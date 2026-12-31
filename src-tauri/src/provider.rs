//! What every provider has in common. Each one has its own adapter, and nothing else knows its interface.

use std::sync::Arc;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::events::Events;

pub mod chatgpt;
pub mod claude;
pub mod gemini;
pub mod lmstudio;
pub mod mistral;
pub mod models;
pub mod ollama;

use models::{Lines, Model};

/// The fixed instructions of Juno, word for word as in the plan.
pub const INSTRUCTIONS: &str = include_str!("provider/instructions.txt");

/// An answer may use this many tokens, so that thinking does not cut it off.
pub const LONGEST_ANSWER: u32 = 32_000;

/// How often the model may search the web for one answer.
pub const MOST_SEARCHES: u32 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Name {
    Claude,
    Chatgpt,
    Gemini,
    Mistral,
    Ollama,
    LmStudio,
}

impl Name {
    /// The providers that need a key.
    pub const ALL: [Self; 4] = [Self::Claude, Self::Chatgpt, Self::Gemini, Self::Mistral];
    /// The programs that run a model on this computer.
    pub const LOCAL: [Self; 2] = [Self::Ollama, Self::LmStudio];

    pub fn is_local(self) -> bool {
        Self::LOCAL.contains(&self)
    }

    pub fn word(self) -> &'static str {
        match self {
            Self::Claude => "claude",
            Self::Chatgpt => "chatgpt",
            Self::Gemini => "gemini",
            Self::Mistral => "mistral",
            Self::Ollama => "ollama",
            Self::LmStudio => "lm-studio",
        }
    }

    /// The adapter of this provider. All its addresses begin with the same server.
    pub fn at(self, server: Option<String>) -> Box<dyn Provider> {
        match self {
            Self::Claude => Box::new(claude::Claude::at(server)),
            Self::Chatgpt => Box::new(chatgpt::Chatgpt::at(server)),
            Self::Gemini => Box::new(gemini::Gemini::at(server)),
            Self::Mistral => Box::new(mistral::Mistral::at(server)),
            Self::Ollama => Box::new(ollama::Ollama::at(server)),
            Self::LmStudio => Box::new(lmstudio::LmStudio::at(server)),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Effort {
    Low,
    #[default]
    Medium,
    High,
}

impl Effort {
    pub fn word(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum From {
    User,
    Model,
}

/// A picture as it is saved and sent, with its size in pixels.
#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    pub file: Arc<Vec<u8>>,
    pub width: u32,
    pub height: u32,
}

/// Earlier answers hold only their visible text, and never what the model thought.
#[derive(Clone, Debug, PartialEq)]
pub struct Message {
    pub from: From,
    pub text: String,
    pub pictures: Vec<Picture>,
}

/// One question with everything that was said before.
#[derive(Clone, Debug)]
pub struct Chat {
    pub model: Model,
    pub effort: Effort,
    pub search: bool,
    /// Nothing of a temporary chat stays at the provider, wherever it allows that.
    pub temporary: bool,
    pub messages: Vec<Message>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Source {
    pub title: String,
    pub address: String,
}

/// What arrives while a model answers.
#[derive(Clone, Debug, PartialEq)]
pub enum News {
    /// The model has begun to search the web, or it has the results.
    Searches(bool),
    Text(String),
    Source(Source),
    /// The search suggestions of Google, as Google draws them.
    Suggestions(String),
    /// The model works, and there is nothing to show.
    Alive,
    End(End),
}

#[derive(Clone, Debug, PartialEq)]
pub enum End {
    Done,
    /// The provider paused a long answer. The same question goes on with these parts of its answer.
    Paused(Value),
    Failed(Failure),
}

/// Why there is no answer, or only a part of it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case", tag = "why")]
pub enum Failure {
    Lost,
    Overloaded,
    Limited {
        seconds: u64,
    },
    Empty,
    Failed,
    /// The model does not want to answer. Asking again would change nothing.
    Refused,
    Key,
    Model,
    Credit,
    Large,
    /// The provider cannot read a picture of the question.
    Picture,
    /// The program of a local model does not answer.
    Down,
}

pub trait Provider: Sync {
    /// The address that a question goes to, and nothing else.
    fn address(&self) -> String;
    /// The headers with the key, and the body. Earlier messages always look exactly the same.
    fn question(&self, chat: &Chat, paused: &[Value], key: &str) -> Written;
    fn reader(&self) -> Box<dyn Reader>;
    /// What an answer without the status 200 means.
    fn failure(&self, status: u16, wait: Option<u64>, body: &[u8]) -> Failure;
    /// How many tokens a picture needs.
    fn weight(&self, picture: &Picture) -> u64;
    /// The address of the list of models with its headers. Reading it costs nothing.
    fn list(&self, key: &str) -> (String, Headers);
    /// The models that can answer a question of Juno.
    fn models(&self, list: &[u8]) -> Option<Vec<Model>>;
    fn lines(&self) -> Lines;
    /// How much of the room is kept free for the answer.
    fn answer(&self, _room: u64) -> u64 {
        LONGEST_ANSWER.into()
    }
    /// What it means if nobody answers at all.
    fn away(&self) -> Failure {
        Failure::Lost
    }
}

pub type Headers = Vec<(&'static str, String)>;

pub struct Written {
    pub headers: Headers,
    pub body: Vec<u8>,
}

pub trait Reader {
    /// Reads the next piece and tells what is new. False means that the stream is damaged.
    fn read(&mut self, data: &[u8], tell: &mut dyn FnMut(News)) -> bool;
}

/// What an adapter makes of the events of its provider.
trait Hears {
    /// Tells what is new. The last event gives the end of the answer.
    fn hear(&mut self, event: &Value, tell: &mut dyn FnMut(News)) -> Option<End>;
}

#[derive(Default)]
struct Stream<T> {
    events: Events,
    ended: bool,
    hears: T,
}

impl<T: Default> Stream<T> {
    fn of_lines() -> Self {
        Self {
            events: Events::of_lines(),
            ..Self::default()
        }
    }
}

impl<T: Hears> Reader for Stream<T> {
    fn read(&mut self, data: &[u8], tell: &mut dyn FnMut(News)) -> bool {
        let (hears, ended) = (&mut self.hears, &mut self.ended);
        let mut fine = true;
        let whole = self.events.read(data, |text| {
            if *ended || !fine {
                return;
            }
            match serde_json::from_str::<Value>(text) {
                Ok(event) => {
                    if let Some(end) = hears.hear(&event, tell) {
                        *ended = true;
                        tell(News::End(end));
                    }
                }
                Err(_) => fine = false,
            }
        });
        whole && fine
    }
}

/// The visible text of an answer. The results of a search stand between two texts.
#[derive(Default)]
struct Speech {
    said: bool,
    apart: bool,
}

impl Speech {
    fn part(&mut self) {
        self.apart = self.said;
    }

    fn say(&mut self, text: &str, tell: &mut dyn FnMut(News)) {
        if text.is_empty() {
            return;
        }
        if std::mem::take(&mut self.apart) {
            tell(News::Text("\n\n".into()));
        }
        self.said |= !text.trim().is_empty();
        tell(News::Text(text.into()));
    }

    fn end(&self) -> End {
        if self.said {
            End::Done
        } else {
            End::Failed(Failure::Empty)
        }
    }
}

/// What a local model thinks. Some programs write it in front of the answer, between these two words.
#[derive(Default)]
struct Thoughts {
    held: String,
    stage: Stage,
}

#[derive(Default, PartialEq)]
enum Stage {
    #[default]
    Start,
    Inside,
    Over,
}

impl Thoughts {
    const BEGIN: &str = "<think>";
    const END: &str = "</think>";

    /// Gives back what the user may see.
    fn take(&mut self, text: &str) -> String {
        if self.stage == Stage::Over {
            return text.into();
        }
        self.held.push_str(text);
        if self.stage == Stage::Start {
            let start = self.held.trim_start();
            if let Some(rest) = start.strip_prefix(Self::BEGIN) {
                self.held = rest.into();
                self.stage = Stage::Inside;
            } else if Self::BEGIN.starts_with(start) {
                return String::new();
            } else {
                self.stage = Stage::Over;
                return self.rest();
            }
        }
        let Some((_, rest)) = self.held.split_once(Self::END) else {
            return String::new();
        };
        self.held = rest.trim_start().into();
        self.stage = Stage::Over;
        self.rest()
    }

    /// What was held back for nothing, because the answer ended.
    fn rest(&mut self) -> String {
        let rest = std::mem::take(&mut self.held);
        if self.stage == Stage::Inside {
            String::new()
        } else {
            rest
        }
    }
}

fn tell_source(source: &Value, tell: &mut dyn FnMut(News)) {
    if let Some(address) = source["url"].as_str() {
        let title = source["title"].as_str().filter(|title| !title.is_empty());
        tell(News::Source(Source {
            title: title.unwrap_or(address).into(),
            address: address.into(),
        }));
    }
}

/// The failures that mean the same at every provider. The rest is a matter of its own words.
fn meaning(status: u16, wait: Option<u64>) -> Failure {
    match (status, wait) {
        (401, _) => Failure::Key,
        (402, _) => Failure::Credit,
        (403 | 404, _) => Failure::Model,
        (413, _) => Failure::Large,
        (429, Some(seconds)) => Failure::Limited { seconds },
        (429 | 503 | 529, _) => Failure::Overloaded,
        _ => Failure::Failed,
    }
}

/// Whether a question was refused because of its pictures. Every provider says it only in words.
fn or_picture(failure: Failure, status: u16, message: &str) -> Failure {
    let is_about = message.to_lowercase().contains("image");
    if status == 400 && failure == Failure::Failed && is_about {
        Failure::Picture
    } else {
        failure
    }
}

/// A token holds at least this many bytes of text. A smaller guess would leave out too little.
const BYTES_OF_A_TOKEN: u64 = 2;
/// Every message needs a few tokens for itself.
const FRAME: u64 = 8;

fn words(text: &str) -> u64 {
    (text.len() as u64).div_ceil(BYTES_OF_A_TOKEN)
}

fn weight_of(message: &Message, provider: &dyn Provider) -> u64 {
    let pictures = message.pictures.iter().map(|one| provider.weight(one));
    words(&message.text) + pictures.sum::<u64>() + FRAME
}

/// A chat that is too long leaves out its oldest pictures first, and then its oldest questions with their
/// answers. The newest question always stays whole.
pub fn fit(chat: &mut Chat, provider: &dyn Provider) {
    let weigh = |message: &Message| weight_of(message, provider);
    let room = chat
        .model
        .room
        .saturating_sub(provider.answer(chat.model.room) + words(INSTRUCTIONS));
    let mut all: u64 = chat.messages.iter().map(weigh).sum();
    let newest = chat.messages.len().saturating_sub(1);
    for message in &mut chat.messages[..newest] {
        while all > room && !message.pictures.is_empty() {
            all -= provider.weight(&message.pictures.remove(0));
        }
    }
    let mut from = 0;
    while all > room && from < newest {
        all -= weigh(&chat.messages[from]);
        from += 1;
        while from < newest && chat.messages[from].from == From::Model {
            all -= weigh(&chat.messages[from]);
            from += 1;
        }
    }
    chat.messages.drain(..from);
}

#[cfg(test)]
pub mod tests {
    use serde_json::json;

    use super::*;

    pub fn says(from: From, text: &str) -> Message {
        Message {
            from,
            text: text.into(),
            pictures: Vec::new(),
        }
    }

    pub fn picture(side: u32) -> Picture {
        Picture {
            file: Arc::new(vec![1, 2, 3]),
            width: side,
            height: side,
        }
    }

    /// A chat with the default model of a provider.
    pub fn chat(name: Name, messages: Vec<Message>) -> Chat {
        let provider = name.at(None);
        let models = provider.models(&list(name)).unwrap();
        let model = models::sort(models, provider.lines()).auto.unwrap();
        Chat {
            model,
            effort: Effort::Medium,
            search: true,
            temporary: false,
            messages,
        }
    }

    /// The list of models as each provider sends it.
    pub fn list(name: Name) -> Vec<u8> {
        let can = |yes: bool| json!({ "supported": yes });
        let claude = |id: &str, name: &str, day: &str, new: bool| {
            json!({ "type": "model", "id": id, "display_name": name, "created_at": format!("{day}T00:00:00Z"),
                "max_input_tokens": if new { 1_000_000 } else { 200_000 },
                "capabilities": { "effort": can(new), "image_input": can(true), "code_execution": can(new),
                    "server_tools": { "supported": true, "web_search": can(true) } } })
        };
        let gemini = |id: &str, name: &str, method: &str| {
            json!({ "name": format!("models/{id}"), "displayName": name, "inputTokenLimit": 1_048_576,
                "supportedGenerationMethods": [method], "thinking": true })
        };
        let mistral = |id: &str, aliases: Value, made: u64, chats: bool| {
            json!({ "id": id, "aliases": aliases, "created": made, "max_context_length": 1_000_000, "archived": false,
                "capabilities": { "completion_chat": chats, "vision": true, "reasoning": true, "function_calling": true } })
        };
        let list = match name {
            Name::Ollama | Name::LmStudio => json!({ "models": [] }),
            Name::Claude => json!({ "data": [
                claude("claude-sonnet-5-6", "Claude Sonnet 5.6", "2026-12-02", true),
                claude("claude-opus-5-6", "Claude Opus 5.6", "2026-12-03", true),
                claude("claude-haiku-5-5", "Claude Haiku 5.5", "2026-11-01", true),
                claude("claude-haiku-4-5", "Claude Haiku 4.5", "2025-10-01", false),
            ] }),
            Name::Chatgpt => json!({ "data": [
                { "id": "gpt-6.2-sol", "created": 30 }, { "id": "gpt-6.3-astra", "created": 40 },
                { "id": "gpt-6-luna", "created": 20 }, { "id": "gpt-6.1-terra", "created": 25 },
                { "id": "gpt-5.4-mini", "created": 5 }, { "id": "gpt-5.4-mini-2026-03-17", "created": 5 },
                { "id": "gpt-5.5-pro", "created": 6 }, { "id": "gpt-image-2.6-flare", "created": 41 },
                { "id": "gpt-audio-1.5", "created": 1 }, { "id": "gpt-4.1", "created": 1 },
                { "id": "text-embedding-4", "created": 1 }, { "id": "gpt-oss-120b", "created": 2 },
            ] }),
            Name::Gemini => json!({ "models": [
                gemini("gemini-3.8-flash", "Gemini 3.8 Flash", "generateContent"),
                gemini("gemini-3.6-flash", "Gemini 3.6 Flash", "generateContent"),
                gemini("gemini-3.5-flash-lite", "Gemini 3.5 Flash-Lite", "generateContent"),
                gemini("gemini-4-carbon", "Gemini Carbon", "generateContent"),
                gemini("gemini-4-live", "Gemini 4 Live", "bidiGenerateContent"),
                gemini("gemini-3.8-flash-tts", "Gemini 3.8 Flash TTS", "generateContent"),
                gemini("gemma-5", "Gemma 5", "generateContent"),
            ] }),
            Name::Mistral => json!({ "object": "list", "data": [
                mistral("mistral-5-0-flash", json!(["mistral-5-flash"]), 30, true),
                mistral("mistral-5-flash", json!(["mistral-5-0-flash"]), 30, true),
                mistral("mistral-large-latest", json!(["mistral-large-4-0", "mistral-large-4"]), 20, true),
                mistral("mistral-5-nano", json!([]), 30, true),
                mistral("mistral-medium-3-5", json!(["mistral-medium-latest"]), 10, true),
                mistral("mistral-embed", json!([]), 1, false),
            ] }),
        };
        list.to_string().into_bytes()
    }

    pub fn body(chat: &Chat, name: Name) -> Value {
        serde_json::from_slice(&name.at(None).question(chat, &[], "a-key").body).unwrap()
    }

    /// Reads a stream in pieces of this size.
    pub fn read(name: Name, stream: &str, size: usize) -> Vec<News> {
        let (mut reader, mut news) = (name.at(None).reader(), Vec::new());
        for piece in stream.as_bytes().chunks(size) {
            assert!(reader.read(piece, &mut |one| news.push(one)));
        }
        news
    }

    /// Writes events as a provider sends them.
    /// The visible text of a whole stream, when it searches, and how it ends.
    pub fn hear(provider: &dyn Provider, stream: &str) -> (String, Vec<bool>, Option<End>) {
        let mut reader = provider.reader();
        let (mut text, mut searches, mut end) = (String::new(), Vec::new(), None);
        for piece in stream.as_bytes().chunks(7) {
            assert!(reader.read(piece, &mut |news| match news {
                News::Text(more) => text.push_str(&more),
                News::Searches(one) => searches.push(one),
                News::End(last) => end = Some(last),
                _ => {}
            }));
        }
        (text, searches, end)
    }

    pub fn stream(events: &[Value]) -> String {
        events
            .iter()
            .map(|event| format!("event: some\ndata: {event}\n\n"))
            .collect()
    }

    pub fn source(title: &str, address: &str) -> News {
        News::Source(Source {
            title: title.into(),
            address: address.into(),
        })
    }

    #[test]
    fn every_provider_sends_earlier_messages_in_the_same_form_jr27_jr28() {
        for name in Name::ALL {
            let mut question = says(From::User, "Where is it? \"ä\" \n $x$");
            question.pictures = vec![picture(536)];
            let first = chat(name, vec![question]);
            let mut second = first.clone();
            second.messages.extend([
                says(From::Model, "At **25 mL**."),
                says(From::User, "And why?"),
            ]);
            let field = match name {
                Name::Ollama | Name::LmStudio => "messages",
                Name::Claude => "messages",
                Name::Chatgpt | Name::Gemini => "input",
                Name::Mistral => "inputs",
            };
            let (first, second) = (body(&first, name), body(&second, name));
            assert_eq!(second[field].as_array().unwrap().len(), 3, "{name:?}");
            assert_eq!(first[field][0].to_string(), second[field][0].to_string());
            assert!(second[field][0].to_string().contains("AQID"), "{name:?}");
            assert!(second[field][1].to_string().contains("At **25 mL**."));
        }
    }

    #[test]
    fn auto_asks_only_the_default_model_of_every_provider_jr30_jr34() {
        for (name, model, longest) in [
            (Name::Claude, "claude-sonnet-5-6", "/max_tokens"),
            (Name::Chatgpt, "gpt-6.2-sol", "/max_output_tokens"),
            (
                Name::Gemini,
                "gemini-3.8-flash",
                "/generation_config/max_output_tokens",
            ),
            (
                Name::Mistral,
                "mistral-5-flash",
                "/completion_args/max_tokens",
            ),
        ] {
            let asked = body(&chat(name, vec![says(From::User, "a")]), name);
            assert_eq!(asked["model"], model);
            assert_eq!(asked.pointer(longest), Some(&json!(32_000)), "{name:?}");
            assert_eq!(asked["stream"], true);
        }
    }

    #[test]
    fn no_provider_stores_a_question_jr29() {
        for name in [Name::Chatgpt, Name::Gemini, Name::Mistral] {
            let asked = body(&chat(name, vec![says(From::User, "a")]), name);
            assert_eq!(asked["store"], false, "{name:?}");
        }
    }

    #[test]
    fn the_effort_is_sent_only_to_a_model_with_levels_j19() {
        for (name, place) in [
            (Name::Claude, "/output_config/effort"),
            (Name::Chatgpt, "/reasoning/effort"),
            (Name::Gemini, "/generation_config/thinking_level"),
            (Name::Mistral, "/completion_args/reasoning_effort"),
        ] {
            let mut one = chat(name, vec![says(From::User, "a")]);
            one.model.efforts = true;
            for (effort, word) in [
                (Effort::Low, "low"),
                (Effort::Medium, "medium"),
                (Effort::High, "high"),
            ] {
                one.effort = effort;
                assert_eq!(
                    body(&one, name).pointer(place),
                    Some(&json!(word)),
                    "{name:?}"
                );
            }
            one.model.efforts = false;
            assert_eq!(body(&one, name).pointer(place), None, "{name:?}");
        }
    }

    #[test]
    fn the_search_can_be_left_out() {
        for name in Name::ALL {
            let mut one = chat(name, vec![says(From::User, "a")]);
            assert!(body(&one, name)["tools"][0]["type"].is_string(), "{name:?}");
            one.search = false;
            assert_eq!(body(&one, name).get("tools"), None, "{name:?}");
            one.search = true;
            one.model.search = None;
            assert_eq!(body(&one, name).get("tools"), None, "{name:?}");
        }
    }

    #[test]
    fn the_key_stands_only_in_a_header_and_goes_only_to_its_provider_jr32() {
        for (name, server) in [
            (Name::Claude, "https://api.anthropic.com/v1/"),
            (Name::Chatgpt, "https://api.openai.com/v1/"),
            (
                Name::Gemini,
                "https://generativelanguage.googleapis.com/v1beta/",
            ),
            (Name::Mistral, "https://api.mistral.ai/v1/"),
        ] {
            let provider = name.at(None);
            let written = provider.question(&chat(name, vec![says(From::User, "a")]), &[], "a-key");
            let (list, headers) = provider.list("a-key");
            for (address, headers) in [(provider.address(), written.headers), (list, headers)] {
                assert!(
                    address.starts_with(server) && !address.contains("a-key"),
                    "{address}"
                );
                assert_eq!(
                    headers
                        .iter()
                        .filter(|(_, value)| value.contains("a-key"))
                        .count(),
                    1
                );
            }
            assert!(!String::from_utf8(written.body).unwrap().contains("a-key"));
        }
    }

    #[test]
    fn a_refused_picture_is_told_apart_jr48() {
        for name in Name::ALL {
            let failure = |status, message: &str| {
                let body = json!({ "error": { "message": message }, "message": message });
                name.at(None)
                    .failure(status, None, body.to_string().as_bytes())
            };
            assert_eq!(
                failure(400, "Could not process image"),
                Failure::Picture,
                "{name:?}"
            );
            assert_eq!(
                failure(400, "messages: too short"),
                Failure::Failed,
                "{name:?}"
            );
            assert_eq!(failure(500, "image"), Failure::Failed, "{name:?}");
        }
    }

    #[test]
    fn a_damaged_stream_is_noticed_everywhere() {
        for name in Name::ALL {
            assert!(!name.at(None).reader().read(b"data: {broken\n", &mut |_| {}));
        }
    }

    /// Every row of the table of failures that a status decides, for every provider.
    #[test]
    fn every_status_has_its_meaning_everywhere_jr46() {
        for name in Name::ALL {
            for (status, wait, failure) in [
                (401, None, Failure::Key),
                (402, None, Failure::Credit),
                (403, None, Failure::Model),
                (404, None, Failure::Model),
                (413, None, Failure::Large),
                (429, Some(24), Failure::Limited { seconds: 24 }),
                (429, None, Failure::Overloaded),
                (503, None, Failure::Overloaded),
                (529, None, Failure::Overloaded),
                (500, None, Failure::Failed),
                (400, None, Failure::Failed),
                (302, None, Failure::Failed),
            ] {
                for body in [
                    "{}",
                    "no json",
                    "{\"error\":{\"code\":null,\"message\":null}}",
                ] {
                    assert_eq!(
                        name.at(None).failure(status, wait, body.as_bytes()),
                        failure,
                        "{name:?} {status}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_long_chat_leaves_out_pictures_first_and_then_questions_jr31() {
        let long = || {
            let mut messages = Vec::new();
            for number in 0..100 {
                let mut question = says(From::User, &format!("question {number:02}"));
                question.pictures = vec![picture(100)];
                messages.extend([question, says(From::Model, "answer")]);
            }
            messages.push(says(From::User, "the newest"));
            messages
        };
        // Every picture weighs 16 tokens at Claude. The room is told without the answer and the instructions.
        let cut = |messages: Vec<Message>, room: u64| {
            let mut one = chat(Name::Claude, messages);
            one.model.room =
                u64::from(LONGEST_ANSWER) + INSTRUCTIONS.len().div_ceil(2) as u64 + room;
            fit(&mut one, &*Name::Claude.at(None));
            one
        };
        let pictures = |chat: &Chat| -> Vec<usize> {
            let has = |(at, one): (usize, &Message)| (!one.pictures.is_empty()).then_some(at / 2);
            chat.messages.iter().enumerate().filter_map(has).collect()
        };
        let whole = cut(long(), 1_000_000);
        assert_eq!((whole.messages.len(), pictures(&whole).len()), (201, 100));
        let words: u64 = 100 * (6 + 8) + 100 * (3 + 8) + 5 + 8;
        let fewer = cut(long(), words + 50 * 16);
        assert_eq!(fewer.messages.len(), 201);
        assert_eq!(pictures(&fewer).first(), Some(&50));
        let short = cut(long(), 300);
        assert!(pictures(&short).is_empty() && short.messages.len() < 30);
        assert_eq!(short.messages[0].from, From::User);
        assert_eq!(short.messages.last().unwrap().text, "the newest");
        let only = cut(vec![says(From::User, &"word ".repeat(1000))], 10);
        assert_eq!(only.messages.len(), 1);
    }

    #[test]
    fn the_instructions_are_those_of_the_plan() {
        let plan = include_str!("../../docs/plan/Juno.md");
        let begin = plan.find("You are Juno,").unwrap();
        let end = begin + plan[begin..].find("\n```").unwrap();
        assert_eq!(INSTRUCTIONS.trim_end(), &plan[begin..end]);
    }
}
