//! Claude: the Messages interface, streamed.

use serde::Deserialize;
use serde_json::{Value, json};

use super::{
    Chat, Effort, End, Failure, From, INSTRUCTIONS, LONGEST_ANSWER, MOST_SEARCHES, Message, News,
    Picture, Provider, Reader, Source, Written,
};
use crate::{events::Events, sixtyfour};

const ADDRESS: &str = "https://api.anthropic.com/v1/messages";
const VERSION: &str = "2026-10-21";
/// The default model. Only the user chooses the strong one.
const AUTO: &str = "claude-sonnet-5-6";
/// How many tokens fit into every current model.
const ROOM: u64 = 1_000_000;
/// The model sees a picture in squares of this many pixels, and each one is a token.
const SQUARE: u32 = 28;

pub struct Claude {
    pub address: String,
}

impl Default for Claude {
    fn default() -> Self {
        Self {
            address: ADDRESS.into(),
        }
    }
}

fn written(message: &Message) -> Value {
    let mut parts: Vec<Value> = message
        .pictures
        .iter()
        .map(|picture| {
            let data = sixtyfour::write(&picture.file);
            json!({ "type": "image", "source": {
                "type": "base64", "media_type": "image/webp", "data": data,
            } })
        })
        .collect();
    parts.push(json!({ "type": "text", "text": message.text }));
    let role = match message.from {
        From::User => "user",
        From::Model => "assistant",
    };
    json!({ "role": role, "content": parts })
}

impl Provider for Claude {
    fn address(&self) -> String {
        self.address.clone()
    }

    fn question(&self, chat: &Chat, paused: &[Value], key: &str) -> Written {
        let effort = match chat.effort {
            Effort::Low => "low",
            Effort::Medium => "medium",
            Effort::High => "high",
        };
        let mut messages: Vec<Value> = chat.messages.iter().map(written).collect();
        for parts in paused {
            messages.push(json!({ "role": "assistant", "content": parts }));
        }
        let mut body = json!({
            "model": chat.model.as_deref().unwrap_or(AUTO),
            "max_tokens": LONGEST_ANSWER,
            "stream": true,
            "output_config": { "effort": effort },
            "system": INSTRUCTIONS.trim_end(),
            "messages": messages,
        });
        if chat.search {
            // The model calls the search itself. Otherwise it would write and run code for it first.
            body["tools"] = json!([{
                "type": "web_search_20260318", "name": "web_search",
                "max_uses": MOST_SEARCHES, "allowed_callers": ["direct"],
            }]);
        }
        if !chat.temporary {
            body["cache_control"] = json!({ "type": "ephemeral" });
        }
        Written {
            headers: vec![
                ("content-type", "application/json".into()),
                ("anthropic-version", VERSION.into()),
                ("x-api-key", key.into()),
            ],
            body: body.to_string().into_bytes(),
        }
    }

    fn reader(&self) -> Box<dyn Reader> {
        Box::new(Stream::default())
    }

    fn failure(&self, status: u16, wait: Option<u64>, body: &[u8]) -> Failure {
        let error = serde_json::from_slice::<Whole>(body)
            .map(|whole| whole.error)
            .unwrap_or_default();
        match (status, wait) {
            (401, _) => Failure::Key,
            (402, _) => Failure::Credit,
            (403 | 404, _) => Failure::Model,
            (413, _) => Failure::Large,
            _ if error.is_about_credit() => Failure::Credit,
            (429, Some(seconds)) => Failure::Limited { seconds },
            (429 | 503 | 529, _) => Failure::Overloaded,
            _ => Failure::Failed,
        }
    }

    fn room(&self) -> u64 {
        ROOM
    }

    fn weight(&self, picture: &Picture) -> u64 {
        u64::from(picture.width.div_ceil(SQUARE)) * u64::from(picture.height.div_ceil(SQUARE))
    }
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Whole {
    error: Error,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Error {
    #[serde(rename = "type")]
    kind: String,
    message: String,
    details: Option<Details>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Details {
    error_code: String,
}

impl Error {
    fn is_about_credit(&self) -> bool {
        let limit = |details: &Details| details.error_code == "enforced_spend_limit_reached";
        self.kind == "billing_error"
            || self.details.as_ref().is_some_and(limit)
            || self.message.contains("credit balance")
            || self.message.contains("usage limits")
    }

    /// The same error inside of a stream has no status.
    fn failure(&self) -> Failure {
        match self.kind.as_str() {
            _ if self.is_about_credit() => Failure::Credit,
            "overloaded_error" | "rate_limit_error" => Failure::Overloaded,
            "authentication_error" => Failure::Key,
            "permission_error" | "not_found_error" => Failure::Model,
            "request_too_large" => Failure::Large,
            _ => Failure::Failed,
        }
    }
}

/// The parts of an answer are kept only until it ends, because a paused answer goes on with them.
#[derive(Default)]
struct Stream {
    events: Events,
    parts: Vec<Value>,
    pieces: String,
    reason: Option<String>,
    said: bool,
    /// The results of a search stand between two texts.
    apart: bool,
    ended: bool,
}

impl Reader for Stream {
    fn read(&mut self, data: &[u8], tell: &mut dyn FnMut(News)) -> bool {
        let mut events = std::mem::take(&mut self.events);
        let mut fine = true;
        let whole = events.read(data, |text| {
            if self.ended || !fine {
                return;
            }
            match serde_json::from_str::<Value>(text) {
                Ok(event) => self.hear(&event, tell),
                Err(_) => fine = false,
            }
        });
        self.events = events;
        whole && fine
    }
}

impl Stream {
    fn hear(&mut self, event: &Value, tell: &mut dyn FnMut(News)) {
        match event["type"].as_str().unwrap_or_default() {
            "content_block_start" => self.begin(&event["content_block"], tell),
            "content_block_delta" => self.go_on(&event["delta"], tell),
            "content_block_stop" => self.finish_part(),
            "message_delta" => {
                if let Some(reason) = event["delta"]["stop_reason"].as_str() {
                    self.reason = Some(reason.into());
                }
            }
            "message_stop" => {
                self.ended = true;
                tell(News::End(self.end()));
            }
            "error" => {
                self.ended = true;
                let error: Error =
                    serde_json::from_value(event["error"].clone()).unwrap_or_default();
                tell(News::End(End::Failed(error.failure())));
            }
            _ => {}
        }
    }

    fn end(&mut self) -> End {
        match self.reason.as_deref() {
            Some("pause_turn") => End::Paused(std::mem::take(&mut self.parts).into()),
            Some("refusal") => End::Failed(Failure::Failed),
            _ if !self.said => End::Failed(Failure::Empty),
            _ => End::Done,
        }
    }

    fn begin(&mut self, part: &Value, tell: &mut dyn FnMut(News)) {
        self.pieces.clear();
        self.parts.push(part.clone());
        match part["type"].as_str().unwrap_or_default() {
            "server_tool_use" => tell(News::Searches(true)),
            "web_search_tool_result" => {
                self.apart = self.said;
                tell(News::Searches(false));
            }
            "text" => self.say(part["text"].as_str().unwrap_or_default(), tell),
            _ => {}
        }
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

    fn go_on(&mut self, delta: &Value, tell: &mut dyn FnMut(News)) {
        let Some(part) = self.parts.last_mut() else {
            return;
        };
        let mut add = |field: &str| {
            let more = delta[field].as_str().unwrap_or_default();
            let before = part[field].as_str().unwrap_or_default();
            part[field] = format!("{before}{more}").into();
        };
        match delta["type"].as_str().unwrap_or_default() {
            "text_delta" => {
                add("text");
                let text = delta["text"].as_str().unwrap_or_default().to_owned();
                self.say(&text, tell);
            }
            "thinking_delta" => add("thinking"),
            "signature_delta" => add("signature"),
            "input_json_delta" => {
                self.pieces
                    .push_str(delta["partial_json"].as_str().unwrap_or_default());
            }
            "citations_delta" => {
                let source = &delta["citation"];
                if !part["citations"].is_array() {
                    part["citations"] = json!([]);
                }
                if let Some(all) = part["citations"].as_array_mut() {
                    all.push(source.clone());
                }
                if let Some(address) = source["url"].as_str() {
                    let title = source["title"].as_str().filter(|title| !title.is_empty());
                    tell(News::Source(Source {
                        title: title.unwrap_or(address).into(),
                        address: address.into(),
                    }));
                }
            }
            _ => {}
        }
    }

    fn finish_part(&mut self) {
        if let (Some(part), false) = (self.parts.last_mut(), self.pieces.is_empty()) {
            part["input"] = serde_json::from_str(&self.pieces).unwrap_or_else(|_| json!({}));
            self.pieces.clear();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::provider::tests::{chat, picture, says};

    fn body(chat: &Chat) -> String {
        String::from_utf8(Claude::default().question(chat, &[], "a-key").body).unwrap()
    }

    fn read(stream: &str, size: usize) -> Vec<News> {
        let (mut reader, mut news) = (Claude::default().reader(), Vec::new());
        for piece in stream.as_bytes().chunks(size) {
            assert!(reader.read(piece, &mut |one| news.push(one)));
        }
        news
    }

    /// Writes one event as the provider sends it.
    fn event(content: Value) -> String {
        let kind = content["type"].as_str().unwrap_or_default().to_owned();
        format!("event: {kind}\ndata: {content}\n\n")
    }

    fn text(at: u32, text: &str) -> String {
        event(
            json!({ "type": "content_block_start", "index": at, "content_block": { "type": "text", "text": "" } }),
        ) + &event(
            json!({ "type": "content_block_delta", "index": at, "delta": { "type": "text_delta", "text": text } }),
        ) + &event(json!({ "type": "content_block_stop", "index": at }))
    }

    fn ends(reason: &str) -> String {
        event(json!({ "type": "message_delta", "delta": { "stop_reason": reason } }))
            + &event(json!({ "type": "message_stop" }))
    }

    #[test]
    fn earlier_messages_are_sent_in_exactly_the_same_form_jr27_jr28() {
        let mut question = says(From::User, "Where is it? \"ä\" \n $x$");
        question.pictures = vec![picture(536)];
        let first = chat(vec![question]);
        let mut second = first.clone();
        second.messages.extend([
            says(From::Model, "At **25 mL**."),
            says(From::User, "And why?"),
        ]);
        let messages = |chat: &Chat| {
            let body = body(chat);
            let from = body.find("\"messages\":[").unwrap();
            let to = body.find("],\"model\"").unwrap();
            body[from..to].to_owned()
        };
        assert!(messages(&second).starts_with(&messages(&first)));
        let whole: Value = serde_json::from_str(&body(&second)).unwrap();
        assert_eq!(whole["system"], INSTRUCTIONS.trim_end());
        assert_eq!(
            whole["messages"][0]["content"][0]["source"]["media_type"],
            "image/webp"
        );
        assert_eq!(whole["messages"][0]["content"][0]["source"]["data"], "AQID");
        assert_eq!(whole["messages"][1]["content"][0]["text"], "At **25 mL**.");
        assert_eq!(
            whole["messages"][2]["content"],
            json!([{ "type": "text", "text": "And why?" }])
        );
    }

    #[test]
    fn auto_asks_only_the_default_model_jr34_jr30() {
        for number in 0..100 {
            let mut one = chat(vec![says(From::User, "a question")]);
            one.effort = [Effort::Low, Effort::Medium, Effort::High][number % 3];
            let whole: Value = serde_json::from_str(&body(&one)).unwrap();
            assert_eq!(whole["model"], "claude-sonnet-5-6");
            assert_eq!(whole["max_tokens"], 32_000);
            assert_eq!(
                whole["output_config"]["effort"],
                ["low", "medium", "high"][number % 3]
            );
            assert_eq!(whole["stream"], true);
            assert_eq!(whole.get("thinking"), None);
        }
    }

    #[test]
    fn the_search_and_the_kept_beginning_can_be_left_out_jr29() {
        let mut one = chat(vec![says(From::User, "a question")]);
        let whole: Value = serde_json::from_str(&body(&one)).unwrap();
        assert_eq!(whole["tools"][0]["max_uses"], 3);
        assert_eq!(whole["cache_control"]["type"], "ephemeral");
        (one.search, one.temporary) = (false, true);
        let whole: Value = serde_json::from_str(&body(&one)).unwrap();
        assert_eq!(
            (whole.get("tools"), whole.get("cache_control")),
            (None, None)
        );
    }

    #[test]
    fn the_key_is_only_in_its_header_jr32() {
        let written = Claude::default().question(&chat(vec![says(From::User, "a")]), &[], "a-key");
        assert!(written.headers.contains(&("x-api-key", "a-key".into())));
        assert!(!String::from_utf8(written.body).unwrap().contains("a-key"));
        assert_eq!(
            Claude::default().address(),
            "https://api.anthropic.com/v1/messages"
        );
    }

    #[test]
    fn an_answer_with_a_search_is_read_in_pieces_of_every_size() {
        let source = json!({ "type": "web_search_result_location", "url": "https://a.org/x", "title": "Titration", "encrypted_index": "E" });
        let stream = event(json!({ "type": "message_start", "message": {} }))
            + &event(json!({ "type": "ping" }))
            + &event(
                json!({ "type": "content_block_start", "index": 0, "content_block": { "type": "thinking", "thinking": "" } }),
            )
            + &event(
                json!({ "type": "content_block_delta", "index": 0, "delta": { "type": "thinking_delta", "thinking": "secret thoughts" } }),
            )
            + &event(
                json!({ "type": "content_block_start", "index": 1, "content_block": { "type": "server_tool_use", "name": "web_search" } }),
            )
            + &event(
                json!({ "type": "content_block_delta", "index": 1, "delta": { "type": "input_json_delta", "partial_json": "{\"query\":" } }),
            )
            + &event(
                json!({ "type": "content_block_start", "index": 2, "content_block": { "type": "web_search_tool_result", "content": [] } }),
            )
            + &event(
                json!({ "type": "content_block_start", "index": 3, "content_block": { "type": "text", "text": "" } }),
            )
            + &event(
                json!({ "type": "content_block_delta", "index": 3, "delta": { "type": "text_delta", "text": "Zwölf — 12" } }),
            )
            + &event(
                json!({ "type": "content_block_delta", "index": 3, "delta": { "type": "citations_delta", "citation": source } }),
            )
            + &event(json!({ "type": "a_new_event", "index": 3 }))
            + &ends("end_turn");
        let wanted = [
            News::Searches(true),
            News::Searches(false),
            News::Text("Zwölf — 12".into()),
            News::Source(Source {
                title: "Titration".into(),
                address: "https://a.org/x".into(),
            }),
            News::End(End::Done),
        ];
        for size in [1, 2, 3, 7, 64, 100_000] {
            assert_eq!(read(&stream, size), wanted, "{size}");
        }
    }

    #[test]
    fn text_after_a_search_begins_a_new_paragraph() {
        let result = event(
            json!({ "type": "content_block_start", "index": 1, "content_block": { "type": "web_search_tool_result", "content": [] } }),
        );
        let stream = text(0, "I will look it up.")
            + &result
            + &text(2, "It is ")
            + &text(3, "25 mL.")
            + &ends("end_turn");
        let said: String = read(&stream, 100_000)
            .into_iter()
            .filter_map(|one| {
                if let News::Text(text) = one {
                    Some(text)
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(said, "I will look it up.\n\nIt is 25 mL.");
    }

    #[test]
    fn a_paused_answer_goes_on_with_its_own_parts() {
        let stream = event(
            json!({ "type": "content_block_start", "index": 0, "content_block": { "type": "server_tool_use", "id": "s1", "name": "web_search", "input": {} } }),
        ) + &event(
            json!({ "type": "content_block_delta", "index": 0, "delta": { "type": "input_json_delta", "partial_json": "{\"query\":" } }),
        ) + &event(
            json!({ "type": "content_block_delta", "index": 0, "delta": { "type": "input_json_delta", "partial_json": "\"pH\"}" } }),
        ) + &event(json!({ "type": "content_block_stop", "index": 0 }))
            + &ends("pause_turn");
        let News::End(End::Paused(parts)) = read(&stream, 5).pop().unwrap() else {
            panic!("the answer is not paused");
        };
        assert_eq!(
            parts,
            json!([{ "type": "server_tool_use", "id": "s1", "name": "web_search", "input": { "query": "pH" } }])
        );
        let written = Claude::default().question(
            &chat(vec![says(From::User, "a")]),
            std::slice::from_ref(&parts),
            "k",
        );
        let whole: Value = serde_json::from_slice(&written.body).unwrap();
        assert_eq!(
            whole["messages"][1],
            json!({ "role": "assistant", "content": parts })
        );
    }

    #[test]
    fn every_end_has_its_meaning_jr46() {
        let last = |stream: String| read(&stream, 9).pop().unwrap();
        let failed = |failure| News::End(End::Failed(failure));
        assert_eq!(last(ends("end_turn")), failed(Failure::Empty));
        assert_eq!(
            last(text(0, " \n ") + &ends("end_turn")),
            failed(Failure::Empty)
        );
        assert_eq!(
            last(text(0, "half") + &ends("max_tokens")),
            News::End(End::Done)
        );
        assert_eq!(
            last(text(0, "half") + &ends("refusal")),
            failed(Failure::Failed)
        );
        for (kind, failure) in [
            ("overloaded_error", Failure::Overloaded),
            ("rate_limit_error", Failure::Overloaded),
            ("api_error", Failure::Failed),
            ("authentication_error", Failure::Key),
            ("billing_error", Failure::Credit),
        ] {
            let error = event(json!({ "type": "error", "error": { "type": kind, "message": "" } }));
            assert_eq!(
                last(text(0, "half") + &error + &ends("end_turn")),
                failed(failure),
                "{kind}"
            );
        }
    }

    #[test]
    fn every_status_has_its_meaning_jr46() {
        let meaning = |status, wait, body: Value| {
            Claude::default().failure(status, wait, body.to_string().as_bytes())
        };
        let error = |kind: &str, message: &str| json!({ "type": "error", "error": { "type": kind, "message": message } });
        for (status, wait, body, failure) in [
            (
                401,
                None,
                error("authentication_error", "invalid x-api-key"),
                Failure::Key,
            ),
            (402, None, error("billing_error", ""), Failure::Credit),
            (
                400,
                None,
                error(
                    "invalid_request_error",
                    "Your credit balance is too low to access the API.",
                ),
                Failure::Credit,
            ),
            (403, None, error("permission_error", ""), Failure::Model),
            (
                404,
                None,
                error("not_found_error", "model: x"),
                Failure::Model,
            ),
            (413, None, error("request_too_large", ""), Failure::Large),
            (
                429,
                Some(24),
                error("rate_limit_error", ""),
                Failure::Limited { seconds: 24 },
            ),
            (
                429,
                None,
                error("rate_limit_error", ""),
                Failure::Overloaded,
            ),
            (
                529,
                None,
                error("overloaded_error", ""),
                Failure::Overloaded,
            ),
            (
                503,
                None,
                json!("no json of the provider"),
                Failure::Overloaded,
            ),
            (500, None, error("api_error", ""), Failure::Failed),
            (
                400,
                None,
                error("invalid_request_error", "messages: too short"),
                Failure::Failed,
            ),
            (302, None, json!(null), Failure::Failed),
        ] {
            assert_eq!(meaning(status, wait, body), failure, "{status}");
        }
        let limit = json!({ "error": { "type": "rate_limit_error", "message": "", "details": { "error_code": "enforced_spend_limit_reached" } } });
        assert_eq!(meaning(429, None, limit), Failure::Credit);
    }

    #[test]
    fn a_damaged_stream_is_noticed() {
        assert!(
            !Claude::default()
                .reader()
                .read(b"data: {broken\n", &mut |_| {})
        );
    }

    #[test]
    fn a_picture_needs_as_many_tokens_as_it_has_squares() {
        assert_eq!(Claude::default().weight(&picture(1568)), 56 * 56);
        assert_eq!(Claude::default().weight(&picture(29)), 4);
    }
}
