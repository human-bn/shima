//! One question to a provider and its answer. The page knows the chat, and only this part knows the key
//! and the pictures.

use std::{thread, time::Duration};

use serde::Deserialize;
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use super::chooser::{self, APP, Pictures};
use crate::{
    gate::Works,
    keyring::{self, is_key},
    net::{self, Go, Part, Patience, Question, Stop},
    provider::{
        self, Chat, Effort, End, Failure, From, Message, Name, News, Provider, models::Model,
    },
    settings,
};

/// A provider may pause a long answer. It goes on at most this many times.
const MOST_PAUSES: usize = 5;
/// The text of an error is never longer.
const LONGEST_ERROR: usize = 64 * 1024;
const LONGEST_LIST: usize = 16 << 20;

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

/// The question of a chat with everything before it, and who answers it.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Asked {
    pub provider: Name,
    /// Without an address, the default model of the provider answers.
    pub model: Option<String>,
    pub messages: Vec<Said>,
    #[serde(default)]
    pub temporary: bool,
}

fn provider(name: Name) -> Box<dyn Provider> {
    #[cfg(feature = "test-entrance")]
    if let Ok(server) = std::env::var("TEST_PROVIDER") {
        return name.at(Some(format!("{server}/{}", name.word())));
    }
    name.at(None)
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

/// Asks a provider for its models with this key. This costs nothing.
fn read_list(name: Name, key: &str) -> Result<Vec<Model>, Failure> {
    let provider = provider(name);
    let (address, headers) = provider.list(key);
    let question = Question {
        address,
        headers,
        body: None,
    };
    let (mut status, mut wait, mut all) = (0, None, Vec::new());
    let result = net::send(question, patience(), &Stop::default(), |part| {
        match part {
            Part::Begin {
                status: own,
                wait: seconds,
                ..
            } => (status, wait) = (own, seconds),
            Part::Data(data) => all.extend(data),
        }
        if all.len() > LONGEST_LIST {
            Go::End
        } else {
            Go::On
        }
    });
    match status {
        0 => Err(Failure::Lost),
        200 if result.is_err() => Err(Failure::Lost),
        200 => provider.models(&all).ok_or(Failure::Failed),
        _ => Err(provider.failure(status, wait, &all)),
    }
}

/// Checks a key once with its provider, and stores it if it was accepted.
pub fn submit(app: &AppHandle, name: Name, key: &str) -> Result<(), Failure> {
    let key = key.trim();
    if !is_key(key) {
        return Err(Failure::Key);
    }
    let models = read_list(name, key)?;
    if !app.state::<keyring::Held>().accept(name, key, models) {
        return Err(Failure::Failed);
    }
    super::tell_soon(app);
    Ok(())
}

fn renew(app: &AppHandle, name: Name) {
    let held = app.state::<keyring::Held>();
    let Some(key) = held.key(name) else {
        return;
    };
    match read_list(name, &key) {
        Ok(models) => held.renew(name, Some(models)),
        Err(Failure::Lost) => return,
        Err(failure) => {
            held.renew(name, None);
            if failure == Failure::Key {
                held.refuse(name, true);
            }
        }
    }
    super::tell_soon(app);
}

/// Opens the connection with the first typed sign, so that Send finds it ready. Lists that are a day old
/// are read again.
pub fn connect(app: &AppHandle, name: Name) {
    let address = provider(name).address();
    let end = address
        .match_indices('/')
        .nth(2)
        .map_or(address.len(), |(at, _)| at);
    net::connect(&address[..end]);
    let app = app.clone();
    thread::spawn(move || {
        for name in app.state::<keyring::Held>().old() {
            renew(&app, name);
        }
    });
}

/// Asks once. Whatever happens, nothing is repeated by itself.
pub fn ask(app: &AppHandle, id: u64, asked: Asked) {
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
        let provider = asked.provider;
        let end = follow(&app, asked, &stop, &tell);
        app.state::<Works>().end(APP, &name);
        if stop.is_pressed() {
            return tell(json!({ "end": { "why": "stopped" } }));
        }
        note(&app, provider, end);
        tell(json!({ "end": end }));
        if end == Some(Failure::Model) {
            renew(&app, provider);
        }
    });
}

/// A refused key is marked until a question works again.
fn note(app: &AppHandle, name: Name, end: Option<Failure>) {
    let rejected = match end {
        Some(Failure::Key) => true,
        None => false,
        Some(_) => return,
    };
    if app.state::<keyring::Held>().refuse(name, rejected) {
        super::tell_soon(app);
    }
}

fn follow(app: &AppHandle, asked: Asked, stop: &Stop, tell: &dyn Fn(Value)) -> Option<Failure> {
    let provider = provider(asked.provider);
    let held = app.state::<keyring::Held>();
    let Some(key) = held.key(asked.provider) else {
        return Some(Failure::Key);
    };
    let Some(model) = held.model(asked.provider, asked.model.as_deref()) else {
        return Some(Failure::Model);
    };
    let own = app.state::<settings::Held>().now().own;
    let value = |key: &str| own.get(APP).and_then(|own| own.get(key)).cloned();
    let pictures = app.state::<Pictures>();
    let messages = asked
        .messages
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
        model,
        effort: value("effort")
            .and_then(|effort| serde_json::from_value::<Effort>(effort).ok())
            .unwrap_or_default(),
        search: value("web-search") != Some(json!(false)),
        temporary: asked.temporary,
        messages,
    };
    provider::fit(&mut chat, &*provider);
    let mut paused = Vec::new();
    loop {
        match once(&*provider, &chat, &paused, &key, stop, tell) {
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
    let mut written = provider.question(chat, paused, key);
    written
        .headers
        .push(("content-type", "application/json".into()));
    let question = Question {
        address: provider.address(),
        headers: written.headers,
        body: Some(written.body),
    };
    let mut reader = provider.reader();
    let (mut status, mut wait, mut error, mut end) = (0, None, Vec::new(), None);
    let _ = net::send(question, patience(), stop, |part| match part {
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
                News::Suggestions(drawn) => tell(json!({ "suggestions": drawn })),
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
        None => End::Failed(Failure::Lost),
    }
}
