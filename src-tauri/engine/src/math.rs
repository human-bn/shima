use crate::graph::Drawing;
use crate::read::Name;
use crate::sheet::{Above, Answer, Effect, Outcome, Row, Word};
use crate::stop::Stop;
use std::collections::{BTreeSet, HashMap, VecDeque};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;
use std::time::Duration;

/// A row gives up after this time.
pub const LONGEST: Duration = Duration::from_secs(10);

/// One row of the sheet: its lasting number and its LaTeX.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub id: u64,
    pub text: String,
}

/// What the engine reports about a row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    pub id: u64,
    /// The change of the sheet to which this answer belongs.
    pub change: u64,
    pub outcome: Outcome,
}

/// Everything on which the answer of a row depends. If it stays the same, so does the answer.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Need {
    text: String,
    degrees: bool,
    /// The rows that give their letters to this one, each with the number of its calculation.
    from: Vec<(u64, u64)>,
}

struct Done {
    need: Need,
    run: u64,
    outcome: Outcome,
    effect: Effect,
    above: Above,
    /// What the graph draws. It is made only if the graph asks for it.
    drawing: Option<Arc<Drawing>>,
}

struct Running {
    need: Need,
    run: u64,
    stop: Arc<AtomicBool>,
}

struct Task {
    id: u64,
    run: u64,
    line: Line,
    above: Above,
    degrees: bool,
    stop: Arc<AtomicBool>,
}

#[derive(Default)]
struct State {
    lines: Vec<Line>,
    degrees: bool,
    change: u64,
    runs: u64,
    done: HashMap<u64, Done>,
    running: HashMap<u64, Running>,
    tasks: VecDeque<Task>,
    told: HashMap<u64, u64>,
    letters: HashMap<u64, (String, BTreeSet<Name>)>,
    /// The rows whose answer is still to come.
    open: Vec<u64>,
    ending: bool,
}

struct Shared {
    state: Mutex<State>,
    news: Condvar,
    report: Box<dyn Fn(Vec<Report>) + Send + Sync>,
    calculated: AtomicUsize,
}

/// The engine in its own threads. No call waits for a calculation.
pub struct Math {
    shared: Arc<Shared>,
    threads: Vec<JoinHandle<()>>,
}

fn lock(shared: &Shared) -> MutexGuard<'_, State> {
    shared.state.lock().unwrap_or_else(PoisonError::into_inner)
}

/// All letters of a row, also those that it defines. A letter too many only costs a calculation.
fn letters(text: &str) -> BTreeSet<Name> {
    let row = Row {
        id: 0,
        above: &Above::default(),
        degrees: false,
        stop: &Stop::after(LONGEST),
    };
    let mut found = BTreeSet::new();
    if let Ok(Some(statement)) = row.read(text) {
        for node in statement.sides.iter().flatten() {
            crate::lower::names(node, &mut found);
        }
        found.extend(statement.defines.map(|(name, _)| name));
    }
    found
}

impl State {
    /// Goes through the sheet from top to bottom and starts every row whose letters are known.
    fn plan(&mut self) -> Vec<Report> {
        let mut above = Above::default();
        // The row that gives a letter its meaning, and the number of its calculation.
        let mut owners: HashMap<Name, (u64, u64)> = HashMap::new();
        let mut waiting_rows: Vec<(BTreeSet<Name>, (u64, u64))> = Vec::new();
        // The letters whose meaning is not known yet, because their row still calculates.
        let mut open: BTreeSet<Name> = BTreeSet::new();
        let mut reports = Vec::new();
        self.open.clear();
        for place in 0..self.lines.len() {
            let line = self.lines[place].clone();
            if self
                .letters
                .get(&line.id)
                .is_none_or(|(text, _)| *text != line.text)
            {
                self.letters
                    .insert(line.id, (line.text.clone(), letters(&line.text)));
            }
            let used = self.letters[&line.id].1.clone();
            let close = |open: &mut BTreeSet<Name>| {
                // The row can also complete a system, and then it gives a meaning to all letters of it.
                let joined = waiting_rows
                    .iter()
                    .filter(|(names, _)| !names.is_disjoint(&used));
                open.extend(
                    joined
                        .flat_map(|(names, _)| names.iter().cloned())
                        .chain(used.iter().cloned()),
                );
            };
            if !used.is_disjoint(&open) {
                self.open.push(line.id);
                self.told.remove(&line.id);
                self.stop(line.id);
                close(&mut open);
                continue;
            }
            let mut from: Vec<(u64, u64)> = used
                .iter()
                .filter_map(|name| owners.get(name).copied())
                .collect();
            from.extend(
                waiting_rows
                    .iter()
                    .filter(|(names, _)| !names.is_disjoint(&used))
                    .map(|(_, owner)| *owner),
            );
            from.dedup();
            let need = Need {
                text: line.text.clone(),
                degrees: self.degrees,
                from,
            };
            if let Some(done) = self.done.get(&line.id).filter(|done| done.need == need) {
                let owner = (line.id, done.run);
                for (name, _) in &done.effect.defines {
                    owners.insert(name.clone(), owner);
                }
                if let Some(waits) = &done.effect.waits {
                    waiting_rows.push((waits.names.clone(), owner));
                }
                above.apply(&done.effect);
                if self.told.get(&line.id) != Some(&done.run) {
                    self.told.insert(line.id, done.run);
                    reports.push(Report {
                        id: line.id,
                        change: self.change,
                        outcome: done.outcome.clone(),
                    });
                }
                continue;
            }
            self.open.push(line.id);
            self.told.remove(&line.id);
            if self
                .running
                .get(&line.id)
                .is_none_or(|running| running.need != need)
            {
                self.stop(line.id);
                self.runs += 1;
                let stop = Arc::new(AtomicBool::new(false));
                let run = self.runs;
                self.running.insert(
                    line.id,
                    Running {
                        need,
                        run,
                        stop: stop.clone(),
                    },
                );
                let task = Task {
                    id: line.id,
                    run,
                    line: line.clone(),
                    above: above.clone(),
                    degrees: self.degrees,
                    stop,
                };
                self.tasks.push_back(task);
            }
            close(&mut open);
        }
        reports
    }

    fn stop(&mut self, id: u64) {
        if let Some(running) = self.running.remove(&id) {
            running.stop.store(true, Ordering::Relaxed);
            self.tasks.retain(|task| task.run != running.run);
        }
    }
}

fn work(shared: &Shared) {
    loop {
        let task = {
            let mut state = lock(shared);
            loop {
                if state.ending {
                    return;
                }
                if let Some(task) = state.tasks.pop_front() {
                    break task;
                }
                state = shared
                    .news
                    .wait(state)
                    .unwrap_or_else(PoisonError::into_inner);
            }
        };
        shared.calculated.fetch_add(1, Ordering::Relaxed);
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| calculate(&task)));
        let (outcome, effect) = match result {
            Ok(Some(both)) => both,
            Ok(None) => continue,
            // A fault in the engine must never end the program, and it must never look like an answer.
            Err(_) => (Outcome::of_word(Word::TooLong), Effect::default()),
        };
        let reports = {
            let mut state = lock(shared);
            if state
                .running
                .get(&task.id)
                .is_none_or(|running| running.run != task.run)
            {
                continue;
            }
            if let Some(running) = state.running.remove(&task.id) {
                state.done.insert(
                    task.id,
                    Done {
                        need: running.need,
                        run: task.run,
                        outcome,
                        effect,
                        above: task.above,
                        drawing: None,
                    },
                );
            }
            state.plan()
        };
        shared.news.notify_all();
        if !reports.is_empty() {
            (shared.report)(reports);
        }
    }
}

fn calculate(task: &Task) -> Option<(Outcome, Effect)> {
    let stop = Stop::with(task.stop.clone(), LONGEST);
    let row = Row {
        id: task.id,
        above: &task.above,
        degrees: task.degrees,
        stop: &stop,
    };
    match row.read(&task.line.text) {
        Ok(Some(statement)) => row.outcome(&statement).ok(),
        Ok(None) => Some((Outcome::of_answer(Answer::Nothing), Effect::default())),
        Err(word) => Some((Outcome::of_word(word), Effect::default())),
    }
}

impl Math {
    pub fn new(report: impl Fn(Vec<Report>) + Send + Sync + 'static) -> Self {
        let shared = Arc::new(Shared {
            state: Mutex::default(),
            news: Condvar::new(),
            report: Box::new(report),
            calculated: AtomicUsize::new(0),
        });
        let count = std::thread::available_parallelism()
            .map_or(2, |count| count.get().saturating_sub(1).clamp(1, 4));
        let thread = |_| {
            let shared = shared.clone();
            let builder = std::thread::Builder::new()
                .name("math".into())
                .stack_size(16 << 20);
            builder.spawn(move || work(&shared)).ok()
        };
        let threads = (0..count).filter_map(thread).collect();
        Self { shared, threads }
    }

    /// Whoever listens now has heard nothing yet, so every answer is reported again.
    pub fn tell_again(&self) {
        lock(&self.shared).told.clear();
    }

    /// Takes the whole sheet and returns the rows whose answer is still to come. Only rows that a
    /// change reaches are calculated again.
    pub fn set(&self, lines: Vec<Line>, degrees: bool, change: u64) -> Vec<u64> {
        let (reports, open) = {
            let mut state = lock(&self.shared);
            let gone: Vec<u64> = state
                .running
                .keys()
                .filter(|id| !lines.iter().any(|line| line.id == **id))
                .copied()
                .collect();
            gone.into_iter().for_each(|id| state.stop(id));
            state
                .done
                .retain(|id, _| lines.iter().any(|line| line.id == *id));
            state
                .told
                .retain(|id, _| lines.iter().any(|line| line.id == *id));
            state
                .letters
                .retain(|id, _| lines.iter().any(|line| line.id == *id));
            state.lines = lines;
            state.degrees = degrees;
            state.change = change;
            (state.plan(), state.open.clone())
        };
        self.shared.news.notify_all();
        if !reports.is_empty() {
            (self.shared.report)(reports);
        }
        open
    }

    /// The drawings of all rows that can be drawn, from top to bottom. A row that still calculates is
    /// missing.
    pub fn drawings(&self, stop: &Stop) -> Vec<(u64, Arc<Drawing>)> {
        let (rows, degrees) = {
            let state = lock(&self.shared);
            let rows: Vec<_> = state
                .lines
                .iter()
                .filter_map(|line| Some((line, state.done.get(&line.id)?)))
                .filter(|(line, done)| done.outcome.drawn && done.need.text == line.text)
                .map(|(line, done)| {
                    let made = done.drawing.clone();
                    (line.clone(), done.run, done.above.clone(), made)
                })
                .collect();
            (rows, state.degrees)
        };
        let mut found = Vec::new();
        for (line, run, above, made) in rows {
            if let Some(made) = made {
                found.push((line.id, made));
                continue;
            }
            let row = Row {
                id: line.id,
                above: &above,
                degrees,
                stop,
            };
            let made = match row.read(&line.text) {
                Ok(Some(statement)) => row.drawing(&statement).ok(),
                _ => None,
            };
            let Some(made) = made.map(Arc::new) else {
                continue;
            };
            if let Some(done) = lock(&self.shared).done.get_mut(&line.id)
                && done.run == run
            {
                done.drawing = Some(made.clone());
            }
            found.push((line.id, made));
        }
        found
    }

    /// How many rows have been calculated so far.
    pub fn calculated(&self) -> usize {
        self.shared.calculated.load(Ordering::Relaxed)
    }
}

impl Drop for Math {
    fn drop(&mut self) {
        {
            let mut state = lock(&self.shared);
            state.ending = true;
            state
                .running
                .values()
                .for_each(|running| running.stop.store(true, Ordering::Relaxed));
        }
        self.shared.news.notify_all();
        for thread in self.threads.drain(..) {
            let _ = thread.join();
        }
    }
}
