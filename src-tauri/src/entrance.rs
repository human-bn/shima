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
    Trial {
        order: Value,
    },
    Toggle,
    Click,
    Icon,
    Theme {
        light: bool,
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
