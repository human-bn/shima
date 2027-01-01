//! Mistral: the Conversations interface, streamed, without storing. Only this one searches the web.

use serde_json::{Value, json};

use super::{
    Chat, End, Failure, From, Headers, Hears, INSTRUCTIONS, LONGEST_ANSWER, Message, News, Picture,
    Provider, Reader, Speech, Stream, Written, meaning,
    models::{self, Lines, Model},
    or_picture, tell_source,
};
use crate::sixtyfour;

const SERVER: &str = "https://api.mistral.ai";
/// How many tokens fit into a model that does not say it.
const ROOM: u64 = 128_000;
/// The model sees a picture in squares of this many pixels, and each one is a token.
const SQUARE: u32 = 28;
/// The code of an unknown model. Its status is 400, and not 404.
const UNKNOWN_MODEL: &str = "1500";

pub struct Mistral(String);

impl Mistral {
    pub fn at(server: Option<String>) -> Self {
        Self(server.unwrap_or_else(|| SERVER.into()))
    }
}

fn written(message: &Message) -> Value {
    if message.from == From::Model {
        return json!({ "type": "message.output", "role": "assistant", "content": message.text });
    }
    let mut parts: Vec<Value> = message
        .pictures
        .iter()
        .map(|picture| {
            let data = sixtyfour::write(&picture.file);
            json!({ "type": "image_url", "image_url": format!("data:image/webp;base64,{data}") })
        })
        .collect();
    parts.push(json!({ "type": "text", "text": message.text }));
    json!({ "type": "message.input", "role": "user", "content": parts })
}

fn headers(key: &str) -> Headers {
    vec![("authorization", format!("Bearer {key}"))]
}

/// A code is a number in one place and a text in another.
fn code(error: &Value) -> String {
    error["code"]
        .as_str()
        .map_or_else(|| error["code"].to_string(), Into::into)
}

/// Every model has several addresses. The best one names its version, but not its day.
fn best<'a>(all: impl Iterator<Item = &'a str>) -> Option<&'a str> {
    let is_named = |id: &&str| {
        let is_day = |word: &str| word.len() == 4 && word.bytes().all(|one| one.is_ascii_digit());
        id.bytes().any(|one| one.is_ascii_digit()) && !id.split('-').any(is_day)
    };
    all.filter(is_named).min_by_key(|id| id.len())
}

fn read(model: &Value) -> Option<Model> {
    let own = model["id"].as_str()?;
    let abilities = &model["capabilities"];
    if abilities["completion_chat"] != true || model["archived"] == true {
        return None;
    }
    let aliases = model["aliases"].as_array().map_or(&[][..], Vec::as_slice);
    let all = aliases.iter().filter_map(Value::as_str);
    let id = best(std::iter::once(own).chain(all)).unwrap_or(own);
    if id.ends_with("latest") {
        return None;
    }
    let name = models::spoken(id).replace(".0 ", " ");
    let name = name.strip_suffix(".0").unwrap_or(&name);
    // Only the large models since version 4 have levels between none and high.
    let efforts = id.starts_with("mistral-large") && models::version(name) >= (4, 0);
    Some(Model {
        id: id.into(),
        name: name.into(),
        efforts: efforts && abilities["reasoning"] == true,
        sees: abilities["vision"] == true,
        search: (abilities["function_calling"] == true).then(|| "web_search".into()),
        skips_thinking: false,
        room: model["max_context_length"].as_u64().unwrap_or(ROOM),
        made: model["created"].as_u64().unwrap_or(0),
    })
}

impl Provider for Mistral {
    fn address(&self) -> String {
        format!("{}/v1/conversations", self.0)
    }

    fn question(&self, chat: &Chat, _: &[Value], key: &str) -> Written {
        let inputs: Vec<Value> = chat.messages.iter().map(written).collect();
        let mut body = json!({
            "model": chat.model.id,
            "completion_args": { "max_tokens": LONGEST_ANSWER },
            "stream": true,
            "store": false,
            "instructions": INSTRUCTIONS.trim_end(),
            "inputs": inputs,
        });
        if chat.model.efforts {
            body["completion_args"]["reasoning_effort"] = chat.effort.word().into();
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
        if status == 400 && code(&body) == UNKNOWN_MODEL {
            return Failure::Model;
        }
        let message = body["message"].as_str().unwrap_or_default();
        or_picture(meaning(status, wait), status, message)
    }

    fn weight(&self, picture: &Picture) -> u64 {
        u64::from(picture.width.div_ceil(SQUARE)) * u64::from(picture.height.div_ceil(SQUARE))
    }

    fn list(&self, key: &str) -> (String, Headers) {
        (format!("{}/v1/models", self.0), headers(key))
    }

    fn models(&self, list: &[u8]) -> Option<Vec<Model>> {
        let list: Value = serde_json::from_slice(list).ok()?;
        let models = list["data"].as_array().or_else(|| list.as_array())?;
        Some(models.iter().filter_map(read).collect())
    }

    fn lines(&self) -> Lines {
        Lines {
            strong: "large",
            auto: "flash",
            light: "nano",
        }
    }
}

#[derive(Default)]
struct Answer(Speech);

impl Hears for Answer {
    fn hear(&mut self, event: &Value, tell: &mut dyn FnMut(News)) -> Option<End> {
        match event["type"].as_str().unwrap_or_default() {
            "tool.execution.started" => tell(News::Searches(true)),
            "tool.execution.done" => {
                self.0.part();
                tell(News::Searches(false));
            }
            "message.output.delta" => {
                let content = &event["content"];
                let text = content.as_str().or_else(|| content["text"].as_str());
                match content["type"].as_str() {
                    Some("tool_reference") => tell_source(content, tell),
                    None | Some("text") => self.0.say(text.unwrap_or_default(), tell),
                    Some(_) => {}
                }
            }
            "conversation.response.done" => return Some(self.0.end()),
            "conversation.response.error" => {
                let code = code(event);
                let status = code.parse().unwrap_or(0);
                return Some(End::Failed(if code == UNKNOWN_MODEL {
                    Failure::Model
                } else {
                    meaning(status, None)
                }));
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
            json!({ "type": "conversation.response.started", "conversation_id": "conv_1" }),
            json!({ "type": "message.output.delta", "content": { "type": "thinking", "thinking": [{ "type": "text", "text": "secret thoughts" }] } }),
            json!({ "type": "tool.execution.started", "name": "web_search" }),
            json!({ "type": "tool.execution.done", "name": "web_search" }),
            json!({ "type": "message.output.delta", "content": "Zwölf " }),
            json!({ "type": "message.output.delta", "content": { "type": "text", "text": "— 12" } }),
            json!({ "type": "message.output.delta", "content": { "type": "tool_reference", "tool": "web_search", "url": "https://a.org/x", "title": "Titration" } }),
            json!({ "type": "conversation.response.done", "usage": {} }),
        ]);
        let wanted = [
            News::Searches(true),
            News::Searches(false),
            News::Text("Zwölf ".into()),
            News::Text("— 12".into()),
            source("Titration", "https://a.org/x"),
            News::End(End::Done),
        ];
        for size in [1, 2, 3, 7, 64, 100_000] {
            assert_eq!(read(Name::Mistral, &events, size), wanted, "{size}");
        }
    }

    #[test]
    fn every_end_has_its_meaning_jr46() {
        let last = |events: &[Value]| read(Name::Mistral, &stream(events), 9).pop().unwrap();
        let word = json!({ "type": "message.output.delta", "content": "half" });
        let end = |failure| News::End(End::Failed(failure));
        assert_eq!(
            last(&[json!({ "type": "conversation.response.done" })]),
            end(Failure::Empty)
        );
        for (code, failure) in [
            (json!(1500), Failure::Model),
            (json!(429), Failure::Overloaded),
            (json!(503), Failure::Overloaded),
            (json!(401), Failure::Key),
            (json!(3051), Failure::Failed),
            (json!(null), Failure::Failed),
        ] {
            let error =
                json!({ "type": "conversation.response.error", "message": "", "code": code });
            assert_eq!(last(&[word.clone(), error]), end(failure), "{code}");
        }
    }

    #[test]
    fn an_unknown_model_has_a_status_of_its_own_jr46() {
        let meaning = |status, body: Value| {
            Mistral::at(None).failure(status, None, body.to_string().as_bytes())
        };
        assert_eq!(
            meaning(
                400,
                json!({ "code": "1500", "message": "Invalid model: x" })
            ),
            Failure::Model
        );
        assert_eq!(meaning(400, json!({ "code": 1500 })), Failure::Model);
        assert_eq!(meaning(400, json!({ "code": "3051" })), Failure::Failed);
        assert_eq!(
            meaning(401, json!({ "detail": "Invalid API Key" })),
            Failure::Key
        );
        assert_eq!(meaning(402, json!({ "code": "2308" })), Failure::Credit);
    }

    #[test]
    fn a_question_has_the_form_of_the_interface() {
        let mut question = says(From::User, "And why?");
        question.pictures = vec![picture(64)];
        let whole = body(
            &chat(
                Name::Mistral,
                vec![says(From::Model, "At 25 mL."), question],
            ),
            Name::Mistral,
        );
        assert_eq!(whole["instructions"], INSTRUCTIONS.trim_end());
        assert_eq!(
            whole["inputs"],
            json!([
                { "type": "message.output", "role": "assistant", "content": "At 25 mL." },
                { "type": "message.input", "role": "user", "content": [
                    { "type": "image_url", "image_url": "data:image/webp;base64,AQID" }, { "type": "text", "text": "And why?" },
                ] },
            ])
        );
        assert_eq!(whole["tools"], json!([{ "type": "web_search" }]));
    }

    #[test]
    fn a_model_with_several_addresses_is_listed_once_jr57() {
        let models = Mistral::at(None).models(&list(Name::Mistral)).unwrap();
        let choice = crate::provider::models::sort(models, Mistral::at(None).lines());
        let names = |models: &[Model]| -> Vec<String> {
            models
                .iter()
                .map(|model| format!("{} = {}", model.name, model.id))
                .collect()
        };
        assert_eq!(
            names(&choice.suggested),
            [
                "Mistral Large 4 = mistral-large-4",
                "Mistral 5 Flash = mistral-5-flash",
                "Mistral 5 Nano = mistral-5-nano"
            ]
        );
        assert_eq!(
            names(&choice.others),
            ["Mistral Medium 3.5 = mistral-medium-3-5"]
        );
        assert!(choice.suggested[0].efforts && !choice.suggested[1].efforts);
    }
}
