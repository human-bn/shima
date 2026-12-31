//! One question to a provider and its answer. The page knows the chat, and only this part knows the key
//! and the pictures.

use std::{sync::Arc, thread, time::Duration};

use serde::Deserialize;
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use super::{
    chooser::{self, APP, Pictures},
    local,
};
use crate::{
    chats::{Chats, Desk},
    gate::Works,
    keyring::{self, is_key},
    local::Found,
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

/// What the lightest model is asked for the name of a chat.
const NAMING: &str = "Name this chat in at most six words, in the language of the question. Write only the name, without quotation marks and without a full stop.";
/// So many signs of the question and of the answer are enough for a name.
const MOST_TO_NAME: usize = 2000;
const LONGEST_NAME: usize = 80;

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

/// A short answer that is read as a whole.
pub struct Got {
    pub status: u16,
    pub wait: Option<u64>,
    pub all: Vec<u8>,
    pub whole: bool,
}

pub fn fetch(question: Question, patience: Patience, stop: &Stop) -> Got {
    let (mut status, mut wait, mut all) = (0, None, Vec::new());
    let result = net::send(question, patience, stop, |part| {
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
    let whole = result.is_ok() && all.len() <= LONGEST_LIST;
    Got {
        status,
        wait,
        all,
        whole,
    }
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
    let got = fetch(question, patience(), &Stop::default());
    match got.status {
        0 => Err(Failure::Lost),
        200 if !got.whole => Err(Failure::Lost),
        200 => provider.models(&got.all).ok_or(Failure::Failed),
        status => Err(provider.failure(status, got.wait, &got.all)),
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
/// are read again. A local model is loaded into the memory.
pub fn connect(app: &AppHandle, asked: Asked) {
    let name = asked.provider;
    if name.is_local() {
        let app = app.clone();
        thread::spawn(move || {
            if let Some(found) = found(&app, &asked) {
                local::load(&found, &chat_of(&app, asked, found.model.clone()));
            }
        });
        return;
    }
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

/// Asks once. Whatever happens, nothing is repeated by itself. The answer to a saved chat is saved while it
/// arrives, also if the page sleeps.
pub fn ask(app: &AppHandle, id: u64, chat: Option<u64>, asked: Asked) {
    let stop = Stop::default();
    let press = stop.clone();
    let name = id.to_string();
    app.state::<Works>()
        .start(APP, &name, Box::new(move || press.press()));
    let app = app.clone();
    let chats = app.state::<Arc<Chats>>().inner().clone();
    if let Some(chat) = chat {
        chats.begin(chat, id);
    }
    thread::spawn(move || {
        let tell = |news: Value| {
            let mut whole = json!({ "answer": id });
            if let (Some(whole), Some(news)) = (whole.as_object_mut(), news.as_object()) {
                whole.extend(news.clone());
            }
            chooser::tell(&app, whole);
        };
        let (provider, model) = (asked.provider, asked.model.clone());
        let first = asked.messages.first().map(|one| one.text.clone());
        let first = first.filter(|_| asked.messages.len() == 1);
        let mut said = String::new();
        let end = follow(&app, asked, &stop, &mut |news| {
            let google = provider == Name::Gemini;
            if let Some(chat) = chat {
                chats.hear(chat, |text, sources, searched| match &news {
                    News::Text(more) => text.push_str(more),
                    News::Source(source) if !sources.contains(source) => {
                        sources.push(source.clone());
                    }
                    News::Searches(true) => *searched |= google,
                    _ => {}
                });
            }
            tell(match news {
                News::Text(text) => {
                    said.push_str(&text);
                    json!({ "text": text })
                }
                News::Searches(searches) => json!({ "searches": searches }),
                News::Source(source) => json!({ "source": source }),
                News::Suggestions(drawn) => json!({ "suggestions": drawn }),
                News::Alive | News::End(_) => return,
            });
        });
        if let Some(chat) = chat {
            chats.end(chat);
        }
        app.state::<Works>().end(APP, &name);
        if stop.is_pressed() {
            return tell(json!({ "end": { "why": "stopped" } }));
        }
        note(&app, provider, end);
        tell(json!({ "end": end }));
        match end {
            Some(Failure::Model | Failure::Down) if provider.is_local() => {
                local::look(&app, None, false);
            }
            Some(Failure::Model) => renew(&app, provider),
            _ => {}
        }
        if let (None, Some(chat), Some(question)) = (end, chat, first) {
            give_name(&app, (provider, model), chat, &question, &said);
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

/// The lightest model names a chat after its first answer, if the user wants that. On this computer, the
/// model that is in the memory does it. A chat that got another name in the meantime keeps it.
fn give_name(
    app: &AppHandle,
    (by, own): (Name, Option<String>),
    chat: u64,
    question: &str,
    answer: &str,
) {
    if setting(app, "name-chats") != Some(json!(true)) {
        return;
    }
    let desk = app.state::<Desk>();
    let (provider, key, model) = if by.is_local() {
        let Some(found) = own.and_then(|id| local::ready(app, by, &id)) else {
            return;
        };
        (by.at(Some(found.server)), String::new(), found.model)
    } else {
        let held = app.state::<keyring::Held>();
        let (Some(key), Some(model)) = (held.key(by), held.light(by)) else {
            return;
        };
        (provider(by), key, model)
    };
    let before = desk.now(move |chats| chats.name_of(chat)).flatten();
    let short = |text: &str| text.chars().take(MOST_TO_NAME).collect::<String>();
    let words = format!("{NAMING}\n\n{}\n\n{}", short(question), short(answer));
    let chat_to_name = Chat {
        model,
        effort: Effort::Low,
        search: false,
        temporary: true,
        messages: vec![Message {
            from: From::User,
            text: words,
            pictures: Vec::new(),
        }],
    };
    let mut name = String::new();
    let end = once(
        &*provider,
        &chat_to_name,
        &[],
        &key,
        &Stop::default(),
        &mut |news| {
            if let News::Text(text) = news {
                name.push_str(&text);
            }
        },
    );
    let name = name.trim().lines().next().unwrap_or_default();
    let name = name
        .trim_matches(['"', '“', '”', '*', '#', ' ', '.'])
        .to_owned();
    let is_good = !name.is_empty() && name.chars().count() <= LONGEST_NAME;
    if end != End::Done || !is_good {
        return;
    }
    let own = name.clone();
    let named = desk.now(move |chats| {
        let same = chats.name_of(chat) == before;
        if same {
            chats.rename(chat, &own);
        }
        same
    });
    if named == Some(true) {
        chooser::tell(app, json!({ "named": { "chat": chat, "name": name } }));
    }
}

pub fn setting(app: &AppHandle, key: &str) -> Option<Value> {
    let own = app.state::<settings::Held>().now().own;
    own.get(APP)?.get(key).cloned()
}

/// The local model that was asked, with its server.
fn found(app: &AppHandle, asked: &Asked) -> Option<Found> {
    local::ready(app, asked.provider, asked.model.as_deref()?)
}

/// Everything that was said, with the pictures that only this part knows.
fn chat_of(app: &AppHandle, asked: Asked, model: Model) -> Chat {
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
    Chat {
        model,
        effort: setting(app, "effort")
            .and_then(|effort| serde_json::from_value::<Effort>(effort).ok())
            .unwrap_or_default(),
        search: setting(app, "web-search") != Some(json!(false)),
        temporary: asked.temporary,
        messages,
    }
}

fn follow(
    app: &AppHandle,
    asked: Asked,
    stop: &Stop,
    tell: &mut dyn FnMut(News),
) -> Option<Failure> {
    let name = asked.provider;
    let (provider, key, model, server) = if name.is_local() {
        let Some(found) = found(app, &asked) else {
            return Some(Failure::Model);
        };
        let server = found.server.clone();
        (
            name.at(Some(found.server)),
            String::new(),
            found.model,
            server,
        )
    } else {
        let held = app.state::<keyring::Held>();
        let Some(key) = held.key(name) else {
            return Some(Failure::Key);
        };
        let Some(model) = held.model(name, asked.model.as_deref()) else {
            return Some(Failure::Model);
        };
        (provider(name), key, model, String::new())
    };
    let mut chat = chat_of(app, asked, model);
    provider::fit(&mut chat, &*provider);
    let mut paused = Vec::new();
    loop {
        match once(&*provider, &chat, &paused, &key, stop, tell) {
            End::Done => return None,
            End::Failed(failure) => return Some(failure),
            End::Paused(parts) if paused.len() < MOST_PAUSES => {
                let parts = if name == Name::Ollama {
                    local::search(app, &server, parts, &paused, stop, tell)
                } else {
                    parts
                };
                paused.push(parts);
            }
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
    tell: &mut dyn FnMut(News),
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
                News::End(last) => end = Some(last),
                news => {
                    word |= matches!(news, News::Text(_) | News::Searches(_) | News::Alive);
                    tell(news);
                }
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
        None if status == 0 => End::Failed(provider.away()),
        None if status != 200 => End::Failed(provider.failure(status, wait, &error)),
        // The stream broke off without its last word.
        None => End::Failed(Failure::Lost),
    }
}
