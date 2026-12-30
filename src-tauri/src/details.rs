use std::{
    collections::BTreeMap,
    sync::{Mutex, PoisonError},
};

use serde::{Deserialize, Serialize};

/// Each app shows at most this many details in the right-click panel.
pub const MOST: usize = 3;

/// One detail of an app in the right-click panel.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct Detail {
    /// The app knows its detail by this name, and a click brings it back.
    pub id: String,
    pub kind: Kind,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    /// What Copy takes, if it is more exact than what is shown.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copy: Option<String>,
    /// How much of the work is done, in percent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub percent: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub button: Option<Button>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    /// Runs, and nobody knows how long.
    Working,
    /// Runs, and the percentage is known.
    Progress,
    Done,
    Failed,
    /// One value on the row of the app itself.
    Value,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Button {
    Stop,
    Copy,
    Folder,
}

impl Detail {
    /// Finished and failed work leaves the panel once its app was opened.
    fn is_over(&self) -> bool {
        matches!(self.kind, Kind::Done | Kind::Failed)
    }
}

pub type All = BTreeMap<String, Vec<Detail>>;

/// The details of all apps, the newest first.
#[derive(Default)]
pub struct Held(Mutex<All>);

impl Held {
    fn with<T>(&self, work: impl FnOnce(&mut All) -> T) -> T {
        work(&mut self.0.lock().unwrap_or_else(PoisonError::into_inner))
    }

    pub fn now(&self) -> All {
        self.with(|all| all.clone())
    }

    /// Takes the details of one app and tells whether anything changed.
    pub fn set(&self, app: &str, mut details: Vec<Detail>) -> bool {
        details.truncate(MOST);
        self.with(|all| {
            let changed = all.get(app) != Some(&details);
            all.insert(app.into(), details);
            changed
        })
    }

    pub fn opened(&self, app: &str) -> bool {
        self.with(|all| {
            let Some(details) = all.get_mut(app) else {
                return false;
            };
            let before = details.len();
            details.retain(|detail| !detail.is_over());
            details.len() != before
        })
    }

    pub fn clear(&self) {
        self.with(BTreeMap::clear);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn detail(id: usize, kind: Kind) -> Detail {
        Detail {
            id: id.to_string(),
            kind,
            name: format!("{id} files to PNG"),
            value: None,
            copy: None,
            percent: None,
            button: None,
        }
    }

    #[test]
    fn an_app_shows_three_details_and_finished_ones_leave_a56() {
        let held = Held::default();
        let five = (0..5).map(|id| detail(id, Kind::Done)).collect();
        assert!(held.set("converter", five));
        assert_eq!(held.now()["converter"].len(), MOST);
        assert_eq!(held.now()["converter"][0].id, "0");
        held.set("math", vec![detail(9, Kind::Value)]);
        let mixed = vec![
            detail(1, Kind::Progress),
            detail(2, Kind::Failed),
            detail(3, Kind::Done),
        ];
        assert!(held.set("converter", mixed.clone()));
        assert!(!held.set("converter", mixed));
        assert!(held.opened("converter"));
        assert!(!held.opened("converter"));
        assert!(!held.opened("math"));
        assert_eq!(held.now()["converter"], [detail(1, Kind::Progress)]);
        assert_eq!(held.now()["math"].len(), 1);
    }
}
