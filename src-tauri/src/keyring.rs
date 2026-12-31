//! The keys of the providers and the models that each of them offers. Only this part reads a key. Everyone
//! else gets its last four signs.

use std::{
    path::Path,
    sync::{Mutex, MutexGuard, PoisonError},
    time::{SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::{
    provider::{
        Name,
        models::{self, Model},
    },
    store::Store,
};

const FORM: u64 = 1;
/// The list of models is read again after this many seconds.
const DAY: u64 = 24 * 60 * 60;
/// This many signs of a key are shown.
const SHOWN: usize = 4;

/// Where the system keeps secrets. On Windows it is a folder with encrypted files.
pub struct Safe {
    #[cfg(target_os = "macos")]
    service: String,
    folder: std::path::PathBuf,
}

impl Safe {
    #[cfg_attr(windows, allow(unused_variables))]
    pub fn new(folder: &Path, service: String) -> Self {
        Self {
            #[cfg(target_os = "macos")]
            service,
            folder: folder.join("keys"),
        }
    }
}

#[cfg(windows)]
mod place {
    use super::{Name, Safe};
    use crate::win::secrets;

    impl Safe {
        pub fn store(&self, name: Name, key: &str, end: &str) -> bool {
            secrets::store(&self.folder, name.word(), key, end)
        }

        pub fn read(&self, name: Name) -> Option<String> {
            secrets::read(&self.folder, name.word())
        }

        pub fn all(&self) -> Vec<(String, String)> {
            secrets::all(&self.folder)
        }

        pub fn remove(&self, name: Name) {
            secrets::remove(&self.folder, name.word());
        }

        pub fn clear(&self) {
            secrets::clear(&self.folder);
        }
    }
}

#[cfg(target_os = "macos")]
mod place {
    use super::{Name, Safe};
    use crate::mac::secrets;

    /// Tests leave the Keychain of the user alone, except the one that is about it.
    fn is_plain() -> bool {
        cfg!(feature = "test-entrance") && std::env::var_os("TEST_KEYCHAIN").is_none()
    }

    impl Safe {
        fn file(&self, name: &str) -> std::path::PathBuf {
            self.folder.join(name)
        }

        pub fn store(&self, name: Name, key: &str, end: &str) -> bool {
            if is_plain() {
                let _ = std::fs::create_dir_all(&self.folder);
                return std::fs::write(self.file(name.word()), key).is_ok();
            }
            secrets::store(&self.service, name.word(), key, end)
        }

        pub fn read(&self, name: Name) -> Option<String> {
            if is_plain() {
                return std::fs::read_to_string(self.file(name.word())).ok();
            }
            secrets::read(&self.service, name.word()).ok()
        }

        pub fn all(&self) -> Vec<(String, String)> {
            if is_plain() {
                let word = |name: Name| Some((name, self.read(name)?));
                let all = Name::ALL.into_iter().filter_map(word);
                return all
                    .map(|(name, key)| (name.word().into(), super::end_of(&key)))
                    .collect();
            }
            secrets::all(&self.service)
        }

        pub fn remove(&self, name: Name) {
            if is_plain() {
                let _ = std::fs::remove_file(self.file(name.word()));
                return;
            }
            secrets::remove(&self.service, name.word());
        }

        pub fn clear(&self) {
            let _ = std::fs::remove_dir_all(&self.folder);
            secrets::clear(&self.service);
        }
    }
}

fn end_of(key: &str) -> String {
    let signs = key.chars().count();
    key.chars().skip(signs.saturating_sub(SHOWN)).collect()
}

/// A key is one word. Anything else would change the headers of the request.
pub fn is_key(key: &str) -> bool {
    !key.is_empty() && key.len() <= 1000 && key.bytes().all(|byte| byte.is_ascii_graphic())
}

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |time| time.as_secs())
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Entry {
    provider: Name,
    /// This is a part of the key, so it is never written into a file.
    #[serde(skip)]
    end: String,
    /// The provider has refused this key, and no question has worked since.
    rejected: bool,
    /// When the list of models was read, in seconds.
    read: u64,
    models: Vec<Model>,
}

pub struct Held {
    safe: Safe,
    store: Store,
    all: Mutex<Vec<Entry>>,
}

impl Held {
    /// Reading the keys takes a moment. Until then, the file tells whose keys there are.
    pub fn new(folder: &Path, service: String) -> Self {
        let store = Store::new(folder, "models", FORM);
        let saved = store.load(|_, _| None).unwrap_or_default();
        Self {
            safe: Safe::new(folder, service),
            store,
            all: Mutex::new(saved),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.lock().is_empty()
    }

    fn lock(&self) -> MutexGuard<'_, Vec<Entry>> {
        self.all.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Finds the stored keys. The file knows only what their providers offer.
    pub fn load(&self) {
        let saved: Vec<Entry> = self.store.load(|_, _| None).unwrap_or_default();
        let found = self.safe.all();
        let entries = Name::ALL.into_iter().filter_map(|provider| {
            let (_, end) = found.iter().find(|(name, _)| name == provider.word())?;
            let saved = saved.iter().find(|entry| entry.provider == provider);
            Some(Entry {
                provider,
                end: end.clone(),
                // Windows cannot decrypt a key after its password was reset by somebody else.
                rejected: end.is_empty() || saved.is_some_and(|entry| entry.rejected),
                read: saved.map_or(0, |entry| entry.read),
                models: saved.map(|entry| entry.models.clone()).unwrap_or_default(),
            })
        });
        *self.lock() = entries.collect();
    }

    fn change<T>(&self, work: impl FnOnce(&mut Vec<Entry>) -> T) -> T {
        let mut all = self.lock();
        let result = work(&mut all);
        let _ = self.store.save(&*all);
        result
    }

    /// Takes a key that its provider has accepted, in the place of the old one.
    pub fn accept(&self, provider: Name, key: &str, models: Vec<Model>) -> bool {
        let end = end_of(key);
        if !self.safe.store(provider, key, &end) {
            return false;
        }
        self.change(|all| {
            all.retain(|entry| entry.provider != provider);
            all.push(Entry {
                provider,
                end,
                rejected: false,
                read: now(),
                models,
            });
            all.sort_by_key(|entry| entry.provider);
        });
        true
    }

    pub fn key(&self, provider: Name) -> Option<String> {
        self.safe.read(provider).filter(|key| is_key(key))
    }

    pub fn remove(&self, provider: Name) {
        self.safe.remove(provider);
        self.change(|all| all.retain(|entry| entry.provider != provider));
    }

    pub fn clear(&self) {
        self.lock().clear();
        self.safe.clear();
        self.store.clear();
    }

    /// Notes whether the provider refuses the key. True means that this is new.
    pub fn refuse(&self, provider: Name, rejected: bool) -> bool {
        let is_new = |entry: &&Entry| entry.provider == provider && entry.rejected != rejected;
        if !self.lock().iter().any(|entry| is_new(&entry)) {
            return false;
        }
        self.change(|all| {
            for entry in all.iter_mut().filter(|entry| entry.provider == provider) {
                entry.rejected = rejected;
            }
        });
        true
    }

    /// Notes that the list was read now. Without a new list, the old one stays.
    pub fn renew(&self, provider: Name, models: Option<Vec<Model>>) {
        self.change(|all| {
            for entry in all.iter_mut().filter(|entry| entry.provider == provider) {
                entry.read = now();
                if let Some(models) = &models {
                    entry.models.clone_from(models);
                }
            }
        });
    }

    /// The providers whose lists are a day old.
    pub fn old(&self) -> Vec<Name> {
        let now = now();
        let is_old = |entry: &&Entry| now.abs_diff(entry.read) >= DAY;
        let all = self.lock();
        all.iter()
            .filter(is_old)
            .map(|entry| entry.provider)
            .collect()
    }

    /// The model with this address, or the default one of its provider.
    pub fn model(&self, provider: Name, id: Option<&str>) -> Option<Model> {
        let all = self.lock();
        let entry = all.iter().find(|entry| entry.provider == provider)?;
        match id {
            Some(id) => entry.models.iter().find(|model| model.id == id).cloned(),
            None => models::sort(entry.models.clone(), provider.at(None).lines()).auto,
        }
    }

    /// The lightest model of a provider, or its default one.
    pub fn light(&self, provider: Name) -> Option<Model> {
        let all = self.lock();
        let entry = all.iter().find(|entry| entry.provider == provider)?;
        models::light(&entry.models, provider.at(None).lines())
    }

    /// What a page may know.
    pub fn facts(&self) -> Value {
        let all = self.lock();
        let facts = all.iter().map(|entry| {
            let lines = entry.provider.at(None).lines();
            let choice = models::sort(entry.models.clone(), lines);
            json!({
                "provider": entry.provider, "end": entry.end, "rejected": entry.rejected,
                "auto": choice.auto, "suggested": choice.suggested, "others": choice.others,
            })
        });
        facts.collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::provider::tests::list;

    fn held(name: &str) -> (std::path::PathBuf, Held) {
        let folder = std::env::temp_dir().join(format!("keyring-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        let held = Held::new(&folder, format!("test of keyring {name}"));
        (folder, held)
    }

    fn models(name: Name) -> Vec<Model> {
        name.at(None).models(&list(name)).unwrap()
    }

    #[test]
    fn each_provider_has_one_key_and_the_page_sees_only_its_end_jr59_jr69() {
        let (folder, held) = held("one");
        assert!(held.accept(Name::Gemini, "AIza-one-e61d", models(Name::Gemini)));
        assert!(held.accept(Name::Claude, "sk-ant-one-8f3a", models(Name::Claude)));
        assert!(held.refuse(Name::Claude, true) && !held.refuse(Name::Claude, true));
        assert!(held.accept(Name::Claude, "sk-ant-two-11aa", models(Name::Claude)));
        let facts = held.facts();
        assert_eq!(
            [
                &facts[0]["provider"],
                &facts[0]["end"],
                &facts[0]["rejected"],
                &facts[1]["provider"]
            ],
            [
                &json!("claude"),
                &json!("11aa"),
                &json!(false),
                &json!("gemini")
            ]
        );
        assert_eq!(facts[0]["auto"]["name"], "Sonnet 5.6");
        assert!(!facts.to_string().contains("sk-ant"));
        assert_eq!(held.key(Name::Claude).as_deref(), Some("sk-ant-two-11aa"));
        for file in ["models.json", "models.second.json"] {
            let text = std::fs::read_to_string(folder.join(file)).unwrap();
            assert!(!text.contains("11aa") && !text.contains("sk-ant"), "{file}");
        }
        let again = Held::new(&folder, "test of keyring one".into());
        again.load();
        assert_eq!(again.facts(), held.facts());
        again.remove(Name::Claude);
        assert_eq!(
            (
                again.key(Name::Claude),
                again.facts().as_array().unwrap().len()
            ),
            (None, 1)
        );
        again.clear();
        assert_eq!(again.facts(), json!([]));
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_list_is_old_after_a_day_jr62() {
        let (folder, held) = held("old");
        held.accept(Name::Claude, "sk-ant-one", models(Name::Claude));
        assert_eq!(held.old(), []);
        held.lock()[0].read = now() - DAY + 100;
        assert_eq!(held.old(), []);
        held.lock()[0].read = now() - DAY;
        assert_eq!(held.old(), [Name::Claude]);
        held.renew(Name::Claude, None);
        assert_eq!(held.old(), []);
        assert!(held.model(Name::Claude, None).is_some());
        held.renew(Name::Claude, Some(Vec::new()));
        assert_eq!(held.model(Name::Claude, None), None);
        held.clear();
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_key_is_one_word() {
        assert!(is_key("sk-ant-api03_abc") && is_key("AIzaSy-1"));
        for text in ["", "two words", "line\nbreak", "ä", &"a".repeat(1001)] {
            assert!(!is_key(text), "{text}");
        }
        assert_eq!(
            (end_of("abcdef"), end_of("ab")),
            ("cdef".into(), "ab".into())
        );
    }
}
