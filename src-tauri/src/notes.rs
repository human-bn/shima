use std::{
    path::Path,
    sync::{Mutex, PoisonError},
};

use serde::{Deserialize, Serialize};

use crate::store::Store;

const FORM: u64 = 1;

/// What the program remembers about itself.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Notes {
    /// Whether the first start is over. Its window and its tip never return.
    pub started: bool,
    /// How far the setup of Juno is: the number of its finished steps.
    pub setup: Setup,
    /// The view that opens by itself after a restart.
    pub resume: Option<String>,
    /// When the program looked for an update last, in milliseconds since 1970.
    pub checked: u64,
    /// How often Windows has told that the computer turns off.
    #[serde(default)]
    pub turned_off: u64,
    /// The update that is downloaded and waits for a click.
    pub update: Option<Waiting>,
    /// How wide the user has made the second part of an app.
    #[serde(default)]
    pub beside: Option<f64>,
    /// Whether the tip after the first selection was shown.
    #[serde(default)]
    pub selected: bool,
}

impl Notes {
    /// After Delete all, the program is as new, but its first start does not come again.
    pub fn after_deletion() -> Self {
        Self {
            started: true,
            ..Self::default()
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Setup {
    #[default]
    Allow,
    Restart,
    Connect,
    /// A model of Ollama is connected, and only its web search is missing.
    Sign,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Waiting {
    pub version: String,
    pub signature: String,
}

pub struct Held {
    now: Mutex<Notes>,
    store: Store,
}

impl Held {
    pub fn new(folder: &Path) -> Self {
        let store = Store::new(folder, "program", FORM);
        Self {
            now: Mutex::new(store.load(|_, _| None).unwrap_or_default()),
            store,
        }
    }

    pub fn now(&self) -> Notes {
        self.now
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    pub fn save(&self) {
        let _ = self.store.save(&self.now());
    }

    pub fn change<T>(&self, work: impl FnOnce(&mut Notes) -> T) -> T {
        let mut now = self.now.lock().unwrap_or_else(PoisonError::into_inner);
        let before = now.clone();
        let result = work(&mut now);
        if *now != before {
            let _ = self.store.save(&*now);
        }
        result
    }
}
