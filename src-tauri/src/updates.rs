use std::{
    fs,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    thread,
    time::Duration,
};

use minisign_verify::{PublicKey, Signature};
use serde::{Deserialize, Serialize};

use crate::{
    net::{self, Lost, Part},
    notes::{self, Waiting},
};

/// What the row of the version shows.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(tag = "state", rename_all = "kebab-case")]
pub enum State {
    #[default]
    Unknown,
    Checking,
    Current,
    Offline,
    Failed,
    Downloading {
        percent: u8,
    },
    Ready {
        version: String,
    },
}

/// Where updates come from, and the public half of the key that signs them.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Source {
    #[serde(default)]
    pub addresses: Vec<String>,
    #[serde(default)]
    pub key: String,
}

#[derive(Clone, Debug, Deserialize)]
struct Offer {
    version: String,
    #[serde(default)]
    mac: Option<Package>,
    #[serde(default)]
    windows: Option<Package>,
}

#[derive(Clone, Debug, Deserialize)]
struct Package {
    url: String,
    signature: String,
    /// The oldest system on which this version runs.
    #[serde(default)]
    oldest: Option<String>,
}

/// Compares versions such as 1.10.0 and 1.9.2 number by number. Everything else counts as zero.
fn is_newer(one: &str, other: &str) -> bool {
    let numbers = |text: &str| -> Vec<u64> {
        let mut numbers: Vec<u64> = text
            .split(['.', '-', '+'])
            .map(|part| part.parse().unwrap_or(0))
            .collect();
        numbers.resize(4, 0);
        numbers
    };
    numbers(one) > numbers(other)
}

fn is_signed(data: &[u8], signature: &str, key: &str) -> bool {
    let key = PublicKey::from_base64(key.trim());
    let signature = Signature::decode(signature);
    matches!((key, signature), (Ok(key), Ok(signature)) if key.verify(data, &signature, false).is_ok())
}

const LONGEST_OFFER: usize = 100_000;
const LARGEST_UPDATE: usize = 300_000_000;
const CURRENT_SHOWN: Duration = Duration::from_secs(3);

enum End {
    Current,
    Offline,
    Failed,
    Ready(Waiting),
}

struct Inside {
    state: Mutex<State>,
    /// Whether a click asked for the check. A failure without a click shows nothing.
    asked: Mutex<bool>,
    folder: PathBuf,
    version: String,
    system: String,
    source: Source,
    changed: Box<dyn Fn() + Send + Sync>,
    ready: Box<dyn Fn(Option<Waiting>) + Send + Sync>,
}

/// Looks for a newer version, downloads it and checks its signature. Nothing is installed without a click.
#[derive(Clone)]
pub struct Updates(Arc<Inside>);

fn lock<T>(lock: &Mutex<T>) -> MutexGuard<'_, T> {
    lock.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Updates {
    pub fn new(
        folder: &Path,
        [version, system]: [String; 2],
        source: Source,
        notes: &notes::Held,
        changed: impl Fn() + Send + Sync + 'static,
        ready: impl Fn(Option<Waiting>) + Send + Sync + 'static,
    ) -> Self {
        let updates = Self(Arc::new(Inside {
            state: Mutex::default(),
            asked: Mutex::default(),
            folder: folder.to_path_buf(),
            version,
            system,
            source,
            changed: Box::new(changed),
            ready: Box::new(ready),
        }));
        // An update from an earlier day is checked again, because its file could have been changed.
        if let Some(waiting) = notes.now().update {
            if updates.is_good(&waiting) {
                *lock(&updates.0.state) = State::Ready {
                    version: waiting.version,
                };
            } else {
                updates.forget();
                notes.change(|notes| notes.update = None);
            }
        }
        updates
    }

    fn file(&self) -> PathBuf {
        self.0.folder.join("update")
    }

    fn is_good(&self, waiting: &Waiting) -> bool {
        is_newer(&waiting.version, &self.0.version)
            && fs::read(self.file())
                .is_ok_and(|data| is_signed(&data, &waiting.signature, &self.0.source.key))
    }

    pub fn state(&self) -> State {
        lock(&self.0.state).clone()
    }

    fn set(&self, state: State) {
        *lock(&self.0.state) = state;
        (self.0.changed)();
    }

    /// The file of the update that is ready, if it still is the signed one.
    pub fn ready(&self, waiting: Option<Waiting>) -> Option<PathBuf> {
        let good = waiting.is_some_and(|waiting| self.is_good(&waiting));
        if !good {
            self.forget();
            (self.0.ready)(None);
            self.set(State::Failed);
        }
        good.then(|| self.file())
    }

    pub fn fail(&self) {
        self.set(State::Failed);
    }

    pub fn forget(&self) {
        let _ = fs::remove_file(self.file());
        *lock(&self.0.state) = State::Unknown;
    }

    /// Looks for a newer version. Without a click, a failure shows nothing and waits for the next day.
    pub fn check(&self, asked: bool) {
        {
            let mut state = lock(&self.0.state);
            let mut wish = lock(&self.0.asked);
            match *state {
                State::Checking | State::Downloading { .. } => {
                    *wish = *wish || asked;
                    return;
                }
                State::Ready { .. } => return,
                _ => {}
            }
            *wish = asked;
            *state = State::Checking;
        }
        (self.0.changed)();
        let own = self.clone();
        let builder = thread::Builder::new().name("update".into());
        let _ = builder.spawn(move || own.run());
    }

    fn run(&self) {
        let end = self.find();
        let asked = *lock(&self.0.asked);
        match end {
            End::Ready(waiting) => {
                let version = waiting.version.clone();
                (self.0.ready)(Some(waiting));
                self.set(State::Ready { version });
            }
            End::Current if asked => {
                self.set(State::Current);
                thread::sleep(CURRENT_SHOWN);
                let still = *lock(&self.0.state) == State::Current;
                if still {
                    self.set(State::Unknown);
                }
            }
            End::Offline if asked => self.set(State::Offline),
            End::Failed if asked => self.set(State::Failed),
            _ => self.set(State::Unknown),
        }
    }

    /// Asks the second address only if the first one does not answer.
    fn offer(&self) -> Result<Offer, Lost> {
        self.0
            .source
            .addresses
            .iter()
            .find_map(|address| {
                let text = net::read_all(address, LONGEST_OFFER).ok()?;
                serde_json::from_slice(&text).ok()
            })
            .ok_or(Lost)
    }

    fn find(&self) -> End {
        let Ok(offer) = self.offer() else {
            return End::Offline;
        };
        let package = if cfg!(windows) {
            offer.windows
        } else {
            offer.mac
        };
        let Some(package) = package else {
            return End::Current;
        };
        let too_old = package
            .oldest
            .is_some_and(|oldest| is_newer(&oldest, &self.0.system));
        if too_old || !is_newer(&offer.version, &self.0.version) {
            return End::Current;
        }
        self.set(State::Downloading { percent: 0 });
        let data = match self.download(&package.url) {
            Ok(data) => data,
            Err(end) => return end,
        };
        if !is_signed(&data, &package.signature, &self.0.source.key) {
            return End::Failed;
        }
        let draft = self.0.folder.join("update.draft");
        if fs::write(&draft, &data).is_err() || fs::rename(&draft, self.file()).is_err() {
            let _ = fs::remove_file(draft);
            return End::Failed;
        }
        End::Ready(Waiting {
            version: offer.version,
            signature: package.signature,
        })
    }

    fn download(&self, url: &str) -> Result<Vec<u8>, End> {
        let (mut all, mut length, mut fine, mut shown) = (Vec::new(), None, false, 0);
        let result = net::read(url, |part| {
            match part {
                Part::Begin {
                    status,
                    length: whole,
                    ..
                } => {
                    fine = status == 200;
                    length = whole;
                }
                Part::Data(data) => {
                    all.extend(data);
                    let percent = length
                        .filter(|length| *length > 0)
                        .map_or(0, |length| all.len() as u64 * 100 / length);
                    let percent = u8::try_from(percent.min(100)).unwrap_or(100);
                    if percent != shown {
                        shown = percent;
                        self.set(State::Downloading { percent });
                    }
                }
            }
            fine = fine && all.len() <= LARGEST_UPDATE;
            fine
        });
        match result {
            Ok(()) if fine => Ok(all),
            _ if !fine => Err(End::Failed),
            _ => Err(End::Offline),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_are_compared_by_their_numbers_a82() {
        for (one, other) in [("1.0.1", "1.0.0"), ("1.10.0", "1.9.9"), ("2.0", "1.99.99")] {
            assert!(
                is_newer(one, other) && !is_newer(other, one),
                "{one} {other}"
            );
        }
        assert!(!is_newer("1.0.0", "1.0.0") && !is_newer("1.0", "1.0.0"));
        assert!(!is_newer("text", "0.0.1"));
    }

    #[test]
    fn a_wrong_signature_is_refused_a82() {
        for (key, signature) in [("", ""), ("RWQ", "untrusted comment: a\nRWQ\n")] {
            assert!(!is_signed(b"data", signature, key));
        }
    }
}
