//! One question to a provider and its answer. The page knows the chat, and only this part knows the key
//! and the pictures.

use std::{fs, thread, time::Duration};

use serde::Deserialize;
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use super::chooser::{self, APP, Pictures};
use crate::{
    gate::Works,
    net::{self, Go, Part, Patience, Question, Stop},
    provider::{self, Chat, Effort, End, Failure, From, Message, News, Provider, claude::Claude},
};

/// A provider may pause a long answer. It goes on at most this many times.
const MOST_PAUSES: usize = 5;
/// The text of an error is never longer.
const LONGEST_ERROR: usize = 64 * 1024;

const PATIENCE: Patience = Patience {
    open: Duration::from_secs(20),
    rest: Duration::from_secs(300),
};

/// One message as the page knows it.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Said {
    pub from: From,
    pub text: String,
    pub pictures: Vec<u64>,
}

fn provider() -> Claude {
    #[cfg(feature = "test-entrance")]
    if let Ok(address) = std::env::var("TEST_PROVIDER") {
        return Claude { address };
    }
    Claude::default()
}

fn patience() -> Patience {
    #[cfg(feature = "test-entrance")]
    if let Ok(times) = std::env::var("TEST_PATIENCE") {
        let mut times = times.split(' ').filter_map(|time| time.parse().ok());
        if let (Some(open), Some(rest)) = (times.next(), times.next()) {
            return Patience {
                open: Duration::from_millis(open),
                rest: Duration::from_millis(rest),
            };
        }
    }
    PATIENCE
}

/// Until the settings can take a key, it lies in a file beside the saved data, outside of the program and
/// of its code.
fn key(app: &AppHandle) -> Option<String> {
    let text = fs::read_to_string(super::folder(app).ok()?.join("claude-key.txt")).ok()?;
    let key = text.trim();
    // A key is one word. Anything else would change the headers of the request.
    let is_word = !key.is_empty() && key.bytes().all(|byte| byte.is_ascii_graphic());
    is_word.then(|| key.to_owned())
}

/// Opens the connection with the first typed sign, so that Send finds it ready.
pub fn connect() {
    let address = provider().address();
    let end = address
        .match_indices('/')
        .nth(2)
        .map_or(address.len(), |(at, _)| at);
    net::connect(&address[..end]);
}

/// Asks once. Whatever happens, nothing is repeated by itself.
pub fn ask(app: &AppHandle, id: u64, said: Vec<Said>, temporary: bool) {
    let stop = Stop::default();
    let press = stop.clone();
    let name = id.to_string();
    app.state::<Works>()
        .start(APP, &name, Box::new(move || press.press()));
    let app = app.clone();
    thread::spawn(move || {
        let tell = |news: Value| {
            let mut whole = json!({ "answer": id });
            if let (Some(whole), Some(news)) = (whole.as_object_mut(), news.as_object()) {
                whole.extend(news.clone());
            }
            chooser::tell(&app, whole);
        };
        let end = follow(&app, said, temporary, &stop, &tell);
        app.state::<Works>().end(APP, &name);
        let end = if stop.is_pressed() {
            json!({ "why": "stopped" })
        } else {
            json!(end)
        };
        tell(json!({ "end": end }));
    });
}

fn follow(
    app: &AppHandle,
    said: Vec<Said>,
    temporary: bool,
    stop: &Stop,
    tell: &dyn Fn(Value),
) -> Option<Failure> {
    let provider = provider();
    let Some(key) = key(app) else {
        return Some(Failure::Key);
    };
    let pictures = app.state::<Pictures>();
    let messages = said
        .into_iter()
        .map(|one| Message {
            from: one.from,
            text: one.text,
            pictures: one
                .pictures
                .iter()
                .filter_map(|id| pictures.written(*id))
                .collect(),
        })
        .collect();
    let mut chat = Chat {
        model: None,
        effort: Effort::default(),
        search: true,
        temporary,
        messages,
    };
    provider::fit(&mut chat, &provider);
    let mut paused = Vec::new();
    loop {
        match once(&provider, &chat, &paused, &key, stop, tell) {
            End::Done => return None,
            End::Failed(failure) => return Some(failure),
            End::Paused(parts) if paused.len() < MOST_PAUSES => paused.push(parts),
            End::Paused(_) => return Some(Failure::Failed),
        }
    }
}

fn once(
    provider: &dyn Provider,
    chat: &Chat,
    paused: &[Value],
    key: &str,
    stop: &Stop,
    tell: &dyn Fn(Value),
) -> End {
    let written = provider.question(chat, paused, key);
    let question = Question {
        address: provider.address(),
        headers: written.headers,
        body: written.body,
    };
    let mut reader = provider.reader();
    let (mut status, mut wait, mut error, mut end) = (0, None, Vec::new(), None);
    let result = net::send(question, patience(), stop, |part| match part {
        Part::Begin {
            status: own,
            wait: seconds,
            ..
        } => {
            (status, wait) = (own, seconds);
            Go::On
        }
        Part::Data(data) if status == 200 => {
            let mut word = false;
            let fine = reader.read(&data, &mut |news| match news {
                News::Text(text) => {
                    word = true;
                    tell(json!({ "text": text }));
                }
                News::Searches(searches) => {
                    word = true;
                    tell(json!({ "searches": searches }));
                }
                News::Source(source) => tell(json!({ "source": source })),
                News::End(last) => end = Some(last),
            });
            if !fine {
                end = Some(End::Failed(Failure::Failed));
            }
            match (&end, word) {
                (Some(_), _) => Go::End,
                (None, true) => Go::Word,
                (None, false) => Go::On,
            }
        }
        Part::Data(data) => {
            error.extend(data);
            if error.len() > LONGEST_ERROR {
                Go::End
            } else {
                Go::On
            }
        }
    });
    match end {
        Some(end) => end,
        None if status != 0 && status != 200 => End::Failed(provider.failure(status, wait, &error)),
        // The stream broke off without its last word.
        None => {
            let _ = result;
            End::Failed(Failure::Lost)
        }
    }
}
