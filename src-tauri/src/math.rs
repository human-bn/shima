use std::{
    collections::{HashMap, HashSet},
    path::Path,
    sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError, mpsc},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use engine::{Answer, Line, Math, Outcome, Part, Report, Shown, Stretch, Word};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::{
    apps::{History, Unit},
    details::{Button, Detail, Kind},
    graph::{Graph, Point, Seen},
    settings::Settings,
    store::Store,
};

pub const APP: &str = "math";

/// The number of the form of the saved rows.
const FORM: u64 = 1;
const REST: Duration = Duration::from_millis(500);
const HOUR: Duration = Duration::from_secs(60 * 60);

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Row {
    pub id: u64,
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slider: Option<Slider>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub fraction: bool,
    /// Whether the graph leaves the curve of this row out.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub hidden: bool,
}

/// A row as the page tells it. Of a row that has not changed, it tells only the number.
#[derive(Clone, Debug, Deserialize)]
#[serde(untagged)]
pub enum Given {
    Same(u64),
    New(Row),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Slider {
    pub low: String,
    pub high: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct Saved {
    /// The time of the last change, in milliseconds since 1970.
    changed: u64,
    /// The start of the computer at the last change.
    #[serde(default)]
    boot: String,
    rows: Vec<Row>,
}

/// The last answer of a row, as the right-click panel shows and copies it.
struct Last {
    letter: String,
    text: String,
    copy: String,
}

struct Follower {
    news: Box<dyn Fn(Value) + Send>,
    last: Box<dyn Fn(Option<Detail>) + Send>,
}

#[derive(Default)]
struct Held {
    saved: Saved,
    /// When the rows changed without being saved yet.
    open: Option<Instant>,
    /// A shift of the clock, for tests only.
    shift: Duration,
    ending: bool,
    degrees: bool,
    history: Option<History>,
    /// The start of the computer that is running now.
    boot: String,
    answers: HashMap<u64, Last>,
    /// The row that was changed last.
    latest: Option<u64>,
    follower: Option<Follower>,
}

struct Inside {
    held: Mutex<Held>,
    news: Condvar,
    store: Store,
}

fn lock(inside: &Inside) -> MutexGuard<'_, Held> {
    inside.held.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Held {
    fn now(&self) -> u64 {
        let time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            + self.shift;
        u64::try_from(time.as_millis()).unwrap_or(u64::MAX)
    }

    /// Whether the time of the rows is over, as the user has chosen it.
    fn is_old(&self) -> bool {
        if self.saved.rows.is_empty() {
            return false;
        }
        match self.history {
            Some(History::Time { count, unit }) => {
                let hours = match unit {
                    Unit::Hours => 1,
                    Unit::Days => 24,
                    Unit::Weeks => 7 * 24,
                };
                let age = Duration::from_millis(self.now().saturating_sub(self.saved.changed));
                age >= HOUR * hours * count
            }
            Some(History::Off { .. }) => self.saved.boot != self.boot,
            _ => false,
        }
    }

    /// The answer of the row that was changed last, or the lowest answer if this row has none.
    fn detail(&self) -> Option<Detail> {
        let rows = &self.saved.rows;
        let latest = rows.iter().filter(|row| Some(row.id) == self.latest);
        let row = latest
            .chain(rows.iter().rev())
            .find(|row| self.answers.contains_key(&row.id))?;
        let last = &self.answers[&row.id];
        Some(Detail {
            id: row.id.to_string(),
            kind: Kind::Value,
            name: last.letter.clone(),
            value: Some(last.text.clone()),
            copy: Some(last.copy.clone()),
            percent: None,
            button: Some(Button::Copy),
        })
    }
}

/// Pasted text as LaTeX, one entry for each row.
pub fn read(text: &str) -> Vec<String> {
    engine::paste(text)
}

/// The rows of Math: the engine, and the file in which they are saved.
pub struct Rows {
    inside: Arc<Inside>,
    math: Math,
    graph: Graph,
}

impl Rows {
    pub fn new(folder: &Path, boot: String, settings: &Settings) -> Self {
        let folder = folder.join("apps").join(APP);
        let _ = std::fs::create_dir_all(&folder);
        let store = Store::new(&folder, "rows", FORM);
        let mut saved: Saved = store.load(|_, _| None).unwrap_or_default();
        // A changed file can hold a number twice. Every row needs its own.
        let numbers: HashSet<u64> = saved.rows.iter().map(|row| row.id).collect();
        if numbers.len() < saved.rows.len() {
            for (id, row) in (1..).zip(&mut saved.rows) {
                row.id = id;
            }
        }
        let held = Held {
            saved,
            boot,
            ..Held::default()
        };
        let inside = Arc::new(Inside {
            held: Mutex::new(held),
            news: Condvar::new(),
            store,
        });
        let (sender, reports) = mpsc::channel();
        let math = Math::new(move |reports| {
            let _ = sender.send(reports);
        });
        let own = inside.clone();
        let builder = thread::Builder::new().name("save rows".into());
        let _ = builder.spawn(move || keep_saving(&own));
        let own = inside.clone();
        let builder = thread::Builder::new().name("math reports".into());
        let _ = builder.spawn(move || {
            for list in reports {
                tell(&own, &list);
            }
        });
        let rows = Self {
            inside,
            math,
            graph: Graph::default(),
        };
        rows.follow_settings(settings);
        rows
    }

    pub fn follow_settings(&self, settings: &Settings) {
        let own = |key: &str| settings.own.get(APP).and_then(|own| own.get(key));
        let mut held = lock(&self.inside);
        held.degrees = own("angles").and_then(Value::as_str) == Some("degrees");
        held.history = own("history").and_then(|value| serde_json::from_value(value.clone()).ok());
    }

    /// Passes every report of the engine on, and the last answer. A later caller takes the place of
    /// the one before, because the page can start again.
    pub fn follow(
        &self,
        news: impl Fn(Value) + Send + 'static,
        last: impl Fn(Option<Detail>) + Send + 'static,
    ) {
        self.math.tell_again();
        lock(&self.inside).follower = Some(Follower {
            news: Box::new(news),
            last: Box::new(last),
        });
    }

    /// The saved rows, or none if their time is over.
    pub fn saved(&self) -> Vec<Row> {
        self.forget_old();
        lock(&self.inside).saved.rows.clone()
    }

    /// Clears the rows if their time is over, and tells whether it did.
    pub fn forget_old(&self) -> bool {
        let mut held = lock(&self.inside);
        if !held.is_old() {
            return false;
        }
        self.empty(&mut held);
        true
    }

    fn empty(&self, held: &mut Held) {
        held.saved = Saved::default();
        held.open = None;
        held.answers.clear();
        self.inside.store.clear();
        if let Some(follower) = &held.follower {
            (follower.last)(None);
        }
    }

    /// Deletes all rows and their files.
    pub fn clear(&self) {
        let mut held = lock(&self.inside);
        self.empty(&mut held);
    }

    /// Takes the rows and returns those whose answer is still to come.
    /// The whole sheet, or nothing if one of its rows was never told.
    pub fn complete(&self, given: Vec<Given>) -> Option<Vec<Row>> {
        let held = lock(&self.inside);
        let known: HashMap<u64, &Row> = held.saved.rows.iter().map(|row| (row.id, row)).collect();
        given
            .into_iter()
            .map(|one| match one {
                Given::New(row) => Some(row),
                Given::Same(id) => known.get(&id).copied().cloned(),
            })
            .collect()
    }

    pub fn set(&self, rows: Vec<Row>, change: u64) -> Vec<u64> {
        let lines = rows
            .iter()
            .map(|row| Line {
                id: row.id,
                text: row.text.clone(),
            })
            .collect();
        let degrees = lock(&self.inside).degrees;
        let open = self.math.set(lines, degrees, change);
        let mut held = lock(&self.inside);
        if held.saved.rows != rows {
            let old = &held.saved.rows;
            let changed = rows.iter().rev().find(|row| !old.contains(row));
            held.latest = changed.map(|row| row.id).or(held.latest);
            held.answers
                .retain(|id, _| rows.iter().any(|row| row.id == *id));
            held.saved = Saved {
                changed: held.now(),
                boot: held.boot.clone(),
                rows,
            };
            if let Some(follower) = &held.follower {
                (follower.last)(held.detail());
            }
            held.open = Some(Instant::now());
            self.inside.news.notify_all();
        }
        open
    }

    fn hidden(&self) -> Vec<u64> {
        let held = lock(&self.inside);
        let hidden = held.saved.rows.iter().filter(|row| row.hidden);
        hidden.map(|row| row.id).collect()
    }

    /// Everything that the graph draws in a view.
    pub fn lines(&self, seen: Seen) -> Vec<u8> {
        self.graph.lines(&self.math, &self.hidden(), seen)
    }

    /// The places of a row that can be copied.
    pub fn points(&self, id: u64, seen: Seen) -> Vec<Point> {
        self.graph.points(&self.math, &self.hidden(), id, seen)
    }

    /// The value of a row under the pointer.
    pub fn value(&self, id: u64, at: (f64, f64), seen: Seen) -> Option<Point> {
        self.graph.value(&self.math, id, at, seen)
    }

    /// Saves at once what is not saved yet. The program calls this before it ends.
    pub fn finish(&self) {
        let mut held = lock(&self.inside);
        held.ending = true;
        if held.open.take().is_some() {
            write(&self.inside.store, &held.saved);
        }
        self.inside.news.notify_all();
    }

    #[cfg(feature = "test-entrance")]
    pub fn shift_clock(&self, days: f64) {
        lock(&self.inside).shift = Duration::from_secs_f64(days * 86_400.0);
    }
}

/// Empty rows alone are not worth a file.
fn write(store: &Store, saved: &Saved) {
    if saved.rows.iter().all(|row| row.text.is_empty()) {
        store.clear();
    } else {
        // Without space on the disk, the rows stay in memory, and the next change tries again.
        let _ = store.save(saved);
    }
}

fn keep_saving(inside: &Inside) {
    let mut held = lock(inside);
    loop {
        if held.ending {
            return;
        }
        let Some(since) = held.open else {
            held = inside
                .news
                .wait(held)
                .unwrap_or_else(PoisonError::into_inner);
            continue;
        };
        let rest = REST.saturating_sub(since.elapsed());
        if rest.is_zero() {
            held.open = None;
            let saved = held.saved.clone();
            drop(held);
            write(&inside.store, &saved);
            held = lock(inside);
        } else {
            held = inside
                .news
                .wait_timeout(held, rest)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
    }
}

fn tell(inside: &Inside, list: &[Report]) {
    let mut held = lock(inside);
    for report in list {
        match last(&report.outcome.answer) {
            Some(last) => held.answers.insert(report.id, last),
            None => held.answers.remove(&report.id),
        };
    }
    if let Some(follower) = &held.follower {
        (follower.news)(list.iter().map(report).collect());
        (follower.last)(held.detail());
    }
}

/// Only an answer with values can be shown on one line and copied.
fn last(answer: &Answer) -> Option<Last> {
    let joined = |values: Vec<&Shown>, part: fn(&Shown) -> &str| {
        values.into_iter().map(part).collect::<Vec<_>>().join(", ")
    };
    let (values, letter) = match answer {
        Answer::Values(groups) => {
            let [group] = groups.as_slice() else {
                return None;
            };
            let values = group.values.iter().map(|part| match part {
                Part::Value(value) => Some(value),
                Part::Undefined => None,
            });
            let values = values.collect::<Option<Vec<_>>>()?;
            let letter = group.name.clone().filter(|_| values.len() == 1);
            (values, letter)
        }
        Answer::List(values) => (values.iter().collect(), None),
        _ => return None,
    };
    (!values.is_empty()).then(|| Last {
        letter: letter.unwrap_or_default(),
        text: joined(values.clone(), |value| &value.text),
        copy: joined(values, |value| &value.copy),
    })
}

fn shown(value: &Shown) -> Value {
    json!({ "text": value.text, "copy": value.copy, "fraction": value.fraction })
}

fn stretch(stretch: &Stretch) -> Value {
    let end = |end: &Option<(Shown, bool)>| {
        end.as_ref()
            .map(|(value, own)| json!({ "text": value.text, "own": own }))
    };
    json!({ "low": end(&stretch.low), "high": end(&stretch.high) })
}

fn word(word: Word) -> &'static str {
    match word {
        Word::Incomplete => "incomplete",
        Word::Undefined => "undefined",
        Word::TooLarge => "too-large",
        Word::TooLong => "too-long",
        Word::NoSolution => "no-solution",
        Word::EveryNumber => "every-number",
        Word::NeverTrue => "never-true",
        Word::Endless => "endless",
        Word::Graph => "graph",
    }
}

fn outcome(outcome: &Outcome) -> Value {
    let answer = match &outcome.answer {
        Answer::Nothing => Value::Null,
        Answer::Word(found) => json!({ "kind": "word", "word": word(*found) }),
        Answer::Values(groups) => {
            let part = |part: &Part| match part {
                Part::Value(value) => shown(value),
                Part::Undefined => Value::Null,
            };
            let groups = groups.iter().map(|group| {
                json!({ "name": group.name, "values": group.values.iter().map(part).collect::<Vec<_>>() })
            });
            json!({ "kind": "values", "groups": groups.collect::<Vec<_>>() })
        }
        Answer::List(values) => {
            json!({ "kind": "list", "values": values.iter().map(shown).collect::<Vec<_>>() })
        }
        Answer::Ranges { name, stretches } => {
            json!({ "kind": "ranges", "name": name, "stretches": stretches.iter().map(stretch).collect::<Vec<_>>() })
        }
    };
    json!({ "answer": answer, "offers": outcome.offers, "drawn": outcome.drawn, "slider": outcome.slider })
}

fn report(report: &Report) -> Value {
    json!({ "id": report.id, "change": report.change, "outcome": outcome(&report.outcome) })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{env, fs, path::PathBuf};

    fn folder(name: &str) -> PathBuf {
        let folder = env::temp_dir().join(format!("rows-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        folder
    }

    fn open(folder: &Path) -> Rows {
        with(
            folder,
            "one",
            json!({ "when": "time", "count": 7, "unit": "days" }),
        )
    }

    fn with(folder: &Path, boot: &str, history: Value) -> Rows {
        let mut settings = Settings::default();
        let own = settings.own.get_mut(APP).unwrap();
        own.insert("history".into(), history);
        Rows::new(folder, boot.into(), &settings)
    }

    fn row(id: u64, text: &str) -> Row {
        Row {
            id,
            text: text.into(),
            slider: None,
            fraction: false,
            hidden: false,
        }
    }

    #[test]
    fn a_row_that_has_not_changed_is_told_by_its_number_mr29() {
        let folder = folder("told");
        let rows = open(&folder);
        let given = |text: &str| serde_json::from_str::<Vec<Given>>(text).unwrap();
        assert_eq!(rows.complete(given("[1]")), None);
        let first = rows
            .complete(given(r#"[{"id":1,"text":"k=2"},{"id":2,"text":"3k"}]"#))
            .unwrap();
        assert_eq!(first, [row(1, "k=2"), row(2, "3k")]);
        rows.set(first, 1);
        let next = rows
            .complete(given(r#"[2,{"id":1,"text":"k=5"}]"#))
            .unwrap();
        assert_eq!(next, [row(2, "3k"), row(1, "k=5")]);
        rows.set(next, 2);
        assert_eq!(rows.complete(given("[1,3]")), None);
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn rows_are_saved_half_a_second_after_the_last_change_mr38() {
        let folder = folder("saved");
        let rows = open(&folder);
        let mut last = Instant::now();
        for n in 0..6 {
            thread::sleep(Duration::from_millis(100));
            assert!(
                !folder.join("apps/math/rows.json").exists(),
                "saved while still typing"
            );
            last = Instant::now();
            rows.set(vec![row(1, &format!("{n}+1"))], n);
        }
        while !folder.join("apps/math/rows.json").exists() {
            assert!(last.elapsed() < Duration::from_secs(5));
            thread::sleep(Duration::from_millis(2));
        }
        let time = last.elapsed().as_millis();
        assert!((500..800).contains(&time), "{time} ms");
        assert_eq!(open(&folder).saved(), [row(1, "5+1")]);
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_change_just_before_the_end_is_saved() {
        let folder = folder("end");
        let rows = open(&folder);
        rows.set(vec![row(1, "x^{2}=9"), row(2, "2x")], 1);
        rows.finish();
        assert_eq!(open(&folder).saved().len(), 2);
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn rows_are_cleared_after_seven_days_mr39() {
        let folder = folder("week");
        let rows = open(&folder);
        rows.set(vec![row(1, "1+1")], 1);
        rows.finish();
        let look = |days: f64| {
            let rows = open(&folder);
            lock(&rows.inside).shift = Duration::from_secs_f64(days * 86_400.0);
            rows.saved().len()
        };
        assert_eq!((look(0.0), look(6.99)), (1, 1));
        assert!(folder.join("apps/math/rows.json").exists());
        assert_eq!(look(7.01), 0);
        assert!(!folder.join("apps/math/rows.json").exists());
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn every_choice_of_the_history_is_followed_mr39_mr40() {
        let folder = folder("history");
        let look = |boot: &str, history: Value, hours: f64| {
            let rows = open(&folder);
            rows.set(vec![row(1, "1+1")], 1);
            rows.finish();
            let rows = with(&folder, boot, history);
            lock(&rows.inside).shift = Duration::from_secs_f64(hours * 3600.0);
            rows.saved().len()
        };
        let time = |count: u32, unit: &str| json!({ "when": "time", "count": count, "unit": unit });
        for (history, before, after) in [
            (time(1, "hours"), 0.99, 1.01),
            (time(12, "hours"), 11.9, 12.1),
            (time(2, "days"), 47.9, 48.1),
            (time(3, "weeks"), 503.9, 504.1),
        ] {
            assert_eq!(look("one", history.clone(), before), 1, "{history}");
            assert_eq!(look("one", history.clone(), after), 0, "{history}");
        }
        let off = json!({ "when": "off", "count": 7, "unit": "days" });
        assert_eq!(look("one", off.clone(), 9000.0), 1);
        assert_eq!(look("two", off, 0.0), 0);
        let never = json!({ "when": "never", "count": 7, "unit": "days" });
        assert_eq!(look("two", never, 9000.0), 1);
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn the_last_answer_belongs_to_the_row_that_was_changed_last_a56() {
        let folder = folder("last");
        let rows = open(&folder);
        let (sender, receiver) = mpsc::channel();
        rows.follow(
            |_| (),
            move |detail| {
                sender
                    .send(detail.map(|one| (one.id, one.name, one.value)))
                    .unwrap()
            },
        );
        let until = |id: &str, name: &str, value: &str| {
            let wanted = Some((id.into(), name.into(), Some(value.into())));
            let end = Instant::now() + Duration::from_secs(10);
            while receiver.recv_timeout(end - Instant::now()).unwrap() != wanted {}
        };
        rows.set(vec![row(1, "x^{3}=8"), row(2, "2+3")], 1);
        until("2", "", "5");
        rows.set(vec![row(1, "x^{3}=27"), row(2, "2+3")], 2);
        until("1", "x", "3");
        rows.set(vec![row(1, "x^{2}=9"), row(2, "2+3")], 3);
        until("1", "", "−3, 3");
        rows.set(vec![row(2, "2+3")], 4);
        until("2", "", "5");
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn angles_follow_the_setting_mr41() {
        let folder = folder("angles");
        let mut settings = Settings::default();
        let rows = Rows::new(&folder, "one".into(), &settings);
        let (sender, receiver) = mpsc::channel();
        rows.follow(|_| (), move |detail| sender.send(detail).unwrap());
        let answer = |change| {
            rows.set(vec![row(1, "\\sin\\left(30\\right)")], change);
            let end = Instant::now() + Duration::from_secs(10);
            loop {
                let detail = receiver.recv_timeout(end - Instant::now()).unwrap();
                if let Some(value) = detail.and_then(|detail| detail.value) {
                    return value;
                }
            }
        };
        assert_eq!(answer(1), "−0.988032");
        let own = settings.own.get_mut(APP).unwrap();
        own.insert("angles".into(), json!("degrees"));
        rows.follow_settings(&settings);
        while receiver.try_recv().is_ok() {}
        rows.math.set(Vec::new(), true, 2);
        assert_eq!(answer(3), "0.5");
        fs::remove_dir_all(folder).unwrap();
    }
}
