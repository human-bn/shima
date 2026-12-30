use std::{
    path::Path,
    sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError, mpsc},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use engine::{Answer, Line, Math, Outcome, Part, Report, Shown, Stretch, Word};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::store::Store;

/// The number of the form of the saved rows.
const FORM: u64 = 1;
const REST: Duration = Duration::from_millis(500);
const WEEK: Duration = Duration::from_secs(7 * 24 * 60 * 60);

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Row {
    pub id: u64,
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slider: Option<Slider>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub fraction: bool,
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
    rows: Vec<Row>,
}

#[derive(Default)]
struct Held {
    saved: Saved,
    /// When the rows changed without being saved yet.
    open: Option<Instant>,
    /// A shift of the clock, for tests only.
    shift: Duration,
    ending: bool,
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

    fn is_old(&self) -> bool {
        !self.saved.rows.is_empty()
            && Duration::from_millis(self.now().saturating_sub(self.saved.changed)) >= WEEK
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
    reports: Mutex<Option<mpsc::Receiver<Vec<Report>>>>,
}

impl Rows {
    pub fn new(folder: &Path) -> Self {
        let store = Store::new(folder, "math", FORM);
        let saved: Saved = store.load(|_, _| None).unwrap_or_default();
        let held = Held {
            saved,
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
        Self {
            inside,
            math,
            reports: Mutex::new(Some(reports)),
        }
    }

    /// Passes every report of the engine on. Only the first caller gets them.
    pub fn follow(&self, send: impl Fn(Value) + Send + 'static) {
        let reports = self
            .reports
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        if let Some(reports) = reports {
            let builder = thread::Builder::new().name("math reports".into());
            let _ = builder.spawn(move || {
                for list in reports {
                    send(list.iter().map(report).collect());
                }
            });
        }
    }

    /// The saved rows, or none if the last change is seven days old.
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
        held.saved = Saved::default();
        held.open = None;
        self.inside.store.clear();
        true
    }

    /// Takes the rows and returns those whose answer is still to come.
    pub fn set(&self, rows: Vec<Row>, change: u64) -> Vec<u64> {
        let lines = rows
            .iter()
            .map(|row| Line {
                id: row.id,
                text: row.text.clone(),
            })
            .collect();
        let open = self.math.set(lines, false, change);
        let mut held = lock(&self.inside);
        if held.saved.rows != rows {
            held.saved = Saved {
                changed: held.now(),
                rows,
            };
            held.open = Some(Instant::now());
            self.inside.news.notify_all();
        }
        open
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

    fn row(id: u64, text: &str) -> Row {
        Row {
            id,
            text: text.into(),
            slider: None,
            fraction: false,
        }
    }

    #[test]
    fn rows_are_saved_half_a_second_after_the_last_change_mr38() {
        let folder = folder("saved");
        let rows = Rows::new(&folder);
        let mut last = Instant::now();
        for n in 0..6 {
            thread::sleep(Duration::from_millis(100));
            assert!(
                !folder.join("math.json").exists(),
                "saved while still typing"
            );
            last = Instant::now();
            rows.set(vec![row(1, &format!("{n}+1"))], n);
        }
        while !folder.join("math.json").exists() {
            assert!(last.elapsed() < Duration::from_secs(5));
            thread::sleep(Duration::from_millis(2));
        }
        let time = last.elapsed().as_millis();
        assert!((500..800).contains(&time), "{time} ms");
        assert_eq!(Rows::new(&folder).saved(), [row(1, "5+1")]);
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_change_just_before_the_end_is_saved() {
        let folder = folder("end");
        let rows = Rows::new(&folder);
        rows.set(vec![row(1, "x^{2}=9"), row(2, "2x")], 1);
        rows.finish();
        assert_eq!(Rows::new(&folder).saved().len(), 2);
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn rows_are_cleared_after_seven_days_mr39() {
        let folder = folder("week");
        let rows = Rows::new(&folder);
        rows.set(vec![row(1, "1+1")], 1);
        rows.finish();
        let look = |days: f64| {
            let rows = Rows::new(&folder);
            lock(&rows.inside).shift = Duration::from_secs_f64(days * 86_400.0);
            rows.saved().len()
        };
        assert_eq!((look(0.0), look(6.99)), (1, 1));
        assert!(folder.join("math.json").exists());
        assert_eq!(look(7.01), 0);
        assert!(!folder.join("math.json").exists());
        fs::remove_dir_all(folder).unwrap();
    }
}
