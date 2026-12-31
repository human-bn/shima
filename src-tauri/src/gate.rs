use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{Mutex, MutexGuard, PoisonError},
};

use serde::Deserialize;
use serde_json::Value;

use crate::{
    apps::{self, Access, LIBRARY},
    chats::Chat,
    details::Detail,
    select::Mode,
    shell::Asked,
    store::Store,
};

/// What an app can ask for. An app never names another app, so it only reaches its own data.
#[derive(Debug, Deserialize, PartialEq)]
#[serde(tag = "do", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Work {
    Save {
        content: Value,
    },
    // With braces, a field that does not belong here is refused as well.
    Load {},
    Details {
        list: Vec<Detail>,
    },
    Copy {
        text: String,
    },
    OpenLink {
        address: String,
    },
    /// Turns a mode for selecting on or off.
    Capture {
        mode: Option<Mode>,
    },
    /// Asks the provider. The answer arrives piece by piece.
    SendRequest {
        id: u64,
        /// The saved chat of this question. A temporary chat has none.
        chat: Option<u64>,
        question: Asked,
    },
    /// All saved chats, and the one whose answer Quit has interrupted.
    Chats {},
    OpenChat {
        id: u64,
    },
    /// The numbers of the chats that hold these words.
    SearchChats {
        text: String,
    },
    SaveChat {
        chat: Box<Chat>,
    },
    RenameChat {
        id: u64,
        name: String,
    },
    DeleteChat {
        id: u64,
    },
    #[serde(rename = "stop-work")]
    End {
        id: String,
    },
    /// Forgets every picture except those of the chat that goes on.
    KeepPictures {
        ids: Vec<u64>,
    },
    /// Opens the connection to the provider and sends nothing, or loads a local model for this chat.
    Connect {
        question: Asked,
    },
    /// Lets the user choose files. They join the list, and the page hears of their names.
    ChooseFiles {},
    RemoveFile {
        id: u64,
    },
    ClearFiles {},
    /// Tries the password of a PDF. It is never saved.
    UnlockFile {
        id: u64,
        password: String,
    },
    /// How many results there would be, and how much space they need.
    EstimateFiles {
        to: String,
        ids: Vec<u64>,
    },
    StartFiles {
        to: String,
        ids: Vec<u64>,
    },
    /// Files that were added during the work are converted too.
    JoinFiles {
        ids: Vec<u64>,
    },
    StopFiles {},
    ResumeFiles {},
    ShowResults {},
    ChooseFolder {},
    OpenStorage {},
    /// Forgets a picture that was removed from the chat.
    ForgetPicture {
        id: u64,
    },
}

/// The name of every request and the access that it needs. Some are built with the app that needs them.
const REQUESTS: [(&str, Access); 31] = [
    ("save", Access::Data),
    ("load", Access::Data),
    ("details", Access::Details),
    ("copy", Access::Copy),
    ("open-link", Access::Link),
    ("prompt", Access::Prompt),
    ("start-work", Access::Work),
    ("stop-work", Access::Work),
    ("capture", Access::Capture),
    ("forget-picture", Access::Capture),
    ("keep-pictures", Access::Capture),
    ("send-request", Access::Provider),
    ("connect", Access::Provider),
    ("chats", Access::Data),
    ("open-chat", Access::Data),
    ("search-chats", Access::Data),
    ("save-chat", Access::Data),
    ("rename-chat", Access::Data),
    ("delete-chat", Access::Data),
    ("choose-files", Access::Files),
    ("remove-file", Access::Files),
    ("clear-files", Access::Files),
    ("unlock-file", Access::Files),
    ("estimate-files", Access::Files),
    ("start-files", Access::Files),
    ("join-files", Access::Files),
    ("stop-files", Access::Files),
    ("resume-files", Access::Files),
    ("show-results", Access::Files),
    ("choose-folder", Access::Files),
    ("open-storage", Access::Files),
];

pub const REFUSED: &str = "refused";
const NOT_BUILT: &str = "not built";

/// Checks every request of an app in one single place.
pub fn check(from: &str, library: u32, order: Value) -> Result<Work, &'static str> {
    let app = apps::find(from).ok_or(REFUSED)?;
    let name = order.get("do").and_then(Value::as_str).ok_or(REFUSED)?;
    let (_, access) = REQUESTS
        .iter()
        .find(|(own, _)| *own == name)
        .ok_or(REFUSED)?;
    if library != LIBRARY || !app.may(*access) {
        return Err(REFUSED);
    }
    const BUILT: [&str; 29] = [
        "save",
        "load",
        "details",
        "copy",
        "open-link",
        "capture",
        "forget-picture",
        "keep-pictures",
        "send-request",
        "stop-work",
        "connect",
        "chats",
        "open-chat",
        "search-chats",
        "save-chat",
        "rename-chat",
        "delete-chat",
        "choose-files",
        "remove-file",
        "clear-files",
        "unlock-file",
        "estimate-files",
        "start-files",
        "join-files",
        "stop-files",
        "resume-files",
        "show-results",
        "choose-folder",
        "open-storage",
    ];
    if !BUILT.contains(&name) {
        return Err(NOT_BUILT);
    }
    let work = serde_json::from_value(order).map_err(|_| REFUSED)?;
    match &work {
        Work::OpenLink { address } if !is_web_address(address) => Err(REFUSED),
        _ => Ok(work),
    }
}

/// Only addresses of the web are opened, never a file or another program.
fn is_web_address(address: &str) -> bool {
    let rest = ["https://", "http://"]
        .iter()
        .find_map(|start| address.strip_prefix(start));
    rest.is_some_and(|rest| {
        !rest.is_empty()
            && !rest.starts_with(['/', '?', '#'])
            && !address
                .chars()
                .any(|sign| sign.is_control() || sign.is_whitespace())
    })
}

type Stop = Box<dyn Fn() + Send>;

/// The saved data of every app and its work that is running.
pub struct Works {
    folder: PathBuf,
    running: Mutex<HashMap<(String, String), Stop>>,
}

/// The form of the data that an app saves through the interface.
const FORM: u64 = 1;

impl Works {
    pub fn new(folder: &Path) -> Self {
        Self {
            folder: folder.join("apps"),
            running: Mutex::default(),
        }
    }

    fn store(&self, app: &str) -> Store {
        Store::new(&self.folder.join(app), "data", FORM)
    }

    pub fn save(&self, app: &str, content: &Value) -> bool {
        std::fs::create_dir_all(self.folder.join(app)).is_ok()
            && self.store(app).save(content).is_ok()
    }

    pub fn load(&self, app: &str) -> Value {
        self.store(app).load(|_, _| None).unwrap_or_default()
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<(String, String), Stop>> {
        self.running.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn start(&self, app: &str, id: &str, stop: Stop) {
        self.lock().insert((app.into(), id.into()), stop);
    }

    pub fn end(&self, app: &str, id: &str) {
        self.lock().remove(&(app.into(), id.into()));
    }

    #[cfg(feature = "test-entrance")]
    pub fn end_all(&self, app: &str) {
        self.lock().retain(|(of, _), _| of != app);
    }

    /// Presses Stop on running work.
    pub fn press(&self, app: &str, id: &str) {
        let stop = self.lock().remove(&(app.into(), id.into()));
        if let Some(stop) = stop {
            stop();
        }
    }

    /// Updates wait while an answer or a conversion is running.
    pub fn is_busy(&self) -> bool {
        !self.lock().is_empty()
    }

    pub fn stop_all(&self) {
        let all: Vec<Stop> = self.lock().drain().map(|(_, stop)| stop).collect();
        all.iter().for_each(|stop| stop());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn asks(from: &str, order: Value) -> Result<Work, &'static str> {
        check(from, LIBRARY, order)
    }

    #[test]
    fn an_app_gets_only_what_it_stated_a86() {
        for (app, name) in [
            ("math", "capture"),
            ("math", "forget-picture"),
            ("math", "send-request"),
            ("math", "read-file"),
            ("juno", "read-file"),
            ("converter", "send-request"),
            ("converter", "capture"),
        ] {
            assert_eq!(
                asks(app, json!({ "do": name })),
                Err(REFUSED),
                "{app} {name}"
            );
        }
        assert_eq!(asks("juno", json!({ "do": "prompt" })), Err(NOT_BUILT));
        assert_eq!(
            asks("juno", json!({ "do": "capture", "mode": "box" })),
            Ok(Work::Capture {
                mode: Some(Mode::Box)
            })
        );
        assert_eq!(
            asks("juno", json!({ "do": "capture", "mode": "window" })),
            Err(REFUSED)
        );
        for app in ["", "settings", "other", "../math"] {
            assert_eq!(asks(app, json!({ "do": "load" })), Err(REFUSED), "{app}");
        }
        for order in [
            json!({}),
            json!([]),
            json!({ "do": "erase" }),
            json!({ "do": 1 }),
        ] {
            assert_eq!(asks("math", order.clone()), Err(REFUSED), "{order}");
        }
        assert_eq!(check("math", 2, json!({ "do": "load" })), Err(REFUSED));
        assert_eq!(asks("math", json!({ "do": "load" })), Ok(Work::Load {}));
    }

    #[test]
    fn an_app_never_reaches_another_one_a87() {
        for order in [
            json!({ "do": "load", "of": "juno" }),
            json!({ "do": "load", "app": "juno" }),
            json!({ "do": "save", "content": 1, "of": "juno" }),
        ] {
            assert_eq!(asks("math", order.clone()), Err(REFUSED), "{order}");
        }
        let folder = std::env::temp_dir().join(format!("works-{}", std::process::id()));
        let works = Works::new(&folder);
        assert!(works.save("juno", &json!(["a chat"])));
        assert_eq!(works.load("math"), Value::Null);
        assert_eq!(works.load("juno"), json!(["a chat"]));
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn only_the_web_is_opened() {
        let opens =
            |address: &str| asks("juno", json!({ "do": "open-link", "address": address })).is_ok();
        assert!(opens("https://en.wikipedia.org/wiki/Titration") && opens("http://a.org"));
        for address in [
            "file:///etc/hosts",
            "javascript:alert(1)",
            "https://",
            "https:///a",
            "ftp://a.org",
            "/Applications",
            "https://a.org/\n",
            "x-apple.systempreferences:",
        ] {
            assert!(!opens(address), "{address}");
        }
    }
}
