//! Talks to the programs that run a model on this computer: looks for them, loads a model, and searches
//! the web through Ollama.

use std::{
    collections::HashMap,
    net::{IpAddr, Ipv4Addr, Ipv6Addr},
    sync::{
        LazyLock, Mutex, PoisonError,
        atomic::{AtomicBool, Ordering},
    },
    thread::{self, sleep},
    time::Duration,
};

use serde_json::{Value, json};
use tauri::{AppHandle, Manager, Url};

use super::{asking, chooser::APP, on_main, system, tell_soon};
use crate::{
    local::{Chosen, Found, Held, Web},
    net::{Patience, Question, Stop},
    notes::{self, Setup},
    provider::{
        Chat, MOST_SEARCHES, Name, News, Source, Written,
        lmstudio::{self, LmStudio},
        models::Model,
        ollama::{self, Ollama},
    },
};

/// A program on this computer answers at once, and another computer nearly so.
const PATIENCE: Patience = Patience {
    open: Duration::from_secs(2),
    rest: Duration::from_secs(5),
};
/// A search goes over the internet.
const SEARCH: Patience = Patience {
    open: Duration::from_secs(10),
    rest: Duration::from_secs(20),
};
/// Loading a large model takes long on a slow computer.
const LOADING: Patience = Patience {
    open: Duration::from_secs(10),
    rest: Duration::from_secs(300),
};
const RESULTS: usize = 3;
/// So much of a page is enough for an answer, and it fits into a small model.
const MOST_OF_A_PAGE: usize = 4000;
const SIGNING: Duration = Duration::from_secs(2);
const MOST_SIGNING: usize = 150;

fn port(name: Name) -> u16 {
    if name == Name::LmStudio { 1234 } else { 11434 }
}

fn is_near(address: IpAddr) -> bool {
    let is_near_4 = |one: Ipv4Addr| one.is_loopback() || one.is_private() || one.is_link_local();
    let is_near_6 = |one: Ipv6Addr| {
        let first = one.segments()[0];
        one.is_loopback() || first & 0xfe00 == 0xfc00 || first & 0xffc0 == 0xfe80
    };
    match address {
        IpAddr::V4(one) => is_near_4(one),
        IpAddr::V6(one) => is_near_6(one),
    }
}

/// Whether a name can only belong to this computer or to the own network.
fn is_near_name(host: &str) -> bool {
    let host = host.trim_end_matches('.');
    host.ends_with(".local") || !host.contains('.')
}

/// Where each program answers at the address that the user typed. Without encryption, only this computer
/// and the own network are allowed.
pub fn read_address(typed: &str) -> Option<[(Name, String); 2]> {
    let typed = typed.trim();
    let whole = if typed.contains("://") {
        typed.to_owned()
    } else {
        format!("http://{typed}")
    };
    let url = Url::parse(&whole).ok()?;
    let host = url.host_str().filter(|host| !host.is_empty())?;
    if !url.username().is_empty() || url.password().is_some() {
        return None;
    }
    let bare = host.trim_start_matches('[').trim_end_matches(']');
    let near = bare.parse().map_or_else(|_| is_near_name(bare), is_near);
    let scheme = url.scheme();
    if !(scheme == "https" || scheme == "http" && near) {
        return None;
    }
    Some(Name::LOCAL.map(|name| {
        let port = match (url.port(), scheme) {
            (Some(port), _) => port,
            (None, "https") => 443,
            // The address itself says 80 only if somebody typed it.
            (None, _) if whole.trim_end_matches('/').ends_with(":80") => 80,
            _ => port(name),
        };
        (name, format!("{scheme}://{host}:{port}"))
    }))
}

fn get(address: String) -> Question {
    Question {
        address,
        headers: Vec::new(),
        body: None,
    }
}

fn post(address: String, body: Vec<u8>) -> Question {
    Question {
        address,
        headers: vec![("content-type", "application/json".into())],
        body: Some(body),
    }
}

fn read(question: Question, patience: Patience, stop: &Stop) -> (u16, Vec<u8>) {
    let got = asking::fetch(question, patience, stop);
    if got.whole {
        (got.status, got.all)
    } else {
        (0, Vec::new())
    }
}

/// The models of one program, or nothing if it does not answer.
fn list(name: Name, server: &str) -> Option<Vec<Found>> {
    let provider = name.at(Some(server.into()));
    let (status, all) = read(get(provider.list("").0), PATIENCE, &Stop::default());
    if status != 200 {
        return None;
    }
    let models = if name == Name::Ollama {
        with_abilities(server, &all)?
    } else {
        provider.models(&all)?
    };
    let found = models.into_iter().map(|model| Found {
        provider: name,
        server: server.into(),
        model,
    });
    Some(found.collect())
}

/// Ollama tells the abilities of a model at an address of their own. They stay the same as long as the
/// model does.
fn with_abilities(server: &str, list: &[u8]) -> Option<Vec<Model>> {
    static KNOWN: LazyLock<Mutex<HashMap<String, Option<Model>>>> = LazyLock::new(Mutex::default);
    let list: Value = serde_json::from_slice(list).ok()?;
    let models = list["models"].as_array()?.iter().filter_map(|model| {
        let id = model["name"].as_str()?;
        let known = format!("{id} {}", model["digest"].as_str().unwrap_or_default());
        let held = || KNOWN.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(model) = held().get(&known) {
            return model.clone();
        }
        let abilities = model["capabilities"].as_array();
        // How a model thinks stands only in its details.
        let is_whole = abilities.is_some_and(|all| !all.contains(&"thinking".into()))
            && model["details"]["context_length"].as_u64().is_some();
        let facts = if is_whole {
            Value::Null
        } else {
            let body = json!({ "model": id }).to_string().into_bytes();
            let question = post(format!("{server}/api/show"), body);
            let (status, all) = read(question, PATIENCE, &Stop::default());
            if status != 200 {
                return None;
            }
            serde_json::from_slice(&all).ok()?
        };
        let own = ollama::read(model, &facts);
        held().insert(known, own.clone());
        own
    });
    Some(models.collect())
}

/// An address of another computer. macOS asks the user once whether the program may reach it.
fn is_elsewhere(address: &str) -> bool {
    Url::parse(address).is_ok_and(|url| {
        let host = url.host_str().unwrap_or_default();
        let number = host.trim_matches(['[', ']']).parse::<IpAddr>();
        host != "localhost" && number.map_or(true, |one| !one.is_loopback())
    })
}

/// The window of this question appears by itself while the program already looks.
fn expect_question(places: &[(Name, String)]) {
    static KNOWN: Mutex<Vec<String>> = Mutex::new(Vec::new());
    let mut known = KNOWN.lock().unwrap_or_else(PoisonError::into_inner);
    for (_, address) in places {
        if is_elsewhere(address) && !known.contains(address) {
            known.push(address.clone());
            system::soon_asked();
        }
    }
}

fn look_at(places: Vec<(Name, String)>) -> Vec<Option<Vec<Found>>> {
    expect_question(&places);
    let looks = places
        .into_iter()
        .map(|(name, server)| thread::spawn(move || list(name, &server)));
    let looks: Vec<_> = looks.collect();
    looks
        .into_iter()
        .map(|look| look.join().ok().flatten())
        .collect()
}

/// Looks for local models, also at an address that the user typed. It counts only if somebody answers
/// there. True means that a program runs.
pub fn look(app: &AppHandle, typed: Option<&str>, web: bool) -> bool {
    static ONE: Mutex<()> = Mutex::new(());
    let _one = ONE.lock().unwrap_or_else(PoisonError::into_inner);
    let held = app.state::<Held>();
    if let Some(typed) = typed {
        let Some(places) = read_address(typed).map(Vec::from) else {
            return false;
        };
        if !look_at(places.clone()).iter().any(Option::is_some) {
            return false;
        }
        held.set_address(typed, places);
    }
    let answers = look_at(held.places());
    let runs = answers.iter().any(Option::is_some);
    if held.found(answers) || typed.is_some() {
        tell_soon(app);
    }
    if web || held.web() != Web::Ready {
        let app = app.clone();
        thread::spawn(move || check_web(&app));
    }
    runs
}

/// Whether the user has signed in to Ollama, and where that happens. Nothing of the account is read.
fn account(app: &AppHandle) -> (Web, Option<String>) {
    let Some(server) = app.state::<Held>().ollama() else {
        return (Web::Unknown, None);
    };
    let question = post(format!("{server}/api/me"), b"{}".to_vec());
    let (status, all) = read(question, SEARCH, &Stop::default());
    match status {
        200 => (Web::Ready, None),
        401 => {
            let body: Value = serde_json::from_slice(&all).unwrap_or_default();
            (Web::SignIn, body["signin_url"].as_str().map(Into::into))
        }
        _ => (Web::Unknown, None),
    }
}

/// Without an answer, the last one counts.
fn note_web(app: &AppHandle, web: Web) {
    if web == Web::Unknown || !app.state::<Held>().set_web(web) {
        return;
    }
    if web == Web::Ready {
        app.state::<notes::Held>().change(|notes| {
            if notes.setup == Setup::Sign {
                notes.setup = Setup::Connect;
            }
        });
    }
    tell_soon(app);
}

fn check_web(app: &AppHandle) {
    note_web(app, account(app).0);
}

/// A page of Ollama, and nothing that another program put in its place.
fn is_of_ollama(address: &str) -> bool {
    Url::parse(address)
        .is_ok_and(|url| url.scheme() == "https" && url.host_str() == Some("ollama.com"))
}

/// Opens the page of Ollama for signing in, and waits until the user has done it. In a closed program,
/// nothing repeats, and the next opening asks again.
pub fn sign_in(app: &AppHandle) {
    static WAITS: AtomicBool = AtomicBool::new(false);
    let (web, address) = account(app);
    note_web(app, web);
    let Some(address) = address.filter(|address| is_of_ollama(address)) else {
        return;
    };
    on_main(app, move |app| system::open_link(app, &address));
    if WAITS.swap(true, Ordering::AcqRel) {
        return;
    }
    let app = app.clone();
    thread::spawn(move || {
        for _ in 0..MOST_SIGNING {
            sleep(SIGNING);
            if !app.state::<super::Program>().open.load(Ordering::Acquire) {
                break;
            }
            check_web(&app);
            if app.state::<Held>().web() == Web::Ready {
                break;
            }
        }
        WAITS.store(false, Ordering::Release);
    });
}

/// The user has chosen a model. In the setup, a model of Ollama that can search is followed by one more step.
pub fn choose(app: &AppHandle, chosen: Chosen, in_setup: bool) {
    let held = app.state::<Held>();
    let model = held.find(chosen.provider, &chosen.model);
    let can_search = model.is_some_and(|found| found.model.search.is_some());
    let asks = in_setup && chosen.provider == Name::Ollama && can_search;
    if asks && held.web() == Web::Unknown {
        note_web(app, account(app).0);
    }
    if asks && held.web() == Web::SignIn {
        app.state::<notes::Held>()
            .change(|notes| notes.setup = Setup::Sign);
    }
    held.choose(chosen);
    tell_soon(app);
}

/// The model with its server, as it is right now. It searches the web only if the user wants that and has
/// signed in.
pub fn ready(app: &AppHandle, name: Name, id: &str) -> Option<Found> {
    let held = app.state::<Held>();
    let mut found = held.find(name, id)?;
    if name == Name::LmStudio {
        // The length of the question is known only after the model was loaded.
        let now = list(name, &found.server).unwrap_or_default();
        if let Some(own) = now.into_iter().find(|one| one.model.id == id) {
            found = own;
        }
    }
    let wants = asking::setting(app, "web-search") != Some(json!(false));
    if !(wants && held.web() == Web::Ready) {
        found.model.search = None;
    }
    Some(found)
}

/// Loads a model with the first typed sign, so that Send finds it ready.
pub fn load(found: &Found, chat: &Chat) {
    let server = Some(found.server.clone());
    let provider = found.provider.at(server.clone());
    let Written { body, .. } = if found.provider == Name::LmStudio {
        // A second copy of the same model would need the memory twice.
        let question = get(provider.list("").0);
        let (_, all) = read(question, PATIENCE, &Stop::default());
        if lmstudio::is_loaded(&all, &found.model.id) {
            return;
        }
        LmStudio::at(server).load(chat)
    } else {
        Ollama::at(server).load(chat)
    };
    let _ = read(post(provider.address(), body), LOADING, &Stop::default());
}

/// Ollama only names the words of a search. The same question goes on with what is found.
pub fn search(
    app: &AppHandle,
    server: &str,
    mut parts: Value,
    paused: &[Value],
    stop: &Stop,
    tell: &mut dyn FnMut(News),
) -> Value {
    let calls = parts[0]["tool_calls"].take();
    let calls = calls.as_array().cloned().unwrap_or_default();
    let left = (MOST_SEARCHES as usize).saturating_sub(ollama::searched(paused));
    let calls: Vec<Value> = calls.into_iter().take(left.max(1)).collect();
    parts[0]["tool_calls"] = json!(calls);
    for call in &calls {
        let words = call["function"]["arguments"]["query"].as_str();
        let found = match words.map(str::trim).filter(|words| !words.is_empty()) {
            Some(words) if call["function"]["name"] == ollama::SEARCH => {
                results(app, server, words, stop, tell)
            }
            _ => None,
        };
        let content = found.unwrap_or_else(|| "The search failed. Answer without it.".into());
        let mut result = json!({ "role": "tool", "tool_name": ollama::SEARCH, "content": content });
        if let Some(id) = call["id"].as_str() {
            result["tool_call_id"] = id.into();
        }
        if let Some(parts) = parts.as_array_mut() {
            parts.push(result);
        }
    }
    tell(News::Searches(false));
    parts
}

fn results(
    app: &AppHandle,
    server: &str,
    words: &str,
    stop: &Stop,
    tell: &mut dyn FnMut(News),
) -> Option<String> {
    let body = json!({ "query": words, "max_results": RESULTS });
    let address = format!("{server}/api/experimental/web_search");
    let (status, all) = read(post(address, body.to_string().into_bytes()), SEARCH, stop);
    if status == 401 {
        note_web(app, Web::SignIn);
    }
    if status != 200 {
        return None;
    }
    let found: Value = serde_json::from_slice(&all).ok()?;
    let pages = found["results"].as_array()?.iter().take(RESULTS);
    let pages: Vec<Value> = pages
        .filter_map(|page| {
            let address = page["url"].as_str()?;
            if !address.starts_with("https://") && !address.starts_with("http://") {
                return None;
            }
            let title = page["title"].as_str().filter(|title| !title.is_empty());
            let title = title.unwrap_or(address);
            tell(News::Source(Source {
                title: title.into(),
                address: address.into(),
            }));
            let text = page["content"].as_str().unwrap_or_default();
            let text: String = text.chars().take(MOST_OF_A_PAGE).collect();
            Some(json!({ "title": title, "url": address, "content": text }))
        })
        .collect();
    Some(json!(pages).to_string())
}

/// Whether the user lets a model on this computer answer.
pub fn is_source(app: &AppHandle) -> bool {
    app.state::<crate::settings::Held>()
        .now()
        .own
        .get(APP)
        .and_then(|own| own.get("model-source"))
        .is_some_and(|source| source == "local-model")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn macos_asks_only_about_other_computers() {
        for here in [
            "http://127.0.0.1:11434",
            "http://localhost:1234",
            "http://[::1]:11434",
        ] {
            assert!(!is_elsewhere(here), "{here}");
        }
        for there in [
            "http://192.168.1.20:11434",
            "http://desk.local:1234",
            "http://[fd00::1]:11434",
        ] {
            assert!(is_elsewhere(there), "{there}");
        }
    }

    #[test]
    fn without_encryption_only_the_own_network_is_allowed_jr63() {
        let first = |typed: &str| read_address(typed).map(|[(_, address), _]| address);
        for (typed, address) in [
            ("http://192.168.1.20:11434", "http://192.168.1.20:11434"),
            (" 192.168.1.20 ", "http://192.168.1.20:11434"),
            ("10.0.0.4:8080/", "http://10.0.0.4:8080"),
            ("http://172.31.0.1:80", "http://172.31.0.1:80"),
            ("localhost", "http://localhost:11434"),
            ("http://my-mac.local/api", "http://my-mac.local:11434"),
            ("desktop:5000", "http://desktop:5000"),
            ("http://[::1]:11434", "http://[::1]:11434"),
            ("http://[fd12::4]", "http://[fd12::4]:11434"),
            (
                "https://models.example.com",
                "https://models.example.com:443",
            ),
            ("https://8.8.8.8:4000", "https://8.8.8.8:4000"),
        ] {
            assert_eq!(first(typed).as_deref(), Some(address), "{typed}");
        }
        for typed in [
            "",
            "http://",
            "http://8.8.8.8:11434",
            "8.8.8.8",
            "http://172.32.0.1",
            "http://models.example.com:11434",
            "http://192.168.1.20.example.com",
            "http://134744072",
            "http://[2001:4860::8888]",
            "http://[::ffff:8.8.8.8]",
            "http://name:word@192.168.1.20",
            "ftp://192.168.1.20",
            "file:///etc/hosts",
        ] {
            assert_eq!(first(typed), None, "{typed}");
        }
        let both = read_address("192.168.1.20").unwrap();
        assert_eq!(both[1], (Name::LmStudio, "http://192.168.1.20:1234".into()));
    }

    #[test]
    fn only_the_page_of_ollama_opens_for_signing_in_jr67() {
        assert!(is_of_ollama("https://ollama.com/connect?name=a&key=b"));
        for other in [
            "http://ollama.com/connect",
            "https://ollama.com.example.com/connect",
            "https://example.com/?https://ollama.com",
            "https://ollama.com@example.com/",
            "file:///Applications",
        ] {
            assert!(!is_of_ollama(other), "{other}");
        }
    }
}
