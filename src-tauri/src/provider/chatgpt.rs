//! ChatGPT: the Responses interface, streamed, without storing.

use serde_json::{Value, json};

use super::{
    Chat, End, Failure, From, Headers, Hears, INSTRUCTIONS, LONGEST_ANSWER, MOST_SEARCHES, Message,
    News, Picture, Provider, Reader, Speech, Stream, Written, meaning,
    models::{self, Lines, Model},
    or_picture, tell_source,
};
use crate::sixtyfour;

const SERVER: &str = "https://api.openai.com";
/// A chat is filled up to so many tokens. More would fit, but then the whole question costs twice as much.
const MOST: u64 = 272_000;
/// The model sees a picture in squares of this many pixels, and five of them are six tokens.
const SQUARE: u32 = 32;
/// Models that hear, draw or only search, and models without the interface of the others.
const OTHER_KINDS: [&str; 10] = [
    "audio",
    "image",
    "live",
    "transcribe",
    "translate",
    "tts",
    "realtime",
    "search",
    "oss",
    "instruct",
];

pub struct Chatgpt(String);

impl Chatgpt {
    pub fn at(server: Option<String>) -> Self {
        Self(server.unwrap_or_else(|| SERVER.into()))
    }
}

fn written(message: &Message) -> Value {
    if message.from == From::Model {
        return json!({ "role": "assistant", "content": message.text });
    }
    let mut parts: Vec<Value> = message
        .pictures
        .iter()
        .map(|picture| {
            let data = sixtyfour::write(&picture.file);
            json!({ "type": "input_image", "image_url": format!("data:image/webp;base64,{data}") })
        })
        .collect();
    parts.push(json!({ "type": "input_text", "text": message.text }));
    json!({ "role": "user", "content": parts })
}

fn headers(key: &str) -> Headers {
    vec![("authorization", format!("Bearer {key}"))]
}

fn read(id: &str, made: u64) -> Option<Model> {
    let mut words = id.strip_prefix("gpt-")?.split('-');
    let number = words.next()?;
    number.parse::<f64>().ok()?;
    let words: Vec<&str> = words.collect();
    let is_date = |word: &&str| word.len() == 4 && word.bytes().all(|byte| byte.is_ascii_digit());
    if words
        .iter()
        .any(|word| is_date(word) || OTHER_KINDS.contains(word))
    {
        return None;
    }
    let small = words.iter().any(|word| ["mini", "nano"].contains(word));
    let mut name = format!("GPT-{number}");
    for word in &words {
        name.push(' ');
        name.push_str(&if small {
            (*word).to_owned()
        } else {
            models::spoken(word)
        });
    }
    let version = models::version(&name);
    // Older models cannot think and search in the same answer.
    if version < (5, 0) {
        return None;
    }
    Some(Model {
        id: id.into(),
        name,
        efforts: !words.contains(&"pro"),
        sees: true,
        search: Some("web_search".into()),
        skips_thinking: false,
        room: MOST + u64::from(LONGEST_ANSWER),
        made,
    })
}

impl Provider for Chatgpt {
    fn address(&self) -> String {
        format!("{}/v1/responses", self.0)
    }

    fn question(&self, chat: &Chat, _: &[Value], key: &str) -> Written {
        let input: Vec<Value> = chat.messages.iter().map(written).collect();
        let mut body = json!({
            "model": chat.model.id,
            "max_output_tokens": LONGEST_ANSWER,
            "stream": true,
            "store": false,
            "instructions": INSTRUCTIONS.trim_end(),
            "input": input,
        });
        if chat.model.efforts {
            body["reasoning"] = json!({ "effort": chat.effort.word() });
        }
        if let (true, Some(tool)) = (chat.search, &chat.model.search) {
            body["tools"] = json!([{ "type": tool }]);
            body["max_tool_calls"] = MOST_SEARCHES.into();
        }
        if chat.temporary && models::version(&chat.model.name) >= (5, 6) {
            // Without a mark in the messages, this mode keeps nothing for later questions.
            body["prompt_cache_options"] = json!({ "mode": "explicit" });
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
        match named(body["error"]["code"].as_str().unwrap_or_default()) {
            Some(Failure::Overloaded) | None => {
                let message = body["error"]["message"].as_str().unwrap_or_default();
                or_picture(meaning(status, wait), status, message)
            }
            Some(failure) => failure,
        }
    }

    fn weight(&self, picture: &Picture) -> u64 {
        let squares =
            u64::from(picture.width.div_ceil(SQUARE)) * u64::from(picture.height.div_ceil(SQUARE));
        (squares * 6).div_ceil(5)
    }

    fn list(&self, key: &str) -> (String, Headers) {
        (format!("{}/v1/models", self.0), headers(key))
    }

    fn models(&self, list: &[u8]) -> Option<Vec<Model>> {
        let list: Value = serde_json::from_slice(list).ok()?;
        let models = list["data"].as_array()?.iter();
        Some(
            models
                .filter_map(|one| read(one["id"].as_str()?, one["created"].as_u64().unwrap_or(0)))
                .collect(),
        )
    }

    fn lines(&self) -> Lines {
        Lines {
            strong: "astra",
            auto: "sol",
            light: "luna",
        }
    }
}

/// What the words of an error say more exactly than its status.
fn named(code: &str) -> Option<Failure> {
    Some(match code {
        "invalid_api_key" => Failure::Key,
        "model_not_found" => Failure::Model,
        "insufficient_quota"
        | "credit_balance_exhausted"
        | "organization_spend_limit_exceeded"
        | "project_spend_limit_exceeded"
        | "api_key_spend_limit_exceeded"
        | "organization_usage_limit_exceeded" => Failure::Credit,
        "rate_limit_exceeded" | "slow_down" | "server_is_overloaded" => Failure::Overloaded,
        _ => return None,
    })
}

#[derive(Default)]
/// The speech, and whether the model has refused. What it says then is no answer.
struct Answer(Speech, bool);

impl Hears for Answer {
    fn hear(&mut self, event: &Value, tell: &mut dyn FnMut(News)) -> Option<End> {
        let failed = |error: &Value| {
            let code = error["code"].as_str().unwrap_or_default();
            Some(End::Failed(named(code).unwrap_or(Failure::Failed)))
        };
        match event["type"].as_str().unwrap_or_default() {
            "response.web_search_call.in_progress" => tell(News::Searches(true)),
            "response.web_search_call.completed" => {
                self.0.part();
                tell(News::Searches(false));
            }
            "response.refusal.delta" => self.1 = true,
            "response.completed" if self.1 => return Some(End::Failed(Failure::Refused)),
            "response.output_text.delta" => {
                self.0
                    .say(event["delta"].as_str().unwrap_or_default(), tell);
            }
            "response.output_text.annotation.added" => tell_source(&event["annotation"], tell),
            "response.completed" => return Some(self.0.end()),
            "response.incomplete" => {
                let reason = &event["response"]["incomplete_details"]["reason"];
                return Some(if reason == "content_filter" || self.1 {
                    End::Failed(Failure::Refused)
                } else {
                    self.0.end()
                });
            }
            "response.failed" => return failed(&event["response"]["error"]),
            "error" => return failed(event),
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
            json!({ "type": "response.created", "response": {} }),
            json!({ "type": "response.reasoning_text.delta", "delta": "secret thoughts" }),
            json!({ "type": "response.output_text.delta", "delta": "I look." }),
            json!({ "type": "response.web_search_call.in_progress", "item_id": "ws_1" }),
            json!({ "type": "response.web_search_call.searching", "item_id": "ws_1" }),
            json!({ "type": "response.web_search_call.completed", "item_id": "ws_1" }),
            json!({ "type": "response.output_text.delta", "delta": "Zwölf — 12" }),
            json!({ "type": "response.output_text.annotation.added", "annotation": { "type": "url_citation", "url": "https://a.org/x", "title": "Titration" } }),
            json!({ "type": "response.output_text.annotation.added", "annotation": { "type": "file_citation", "file_id": "f" } }),
            json!({ "type": "response.completed", "response": { "status": "completed" } }),
            json!({ "type": "response.output_text.delta", "delta": "after the end" }),
        ]);
        let wanted = [
            News::Text("I look.".into()),
            News::Searches(true),
            News::Searches(false),
            News::Text("\n\n".into()),
            News::Text("Zwölf — 12".into()),
            source("Titration", "https://a.org/x"),
            News::End(End::Done),
        ];
        for size in [1, 2, 3, 7, 64, 100_000] {
            assert_eq!(read(Name::Chatgpt, &events, size), wanted, "{size}");
        }
    }

    #[test]
    fn every_end_has_its_meaning_jr46() {
        let last = |events: &[Value]| read(Name::Chatgpt, &stream(events), 9).pop().unwrap();
        let word = json!({ "type": "response.output_text.delta", "delta": "half" });
        let failed = |code: &str| json!({ "type": "response.failed", "response": { "error": { "code": code } } });
        let cut = |reason: &str| json!({ "type": "response.incomplete", "response": { "incomplete_details": { "reason": reason } } });
        let end = |failure| News::End(End::Failed(failure));
        assert_eq!(
            last(&[json!({ "type": "response.completed" })]),
            end(Failure::Empty)
        );
        assert_eq!(
            last(&[word.clone(), cut("max_output_tokens")]),
            News::End(End::Done)
        );
        assert_eq!(last(&[cut("max_output_tokens")]), end(Failure::Empty));
        assert_eq!(
            last(&[word.clone(), cut("content_filter")]),
            end(Failure::Refused)
        );
        let refuses = json!({ "type": "response.refusal.delta", "delta": "I cannot help" });
        let done = json!({ "type": "response.completed" });
        assert_eq!(last(&[refuses.clone(), done]), end(Failure::Refused));
        let all = read(Name::Chatgpt, &stream(&[refuses]), 9);
        assert!(!all.iter().any(|one| matches!(one, News::Text(_))));
        for (code, failure) in [
            ("server_error", Failure::Failed),
            ("rate_limit_exceeded", Failure::Overloaded),
            ("server_is_overloaded", Failure::Overloaded),
            ("insufficient_quota", Failure::Credit),
            ("model_not_found", Failure::Model),
            ("invalid_api_key", Failure::Key),
        ] {
            assert_eq!(last(&[word.clone(), failed(code)]), end(failure), "{code}");
            assert_eq!(
                last(&[json!({ "type": "error", "code": code })]),
                end(failure),
                "{code}"
            );
        }
    }

    #[test]
    fn a_limit_of_money_is_not_a_limit_of_time_jr46() {
        let meaning = |status, wait, code: &str| {
            let body = json!({ "error": { "code": code, "type": "insufficient_quota" } });
            Chatgpt::at(None).failure(status, wait, body.to_string().as_bytes())
        };
        for code in [
            "insufficient_quota",
            "credit_balance_exhausted",
            "organization_spend_limit_exceeded",
            "project_spend_limit_exceeded",
            "api_key_spend_limit_exceeded",
            "organization_usage_limit_exceeded",
        ] {
            assert_eq!(meaning(429, Some(20), code), Failure::Credit, "{code}");
        }
        assert_eq!(
            meaning(429, Some(20), "rate_limit_exceeded"),
            Failure::Limited { seconds: 20 }
        );
        assert_eq!(meaning(400, None, "invalid_prompt"), Failure::Failed);
    }

    #[test]
    fn a_question_has_the_form_of_the_interface() {
        let mut question = says(From::User, "And why?");
        question.pictures = vec![picture(64)];
        let mut one = chat(
            Name::Chatgpt,
            vec![says(From::Model, "At 25 mL."), question],
        );
        let whole = body(&one, Name::Chatgpt);
        assert_eq!(whole["instructions"], INSTRUCTIONS.trim_end());
        assert_eq!(
            whole["input"][0],
            json!({ "role": "assistant", "content": "At 25 mL." })
        );
        assert_eq!(
            whole["input"][1]["content"],
            json!([{ "type": "input_image", "image_url": "data:image/webp;base64,AQID" }, { "type": "input_text", "text": "And why?" }])
        );
        assert_eq!(
            (&whole["tools"], &whole["max_tool_calls"]),
            (&json!([{ "type": "web_search" }]), &json!(3))
        );
        assert_eq!(whole.get("prompt_cache_options"), None);
        one.temporary = true;
        assert_eq!(
            body(&one, Name::Chatgpt)["prompt_cache_options"]["mode"],
            "explicit"
        );
    }

    #[test]
    fn only_models_that_answer_are_listed_jr57() {
        let models = Chatgpt::at(None).models(&list(Name::Chatgpt)).unwrap();
        let names: Vec<&str> = models.iter().map(|model| model.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "GPT-6.2 Sol",
                "GPT-6.3 Astra",
                "GPT-6 Luna",
                "GPT-6.1 Terra",
                "GPT-5.4 mini",
                "GPT-5.5 Pro"
            ]
        );
        assert!(!models[5].efforts);
        // From 272,000 tokens on, a whole question costs twice as much.
        for model in &models {
            assert_eq!(
                model.room - u64::from(LONGEST_ANSWER),
                272_000,
                "{}",
                model.name
            );
        }
    }

    #[test]
    fn five_squares_of_a_picture_are_six_tokens() {
        assert_eq!(Chatgpt::at(None).weight(&picture(320)), 120);
        assert_eq!(Chatgpt::at(None).weight(&picture(33)), 5);
    }
}
