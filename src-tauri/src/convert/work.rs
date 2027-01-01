//! The work on the files. Every file is converted by a program of its own, and this part only watches it,
//! holds it, and brings its result to the folder of the user.

use std::{
    collections::VecDeque,
    fs::{self, File, OpenOptions},
    io::{self, BufRead, BufReader, Read, Write},
    path::{Path, PathBuf},
    sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError},
    thread,
    time::{Duration, Instant},
};

use converter::{
    containers::is_stream_whole,
    kinds::Kind,
    message::{self, Failed, Message},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::{
    Part, Parts, estimate,
    list::{self, Held, Item, MOST},
    names::{fitting, move_in},
    streams::{self, Facts, Way},
};
#[cfg(target_os = "macos")]
use crate::mac::closed::{self, Group};
use crate::store::Store;
#[cfg(windows)]
use crate::win::closed::{self, Group};

const FORM: u64 = 1;
/// A file that makes no progress for so long is given up.
const PATIENCE: Duration = Duration::from_secs(120);
/// One more file at the same time needs about so much memory.
const MEMORY: u64 = 2 << 30;
const TOLD: usize = 64 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Now {
    Waiting,
    Running,
    Done,
    Damaged,
    Unsupported,
    Unsaved,
    Password,
    Slow,
}

impl Now {
    fn is_over(self) -> bool {
        !matches!(self, Self::Waiting | Self::Running | Self::Unsaved)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Outcome {
    pub id: u64,
    /// The file that it was made from.
    pub of: u64,
    pub name: String,
    pub now: Now,
    /// How much of it is done, from 0 to 1.
    pub share: f64,
    pub size: u64,
    pub path: Option<PathBuf>,
    /// All results of one Start have the same number.
    pub batch: u64,
    kind: String,
    /// The size of its source, which tells how much work it is.
    weight: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Problem {
    Full,
    Gone,
}

struct Run {
    to: Kind,
    batch: u64,
    queue: VecDeque<u64>,
    stopped: bool,
    running: Vec<(u64, Group)>,
    /// How many files a worker has taken. Between two programs for the same file, none of them runs.
    taken: usize,
    /// After a new start of the program, nobody works until the user presses Resume.
    has_workers: bool,
}

#[derive(Default)]
struct State {
    items: Vec<Item>,
    results: Vec<Outcome>,
    run: Option<Run>,
    problem: Option<Problem>,
    held: Option<Held>,
    /// The folder that the user has chosen, and the usual one.
    chosen: Option<PathBuf>,
    usual: PathBuf,
    /// When the user has last done something here, in seconds since 1970.
    used: u64,
    /// The start of the computer in which that was, and the start now.
    used_boot: String,
    boot: String,
    /// The newest results that nobody has seen yet.
    unseen: Option<u64>,
    /// Tells one Start from another, so that an old worker never touches a new one.
    turn: u64,
    last: u64,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Saved {
    items: Vec<Item>,
    results: Vec<Outcome>,
    /// The kind and the number of the work that was not finished.
    run: Option<(String, u64)>,
    folder: Option<PathBuf>,
    used: u64,
    boot: String,
}

/// What everybody may know who does not look at the results.
#[derive(Clone, Debug, PartialEq)]
pub enum News {
    Nothing,
    Runs {
        done: usize,
        all: usize,
        to: Kind,
        share: f64,
    },
    Over {
        done: usize,
        to: Kind,
        failed: Vec<(u64, String, Now)>,
    },
}

impl State {
    fn touch(&mut self) {
        self.used = now();
        self.used_boot.clone_from(&self.boot);
    }

    fn folder(&self) -> &Path {
        self.chosen.as_deref().unwrap_or(&self.usual)
    }
}

fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |time| time.as_secs())
}

type Tell = Box<dyn Fn(Value) + Send + Sync>;

pub struct Work {
    state: Mutex<State>,
    /// Wakes the workers after Resume, and everybody who waits for the end.
    changed: Condvar,
    store: Store,
    parts: Parts,
    tell: Tell,
}

/// Why a file has no result.
enum Lost {
    Because(Now),
    Problem(Problem),
    /// The work was ended by the user.
    Ended,
}

impl From<Failed> for Lost {
    fn from(failed: Failed) -> Self {
        Self::Because(match failed {
            Failed::Damaged => Now::Damaged,
            Failed::Unsupported => Now::Unsupported,
            Failed::Password => Now::Password,
        })
    }
}

fn problem(error: &io::Error) -> Problem {
    match error.kind() {
        io::ErrorKind::StorageFull | io::ErrorKind::QuotaExceeded => Problem::Full,
        _ => Problem::Gone,
    }
}

impl Work {
    pub fn new(folder: &Path, parts: Parts, usual: PathBuf, boot: String, tell: Tell) -> Self {
        let store = Store::new(&folder.join("apps/converter"), "files", FORM);
        let saved: Saved = store.load(|_, _| None).unwrap_or_default();
        // A source that is gone leaves the list.
        let items: Vec<Item> = saved
            .items
            .into_iter()
            .filter(|item| item.path.is_file())
            .collect();
        let mut results = saved.results;
        let run = saved
            .run
            .and_then(|(to, batch)| Some((Kind::of(&to)?, batch)));
        results.retain(|one| {
            let is_open = run.is_some_and(|(_, batch)| one.batch == batch) && !one.now.is_over();
            one.now == Now::Done || is_open && items.iter().any(|item| item.id == one.of)
        });
        let mut queue = VecDeque::new();
        for one in results.iter_mut().filter(|one| one.now != Now::Done) {
            // The interrupted file starts from its beginning.
            (one.now, one.share) = (Now::Waiting, 0.0);
            queue.push_back(one.id);
        }
        let ids = items.iter().map(|item| item.id);
        let ids = ids.chain(results.iter().flat_map(|one| [one.id, one.batch]));
        let state = State {
            last: ids.max().unwrap_or(0),
            run: run.filter(|_| !queue.is_empty()).map(|(to, batch)| Run {
                to,
                batch,
                queue,
                stopped: true,
                running: Vec::new(),
                taken: 0,
                has_workers: false,
            }),
            items,
            results,
            chosen: saved.folder,
            usual,
            used: saved.used,
            used_boot: saved.boot,
            boot,
            ..State::default()
        };
        Self {
            state: Mutex::new(state),
            changed: Condvar::new(),
            store,
            parts,
            tell,
        }
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn save(&self, state: &State) {
        let saved = Saved {
            items: state.items.clone(),
            results: state.results.clone(),
            run: state
                .run
                .as_ref()
                .map(|run| (run.to.word().into(), run.batch)),
            folder: state.chosen.clone(),
            used: state.used,
            boot: state.used_boot.clone(),
        };
        let _ = fs::create_dir_all(self.store.folder());
        let _ = self.store.save(&saved);
    }

    /// Everything that the page shows. It never gets a path.
    pub fn facts(&self) -> Value {
        let state = self.lock();
        let items = state.items.iter().map(|item| {
            json!({
                "id": item.id, "name": item.name(), "size": item.size, "kind": item.kind,
                "pages": item.pages, "locked": item.locked, "made": item.made,
            })
        });
        let results = state.results.iter().map(|one| {
            json!({
                "id": one.id, "of": one.of, "name": one.name, "now": one.now, "share": one.share,
                "size": one.size, "batch": one.batch,
            })
        });
        let run = state.run.as_ref().map(|run| {
            json!({ "to": run.to.word(), "stopped": run.stopped, "share": share(&state.results, run.batch) })
        });
        let folder = state.folder();
        let folder = folder.file_name().unwrap_or(folder.as_os_str());
        json!({
            "items": items.collect::<Vec<_>>(), "results": results.collect::<Vec<_>>(), "run": run,
            "problem": state.problem, "held": state.held, "folder": folder.to_string_lossy(),
        })
    }

    /// The name of the folder of the results.
    pub fn folder(&self) -> String {
        let state = self.lock();
        let folder = state.folder();
        let name = folder.file_name().unwrap_or(folder.as_os_str());
        name.to_string_lossy().into_owned()
    }

    fn told(&self) {
        (self.tell)(json!({ "facts": self.facts() }));
    }

    pub fn set_folder(self: &Arc<Self>, folder: PathBuf) {
        let mut state = self.lock();
        state.chosen = Some(folder);
        self.save(&state);
        let was_gone = state.problem == Some(Problem::Gone);
        drop(state);
        self.told();
        // The user has only chosen another folder, so the work goes on by itself.
        if was_gone {
            self.resume();
        }
    }

    /// Files are held over the window, or they have left it.
    pub fn hold(&self, places: Option<&[PathBuf]>) {
        let count = self.lock().items.len();
        let held = places.map(|places| list::held(places, count));
        self.lock().held = held;
        self.told();
    }

    /// Adds files and folders. While something is converted, the work stops first.
    pub fn add(self: &Arc<Self>, places: &[PathBuf]) {
        let (mut again, mut new) = (Vec::new(), Vec::new());
        let looked: Vec<_> = closed::asking(|| {
            let found = list::files(places, MOST + 1).into_iter();
            found
                .filter_map(|path| list::look(&path).map(|(size, kind)| (path, size, kind)))
                .collect()
        });
        let mut state = self.lock();
        state.held = None;
        state.touch();
        let is_useful = looked.iter().any(|(_, _, kind)| kind.is_some());
        if is_useful && state.items.len() + looked.len() <= MOST {
            for (path, size, kind) in looked {
                if let Some(item) = state.items.iter().find(|item| item.path == path) {
                    again.push(item.id);
                    continue;
                }
                state.last += 1;
                let id = state.last;
                state.items.push(Item {
                    id,
                    path,
                    size,
                    kind: kind.map(|kind| kind.word().into()),
                    pages: 0,
                    locked: false,
                    password: None,
                    made: Vec::new(),
                });
                new.push(id);
            }
        }
        let is_running = state.run.is_some();
        self.save(&state);
        drop(state);
        if is_running && !new.is_empty() {
            self.stop();
        }
        (self.tell)(json!({ "again": again, "new": new, "facts": self.facts() }));
        let own = self.clone();
        thread::spawn(move || own.count_pages(&new));
    }

    /// Files that have joined the list during the work are converted too, if they can be.
    pub fn join(&self, ids: &[u64]) {
        let mut state = self.lock();
        let state = &mut *state;
        let Some(run) = &mut state.run else {
            return;
        };
        for id in ids {
            let Some(item) = state
                .items
                .iter()
                .find(|item| item.id == *id && item.is_ready())
            else {
                continue;
            };
            state.last += 1;
            run.queue.push_back(state.last);
            state
                .results
                .push(outcome(state.last, item, run.to, run.batch));
        }
        self.told_soon();
    }

    /// The caller still holds the state, so the page hears of it a moment later.
    fn told_soon(&self) {
        (self.tell)(json!({ "soon": true }));
    }

    /// A PDF tells its pages, or that it wants its password.
    fn count_pages(&self, ids: &[u64]) {
        for id in ids {
            let item = self
                .lock()
                .items
                .iter()
                .find(|item| item.id == *id)
                .cloned();
            let Some(item) = item.filter(|item| item.kind() == Some(Kind::Pdf)) else {
                continue;
            };
            let (pages, locked) = self.examine(&item.path, "");
            let mut state = self.lock();
            if let Some(item) = state.items.iter_mut().find(|item| item.id == *id) {
                (item.pages, item.locked) = (pages, locked);
            }
            self.save(&state);
            drop(state);
            self.told();
        }
    }

    fn examine(&self, path: &Path, password: &str) -> (u32, bool) {
        let count = || {
            let file = closed::asking(|| File::open(path)).ok()?;
            let words = [
                "pdf".into(),
                "-".into(),
                self.parts.word(Part::Ffmpeg),
                self.parts.word(Part::Pdfium),
            ];
            let (mut child, _) =
                closed::start(&self.parts, Part::Converter, &words, &file, None, password).ok()?;
            let told = message::read(&mut BufReader::new(child.stdout.take()?));
            let _ = child.kill();
            let _ = child.wait();
            told
        };
        match count() {
            Some(Message::Count(count)) => (count, false),
            Some(Message::Failed(Failed::Password)) => (0, true),
            _ => (0, false),
        }
    }

    /// True means that the password was right. It is never saved.
    pub fn unlock(&self, id: u64, password: &str) -> bool {
        let path = self
            .lock()
            .items
            .iter()
            .find(|item| item.id == id)
            .map(|item| item.path.clone());
        let Some(path) = path else {
            return false;
        };
        let (pages, locked) = self.examine(&path, password);
        if locked || pages == 0 {
            return false;
        }
        if let Some(item) = self.lock().items.iter_mut().find(|item| item.id == id) {
            (item.pages, item.locked, item.password) = (pages, false, Some(password.into()));
        }
        self.told();
        true
    }

    pub fn remove(&self, id: u64) {
        let mut state = self.lock();
        state.items.retain(|item| item.id != id);
        self.save(&state);
        drop(state);
        self.told();
    }

    /// Empties the list and the results. The files on the disk stay.
    pub fn clear(&self) {
        let mut state = self.lock();
        end(&mut state);
        state.items.clear();
        state.results.clear();
        state.problem = None;
        self.save(&state);
        drop(state);
        self.changed.notify_all();
        self.told();
    }

    /// How many results there will be, how much space they need, and how much is free.
    pub fn estimate(&self, to: Kind, ids: &[u64]) -> Value {
        let state = self.lock();
        let (mut count, mut bytes) = (0, 0);
        for item in state
            .items
            .iter()
            .filter(|item| ids.contains(&item.id) && item.is_ready())
        {
            let Some(from) = item.kind() else { continue };
            count += if from == Kind::Pdf && to != Kind::Txt {
                item.pages.max(1)
            } else {
                1
            };
            bytes += estimate::size(from, to, item.size, item.pages);
        }
        let free = closed::free(state.folder());
        let asks = if free.is_some_and(|free| free < bytes) {
            "space"
        } else if count > estimate::MANY || bytes > estimate::LARGE {
            "many"
        } else {
            "nothing"
        };
        json!({ "asks": asks, "count": count, "bytes": bytes, "free": free })
    }

    pub fn start(self: &Arc<Self>, to: Kind, ids: &[u64]) {
        let mut state = self.lock();
        end(&mut state);
        state.problem = None;
        state.last += 1;
        let batch = state.last;
        let mut queue = VecDeque::new();
        for item in state
            .items
            .clone()
            .iter()
            .filter(|item| ids.contains(&item.id))
        {
            state.last += 1;
            let id = state.last;
            let mut one = outcome(id, item, to, batch);
            if item.locked {
                one.now = Now::Password;
                one.name = item.name();
            } else {
                queue.push_back(id);
            }
            state.results.push(one);
        }
        state.turn += 1;
        let turn = state.turn;
        state.run = Some(Run {
            to,
            batch,
            queue,
            stopped: false,
            running: Vec::new(),
            taken: 0,
            has_workers: true,
        });
        state.touch();
        self.save(&state);
        drop(state);
        self.changed.notify_all();
        self.told();
        self.hire(turn);
    }

    fn hire(self: &Arc<Self>, turn: u64) {
        // Videos already use every core themselves, so there is never more than one of them.
        for place in 0..places() {
            let own = self.clone();
            thread::spawn(move || own.work(turn, place == 0));
        }
    }

    pub fn stop(&self) {
        let mut state = self.lock();
        if let Some(run) = &mut state.run {
            run.stopped = true;
            for (_, group) in &run.running {
                group.hold();
            }
        }
        drop(state);
        self.told();
    }

    pub fn resume(self: &Arc<Self>) {
        let mut state = self.lock();
        state.problem = None;
        let turn = state.turn;
        let mut is_new = false;
        if let Some(run) = &mut state.run {
            run.stopped = false;
            is_new = !std::mem::replace(&mut run.has_workers, true);
            for (_, group) in &run.running {
                group.go_on();
            }
        }
        drop(state);
        self.changed.notify_all();
        self.told();
        if is_new {
            self.hire(turn);
        }
    }

    /// Leaves nothing running behind the program. What was not finished is still there at its next start.
    pub fn finish(&self) {
        let mut state = self.lock();
        self.save(&state);
        end(&mut state);
        drop(state);
        self.changed.notify_all();
    }

    /// Forgets everything, also the chosen folder. This belongs to Delete all.
    pub fn forget(&self) {
        self.clear();
        let mut state = self.lock();
        state.chosen = None;
        drop(state);
        self.store.clear();
        self.told();
    }

    /// Clears the list if the time of the history is over. Nothing is cleared while something runs.
    pub fn clear_old(&self, is_over: impl FnOnce(Duration, bool) -> bool) {
        let state = self.lock();
        let is_due = !state.items.is_empty()
            && state.run.is_none()
            && is_over(
                Duration::from_secs(now().saturating_sub(state.used)),
                state.used_boot != state.boot,
            );
        drop(state);
        if is_due {
            self.clear();
        }
    }

    #[cfg(feature = "test-entrance")]
    pub fn shift_clock(&self, days: f64) {
        let mut state = self.lock();
        state.used = state.used.saturating_sub((days * 86_400.0) as u64);
    }

    /// The user looks at the results now.
    pub fn seen(&self) {
        self.lock().unseen = None;
    }

    /// What the right-click panel shows: the running work, the finished one, and files without a result.
    pub fn news(&self) -> News {
        let state = self.lock();
        if let Some(run) = state.run.as_ref().filter(|run| !run.stopped) {
            let own = || state.results.iter().filter(|one| one.batch == run.batch);
            return News::Runs {
                done: own().filter(|one| one.now.is_over()).count(),
                all: own().count(),
                to: run.to,
                share: share(&state.results, run.batch),
            };
        }
        let Some(batch) = state.unseen else {
            return News::Nothing;
        };
        let own = || state.results.iter().filter(|one| one.batch == batch);
        News::Over {
            done: own().filter(|one| one.now == Now::Done).count(),
            to: own()
                .find_map(|one| Kind::of(&one.kind))
                .unwrap_or(Kind::Png),
            failed: own()
                .filter(|one| one.now.is_over() && one.now != Now::Done)
                .map(|one| (one.id, one.name.clone(), one.now))
                .collect(),
        }
    }

    /// Where the results lie that the last Start has made.
    pub fn newest(&self) -> (PathBuf, Vec<PathBuf>) {
        let state = self.lock();
        let batch = state
            .results
            .iter()
            .filter(|one| one.now == Now::Done)
            .map(|one| one.batch)
            .max();
        let own = state.results.iter().filter(|one| Some(one.batch) == batch);
        let paths = own
            .filter_map(|one| one.path.clone())
            .filter(|path| path.exists());
        (state.folder().to_owned(), paths.collect())
    }

    /// Takes one file after another until none is left. Only the first worker takes videos.
    fn work(&self, turn: u64, takes_videos: bool) {
        loop {
            let mut state = self.lock();
            let job = loop {
                if state.turn != turn {
                    return;
                }
                let Some(run) = &state.run else { return };
                if run.queue.is_empty() && run.taken == 0 && !run.stopped {
                    break None;
                }
                let next = run
                    .queue
                    .iter()
                    .position(|id| takes_videos || !is_large(&state, *id, run.to));
                if let (Some(place), false) = (next, run.stopped) {
                    let Some(run) = &mut state.run else { return };
                    run.taken += 1;
                    break run.queue.remove(place);
                }
                if run.queue.is_empty() && !takes_videos {
                    return;
                }
                state = self
                    .changed
                    .wait_timeout(state, Duration::from_millis(200))
                    .unwrap_or_else(PoisonError::into_inner)
                    .0;
            };
            let Some(id) = job else {
                state.unseen = state.run.take().map(|run| run.batch);
                self.save(&state);
                drop(state);
                self.told();
                return;
            };
            let Some(one) = state.results.iter_mut().find(|one| one.id == id) else {
                drop(state);
                self.note(turn, id, Err(Lost::Ended));
                continue;
            };
            one.now = Now::Running;
            one.share = 0.0;
            let one = one.clone();
            let item = state.items.iter().find(|item| item.id == one.of).cloned();
            let folder = state.folder().to_owned();
            drop(state);
            self.told();
            let result = match item {
                Some(item) => self.convert(turn, &one, &item, &folder),
                None => Err(Lost::Because(Now::Damaged)),
            };
            self.note(turn, id, result);
        }
    }

    fn note(&self, turn: u64, id: u64, result: Result<(PathBuf, u64), Lost>) {
        let mut state = self.lock();
        if state.turn != turn {
            return;
        }
        let state = &mut *state;
        if let Some(run) = &mut state.run {
            run.running.retain(|(own, _)| *own != id);
            run.taken = run.taken.saturating_sub(1);
        }
        let Some(one) = state.results.iter_mut().find(|one| one.id == id) else {
            return;
        };
        match result {
            Ok((path, size)) => {
                one.name = path
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned();
                (one.now, one.share, one.size, one.path) = (Now::Done, 1.0, size, Some(path));
                if let Some(item) = state.items.iter_mut().find(|item| item.id == one.of)
                    && !item.made.contains(&one.kind)
                {
                    item.made.push(one.kind.clone());
                }
            }
            Err(Lost::Because(now)) => {
                (one.now, one.share) = (now, 1.0);
                if let Some(item) = state.items.iter().find(|item| item.id == one.of) {
                    one.name = item.name();
                }
            }
            Err(Lost::Problem(problem)) => {
                // Another file beside it may have met the same problem before. Only the first one tells it.
                let is_first = state.problem.is_none();
                one.now = if is_first { Now::Unsaved } else { Now::Waiting };
                one.share = 0.0;
                state.problem = Some(problem);
                if let Some(run) = &mut state.run {
                    let place = run.queue.iter().take_while(|other| **other < id).count();
                    run.queue.insert(place, id);
                    run.stopped = true;
                    for (_, group) in &run.running {
                        group.hold();
                    }
                }
            }
            Err(Lost::Ended) => {}
        }
        self.save(state);
        self.changed.notify_all();
        self.told_soon();
    }

    fn progress(&self, turn: u64, id: u64, share: f64) {
        let mut state = self.lock();
        if state.turn != turn {
            return;
        }
        if let Some(one) = state.results.iter_mut().find(|one| one.id == id) {
            one.share = share.clamp(0.0, 1.0);
        }
        drop(state);
        self.told_soon();
    }

    /// Notes the group of a program that has just started. If the user has ended the work in the meantime,
    /// it ends at once.
    fn is_welcome(&self, turn: u64, id: u64, group: Group) -> bool {
        let mut state = self.lock();
        let is_own = state.turn == turn;
        match &mut state.run {
            Some(run) if is_own => {
                run.running.push((id, group));
                if run.stopped {
                    group.hold();
                }
                true
            }
            _ => {
                group.end();
                false
            }
        }
    }

    fn convert(
        &self,
        turn: u64,
        one: &Outcome,
        item: &Item,
        folder: &Path,
    ) -> Result<(PathBuf, u64), Lost> {
        let (Some(from), Some(to)) = (item.kind(), Kind::of(&one.kind)) else {
            return Err(Lost::Because(Now::Unsupported));
        };
        if !folder.is_dir() {
            return Err(Lost::Problem(Problem::Gone));
        }
        // macOS can ask the user whether the program may use these folders.
        let input = closed::asking(|| File::open(&item.path));
        let input = input.map_err(|_| Lost::Because(Now::Damaged))?;
        let draft = closed::asking(|| Draft::new(folder));
        let draft = draft.map_err(|error| Lost::Problem(problem(&error)))?;
        let is_streamed =
            from.is_stream() || from == Kind::Gif && !matches!(to, Kind::Png | Kind::Jpg);
        let made = if is_streamed {
            self.stream(turn, one, &input, (from, to), &draft)?
        } else {
            self.draw(turn, one, item, &input, (from, to), &draft)?
        };
        let ending = if made.is_dir() { "" } else { to.word() };
        let size = size_of(&made);
        let place = closed::asking(|| move_in(&made, folder, &item.stem(), ending));
        let place = place.map_err(|error| Lost::Problem(problem(&error)))?;
        Ok((place, size))
    }

    /// A picture, a drawing or a PDF.
    fn draw(
        &self,
        turn: u64,
        one: &Outcome,
        item: &Item,
        input: &File,
        (from, to): (Kind, Kind),
        draft: &Draft,
    ) -> Result<PathBuf, Lost> {
        let words = [
            from.word().into(),
            to.word().into(),
            self.parts.word(Part::Ffmpeg),
            self.parts.word(Part::Pdfium),
        ];
        let password = item.password.as_deref().unwrap_or_default();
        let (mut child, group) =
            closed::start(&self.parts, Part::Converter, &words, input, None, password)
                .map_err(|_| Lost::Because(Now::Unsupported))?;
        if !self.is_welcome(turn, one.id, group) {
            let _ = child.wait();
            return Err(Lost::Ended);
        }
        let watch = self.watch(turn, group);
        let mut told = BufReader::new(child.stdout.take().ok_or(Lost::Ended)?);
        let (mut count, mut done, mut result) = (1, 0u32, None);
        let end = loop {
            match message::read(&mut told) {
                Some(Message::Count(all)) => count = all,
                Some(Message::Result(bytes)) => {
                    done += 1;
                    let name = if count > 1 || from == Kind::Pdf && to != Kind::Txt {
                        let digits = count.to_string().len();
                        fitting(&item.stem(), &format!(" {done:0digits$}.{}", to.word()))
                    } else {
                        "result".into()
                    };
                    let path = draft.0.join(name);
                    if let Err(error) = write(&path, &bytes) {
                        group.end();
                        let _ = child.wait();
                        return Err(Lost::Problem(problem(&error)));
                    }
                    result = Some(path);
                    watch.lives();
                    if count > 1 {
                        self.progress(turn, one.id, f64::from(done) / f64::from(count));
                    }
                }
                Some(Message::Failed(failed)) => break Err(Lost::from(failed)),
                None => break Ok(()),
            }
        };
        let _ = child.wait();
        watch.end(self, turn)?;
        end?;
        match result {
            // One page needs no folder.
            Some(path) if done == count && count == 1 => Ok(path),
            Some(_) if done == count => Ok(draft.0.clone()),
            _ => Err(Lost::Because(Now::Damaged)),
        }
    }

    /// Sound, a video or a moving picture.
    fn stream(
        &self,
        turn: u64,
        one: &Outcome,
        input: &File,
        (from, to): (Kind, Kind),
        draft: &Draft,
    ) -> Result<PathBuf, Lost> {
        let unsupported = || Lost::Because(Now::Unsupported);
        let mut reader = input;
        if !is_stream_whole(from, &mut reader) {
            return Err(Lost::Because(Now::Damaged));
        }
        let _ = io::Seek::seek(&mut reader, io::SeekFrom::Start(0));
        let first = |words: &[&str]| {
            words
                .iter()
                .map(|word| (*word).to_owned())
                .collect::<Vec<_>>()
        };
        let words = first(&["-hide_banner", "-nostdin", "-fd", "3", "-i", "fd:"]);
        let (child, group) = closed::start(&self.parts, Part::Ffmpeg, &words, input, None, "")
            .map_err(|_| unsupported())?;
        if !self.is_welcome(turn, one.id, group) {
            return Err(Lost::Ended);
        }
        let told = child.wait_with_output().map_err(|_| unsupported())?;
        self.leave(turn, one.id);
        let told = String::from_utf8_lossy(&told.stderr).into_owned();
        let facts = Facts::read(&told);
        if facts.streams.is_empty() {
            return Err(Lost::Because(Now::Damaged));
        }
        let threads = cores().saturating_sub(1).max(1);
        // A video can need another way than the first one, and a few need both.
        let mut way = Way::FIRST;
        loop {
            let mut words = words.clone();
            words.extend(streams::order(from, to, &facts, threads, way).ok_or_else(unsupported)?);
            let is_cleaned = words.iter().any(|word| word == streams::CLEAN);
            words.extend(first(&[
                "-progress",
                "pipe:1",
                "-stats_period",
                "0.1",
                "-loglevel",
                "warning",
                "-y",
                "-fd",
                "4",
                "fd:",
            ]));
            let path = draft.0.join("result");
            let (is_fine, errors) = self.run(turn, one, input, &words, &path, facts.seconds)?;
            if errors.contains("No space left") {
                return Err(Lost::Problem(Problem::Full));
            }
            if !way.fresh && is_cleaned && errors.contains("bitstream filter") {
                let _ = fs::remove_file(&path);
                way.fresh = true;
                continue;
            }
            if !way.by_bits && errors.contains("Error while opening encoder") {
                let _ = fs::remove_file(&path);
                way.by_bits = true;
                continue;
            }
            let is_cut = [
                "partial file",
                "ended prematurely",
                "Invalid data found",
                "moov atom not found",
            ]
            .iter()
            .any(|word| errors.contains(word));
            return match (is_fine, is_cut) {
                (true, false) if size_of(&path) > 0 => Ok(path),
                (_, true) => Err(Lost::Because(Now::Damaged)),
                _ => Err(unsupported()),
            };
        }
    }

    /// One run of FFmpeg: whether it ended well, and what it said.
    fn run(
        &self,
        turn: u64,
        one: &Outcome,
        input: &File,
        words: &[String],
        path: &Path,
        seconds: Option<f64>,
    ) -> Result<(bool, String), Lost> {
        let output = OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .open(path);
        let output = output.map_err(|error| Lost::Problem(problem(&error)))?;
        let mut input = input;
        let _ = io::Seek::seek(&mut input, io::SeekFrom::Start(0));
        let (mut child, group) =
            closed::start(&self.parts, Part::Ffmpeg, words, input, Some(&output), "")
                .map_err(|_| Lost::Because(Now::Unsupported))?;
        if !self.is_welcome(turn, one.id, group) {
            let _ = child.wait();
            return Err(Lost::Ended);
        }
        let watch = self.watch(turn, group);
        let mut errors = child.stderr.take();
        let errors = thread::spawn(move || {
            let mut all = Vec::new();
            if let Some(from) = &mut errors {
                let _ = from.take(TOLD as u64).read_to_end(&mut all);
                let _ = io::copy(from, &mut io::sink());
            }
            String::from_utf8_lossy(&all).into_owned()
        });
        let mut last = 0.0;
        for line in BufReader::new(child.stdout.take().ok_or(Lost::Ended)?)
            .lines()
            .map_while(Result::ok)
        {
            let time = line
                .strip_prefix("out_time_us=")
                .and_then(|time| time.parse::<f64>().ok());
            if let Some(time) = time.filter(|time| *time > last) {
                last = time;
                watch.lives();
                if let Some(all) = seconds.filter(|all| *all > 0.0) {
                    self.progress(turn, one.id, time / 1e6 / all);
                }
            }
        }
        let is_fine = child.wait().is_ok_and(|status| status.success());
        let errors = errors.join().unwrap_or_default();
        watch.end(self, turn)?;
        Ok((is_fine, errors))
    }

    fn leave(&self, turn: u64, id: u64) {
        let mut state = self.lock();
        let is_own = state.turn == turn;
        if let Some(run) = state.run.as_mut().filter(|_| is_own) {
            run.running.retain(|(own, _)| *own != id);
        }
    }

    /// Ends a program that has made no progress for too long. While the work is stopped, no time passes.
    fn watch(&self, turn: u64, group: Group) -> Watch {
        let shared = Arc::new((Mutex::new(Patience::default()), Condvar::new()));
        let own = shared.clone();
        thread::spawn(move || {
            let (lock, changed) = &*own;
            let mut now = lock.lock().unwrap_or_else(PoisonError::into_inner);
            let mut before = Instant::now();
            const STEP: Duration = Duration::from_millis(500);
            while !now.over {
                now = changed
                    .wait_timeout(now, STEP)
                    .unwrap_or_else(PoisonError::into_inner)
                    .0;
                // A computer that slept, or a program that was held, has not worked in the meantime.
                let passed = before.elapsed();
                before = Instant::now();
                if !now.held && passed < STEP * 4 {
                    now.waited += passed;
                }
                if now.waited > patience() && !now.over {
                    now.slow = true;
                    group.end();
                    break;
                }
            }
        });
        let _ = turn;
        Watch(shared)
    }
}

fn patience() -> Duration {
    #[cfg(feature = "test-entrance")]
    if let Some(time) = std::env::var("TEST_SLOW")
        .ok()
        .and_then(|time| time.parse().ok())
    {
        return Duration::from_millis(time);
    }
    PATIENCE
}

#[derive(Default)]
struct Patience {
    waited: Duration,
    held: bool,
    over: bool,
    slow: bool,
}

struct Watch(Arc<(Mutex<Patience>, Condvar)>);

impl Watch {
    fn with<T>(&self, work: impl FnOnce(&mut Patience) -> T) -> T {
        let result = work(&mut self.0.0.lock().unwrap_or_else(PoisonError::into_inner));
        self.0.1.notify_all();
        result
    }

    fn lives(&self) {
        self.with(|now| now.waited = Duration::ZERO);
    }

    /// The program has ended. This tells whether it was given up, or ended by the user.
    fn end(&self, work: &Work, turn: u64) -> Result<(), Lost> {
        let slow = self.with(|now| {
            now.over = true;
            now.slow
        });
        if work.lock().turn != turn {
            return Err(Lost::Ended);
        }
        if slow {
            Err(Lost::Because(Now::Slow))
        } else {
            Ok(())
        }
    }
}

impl Drop for Watch {
    fn drop(&mut self) {
        self.with(|now| now.over = true);
    }
}

fn is_large(state: &State, id: u64, to: Kind) -> bool {
    let one = state.results.iter().find(|one| one.id == id);
    let from = one
        .and_then(|one| state.items.iter().find(|item| item.id == one.of))
        .and_then(Item::kind);
    from.is_some_and(|from| from.is_video() || from == Kind::Gif || to.is_video())
}

fn outcome(id: u64, item: &Item, to: Kind, batch: u64) -> Outcome {
    let is_many = item.kind() == Some(Kind::Pdf) && to != Kind::Txt && item.pages > 1;
    let name = if is_many {
        item.stem()
    } else {
        fitting(&item.stem(), &format!(".{}", to.word()))
    };
    Outcome {
        id,
        of: item.id,
        name,
        now: Now::Waiting,
        share: 0.0,
        size: 0,
        path: None,
        batch,
        kind: to.word().into(),
        weight: item.size.max(1),
    }
}

/// How much of the whole work is done, counted in the bytes of the sources.
fn share(results: &[Outcome], batch: u64) -> f64 {
    let own = || results.iter().filter(|one| one.batch == batch);
    let all: f64 = own().map(|one| one.weight as f64).sum();
    let done: f64 = own()
        .map(|one| one.weight as f64 * if one.now.is_over() { 1.0 } else { one.share })
        .sum();
    if all > 0.0 { done / all } else { 1.0 }
}

/// Ends the running work. What is not finished leaves the list of results.
fn end(state: &mut State) {
    state.turn += 1;
    if let Some(run) = state.run.take() {
        for (_, group) in &run.running {
            group.end();
        }
    }
    state.results.retain(|one| one.now.is_over());
}

fn cores() -> usize {
    thread::available_parallelism().map_or(2, usize::from)
}

/// One core always stays free, and the memory sets the number too.
fn places() -> usize {
    let memory = (closed::memory() / MEMORY) as usize;
    (cores() - 1).min(memory).max(1)
}

fn write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut file = File::create_new(path)?;
    file.write_all(bytes)?;
    file.sync_data()
}

fn size_of(path: &Path) -> u64 {
    let Ok(facts) = path.metadata() else {
        return 0;
    };
    if !facts.is_dir() {
        return facts.len();
    }
    let inside = fs::read_dir(path).into_iter().flatten().flatten();
    inside
        .map(|entry| entry.metadata().map_or(0, |facts| facts.len()))
        .sum()
}

/// A folder on the same disk as the results, where nobody looks. It is gone afterwards, whatever happens.
struct Draft(PathBuf);

impl Draft {
    fn new(folder: &Path) -> io::Result<Self> {
        closed::draft_folder(folder).map(Self)
    }
}

impl Drop for Draft {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
        if let Some(around) = self.0.parent() {
            let _ = fs::remove_dir(around);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(now: Now, share: f64, weight: u64) -> Outcome {
        Outcome {
            id: 1,
            of: 1,
            name: String::new(),
            now,
            share,
            size: 0,
            path: None,
            batch: 1,
            kind: "png".into(),
            weight,
        }
    }

    #[test]
    fn the_share_counts_the_bytes_of_the_sources_cr17() {
        let all = [
            one(Now::Done, 1.0, 100),
            one(Now::Running, 0.5, 200),
            one(Now::Waiting, 0.0, 600),
            one(Now::Damaged, 1.0, 100),
        ];
        assert_eq!(share(&all, 1), 0.3);
        assert_eq!(share(&all, 2), 1.0);
    }

    #[test]
    fn one_core_always_stays_free_cr19() {
        assert!(places() >= 1 && places() < cores().max(2));
    }
}
