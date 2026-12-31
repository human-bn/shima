use std::{collections::BTreeMap, sync::LazyLock, time::Duration};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::look::{LOOK, Size};

/// What an app may ask the system part for. It has to state every one of them in its description.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Access {
    Data,
    Details,
    Copy,
    Link,
    Prompt,
    Work,
    Capture,
    Provider,
    Files,
}

#[derive(Clone, Copy, Deserialize)]
struct Window {
    width: f64,
    height: f64,
    least: f64,
    /// How far a menu of the app may reach out of the window at its right side.
    #[serde(default)]
    reach: f64,
    wide: Option<Wide>,
}

/// An app can open a second part beside its own one, such as the graph. The user can drag its edge.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
pub struct Wide {
    /// The width of the first part while the second one is open.
    pub own: f64,
    /// The width of the second part before the user has dragged it.
    pub beside: f64,
    pub least: f64,
}

const HOUR: Duration = Duration::from_secs(60 * 60);

/// When saved work of an app is cleared.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "when", rename_all = "kebab-case")]
pub enum History {
    Time { count: u32, unit: Unit },
    Off { count: u32, unit: Unit },
    Never { count: u32, unit: Unit },
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Unit {
    Hours,
    Days,
    Weeks,
}

impl History {
    /// Whether something that was changed so long ago has to be cleared. The computer may have been turned
    /// off since then.
    pub fn is_over(&self, age: Duration, was_off: bool) -> bool {
        match self {
            Self::Time { count, unit } => {
                let hours = match unit {
                    Unit::Hours => 1,
                    Unit::Days => 24,
                    Unit::Weeks => 7 * 24,
                };
                age >= HOUR * hours * *count
            }
            Self::Off { .. } => was_off,
            Self::Never { .. } => false,
        }
    }
}

pub const MOST_UNITS: u32 = 999;

#[derive(Deserialize)]
struct Setting {
    key: String,
    #[serde(default)]
    choices: Vec<String>,
    /// The first value, if it is not the first choice.
    first: Option<String>,
    #[serde(default)]
    fonts: Vec<String>,
    history: Option<History>,
    /// A setting that is only on or off, with its first value.
    on: Option<bool>,
    /// A folder of the user. It is kept with the files of the app, because no page may know it.
    #[serde(default)]
    folder: bool,
}

impl Setting {
    fn first(&self) -> Value {
        match (&self.history, self.on) {
            (Some(history), _) => json!(history),
            (_, Some(on)) => json!(on),
            _ => json!(
                self.first
                    .as_ref()
                    .or(self.choices.first())
                    .or(self.fonts.first())
            ),
        }
    }

    fn accepts(&self, value: &Value) -> bool {
        if self.folder {
            return false;
        }
        if self.history.is_some() {
            return serde_json::from_value(value.clone()).is_ok_and(|history| {
                let (History::Time { count, .. }
                | History::Off { count, .. }
                | History::Never { count, .. }) = history;
                (1..=MOST_UNITS).contains(&count)
            });
        }
        if self.on.is_some() {
            return value.is_boolean();
        }
        value.as_str().is_some_and(|value| {
            self.choices
                .iter()
                .chain(&self.fonts)
                .any(|own| own == value)
        })
    }
}

/// The description of one app, as src/apps/<id>/app.json states it.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct App {
    pub id: String,
    pub library: u32,
    window: Window,
    extras: bool,
    access: Vec<Access>,
    settings: Vec<Setting>,
    /// Only for tests of the app interface.
    #[serde(default)]
    trial: bool,
}

/// The version of the app interface.
pub const LIBRARY: u32 = 1;
pub const SETTINGS: &str = "settings";

impl App {
    pub fn may(&self, access: Access) -> bool {
        self.library == LIBRARY && self.access.contains(&access)
    }

    fn size(&self) -> Size {
        let Window {
            width,
            height,
            least,
            ..
        } = self.window;
        Size {
            width,
            height,
            least,
            extras: self.extras,
        }
    }
}

pub static APPS: LazyLock<Vec<App>> = LazyLock::new(|| {
    let all: Vec<App> = serde_json::from_str(include_str!(concat!(env!("OUT_DIR"), "/apps.json")))
        .expect("the description of an app is damaged");
    let trial = cfg!(feature = "test-entrance") && std::env::var_os("TEST_APP").is_some();
    all.into_iter().filter(|app| trial || !app.trial).collect()
});

/// The apps in the order of the first start.
const ORDER: [&str; 3] = ["juno", "math", "converter"];

pub fn first_order() -> Vec<String> {
    let place = |app: &App| {
        ORDER
            .iter()
            .position(|id| *id == app.id)
            .unwrap_or(ORDER.len())
    };
    let mut apps: Vec<&App> = APPS.iter().collect();
    apps.sort_by_key(|app| place(app));
    apps.into_iter().map(|app| app.id.clone()).collect()
}

pub fn find(id: &str) -> Option<&'static App> {
    APPS.iter().find(|app| app.id == id)
}

/// The app with a second part, and the size of that part.
pub fn reach(name: &str) -> f64 {
    APPS.iter()
        .find(|app| app.id == name)
        .map_or(0.0, |app| app.window.reach)
}

pub fn wide() -> Option<(&'static str, Wide)> {
    APPS.iter()
        .find_map(|app| Some((app.id.as_str(), app.window.wide?)))
}

/// The size of every view: each app, and the settings.
pub fn sizes() -> BTreeMap<String, Size> {
    APPS.iter()
        .map(|app| (app.id.clone(), app.size()))
        .chain([(SETTINGS.into(), LOOK.settings)])
        .collect()
}

pub type Own = BTreeMap<String, BTreeMap<String, Value>>;

/// The first values of the settings of every app.
pub fn first_values() -> Own {
    APPS.iter()
        .map(|app| {
            let own = app
                .settings
                .iter()
                .filter(|setting| !setting.folder)
                .map(|setting| (setting.key.clone(), setting.first()));
            (app.id.clone(), own.collect())
        })
        .collect()
}

pub fn accepts(app: &str, key: &str, value: &Value) -> bool {
    find(app)
        .and_then(|app| app.settings.iter().find(|setting| setting.key == key))
        .is_some_and(|setting| setting.accepts(value))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_app_is_described_a89_a90() {
        assert_eq!(first_order(), ORDER);
        for app in APPS.iter() {
            assert_eq!(app.library, LIBRARY);
            assert!(app.may(Access::Data) && app.may(Access::Details));
        }
        let may = |id: &str, access| find(id).unwrap().may(access);
        assert!(may("juno", Access::Capture) && !may("math", Access::Capture));
        assert!(may("converter", Access::Files) && !may("juno", Access::Files));
        assert!(may("juno", Access::Provider) && !may("converter", Access::Provider));
    }

    #[test]
    fn only_described_values_are_accepted_a68() {
        assert!(accepts("math", "angles", &json!("degrees")));
        for (app, key, value) in [
            ("math", "angles", json!("turns")),
            ("math", "angles", json!(1)),
            ("math", "colors", json!("radians")),
            ("juno", "angles", json!("radians")),
            (
                "math",
                "history",
                json!({ "when": "time", "count": 0, "unit": "days" }),
            ),
            (
                "math",
                "history",
                json!({ "when": "time", "count": 5000, "unit": "days" }),
            ),
            ("math", "history", json!({ "when": "soon" })),
        ] {
            assert!(!accepts(app, key, &value), "{app} {key} {value}");
        }
        assert!(accepts(
            "math",
            "history",
            &json!({ "when": "never", "count": 3, "unit": "weeks" })
        ));
    }
}
