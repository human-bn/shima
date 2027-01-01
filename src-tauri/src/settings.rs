use std::{
    path::Path,
    sync::{Mutex, MutexGuard, PoisonError, RwLock},
};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::{
    apps::{self, Own},
    keys::{FIRST, Keys},
    look::{LOOK, Times},
    store::Store,
};

/// The number of the form of the saved settings.
const FORM: u64 = 1;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Background {
    #[default]
    Glass,
    Solid,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Accent {
    #[default]
    Orange,
    Blue,
    Violet,
    Rose,
}

impl Accent {
    pub fn color(self) -> &'static str {
        let name = match self {
            Self::Orange => "orange",
            Self::Blue => "blue",
            Self::Violet => "violet",
            Self::Rose => "rose",
        };
        &LOOK.accents[name]
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Speed {
    Slow,
    Medium,
    #[default]
    Fast,
    Instant,
}

impl Speed {
    pub fn times(self) -> Times {
        let own = match self {
            Self::Slow => &LOOK.speeds.slow,
            Self::Medium => &LOOK.speeds.medium,
            Self::Fast => return LOOK.times,
            Self::Instant => &LOOK.speeds.instant,
        };
        let [small, medium, large] = *own;
        Times {
            small,
            medium,
            large,
            ..LOOK.times
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Font {
    #[default]
    System,
    Geist,
    Inter,
    IbmPlexSans,
    Figtree,
    Manrope,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub theme: Theme,
    pub background: Background,
    pub accent: Accent,
    pub speed: Speed,
    pub font: Font,
    pub apps: Vec<String>,
    pub shortcut: Keys,
    pub login: bool,
    /// The settings of each app, by the identifier of the app and the key of the setting.
    pub own: Own,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: Theme::default(),
            background: Background::default(),
            accent: Accent::default(),
            speed: Speed::default(),
            font: Font::default(),
            apps: apps::first_order(),
            shortcut: FIRST,
            login: false,
            own: apps::first_values(),
        }
    }
}

impl Settings {
    /// Saved settings may come from another version. Values that are missing or unknown get their
    /// first value, and an app that is new stands behind the others.
    fn completed(mut self) -> Self {
        let known = apps::first_order();
        self.apps.retain(|app| known.contains(app));
        let mut seen = Vec::new();
        self.apps
            .retain(|app| !seen.contains(app) && (seen.push(app.clone()), true).1);
        self.apps
            .extend(known.into_iter().filter(|app| !seen.contains(app)));
        let mut own = apps::first_values();
        for (app, values) in &mut own {
            for (key, first) in values {
                if let Some(value) = self.own.get(app).and_then(|own| own.get(key))
                    && apps::accepts(app, key, value)
                {
                    first.clone_from(value);
                }
            }
        }
        self.own = own;
        if !self.shortcut.is_possible() {
            self.shortcut = FIRST;
        }
        self
    }

    /// The settings after one change, or nothing if the value is not possible.
    fn with(&self, key: &str, value: Value) -> Option<Self> {
        let mut all = serde_json::to_value(self).ok()?;
        *all.get_mut(key)? = value;
        let next: Self = serde_json::from_value(all).ok()?;
        (next.clone().completed() == next).then_some(next)
    }
}

/// The settings that count now, with the file in which they are saved.
pub struct Held {
    now: Mutex<Settings>,
    store: Store,
}

static TIMES: RwLock<Times> = RwLock::new(LOOK_TIMES);
const LOOK_TIMES: Times = Times {
    small: 0,
    medium: 0,
    large: 0,
    settle: 0,
    follow: 0,
    permission: 0,
};

/// How long movements last with the chosen speed.
pub fn times() -> Times {
    let times = *TIMES.read().unwrap_or_else(PoisonError::into_inner);
    if times == LOOK_TIMES {
        LOOK.times
    } else {
        times
    }
}

fn set_times(speed: Speed) {
    *TIMES.write().unwrap_or_else(PoisonError::into_inner) = speed.times();
}

impl Held {
    pub fn new(folder: &Path) -> Self {
        let store = Store::new(folder, "settings", FORM);
        let now: Settings = store.load(|_, _| None).unwrap_or_default();
        let now = now.completed();
        set_times(now.speed);
        Self {
            now: Mutex::new(now),
            store,
        }
    }

    fn lock(&self) -> MutexGuard<'_, Settings> {
        self.now.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn now(&self) -> Settings {
        self.lock().clone()
    }

    /// Changes one setting and saves it. Without space on the disk, the change counts until the end.
    pub fn change(&self, key: &str, value: Value) -> Option<Settings> {
        let mut now = self.lock();
        let next = now.with(key, value)?;
        if *now != next {
            now.clone_from(&next);
            set_times(next.speed);
            let _ = self.store.save(&next);
        }
        Some(next)
    }

    pub fn change_own(&self, app: &str, key: &str, value: Value) -> Option<Settings> {
        if !apps::accepts(app, key, &value) {
            return None;
        }
        let mut own = self.now().own;
        own.get_mut(app)?.insert(key.into(), value);
        self.change("own", json!(own))
    }

    /// Returns to the first values and deletes the file.
    pub fn clear(&self) -> Settings {
        let mut now = self.lock();
        *now = Settings::default();
        set_times(now.speed);
        self.store.clear();
        now.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{env, fs, path::PathBuf};

    fn folder(name: &str) -> PathBuf {
        let folder = env::temp_dir().join(format!("settings-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        folder
    }

    #[test]
    fn every_change_is_saved_a68() {
        let folder = folder("saved");
        let held = Held::new(&folder);
        assert_eq!(held.now(), Settings::default());
        assert!(!folder.join("settings.json").exists());
        for (key, value) in [
            ("theme", json!("light")),
            ("background", json!("solid")),
            ("accent", json!("violet")),
            ("speed", json!("slow")),
            ("font", json!("ibm-plex-sans")),
            ("apps", json!(["converter", "juno", "math"])),
            ("login", json!(true)),
        ] {
            let next = held.change(key, value.clone()).unwrap();
            assert_eq!(serde_json::to_value(&next).unwrap()[key], value);
            assert_eq!(Held::new(&folder).now(), next);
        }
        let next = held.change_own("math", "angles", json!("degrees")).unwrap();
        assert_eq!(next.own["math"]["angles"], json!("degrees"));
        assert_eq!(Held::new(&folder).now(), next);
        assert_eq!(held.clear(), Settings::default());
        assert_eq!(fs::read_dir(&folder).unwrap().count(), 0);
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn the_program_opens_at_login_only_if_the_user_wants_it() {
        assert!(!Settings::default().login);
    }

    #[test]
    fn a_wrong_value_changes_nothing() {
        let folder = folder("wrong");
        let held = Held::new(&folder);
        for (key, value) in [
            ("theme", json!("pink")),
            ("speed", json!(3)),
            ("apps", json!(["juno", "math"])),
            ("apps", json!(["juno", "math", "math"])),
            ("apps", json!(["juno", "math", "other"])),
            ("login", json!("yes")),
            ("shortcut", json!({ "key": "KeyS" })),
            ("shortcut", json!({ "key": "Nothing", "alt": true })),
            ("own", json!({ "math": { "angles": "turns" } })),
            ("name", json!("value")),
        ] {
            assert_eq!(held.change(key, value.clone()), None, "{key} {value}");
        }
        assert_eq!(held.change_own("juno", "angles", json!("degrees")), None);
        assert_eq!(held.now(), Settings::default());
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn settings_of_another_version_are_completed_b16() {
        let folder = folder("older");
        let old = json!({ "form": 1, "content": {
            "accent": "rose",
            "apps": ["math", "gone", "math"],
            "own": { "math": { "angles": "degrees", "gone": 1 }, "gone": {} },
        }});
        fs::write(folder.join("settings.json"), old.to_string()).unwrap();
        let now = Held::new(&folder).now();
        assert_eq!(now.accent, Accent::Rose);
        assert_eq!(now.apps, ["math", "juno", "converter"]);
        assert_eq!(now.own["math"]["angles"], json!("degrees"));
        assert_eq!(now.own["math"].len(), apps::first_values()["math"].len());
        assert_eq!(now.shortcut, FIRST);
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn the_speeds_have_their_times() {
        let times = |speed: Speed| {
            let times = speed.times();
            [times.small, times.medium, times.large]
        };
        assert_eq!(times(Speed::Slow), [160, 240, 320]);
        assert_eq!(times(Speed::Medium), [120, 180, 240]);
        assert_eq!(times(Speed::Fast), [80, 120, 160]);
        assert_eq!(times(Speed::Instant), [0, 0, 0]);
    }
}
