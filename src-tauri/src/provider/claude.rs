//! Claude: the Messages interface, streamed.

use serde::Deserialize;
use serde_json::{Value, json};

use super::{
    Chat, End, Failure, From, Headers, Hears, INSTRUCTIONS, LONGEST_ANSWER, MOST_SEARCHES, Message,
    News, Picture, Provider, Reader, Speech, Stream, Written, meaning,
    models::{Lines, Model},
    or_picture, tell_source,
};
use crate::sixtyfour;

const SERVER: &str = "https://api.anthropic.com";
const VERSION: &str = "2026-10-21";
/// How many tokens fit into a model that does not say it.
const ROOM: u64 = 200_000;
/// The model sees a picture in squares of this many pixels, and each one is a token.
const SQUARE: u32 = 28;

pub struct Claude(String);

impl Claude {
    pub fn at(server: Option<String>) -> Self {
        Self(server.unwrap_or_else(|| SERVER.into()))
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

fn headers(key: &str) -> Headers {
    vec![
        ("anthropic-version", VERSION.into()),
        ("x-api-key", key.into()),
    ]
}

impl Provider for Claude {
    fn address(&self) -> String {
        format!("{}/v1/messages", self.0)
    }

    fn question(&self, chat: &Chat, paused: &[Value], key: &str) -> Written {
        let mut messages: Vec<Value> = chat.messages.iter().map(written).collect();
        for parts in paused {
            messages.push(json!({ "role": "assistant", "content": parts }));
        }
        let mut body = json!({
            "model": chat.model.id,
            "max_tokens": LONGEST_ANSWER,
            "stream": true,
            "system": INSTRUCTIONS.trim_end(),
            "messages": messages,
        });
        if chat.model.efforts {
            body["output_config"] = json!({ "effort": chat.effort.word() });
        }
        if let (true, Some(tool)) = (chat.search, &chat.model.search) {
            // The model calls the search itself. Otherwise it would write and run code for it first.
            body["tools"] = json!([{
                "type": tool, "name": "web_search",
                "max_uses": MOST_SEARCHES, "allowed_callers": ["direct"],
            }]);
        }
        if !chat.temporary {
            body["cache_control"] = json!({ "type": "ephemeral" });
        }
        Written {
            headers: headers(key),
            body: body.to_string().into_bytes(),
        }
    }

    fn reader(&self) -> Box<dyn Reader> {
        Box::new(Stream::<Answer>::default())
    }

    fn failure(&self, status: u16, wait: Option<u64>, body: &[u8]) -> Failure {
        let error = serde_json::from_slice::<Whole>(body)
            .map(|whole| whole.error)
            .unwrap_or_default();
        match meaning(status, wait) {
            Failure::Limited { .. } | Failure::Overloaded | Failure::Failed
                if error.is_about_credit() =>
            {
                Failure::Credit
            }
            failure => or_picture(failure, status, &error.message),
        }
    }

    fn weight(&self, picture: &Picture) -> u64 {
        u64::from(picture.width.div_ceil(SQUARE)) * u64::from(picture.height.div_ceil(SQUARE))
    }

    fn list(&self, key: &str) -> (String, Headers) {
        (format!("{}/v1/models?limit=1000", self.0), headers(key))
    }

    fn models(&self, list: &[u8]) -> Option<Vec<Model>> {
        let list: Value = serde_json::from_slice(list).ok()?;
        let read = |model: &Value| {
            let id = model["id"].as_str()?;
            let can = |what: &Value| what["supported"] == true;
            let abilities = &model["capabilities"];
            let name = model["display_name"].as_str().unwrap_or(id);
            let day = model["created_at"].as_str().unwrap_or_default();
            // Only a model whose code can call the search knows the newer tool.
            let search = match (
                can(&abilities["server_tools"]["web_search"]),
                can(&abilities["code_execution"]),
            ) {
                (true, true) => Some("web_search_20260318"),
                (true, false) => Some("web_search_20250305"),
                _ => None,
            };
            Some(Model {
                id: id.into(),
                name: name.strip_prefix("Claude ").unwrap_or(name).into(),
                efforts: can(&abilities["effort"]),
                sees: can(&abilities["image_input"]),
                search: search.map(Into::into),
                skips_thinking: false,
                room: model["max_input_tokens"]
                    .as_u64()
                    .filter(|room| *room > 0)
                    .unwrap_or(ROOM),
                made: day
                    .chars()
                    .filter(char::is_ascii_digit)
                    .take(8)
                    .collect::<String>()
                    .parse()
                    .unwrap_or(0),
            })
        };
        Some(list["data"].as_array()?.iter().filter_map(read).collect())
    }

    fn lines(&self) -> Lines {
        Lines {
            strong: "opus",
            auto: "sonnet",
            light: "haiku",
        }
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
struct Answer {
    parts: Vec<Value>,
    pieces: String,
    reason: Option<String>,
    speech: Speech,
}

impl Hears for Answer {
    fn hear(&mut self, event: &Value, tell: &mut dyn FnMut(News)) -> Option<End> {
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
                return Some(match self.reason.as_deref() {
                    Some("pause_turn") => End::Paused(std::mem::take(&mut self.parts).into()),
                    Some("refusal") => End::Failed(Failure::Refused),
                    _ => self.speech.end(),
                });
            }
            "error" => {
                let error: Error =
                    serde_json::from_value(event["error"].clone()).unwrap_or_default();
                return Some(End::Failed(error.failure()));
            }
            _ => {}
        }
        None
    }
}

impl Answer {
    fn begin(&mut self, part: &Value, tell: &mut dyn FnMut(News)) {
        self.pieces.clear();
        self.parts.push(part.clone());
        match part["type"].as_str().unwrap_or_default() {
            "server_tool_use" => tell(News::Searches(true)),
            "web_search_tool_result" => {
                self.speech.part();
                tell(News::Searches(false));
            }
            "text" => self
                .speech
                .say(part["text"].as_str().unwrap_or_default(), tell),
            _ => {}
        }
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
                self.speech
                    .say(delta["text"].as_str().unwrap_or_default(), tell);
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
                tell_source(source, tell);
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
    use crate::provider::{
        Name, Source,
        tests::{self, body, chat, picture, says},
    };

    fn read(stream: &str, size: usize) -> Vec<News> {
        tests::read(Name::Claude, stream, size)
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
    fn the_search_and_the_kept_beginning_can_be_left_out_jr29() {
        let mut one = chat(Name::Claude, vec![says(From::User, "a question")]);
        let whole = body(&one, Name::Claude);
        assert_eq!(whole["tools"][0]["max_uses"], 3);
        assert_eq!(whole["cache_control"]["type"], "ephemeral");
        (one.search, one.temporary) = (false, true);
        let whole = body(&one, Name::Claude);
        assert_eq!(
            (whole.get("tools"), whole.get("cache_control")),
            (None, None)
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
        let written = Claude::at(None).question(
            &chat(Name::Claude, vec![says(From::User, "a")]),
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
            failed(Failure::Refused)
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
            Claude::at(None).failure(status, wait, body.to_string().as_bytes())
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
    fn a_picture_needs_as_many_tokens_as_it_has_squares() {
        assert_eq!(Claude::at(None).weight(&picture(1568)), 56 * 56);
        assert_eq!(Claude::at(None).weight(&picture(29)), 4);
    }

    #[test]
    fn the_list_of_models_tells_what_each_one_can_jr57() {
        let models = Claude::at(None).models(&tests::list(Name::Claude)).unwrap();
        let facts = |name: &str| {
            let model = models.iter().find(|model| model.name == name).unwrap();
            (
                model.efforts,
                model.search.as_deref(),
                model.room,
                model.made,
            )
        };
        assert_eq!(
            facts("Sonnet 5.6"),
            (true, Some("web_search_20260318"), 1_000_000, 20_261_202)
        );
        assert_eq!(
            facts("Haiku 4.5"),
            (false, Some("web_search_20250305"), 200_000, 20_251_001)
        );
        assert_eq!(Claude::at(None).models(b"no list"), None);
    }
}
