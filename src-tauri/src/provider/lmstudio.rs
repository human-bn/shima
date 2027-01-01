//! LM Studio: the interface that is compatible with OpenAI, on this computer. It has no web search.

use serde_json::{Value, json};

use super::{
    Chat, End, Failure, From, Headers, Hears, INSTRUCTIONS, Message, News, Picture, Provider,
    Reader, Speech, Stream, Thoughts, Written, meaning,
    models::{Lines, Model},
    or_picture,
};
use crate::sixtyfour;

/// LM Studio decides about the length when it loads a model. Until then, only this much is certain.
const ROOM: u64 = 4_096;
const SQUARE: u32 = 28;
const LEAST_PICTURE: u64 = 256;
/// A model that LM Studio has loaded for Juno leaves the memory after so many seconds of rest.
const REST: u64 = 300;

pub struct LmStudio(String);

impl LmStudio {
    pub fn at(server: Option<String>) -> Self {
        Self(server.unwrap_or_default())
    }

    /// Loads the model into the memory with the shortest possible answer.
    pub fn load(&self, chat: &Chat) -> Written {
        written(&json!({
            "model": chat.model.id,
            "messages": [{ "role": "user", "content": "." }],
            "max_tokens": 1,
            "stream": false,
            "ttl": REST,
        }))
    }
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
    if message.pictures.is_empty() {
        return json!({ "role": "user", "content": message.text });
    }
    let mut parts: Vec<Value> = message
        .pictures
        .iter()
        .map(|picture| {
            let data = sixtyfour::write(&picture.file);
            json!({ "type": "image_url", "image_url": { "url": format!("data:image/webp;base64,{data}") } })
        })
        .collect();
    parts.push(json!({ "type": "text", "text": message.text }));
    json!({ "role": "user", "content": parts })
}

fn read(model: &Value) -> Option<Model> {
    let id = model["key"].as_str()?;
    if model["type"] != "llm" {
        return None;
    }
    let loaded = &model["loaded_instances"][0]["config"]["context_length"];
    let most = model["max_context_length"].as_u64().unwrap_or(ROOM);
    Some(Model {
        id: id.into(),
        name: model["display_name"].as_str().unwrap_or(id).into(),
        efforts: false,
        sees: model["capabilities"]["vision"] == true,
        search: None,
        skips_thinking: false,
        room: loaded.as_u64().unwrap_or(ROOM.min(most)),
        made: 0,
    })
}

/// Whether the list says that this model is in the memory.
pub fn is_loaded(list: &[u8], id: &str) -> bool {
    let list: Value = serde_json::from_slice(list).unwrap_or_default();
    let mut all = list["models"].as_array().into_iter().flatten();
    all.any(|one| one["key"] == id && one["loaded_instances"][0].is_object())
}

impl Provider for LmStudio {
    fn address(&self) -> String {
        format!("{}/v1/chat/completions", self.0)
    }

    fn question(&self, chat: &Chat, _: &[Value], _: &str) -> Written {
        let mut messages = vec![json!({ "role": "system", "content": INSTRUCTIONS.trim_end() })];
        messages.extend(chat.messages.iter().map(message));
        written(&json!({
            "model": chat.model.id,
            "messages": messages,
            "stream": true,
            "ttl": REST,
        }))
    }

    fn reader(&self) -> Box<dyn Reader> {
        Box::new(Stream::<Answer>::default())
    }

    fn failure(&self, status: u16, wait: Option<u64>, body: &[u8]) -> Failure {
        let body: Value = serde_json::from_slice(body).unwrap_or_default();
        let error = &body["error"];
        let message = error["message"].as_str().or_else(|| error.as_str());
        let message = message.unwrap_or_default();
        if status == 400 && message.contains("context") {
            return Failure::Large;
        }
        or_picture(meaning(status, wait), status, message)
    }

    fn weight(&self, picture: &Picture) -> u64 {
        let squares = |side: u32| u64::from(side.div_ceil(SQUARE));
        (squares(picture.width) * squares(picture.height)).max(LEAST_PICTURE)
    }

    fn list(&self, _: &str) -> (String, Headers) {
        (format!("{}/api/v1/models", self.0), Vec::new())
    }

    fn models(&self, list: &[u8]) -> Option<Vec<Model>> {
        let list: Value = serde_json::from_slice(list).ok()?;
        let models = list["models"].as_array()?;
        // Ollama has a list of the same name at another address, and its models have no key.
        Some(models.iter().filter_map(read).collect())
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
}

impl Hears for Answer {
    fn hear(&mut self, event: &Value, tell: &mut dyn FnMut(News)) -> Option<End> {
        if !event["error"].is_null() {
            return Some(End::Failed(Failure::Failed));
        }
        let choice = &event["choices"][0];
        let text = choice["delta"]["content"].as_str().unwrap_or_default();
        self.speech.say(&self.thoughts.take(text), tell);
        if choice["finish_reason"].is_string() {
            self.speech.say(&self.thoughts.rest(), tell);
            return Some(self.speech.end());
        }
        tell(News::Alive);
        None
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{hear, picture, says};
    use super::*;
    use crate::provider::Effort;

    const LIST: &str = r#"{ "models": [
        { "type": "llm", "key": "google/gemma-4-26b", "display_name": "Gemma 4 26B", "max_context_length": 262144,
          "capabilities": { "vision": true }, "loaded_instances": [{ "id": "a", "config": { "context_length": 16384 } }] },
        { "type": "llm", "key": "small", "display_name": "Small", "max_context_length": 2048,
          "capabilities": { "vision": false }, "loaded_instances": [] },
        { "type": "embedding", "key": "nomic", "display_name": "Nomic", "loaded_instances": [] }
    ] }"#;

    #[test]
    fn its_list_tells_what_a_model_can_and_how_much_fits_jr63_jr30() {
        let models = LmStudio::at(None).models(LIST.as_bytes()).unwrap();
        let facts: Vec<_> = models
            .iter()
            .map(|one| (one.name.as_str(), one.sees, one.room))
            .collect();
        assert_eq!(
            facts,
            [("Gemma 4 26B", true, 16_384), ("Small", false, 2_048)]
        );
        assert!(is_loaded(LIST.as_bytes(), "google/gemma-4-26b"));
        assert!(!is_loaded(LIST.as_bytes(), "small"));
    }

    #[test]
    fn a_question_has_the_form_of_openai_jr27() {
        let mut first = says(From::User, "Where?");
        first.pictures = vec![picture(536)];
        let chat = Chat {
            model: LmStudio::at(None)
                .models(LIST.as_bytes())
                .unwrap()
                .remove(0),
            effort: Effort::High,
            search: true,
            temporary: false,
            messages: vec![first, says(From::Model, "There."), says(From::User, "Why?")],
        };
        let written = LmStudio::at(None).question(&chat, &[], "");
        assert!(written.headers.is_empty());
        let whole: Value = serde_json::from_slice(&written.body).unwrap();
        assert_eq!(whole["messages"][0]["role"], "system");
        assert_eq!(
            whole["messages"][1]["content"][0]["image_url"]["url"],
            "data:image/webp;base64,AQID"
        );
        assert_eq!(whole["messages"][1]["content"][1]["text"], "Where?");
        assert_eq!(whole["messages"][3]["content"], "Why?");
        assert_eq!(whole.get("tools"), None);
        assert_eq!(whole.get("reasoning_effort"), None);
    }

    #[test]
    fn an_answer_is_read_and_its_thoughts_stay_hidden_jr28() {
        let stream = concat!(
            "data: {\"choices\":[{\"delta\":{\"role\":\"assistant\",\"reasoning_content\":\"hm\"},\"finish_reason\":null}]}\n\n",
            "data: {\"choices\":[{\"delta\":{\"content\":\"At 25\"},\"finish_reason\":null}]}\n\n",
            "data: {\"choices\":[{\"delta\":{\"content\":\" mL\"},\"finish_reason\":null}]}\n\n",
            "data: {\"choices\":[{\"delta\":{},\"finish_reason\":\"stop\"}]}\n\ndata: [DONE]\n\n",
        );
        let (text, _, end) = hear(&LmStudio::at(None), stream);
        assert_eq!((text.as_str(), end), ("At 25 mL", Some(End::Done)));
        let wrong = "data: {\"error\":{\"message\":\"no\"}}\n\n";
        assert_eq!(
            hear(&LmStudio::at(None), wrong).2,
            Some(End::Failed(Failure::Failed))
        );
    }
}
