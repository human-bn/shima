//! Ollama: its own chat interface on this computer, streamed as one line for each piece. It only names
//! the words of a web search, and Juno asks for the results.

use serde_json::{Value, json};

use super::{
    Chat, End, Failure, From, Headers, Hears, INSTRUCTIONS, MOST_SEARCHES, Message, News, Picture,
    Provider, Reader, Speech, Stream, Thoughts, Written, meaning,
    models::{Lines, Model},
    or_picture, weight_of, words,
};
use crate::sixtyfour;

/// The lengths that a question can ask for. Another length loads the model anew, so there are only a few,
/// and a longer one needs more memory than a slow computer has.
const LENGTHS: [u64; 3] = [8_192, 16_384, 32_768];
/// The results of a search need this length.
const LEAST_WITH_SEARCH: u64 = 16_384;
/// The models of Ollama see a picture in squares of this many pixels, and each one is a token.
const SQUARE: u32 = 28;
/// Some models need this many tokens for the smallest picture.
const LEAST_PICTURE: u64 = 256;
pub const SEARCH: &str = "web_search";

pub struct Ollama(String);

impl Ollama {
    pub fn at(server: Option<String>) -> Self {
        Self(server.unwrap_or_default())
    }

    /// How long the question with its answer may be. Ollama would cut the beginning without a word. A model
    /// that can search keeps the same length for a question without a search, or it would load again.
    fn length(&self, chat: &Chat) -> u64 {
        let messages = chat.messages.iter().map(|one| weight_of(one, self));
        let all = messages.sum::<u64>() + words(INSTRUCTIONS);
        let least = if chat.model.search.is_some() {
            LEAST_WITH_SEARCH
        } else {
            0
        };
        let fits = |length: &&u64| **length >= least && all + self.answer(**length) <= **length;
        let length = LENGTHS.iter().find(fits).unwrap_or(&LENGTHS[2]);
        (*length).min(chat.model.room)
    }

    /// Loads the model into the memory with the length that the question will need, and says nothing.
    pub fn load(&self, chat: &Chat) -> Written {
        let body = json!({
            "model": chat.model.id,
            "messages": [],
            "stream": false,
            "options": { "num_ctx": self.length(chat) },
        });
        written(&body)
    }
}

fn searches(chat: &Chat) -> bool {
    chat.search && chat.model.search.is_some()
}

fn written(body: &Value) -> Written {
    Written {
        headers: Vec::new(),
        body: body.to_string().into_bytes(),
    }
}

fn message(message: &Message) -> Value {
    if message.from == From::Model {
        return json!({ "role": "assistant", "content": message.text });
    }
    let mut own = json!({ "role": "user", "content": message.text });
    if !message.pictures.is_empty() {
        let all = message.pictures.iter();
        own["images"] = all.map(|one| sixtyfour::write(&one.file)).collect();
    }
    own
}

/// Whether a model that thinks can also answer at once. Older versions of Ollama only tell that it thinks,
/// and all of them take the wish.
fn skips_thinking(facts: &Value, thinks: bool) -> bool {
    facts["thinking"]["values"]
        .as_array()
        .map_or(thinks, |values| {
            values.len() > 1 && values.contains(&false.into())
        })
}

/// What a model can do. A model that cannot answer, or that runs on another computer, is none of ours.
pub fn read(model: &Value, facts: &Value) -> Option<Model> {
    let id = model["name"].as_str()?;
    let is_away = |facts: &Value| {
        facts["remote_host"]
            .as_str()
            .is_some_and(|one| !one.is_empty())
    };
    if is_away(model) || is_away(facts) {
        return None;
    }
    let abilities = [facts, model]
        .into_iter()
        .find_map(|one| one["capabilities"].as_array())?;
    let can = |ability: &str| abilities.iter().any(|one| one == ability);
    if !can("completion") {
        return None;
    }
    let own = facts["model_info"].as_object();
    let mut info = own.into_iter().flatten();
    let length = info
        .find(|(name, _)| name.ends_with(".context_length"))
        .and_then(|(_, length)| length.as_u64())
        .or_else(|| model["details"]["context_length"].as_u64())
        .unwrap_or(LENGTHS[0]);
    Some(Model {
        id: id.into(),
        name: id.into(),
        efforts: false,
        sees: can("vision"),
        search: can("tools").then(|| SEARCH.into()),
        skips_thinking: skips_thinking(facts, can("thinking")),
        room: length.min(LENGTHS[2]),
        made: 0,
    })
}

/// How often the model has searched for this answer.
pub fn searched(paused: &[Value]) -> usize {
    let all = paused.iter().filter_map(Value::as_array).flatten();
    all.filter(|one| one["role"] == "tool").count()
}

impl Provider for Ollama {
    fn address(&self) -> String {
        format!("{}/api/chat", self.0)
    }

    fn question(&self, chat: &Chat, paused: &[Value], _: &str) -> Written {
        let mut messages = vec![json!({ "role": "system", "content": INSTRUCTIONS.trim_end() })];
        messages.extend(chat.messages.iter().map(message));
        messages.extend(paused.iter().filter_map(Value::as_array).flatten().cloned());
        let mut body = json!({
            "model": chat.model.id,
            "messages": messages,
            "stream": true,
            "truncate": false,
            "options": { "num_ctx": self.length(chat) },
        });
        if chat.model.skips_thinking {
            body["think"] = false.into();
        }
        if searches(chat) && searched(paused) < MOST_SEARCHES as usize {
            body["tools"] = json!([{ "type": "function", "function": {
                "name": SEARCH,
                "description": "Searches the web. Use it only if the answer needs current or unknown facts.",
                "parameters": {
                    "type": "object",
                    "properties": { "query": { "type": "string", "description": "The words to search for" } },
                    "required": ["query"],
                },
            } }]);
        }
        written(&body)
    }

    fn reader(&self) -> Box<dyn Reader> {
        Box::new(Stream::<Answer>::of_lines())
    }

    fn failure(&self, status: u16, wait: Option<u64>, body: &[u8]) -> Failure {
        let body: Value = serde_json::from_slice(body).unwrap_or_default();
        let message = body["error"].as_str().unwrap_or_default();
        if status == 400 && message.contains("context length") {
            return Failure::Large;
        }
        or_picture(meaning(status, wait), status, message)
    }

    fn weight(&self, picture: &Picture) -> u64 {
        let squares = |side: u32| u64::from(side.div_ceil(SQUARE));
        (squares(picture.width) * squares(picture.height)).max(LEAST_PICTURE)
    }

    fn list(&self, _: &str) -> (String, Headers) {
        (format!("{}/api/tags", self.0), Vec::new())
    }

    /// Without the abilities of a model, its list says too little. They have an address of their own.
    fn models(&self, list: &[u8]) -> Option<Vec<Model>> {
        let list: Value = serde_json::from_slice(list).ok()?;
        let models = list["models"].as_array()?;
        Some(
            models
                .iter()
                .filter_map(|model| read(model, &Value::Null))
                .collect(),
        )
    }

    fn lines(&self) -> Lines {
        Lines::NONE
    }

    fn answer(&self, room: u64) -> u64 {
        room / 4
    }

    fn away(&self) -> Failure {
        Failure::Down
    }
}

#[derive(Default)]
struct Answer {
    speech: Speech,
    thoughts: Thoughts,
    text: String,
    calls: Vec<Value>,
}

impl Answer {
    fn say(&mut self, text: &str, tell: &mut dyn FnMut(News)) {
        self.text.push_str(text);
        self.speech.say(text, tell);
    }
}

impl Hears for Answer {
    fn hear(&mut self, event: &Value, tell: &mut dyn FnMut(News)) -> Option<End> {
        if event["error"].is_string() {
            return Some(End::Failed(Failure::Failed));
        }
        let message = &event["message"];
        let text = self
            .thoughts
            .take(message["content"].as_str().unwrap_or_default());
        self.say(&text, tell);
        if let Some(calls) = message["tool_calls"].as_array() {
            self.calls.extend(calls.iter().cloned());
        }
        if event["done"] != true {
            tell(News::Alive);
            return None;
        }
        let rest = self.thoughts.rest();
        self.say(&rest, tell);
        if self.calls.is_empty() {
            return Some(self.speech.end());
        }
        tell(News::Searches(true));
        let own = json!({
            "role": "assistant",
            "content": std::mem::take(&mut self.text),
            "tool_calls": std::mem::take(&mut self.calls),
        });
        Some(End::Paused(json!([own])))
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{hear, picture, says};
    use super::*;
    use crate::provider::{Effort, fit};

    fn model(room: u64) -> Model {
        let facts = json!({
            "capabilities": ["completion", "vision", "tools"],
            "model_info": { "qwen25vl.context_length": room, "qwen25vl.block_count": 28 },
        });
        read(&json!({ "name": "qwen2.5vl:7b" }), &facts).unwrap()
    }

    fn chat(room: u64, messages: Vec<Message>) -> Chat {
        Chat {
            model: model(room),
            effort: Effort::Medium,
            search: false,
            temporary: false,
            messages,
        }
    }

    fn body(chat: &Chat, paused: &[Value]) -> Value {
        let written = Ollama::at(None).question(chat, paused, "");
        assert!(written.headers.is_empty());
        serde_json::from_slice(&written.body).unwrap()
    }

    #[test]
    fn a_question_holds_the_instructions_the_chat_and_its_length_jr27_jr31() {
        let mut first = says(From::User, "Where is it?");
        first.pictures = vec![picture(536)];
        let all = vec![
            first,
            says(From::Model, "At 25 mL."),
            says(From::User, "Why?"),
        ];
        let mut chat = chat(128_000, all);
        assert_eq!(body(&chat, &[])["options"]["num_ctx"], 16_384);
        chat.model.search = None;
        let whole = body(&chat, &[]);
        assert_eq!(whole["model"], "qwen2.5vl:7b");
        assert_eq!(whole["messages"][0]["role"], "system");
        assert_eq!(whole["messages"][0]["content"], INSTRUCTIONS.trim_end());
        assert_eq!(
            whole["messages"][1],
            json!({ "role": "user", "content": "Where is it?", "images": ["AQID"] })
        );
        assert_eq!(
            whole["messages"][2],
            json!({ "role": "assistant", "content": "At 25 mL." })
        );
        assert_eq!(whole["options"]["num_ctx"], 8192);
        assert_eq!(whole["truncate"], false);
        assert_eq!(whole.get("tools"), None);
        assert_eq!(whole.get("think"), None);
    }

    #[test]
    fn the_length_grows_with_the_chat_and_never_over_the_model_jr30_jr31() {
        let long = |bytes: usize| vec![says(From::User, &"a".repeat(bytes))];
        let length = |room, bytes| {
            let mut chat = chat(room, long(bytes));
            chat.model.search = None;
            body(&chat, &[])["options"]["num_ctx"].clone()
        };
        assert_eq!(length(128_000, 1_000), 8_192);
        assert_eq!(length(128_000, 20_000), 16_384);
        assert_eq!(length(128_000, 40_000), 32_768);
        assert_eq!(length(4_096, 1_000), 4_096);
        let mut full = chat(4_096, Vec::new());
        for _ in 0..40 {
            full.messages.push(says(From::User, &"a".repeat(400)));
            full.messages.push(says(From::Model, &"b".repeat(400)));
        }
        full.messages.push(says(From::User, "the newest"));
        fit(&mut full, &Ollama::at(None));
        assert!(full.messages.len() < 20 && full.messages.len() > 1);
        assert_eq!(full.messages[0].from, From::User);
        assert_eq!(full.messages.last().unwrap().text, "the newest");
    }

    #[test]
    fn loading_says_nothing_and_asks_for_the_same_length_t12() {
        let chat = chat(128_000, vec![says(From::User, &"a".repeat(20_000))]);
        let written = Ollama::at(None).load(&chat);
        let load: Value = serde_json::from_slice(&written.body).unwrap();
        assert_eq!(load["messages"], json!([]));
        assert_eq!(load["options"], body(&chat, &[])["options"]);
    }

    #[test]
    fn at_most_three_searches_are_offered_and_only_if_the_model_can_jr67() {
        let mut chat = chat(128_000, vec![says(From::User, "news?")]);
        chat.search = true;
        let whole = body(&chat, &[]);
        assert_eq!(whole["tools"][0]["function"]["name"], "web_search");
        assert_eq!(whole["options"]["num_ctx"], 16_384);
        let once = json!([
            { "role": "assistant", "content": "", "tool_calls": [{ "function": { "name": SEARCH, "arguments": { "query": "a" } } }] },
            { "role": "tool", "tool_name": SEARCH, "content": "[]" },
        ]);
        let twice = body(&chat, &[once.clone(), once.clone()]);
        assert!(twice["tools"].is_array());
        assert_eq!(twice["messages"].as_array().unwrap().len(), 6);
        let last = body(&chat, &[once.clone(), once.clone(), once]);
        assert_eq!(last.get("tools"), None);
        chat.model.search = None;
        assert_eq!(body(&chat, &[]).get("tools"), None);
    }

    #[test]
    fn an_answer_is_read_in_pieces_and_its_thoughts_stay_hidden_jr28() {
        let stream = concat!(
            "{\"message\":{\"role\":\"assistant\",\"content\":\"\",\"thinking\":\"hm\"},\"done\":false}\n",
            "{\"message\":{\"content\":\"At **25\"},\"done\":false}\n",
            "{\"message\":{\"content\":\" mL**\"},\"done\":false}\n",
            "{\"message\":{\"content\":\"\"},\"done\":true,\"done_reason\":\"stop\"}\n",
        );
        let (text, _, end) = hear(&Ollama::at(None), stream);
        assert_eq!((text.as_str(), end), ("At **25 mL**", Some(End::Done)));
        let older = "{\"message\":{\"content\":\"<think>I must\"},\"done\":false}\n{\"message\":{\"content\":\" look</think>\\n\\nYes.\"},\"done\":true}\n";
        let (text, _, end) = hear(&Ollama::at(None), older);
        assert_eq!((text.as_str(), end), ("Yes.", Some(End::Done)));
        let empty = "{\"message\":{\"content\":\"\"},\"done\":true}\n";
        assert_eq!(
            hear(&Ollama::at(None), empty).2,
            Some(End::Failed(Failure::Empty))
        );
        let wrong = "{\"message\":{\"content\":\"One\"},\"done\":false}\n{\"error\":\"no\"}\n";
        assert_eq!(
            hear(&Ollama::at(None), wrong).2,
            Some(End::Failed(Failure::Failed))
        );
    }

    #[test]
    fn a_search_pauses_the_answer_with_its_words_jr67() {
        let stream = "{\"message\":{\"content\":\"\",\"tool_calls\":[{\"function\":{\"name\":\"web_search\",\"arguments\":{\"query\":\"pH\"}}}]},\"done\":false}\n{\"message\":{\"content\":\"\"},\"done\":true}\n";
        let (_, searches, end) = hear(&Ollama::at(None), stream);
        assert_eq!(searches, [true]);
        let Some(End::Paused(parts)) = end else {
            panic!("{end:?}")
        };
        assert_eq!(parts[0]["role"], "assistant");
        assert_eq!(
            parts[0]["tool_calls"][0]["function"]["arguments"]["query"],
            "pH"
        );
    }

    #[test]
    fn only_models_that_answer_on_this_computer_count_jr63() {
        let list = json!({ "models": [
            { "name": "a", "capabilities": ["completion", "vision"], "details": { "context_length": 4096 } },
            { "name": "b", "capabilities": ["completion", "tools"], "details": { "context_length": 262_144 } },
            { "name": "c", "capabilities": ["embedding"] },
            { "name": "d:cloud", "capabilities": ["completion"], "remote_host": "https://ollama.com:443" },
            { "name": "older, without its abilities" },
        ] });
        let models = Ollama::at(None)
            .models(list.to_string().as_bytes())
            .unwrap();
        let facts: Vec<_> = models
            .iter()
            .map(|one| (one.id.as_str(), one.sees, one.search.is_some(), one.room))
            .collect();
        assert_eq!(
            facts,
            [("a", true, false, 4096), ("b", false, true, 32_768)]
        );
    }

    #[test]
    fn a_model_skips_its_thinking_only_where_ollama_allows_it_jr63() {
        let asks = |abilities: Value, thinking: Value| {
            let mut facts = json!({ "capabilities": abilities });
            if !thinking.is_null() {
                facts["thinking"] = json!({ "values": thinking });
            }
            let mut chat = chat(8192, vec![says(From::User, "Why?")]);
            chat.model = read(&json!({ "name": "a" }), &facts).unwrap();
            body(&chat, &[]).get("think").cloned()
        };
        let thinks = || json!(["completion", "thinking"]);
        assert_eq!(asks(thinks(), json!([true, false])), Some(json!(false)));
        assert_eq!(
            asks(thinks(), json!([false, "low", "high"])),
            Some(json!(false))
        );
        // Ollama does not allow it, or the model never thinks.
        assert_eq!(asks(thinks(), json!(["low", "medium", "high"])), None);
        assert_eq!(asks(thinks(), json!([true])), None);
        assert_eq!(asks(json!(["completion"]), json!([false])), None);
        // Older versions only tell that a model thinks, and all of them take the wish.
        assert_eq!(asks(thinks(), Value::Null), Some(json!(false)));
        assert_eq!(asks(json!(["completion"]), Value::Null), None);
    }

    #[test]
    fn failures_have_a_meaning_jr46() {
        let why = |status, text: &str| {
            Ollama::at(None).failure(
                status,
                None,
                json!({ "error": text }).to_string().as_bytes(),
            )
        };
        assert_eq!(why(404, "model 'x' not found"), Failure::Model);
        assert_eq!(why(503, "server busy"), Failure::Overloaded);
        assert_eq!(why(500, "more system memory"), Failure::Failed);
        assert_eq!(
            why(400, "exceeds the available context length"),
            Failure::Large
        );
        assert_eq!(
            why(400, "this model cannot read an image"),
            Failure::Picture
        );
        assert_eq!(Ollama::at(None).away(), Failure::Down);
    }
}
