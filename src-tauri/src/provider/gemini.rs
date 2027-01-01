//! Gemini: the Interactions interface, streamed, without storing.

use serde_json::{Value, json};

use super::{
    Chat, End, Failure, From, Headers, Hears, INSTRUCTIONS, LONGEST_ANSWER, Message, News, Picture,
    Provider, Reader, Speech, Stream, Written, meaning,
    models::{Lines, Model},
    or_picture, tell_source,
};
use crate::sixtyfour;

const SERVER: &str = "https://generativelanguage.googleapis.com";
const REVISION: &str = "2026-05-20";
/// How many tokens fit into a model that does not say it.
const ROOM: u64 = 1_000_000;
/// A picture costs this many tokens for each square of this many pixels.
const SQUARE: (u64, u32) = (258, 768);
/// Models that draw, speak or move something.
const OTHER_KINDS: [&str; 11] = [
    "image",
    "tts",
    "live",
    "transcribe",
    "translate",
    "audio",
    "embedding",
    "robotics",
    "banana",
    "computer",
    "customtools",
];

pub struct Gemini(String);

impl Gemini {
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
            json!({ "type": "image", "mime_type": "image/webp", "data": data })
        })
        .collect();
    parts.push(json!({ "type": "text", "text": message.text }));
    let kind = match message.from {
        From::User => "user_input",
        From::Model => "model_output",
    };
    json!({ "type": kind, "content": parts })
}

fn headers(key: &str) -> Headers {
    vec![
        ("api-revision", REVISION.into()),
        ("x-goog-api-key", key.into()),
    ]
}

/// The time that Google names only inside of its message, such as “Please retry in 24.3s”.
fn wait_in(message: &str) -> Option<u64> {
    let (_, after) = message.split_once("retry in ")?;
    let number = after.split('s').next()?;
    let seconds = number.parse::<f64>().ok()?.ceil();
    (0.0..=86_400.0)
        .contains(&seconds)
        .then_some(seconds as u64)
}

impl Provider for Gemini {
    fn address(&self) -> String {
        format!("{}/v1beta/interactions?alt=sse", self.0)
    }

    fn question(&self, chat: &Chat, _: &[Value], key: &str) -> Written {
        let input: Vec<Value> = chat.messages.iter().map(written).collect();
        let mut body = json!({
            "model": chat.model.id,
            "generation_config": { "max_output_tokens": LONGEST_ANSWER },
            "stream": true,
            "store": false,
            "system_instruction": INSTRUCTIONS.trim_end(),
            "input": input,
        });
        if chat.model.efforts {
            body["generation_config"]["thinking_level"] = chat.effort.word().into();
        }
        if let (true, Some(tool)) = (chat.search, &chat.model.search) {
            body["tools"] = json!([{ "type": tool }]);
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
        let body: Value = serde_json::from_slice(body).unwrap_or_default();
        let message = body["error"]["message"].as_str().unwrap_or_default();
        if status == 400 && message.contains("API key not valid") {
            return Failure::Key;
        }
        let failure = meaning(status, wait.or_else(|| wait_in(message)));
        or_picture(failure, status, message)
    }

    fn weight(&self, picture: &Picture) -> u64 {
        let squares = |side: u32| u64::from(side.div_ceil(SQUARE.1));
        SQUARE.0 * squares(picture.width) * squares(picture.height)
    }

    fn list(&self, key: &str) -> (String, Headers) {
        (
            format!("{}/v1beta/models?pageSize=1000", self.0),
            headers(key),
        )
    }

    fn models(&self, list: &[u8]) -> Option<Vec<Model>> {
        let list: Value = serde_json::from_slice(list).ok()?;
        let read = |model: &Value| {
            let id = model["name"].as_str()?.strip_prefix("models/")?;
            let mut words = id.split('-');
            let answers = model["supportedGenerationMethods"]
                .as_array()?
                .iter()
                .any(|method| method == "generateContent");
            if words.next() != Some("gemini")
                || !answers
                || words.any(|word| OTHER_KINDS.contains(&word))
            {
                return None;
            }
            Some(Model {
                id: id.into(),
                name: model["displayName"].as_str().unwrap_or(id).into(),
                efforts: model["thinking"] == true,
                sees: true,
                search: Some("google_search".into()),
                skips_thinking: false,
                room: model["inputTokenLimit"].as_u64().unwrap_or(ROOM),
                made: 0,
            })
        };
        Some(list["models"].as_array()?.iter().filter_map(read).collect())
    }

    fn lines(&self) -> Lines {
        Lines {
            strong: "carbon",
            auto: "flash",
            light: "flash-lite",
        }
    }
}

fn named(code: &str) -> Failure {
    match code {
        "authentication" => Failure::Key,
        "payment_required" => Failure::Credit,
        "permission_denied" | "not_found" | "model_not_found" => Failure::Model,
        "rate_limit_exceeded" | "quota_exceeded" | "too_many_requests" | "service_unavailable" => {
            Failure::Overloaded
        }
        "safety" => Failure::Refused,
        _ => Failure::Failed,
    }
}

#[derive(Default)]
struct Answer(Speech);

impl Answer {
    /// A step or a piece of one. Both hold the same fields.
    fn take(&mut self, piece: &Value, tell: &mut dyn FnMut(News)) {
        let list = |field: &str| piece[field].as_array().cloned().unwrap_or_default();
        match piece["type"].as_str().unwrap_or_default() {
            "google_search_result" => {
                for result in list("result") {
                    if let Some(drawn) = result["search_suggestions"].as_str() {
                        tell(News::Suggestions(drawn.into()));
                    }
                }
            }
            "model_output" => {
                for part in list("content") {
                    self.take(&part, tell);
                }
            }
            "text" => {
                self.0.say(piece["text"].as_str().unwrap_or_default(), tell);
                for source in list("annotations") {
                    tell_source(&source, tell);
                }
            }
            "text_annotation_delta" => {
                for source in list("annotations") {
                    tell_source(&source, tell);
                }
            }
            _ => {}
        }
    }
}

impl Hears for Answer {
    fn hear(&mut self, event: &Value, tell: &mut dyn FnMut(News)) -> Option<End> {
        match event["event_type"].as_str().unwrap_or_default() {
            "step.start" => {
                let step = &event["step"];
                match step["type"].as_str().unwrap_or_default() {
                    "google_search_call" => tell(News::Searches(true)),
                    "google_search_result" => {
                        self.0.part();
                        tell(News::Searches(false));
                    }
                    _ => {}
                }
                self.take(step, tell);
            }
            "step.delta" => self.take(&event["delta"], tell),
            "interaction.completed" => {
                let status = event["interaction"]["status"].as_str().unwrap_or_default();
                return Some(if ["failed", "cancelled"].contains(&status) {
                    End::Failed(Failure::Failed)
                } else {
                    self.0.end()
                });
            }
            "error" => {
                let code = event["error"]["code"].as_str().unwrap_or_default();
                return Some(End::Failed(named(code)));
            }
            _ => {}
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::provider::{
        Name,
        tests::{body, chat, list, picture, read, says, source, stream},
    };

    #[test]
    fn an_answer_with_a_search_is_read_in_pieces_of_every_size() {
        let events = stream(&[
            json!({ "event_type": "interaction.created", "interaction": { "status": "in_progress" } }),
            json!({ "event_type": "step.start", "index": 0, "step": { "type": "thought" } }),
            json!({ "event_type": "step.delta", "index": 0, "delta": { "type": "thought_summary", "content": { "type": "text", "text": "secret thoughts" } } }),
            json!({ "event_type": "step.start", "index": 1, "step": { "type": "google_search_call", "arguments": { "queries": ["pH"] } } }),
            json!({ "event_type": "step.start", "index": 2, "step": { "type": "google_search_result" } }),
            json!({ "event_type": "step.delta", "index": 2, "delta": { "type": "google_search_result", "result": [{ "search_suggestions": "<div>pH</div>" }] } }),
            json!({ "event_type": "step.start", "index": 3, "step": { "type": "model_output" } }),
            json!({ "event_type": "step.delta", "index": 3, "delta": { "type": "text", "text": "Zwölf — 12" } }),
            json!({ "event_type": "step.delta", "index": 3, "delta": { "type": "text_annotation_delta", "annotations": [
                { "type": "url_citation", "url": "https://a.org/x", "title": "a.org" }, { "type": "file_citation", "file_name": "f" },
            ] } }),
            json!({ "event_type": "step.stop", "index": 3 }),
            json!({ "event_type": "interaction.completed", "interaction": { "status": "completed" } }),
        ]) + "event: done\ndata: [DONE]\n\n";
        let wanted = [
            News::Searches(true),
            News::Searches(false),
            News::Suggestions("<div>pH</div>".into()),
            News::Text("Zwölf — 12".into()),
            source("a.org", "https://a.org/x"),
            News::End(End::Done),
        ];
        for size in [1, 2, 3, 7, 64, 100_000] {
            assert_eq!(read(Name::Gemini, &events, size), wanted, "{size}");
        }
    }

    #[test]
    fn a_whole_step_is_read_like_its_pieces() {
        let step = json!({ "type": "model_output", "content": [{ "type": "text", "text": "At once.", "annotations": [
            { "type": "url_citation", "url": "https://a.org" },
        ] }] });
        let events = stream(&[
            json!({ "event_type": "step.start", "step": step }),
            json!({ "event_type": "interaction.completed", "interaction": { "status": "incomplete" } }),
        ]);
        assert_eq!(
            read(Name::Gemini, &events, 50),
            [
                News::Text("At once.".into()),
                source("https://a.org", "https://a.org"),
                News::End(End::Done)
            ]
        );
    }

    #[test]
    fn every_end_has_its_meaning_jr46() {
        let last = |events: &[Value]| read(Name::Gemini, &stream(events), 9).pop().unwrap();
        let done = |status: &str| json!({ "event_type": "interaction.completed", "interaction": { "status": status } });
        let word =
            json!({ "event_type": "step.delta", "delta": { "type": "text", "text": "half" } });
        let end = |failure| News::End(End::Failed(failure));
        assert_eq!(last(&[done("completed")]), end(Failure::Empty));
        assert_eq!(last(&[word.clone(), done("failed")]), end(Failure::Failed));
        for (code, failure) in [
            ("authentication", Failure::Key),
            ("payment_required", Failure::Credit),
            ("permission_denied", Failure::Model),
            ("model_not_found", Failure::Model),
            ("rate_limit_exceeded", Failure::Overloaded),
            ("quota_exceeded", Failure::Overloaded),
            ("service_unavailable", Failure::Overloaded),
            ("safety", Failure::Refused),
            ("api_error", Failure::Failed),
        ] {
            let error = json!({ "event_type": "error", "error": { "code": code, "message": "" } });
            assert_eq!(last(&[word.clone(), error]), end(failure), "{code}");
        }
    }

    #[test]
    fn a_refused_key_and_a_waiting_time_stand_in_the_message_jr46() {
        let meaning = |status, message: &str| {
            let body = json!({ "error": { "code": "some", "message": message } });
            Gemini::at(None).failure(status, None, body.to_string().as_bytes())
        };
        assert_eq!(
            meaning(400, "API key not valid. Please pass a valid API key."),
            Failure::Key
        );
        assert_eq!(
            meaning(429, "Quota exceeded. Please retry in 23.4s."),
            Failure::Limited { seconds: 24 }
        );
        for message in [
            "Quota exceeded.",
            "retry in many s",
            "retry in -4s",
            "retry in 1e99s",
        ] {
            assert_eq!(meaning(429, message), Failure::Overloaded, "{message}");
        }
        assert_eq!(meaning(400, "The value is not supported."), Failure::Failed);
    }

    #[test]
    fn a_question_has_the_form_of_the_interface() {
        let mut question = says(From::User, "And why?");
        question.pictures = vec![picture(64)];
        let whole = body(
            &chat(Name::Gemini, vec![says(From::Model, "At 25 mL."), question]),
            Name::Gemini,
        );
        assert_eq!(whole["system_instruction"], INSTRUCTIONS.trim_end());
        assert_eq!(
            whole["input"],
            json!([
                { "type": "model_output", "content": [{ "type": "text", "text": "At 25 mL." }] },
                { "type": "user_input", "content": [
                    { "type": "image", "mime_type": "image/webp", "data": "AQID" }, { "type": "text", "text": "And why?" },
                ] },
            ])
        );
        assert_eq!(whole["tools"], json!([{ "type": "google_search" }]));
    }

    #[test]
    fn only_models_that_answer_are_listed_jr57() {
        let models = Gemini::at(None).models(&list(Name::Gemini)).unwrap();
        let names: Vec<&str> = models.iter().map(|model| model.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "Gemini 3.8 Flash",
                "Gemini 3.6 Flash",
                "Gemini 3.5 Flash-Lite",
                "Gemini Carbon"
            ]
        );
        let choice = crate::provider::models::sort(models, Gemini::at(None).lines());
        let suggested: Vec<&str> = choice
            .suggested
            .iter()
            .map(|model| model.name.as_str())
            .collect();
        assert_eq!(
            suggested,
            ["Gemini Carbon", "Gemini 3.8 Flash", "Gemini 3.5 Flash-Lite"]
        );
    }

    #[test]
    fn a_picture_costs_the_same_for_each_square() {
        assert_eq!(Gemini::at(None).weight(&picture(300)), 258);
        assert_eq!(Gemini::at(None).weight(&picture(1000)), 4 * 258);
    }
}
