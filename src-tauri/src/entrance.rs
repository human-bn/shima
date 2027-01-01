use std::{
    io::{BufRead, Write, stdin, stdout},
    thread,
};

use serde::Deserialize;
use serde_json::{Value, json};

pub const MARK: &str = "test-entrance-is-open";

#[derive(Debug, Deserialize, PartialEq)]
#[serde(tag = "do", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Request {
    State,
    /// macOS tells that the displays have changed, as it does at every step of their brightness.
    Brightness,
    /// macOS asks about the next work that needs a permission, and holds it until the answer.
    Question,
    /// The user gives the permission for screen recording, or takes it away.
    Allow {
        on: bool,
    },
    Trial {
        order: Value,
    },
    Toggle,
    Click,
    Icon,
    Theme {
        light: bool,
    },
    /// What the system wishes: less motion and no transparency.
    Wishes {
        still: Option<bool>,
        opaque: Option<bool>,
    },
    /// A real press of the mouse on the icon.
    IconPress {
        right: bool,
        control: bool,
    },
    /// A right click on the icon.
    RightClick,
    /// A press of the mouse in another program.
    Elsewhere,
    /// The details that an app would show in the right-click panel. Its running work can be stopped.
    Details {
        app: String,
        list: Value,
    },
    Crash {
        kind: String,
    },
    /// Files are held over the window, dropped there, or moved away again.
    Drag {
        paths: Option<Vec<std::path::PathBuf>>,
        #[serde(default)]
        drop: bool,
        /// Also if File Converter is not on display.
        #[serde(default)]
        always: bool,
    },
    /// The files, the work and its results.
    Converting,
    /// The folder that the user would have chosen for the results.
    SaveTo {
        folder: std::path::PathBuf,
    },
    /// Stores a secret in the Keychain, or reads it without asking the user.
    Secret {
        store: Option<String>,
    },
    /// Gives a key as the settings do.
    Key {
        provider: crate::provider::Name,
        key: String,
    },
    /// Whether the system keeps a key, or no longer after it was cleared.
    Stored {
        provider: crate::provider::Name,
        #[serde(default)]
        clear: bool,
    },
    /// Whether the system opens the program at login, after a change if one is given.
    Login {
        on: Option<bool>,
    },
    /// An order of an app, as the page would send it.
    Ask {
        from: String,
        order: Value,
    },
    Clock {
        days: f64,
    },
    Copied,
    Open {
        #[serde(default)]
        longer: u64,
        spot: Option<(f64, f64)>,
    },
    Hold {
        moment: f64,
        open: bool,
        views: Option<[String; 2]>,
    },
    Layout,
    At {
        x: f64,
        y: f64,
    },
    Backdrop {
        picture: Option<String>,
    },
    Keep {
        path: String,
    },
    /// The process whose windows a test has laid over every display. Without it, no picture is taken.
    Cover {
        process: i64,
    },
    /// An event of the mouse on the selection layer, at a point of the space of all displays.
    Mouse {
        kind: String,
        x: f64,
        y: f64,
    },
    Layer,
    /// The size of a picture that was taken, and its colors at some points.
    Picture {
        id: u64,
        at: Vec<(u32, u32)>,
    },
    Press {
        code: u16,
        letters: String,
        command: bool,
    },
    Time {
        code: u16,
        letters: String,
        x: f64,
        y: f64,
    },
    Apps {
        apps: Vec<String>,
    },
    Job {
        start: bool,
    },
    Quit,
}

pub fn read(line: &str) -> Result<Request, Value> {
    serde_json::from_str(line).map_err(|_| json!({ "refused": true }))
}

pub fn open(answer: impl Fn(Request) -> Value + Send + 'static) {
    thread::spawn(move || {
        say(&json!({ "mark": MARK }));
        for line in stdin().lock().lines() {
            let Ok(line) = line else { break };
            say(&read(&line).map_or_else(|refusal| refusal, &answer));
        }
        answer(Request::Quit);
    });
}

fn say(value: &Value) {
    let mut out = stdout().lock();
    let _ = writeln!(out, "{value}");
    let _ = out.flush();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_requests_are_read() {
        assert_eq!(read(r#"{"do":"state"}"#), Ok(Request::State));
        assert_eq!(read(r#"{"do":"quit"}"#), Ok(Request::Quit));
    }

    #[test]
    fn wrong_requests_are_refused() {
        for line in [
            "",
            "state",
            "{}",
            r#"{"do":"erase"}"#,
            r#"{"do":["state"]}"#,
        ] {
            assert_eq!(read(line), Err(json!({ "refused": true })), "{line}");
        }
    }
}
