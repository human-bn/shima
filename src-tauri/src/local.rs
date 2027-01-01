//! The models on this computer, or on another one in the own network: where they were found, and which
//! one the user has chosen.

use std::{
    path::Path,
    sync::{Mutex, MutexGuard, PoisonError},
};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::{
    provider::{Name, models::Model},
    store::Store,
};

const FORM: u64 = 1;

/// The usual address of each program.
#[cfg(not(feature = "test-entrance"))]
fn usual(name: Name) -> &'static str {
    match name {
        Name::LmStudio => "http://127.0.0.1:1234",
        _ => "http://127.0.0.1:11434",
    }
}

/// Whether a model of Ollama may search the web.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Web {
    /// Nobody has asked yet, or Ollama had no internet.
    #[default]
    Unknown,
    SignIn,
    Ready,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Found {
    pub provider: Name,
    pub server: String,
    pub model: Model,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Chosen {
    pub provider: Name,
    pub model: String,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Saved {
    /// The address that the user typed, and where each program answers there.
    address: Option<String>,
    places: Vec<(Name, String)>,
    chosen: Option<Chosen>,
    /// What was found last. A closed program still has the names of its models.
    models: Vec<Found>,
}

#[derive(Default)]
struct State {
    saved: Saved,
    /// The programs that answered last. Before the first look, nobody knows.
    running: Option<Vec<Name>>,
    web: Web,
}

pub struct Held {
    store: Store,
    state: Mutex<State>,
}

impl Held {
    pub fn new(folder: &Path) -> Self {
        let store = Store::new(folder, "local", FORM);
        let saved = store.load(|_, _| None).unwrap_or_default();
        let state = Mutex::new(State {
            saved,
            ..State::default()
        });
        Self { store, state }
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Where the programs are looked for: at the usual addresses, and at the one that the user typed.
    pub fn places(&self) -> Vec<(Name, String)> {
        let mut all = self.lock().saved.places.clone();
        all.extend(Self::usual());
        all.dedup();
        all
    }

    #[cfg(not(feature = "test-entrance"))]
    fn usual() -> Vec<(Name, String)> {
        Name::LOCAL.map(|name| (name, usual(name).into())).into()
    }

    /// A test never talks to the programs of the user.
    #[cfg(feature = "test-entrance")]
    fn usual() -> Vec<(Name, String)> {
        let own = std::env::var("TEST_LOCAL").unwrap_or_default();
        let all = Name::LOCAL.into_iter().zip(own.split_whitespace());
        all.map(|(name, server)| (name, server.into())).collect()
    }

    /// Notes what every place has answered. True means that a page has to hear of it.
    pub fn found(&self, places: Vec<Option<Vec<Found>>>) -> bool {
        let all: Vec<Found> = places.iter().flatten().flatten().cloned().collect();
        let mut running: Vec<Name> = all.iter().map(|one| one.provider).collect();
        running.sort();
        running.dedup();
        let mut models: Vec<Found> = Vec::new();
        for one in all {
            let is_same =
                |own: &Found| own.provider == one.provider && own.model.id == one.model.id;
            if !models.iter().any(is_same) {
                models.push(one);
            }
        }
        // Juno is made for pictures, so the models that see them come first.
        models.sort_by_key(|one| !one.model.sees);
        let mut state = self.lock();
        let gone = |one: &&Found| !running.contains(&one.provider);
        let asleep = state.saved.models.iter().filter(gone).cloned();
        models.extend(asleep.collect::<Vec<_>>());
        let is_new = state.running.as_ref() != Some(&running) || state.saved.models != models;
        state.running = Some(running);
        if state.saved.models != models {
            state.saved.models = models;
            let _ = self.store.save(&state.saved);
        }
        is_new
    }

    pub fn set_address(&self, address: &str, places: Vec<(Name, String)>) {
        let mut state = self.lock();
        state.saved.address = Some(address.trim().into());
        state.saved.places = places;
        let _ = self.store.save(&state.saved);
    }

    pub fn choose(&self, chosen: Chosen) {
        let mut state = self.lock();
        state.saved.chosen = Some(chosen);
        let _ = self.store.save(&state.saved);
    }

    pub fn chosen(&self) -> Option<Chosen> {
        self.lock().saved.chosen.clone()
    }

    pub fn find(&self, provider: Name, id: &str) -> Option<Found> {
        let state = self.lock();
        let is_own = |one: &&Found| one.provider == provider && one.model.id == id;
        state.saved.models.iter().find(is_own).cloned()
    }

    pub fn web(&self) -> Web {
        self.lock().web
    }

    /// True means that this is new.
    pub fn set_web(&self, web: Web) -> bool {
        std::mem::replace(&mut self.lock().web, web) != web
    }

    /// The server of Ollama, if it answers.
    pub fn ollama(&self) -> Option<String> {
        let state = self.lock();
        let running = state.running.as_ref()?.contains(&Name::Ollama);
        let mut all = state.saved.models.iter();
        let own = all.find(|one| running && one.provider == Name::Ollama)?;
        Some(own.server.clone())
    }

    pub fn clear(&self) {
        *self.lock() = State::default();
        self.store.clear();
    }

    /// What a page may know.
    pub fn facts(&self) -> Value {
        let state = self.lock();
        let runs = |name| {
            state
                .running
                .as_ref()
                .is_some_and(|all| all.contains(&name))
        };
        let models = state.saved.models.iter().map(|one| {
            json!({
                "provider": one.provider, "id": one.model.id, "name": one.model.name,
                "efforts": false, "sees": one.model.sees, "runs": runs(one.provider),
            })
        });
        json!({
            "looked": state.running.is_some(), "models": models.collect::<Vec<_>>(),
            "address": state.saved.address, "chosen": state.saved.chosen, "web": state.web,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn model(id: &str, sees: bool) -> Model {
        Model {
            id: id.into(),
            name: id.into(),
            efforts: false,
            sees,
            search: None,
            skips_thinking: false,
            room: 8192,
            made: 0,
        }
    }

    fn found(provider: Name, server: &str, id: &str, sees: bool) -> Found {
        Found {
            provider,
            server: server.into(),
            model: model(id, sees),
        }
    }

    fn folder(name: &str) -> std::path::PathBuf {
        let folder = std::env::temp_dir().join(format!("local-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        folder
    }

    #[test]
    fn a_closed_program_keeps_its_names_and_a_deleted_model_is_gone_jr26_jr63() {
        let folder = folder("closed");
        let held = Held::new(&folder);
        assert_eq!(held.facts()["looked"], false);
        let both = || {
            vec![
                None,
                Some(vec![
                    found(Name::Ollama, "here", "text", false),
                    found(Name::Ollama, "here", "sees", true),
                ]),
                Some(vec![found(Name::LmStudio, "here", "other", true)]),
            ]
        };
        assert!(held.found(both()));
        assert!(!held.found(both()));
        let names = |held: &Held| {
            let facts = held.facts();
            let all = facts["models"].as_array().unwrap().iter();
            all.map(|one| (one["id"].as_str().unwrap().to_owned(), one["runs"] == true))
                .collect::<Vec<_>>()
        };
        let named = |all: &[(&str, bool)]| {
            all.iter()
                .map(|(id, runs)| ((*id).to_owned(), *runs))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            names(&held),
            named(&[("sees", true), ("other", true), ("text", true)])
        );
        assert_eq!(held.ollama().as_deref(), Some("here"));
        let less = vec![
            None,
            None,
            Some(vec![found(Name::LmStudio, "here", "new", true)]),
        ];
        assert!(held.found(less));
        assert_eq!(
            names(&held),
            named(&[("new", true), ("sees", false), ("text", false)])
        );
        assert_eq!(held.ollama(), None);
        held.choose(Chosen {
            provider: Name::Ollama,
            model: "sees".into(),
        });
        let place = (Name::Ollama, "http://192.168.1.20:11434".to_owned());
        held.set_address(" 192.168.1.20 ", vec![place.clone()]);
        let again = Held::new(&folder);
        assert_eq!(again.facts()["address"], "192.168.1.20");
        assert_eq!(again.places().first(), Some(&place));
        assert_eq!(again.chosen().unwrap().model, "sees");
        assert_eq!(names(&again).len(), 3);
        again.clear();
        assert_eq!(Held::new(&folder).facts()["models"], json!([]));
    }

    #[test]
    fn the_typed_address_comes_before_the_usual_one_jr63() {
        let folder = folder("typed");
        let held = Held::new(&folder);
        held.found(vec![
            Some(vec![found(Name::Ollama, "there", "same", true)]),
            Some(vec![found(Name::Ollama, "here", "same", true)]),
        ]);
        assert_eq!(held.find(Name::Ollama, "same").unwrap().server, "there");
    }
}
