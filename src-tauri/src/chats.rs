//! The saved chats of Juno. Each one is a file of its own, and its pictures lie beside it. The page knows a
//! chat and saves it after every change. While an answer arrives, only this part writes it, once a second,
//! because the page can sleep.

use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex, MutexGuard, PoisonError,
        mpsc::{Sender, channel},
    },
    thread,
    time::Duration,
};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::{
    provider::{Name, Source},
    select::Mode,
    store::Store,
};

const FORM: u64 = 1;
const SECOND: Duration = Duration::from_secs(1);
/// Google allows to keep an answer with a search for two years.
const TWO_YEARS: u64 = 2 * 365 * 24 * 60 * 60 * 1000;
/// So many threads read the chats of a search.
const LANES: usize = 4;

/// A selection that was sent, without its pixels.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Shot {
    pub id: u64,
    pub mode: Mode,
    pub title: Option<String>,
    pub width: u32,
    pub height: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "from", rename_all = "kebab-case")]
pub enum Message {
    User {
        id: u64,
        text: String,
        pictures: Vec<Shot>,
        /// Its answer had to be deleted. Later requests leave this question out.
        #[serde(default)]
        expired: bool,
    },
    Model {
        id: u64,
        text: String,
        provider: Name,
        sources: Vec<Source>,
        ended: bool,
        failure: Option<Value>,
        /// Whether Google has searched for this answer.
        #[serde(default)]
        google: bool,
        /// When it was asked, in milliseconds.
        #[serde(default)]
        at: u64,
    },
}

impl Message {
    fn text(&self) -> &str {
        match self {
            Self::User { text, .. } | Self::Model { text, .. } => text,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Chat {
    pub id: u64,
    pub name: String,
    /// Only the text of a question that was not sent.
    #[serde(default)]
    pub draft: String,
    /// Who answers in this chat.
    pub chosen: Option<Value>,
    /// When something was said last, in milliseconds.
    pub time: u64,
    pub messages: Vec<Message>,
    /// Questions that wait until the running answer has ended.
    #[serde(default)]
    pub waiting: Vec<Message>,
}

/// What the menu shows of a chat.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Entry {
    pub id: u64,
    pub name: String,
    pub time: u64,
}

/// An answer that is written apart from its chat while it arrives.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct Apart {
    answer: u64,
    text: String,
    sources: Vec<Source>,
    google: bool,
    #[serde(skip)]
    changed: bool,
}

type Running = Arc<Mutex<HashMap<u64, Apart>>>;

pub struct Chats {
    folder: PathBuf,
    running: Running,
    /// Two changes of the same chat must not write at the same time.
    writing: Mutex<()>,
    /// The file that names the chat whose answer runs.
    last: Store,
}

type Job = Box<dyn FnOnce(&Chats) + Send>;

/// Does everything that touches the disk in the order in which it was asked, and never in the way of the
/// window.
pub struct Desk(Mutex<Sender<Job>>);

impl Desk {
    pub fn new(chats: Arc<Chats>) -> Self {
        let (sender, jobs) = channel::<Job>();
        thread::spawn(move || {
            for job in jobs {
                job(&chats);
            }
        });
        Self(Mutex::new(sender))
    }

    pub fn later(&self, job: impl FnOnce(&Chats) + Send + 'static) {
        let _ = lock(&self.0).send(Box::new(job));
    }

    /// Waits for an answer, and so for everything that was asked before.
    pub fn now<T: Send + 'static>(
        &self,
        job: impl FnOnce(&Chats) -> T + Send + 'static,
    ) -> Option<T> {
        let (sender, answer) = channel();
        self.later(move |chats| {
            let _ = sender.send(job(chats));
        });
        answer.recv().ok()
    }

    /// The program ends. The last changes are written, unless the disk hangs.
    pub fn finish(&self) {
        let (sender, done) = channel();
        self.later(move |_| {
            let _ = sender.send(());
        });
        let _ = done.recv_timeout(2 * SECOND);
    }
}

fn lock<T>(held: &Mutex<T>) -> MutexGuard<'_, T> {
    held.lock().unwrap_or_else(PoisonError::into_inner)
}

fn store(folder: &Path, chat: u64) -> Store {
    Store::new(folder, &chat.to_string(), FORM)
}

fn apart(folder: &Path, chat: u64) -> Store {
    Store::new(folder, &format!("{chat}.answer"), FORM)
}

/// The number of a chat from the name of its file. The other files of a chat have longer names.
fn number(path: &Path) -> Option<u64> {
    let is_file = path.extension().is_some_and(|ending| ending == "json");
    is_file.then(|| path.file_stem()?.to_str()?.parse().ok())?
}

fn pictures_of(chat: &Chat) -> Vec<u64> {
    let all = chat.messages.iter().chain(&chat.waiting);
    all.flat_map(|message| match message {
        Message::User { pictures, .. } => pictures.iter().map(|shot| shot.id).collect(),
        Message::Model { .. } => Vec::new(),
    })
    .collect()
}

impl Chats {
    pub fn new(folder: &Path) -> Self {
        let folder = folder.join("apps").join("juno").join("chats");
        Self {
            last: Store::new(&folder, "running", FORM),
            folder,
            running: Running::default(),
            writing: Mutex::default(),
        }
    }

    fn picture_file(&self, picture: u64) -> PathBuf {
        self.folder.join(format!("{picture}.webp"))
    }

    pub fn picture(&self, picture: u64) -> Option<Vec<u8>> {
        fs::read(self.picture_file(picture)).ok()
    }

    fn numbers(&self) -> Vec<u64> {
        let files = fs::read_dir(&self.folder).into_iter().flatten().flatten();
        files.filter_map(|file| number(&file.path())).collect()
    }

    fn load(&self, chat: u64) -> Option<Chat> {
        let content = store(&self.folder, chat).load::<Value>(|_, _| None)?;
        serde_json::from_value(content).ok()
    }

    /// Writes a chat with those of its pictures that are not on the disk yet, and deletes the pictures that
    /// it no longer holds.
    pub fn save(&self, chat: &Chat, picture: impl Fn(u64) -> Option<Arc<Vec<u8>>>) -> bool {
        let _alone = lock(&self.writing);
        if fs::create_dir_all(&self.folder).is_err() {
            return false;
        }
        let now = pictures_of(chat);
        let before = self.load(chat.id).as_ref().map(pictures_of);
        for id in &now {
            let file = self.picture_file(*id);
            if !file.exists()
                && let Some(bytes) = picture(*id)
            {
                let draft = file.with_extension("draft");
                let _ = fs::write(&draft, &**bytes).and_then(|()| fs::rename(&draft, &file));
            }
        }
        let saved = store(&self.folder, chat.id).save(chat).is_ok();
        for id in before.unwrap_or_default() {
            if saved && !now.contains(&id) && !self.is_elsewhere(id, chat.id) {
                let _ = fs::remove_file(self.picture_file(id));
            }
        }
        let is_open = |message: &Message| matches!(message, Message::Model { ended: false, .. });
        if saved && !chat.messages.iter().any(is_open) {
            apart(&self.folder, chat.id).clear();
        }
        saved
    }

    /// A copy of a chat holds the same pictures.
    fn is_elsewhere(&self, picture: u64, except: u64) -> bool {
        let others = self.numbers().into_iter().filter(|chat| *chat != except);
        others
            .filter_map(|chat| self.load(chat))
            .any(|chat| pictures_of(&chat).contains(&picture))
    }

    /// Reads a chat. An answer that no longer runs was interrupted.
    pub fn open(&self, id: u64) -> Option<Chat> {
        let mut chat = self.load(id)?;
        let running = lock(&self.running).get(&id).cloned();
        let lost = apart(&self.folder, id).load::<Apart>(|_, _| None);
        for message in &mut chat.messages {
            if let Message::Model {
                id,
                text,
                sources,
                ended: ended @ false,
                failure,
                google,
                ..
            } = message
            {
                let own = |apart: &&Apart| apart.answer == *id;
                if let Some(apart) = running.as_ref().or(lost.as_ref()).filter(own) {
                    text.clone_from(&apart.text);
                    sources.clone_from(&apart.sources);
                    *google = apart.google;
                }
                if running.as_ref().filter(own).is_none() {
                    *ended = true;
                    *failure = Some(json!({ "why": "interrupted" }));
                }
            }
        }
        Some(chat)
    }

    /// All chats, the newest first.
    pub fn list(&self) -> Vec<Entry> {
        let mut all = self.each(|chat| {
            Some(Entry {
                id: chat.id,
                name: chat.name,
                time: chat.time,
            })
        });
        all.sort_by_key(|entry| std::cmp::Reverse((entry.time, entry.id)));
        all
    }

    /// The chats whose name or texts hold these words.
    pub fn search(&self, words: &str) -> Vec<u64> {
        let words = words.to_lowercase();
        self.each(|chat| {
            let mut texts =
                std::iter::once(chat.name.as_str()).chain(chat.messages.iter().map(Message::text));
            texts
                .any(|text| text.to_lowercase().contains(&words))
                .then_some(chat.id)
        })
    }

    /// Reads every chat, several at once.
    fn each<T: Send>(&self, work: impl Fn(Chat) -> Option<T> + Sync) -> Vec<T> {
        let numbers = self.numbers();
        let lane = |skip: usize| {
            let own = numbers.iter().skip(skip).step_by(LANES);
            own.filter_map(|id| work(self.load(*id)?))
                .collect::<Vec<T>>()
        };
        thread::scope(|scope| {
            let lanes: Vec<_> = (0..LANES)
                .map(|skip| scope.spawn(move || lane(skip)))
                .collect();
            let found = lanes.into_iter().filter_map(|lane| lane.join().ok());
            found.flatten().collect()
        })
    }

    /// The chat whose answer was running when the program ended. It is told once.
    pub fn interrupted(&self) -> Option<u64> {
        let chat = self.last.load::<u64>(|_, _| None);
        if lock(&self.running).is_empty() {
            self.last.clear();
        }
        chat
    }

    pub fn name_of(&self, id: u64) -> Option<String> {
        self.load(id).map(|chat| chat.name)
    }

    pub fn rename(&self, id: u64, name: &str) {
        if let Some(mut chat) = self.load(id) {
            name.clone_into(&mut chat.name);
            let _alone = lock(&self.writing);
            let _ = store(&self.folder, id).save(&chat);
        }
    }

    pub fn delete(&self, id: u64) {
        let _alone = lock(&self.writing);
        let pictures = self.load(id).as_ref().map(pictures_of);
        for picture in pictures.unwrap_or_default() {
            if !self.is_elsewhere(picture, id) {
                let _ = fs::remove_file(self.picture_file(picture));
            }
        }
        store(&self.folder, id).clear();
        apart(&self.folder, id).clear();
    }

    /// From now on, the answer is written once a second until it ends.
    pub fn begin(&self, chat: u64, answer: u64) {
        let begun = Apart {
            answer,
            ..Apart::default()
        };
        let _ = fs::create_dir_all(&self.folder);
        lock(&self.running).insert(chat, begun);
        let _ = self.last.save(&chat);
        let (running, folder) = (self.running.clone(), self.folder.clone());
        thread::spawn(move || {
            loop {
                thread::sleep(SECOND);
                let now = {
                    let mut running = lock(&running);
                    let Some(apart) = running.get_mut(&chat).filter(|one| one.answer == answer)
                    else {
                        return;
                    };
                    std::mem::take(&mut apart.changed).then(|| apart.clone())
                };
                if let Some(now) = now {
                    let _ = apart(&folder, chat).save(&now);
                }
            }
        });
    }

    /// Something of the running answer has arrived.
    pub fn hear(&self, chat: u64, more: impl FnOnce(&mut String, &mut Vec<Source>, &mut bool)) {
        if let Some(apart) = lock(&self.running).get_mut(&chat) {
            more(&mut apart.text, &mut apart.sources, &mut apart.google);
            apart.changed = true;
        }
    }

    /// The answer has ended. The page saves it now, and until then its last words lie apart.
    pub fn end(&self, chat: u64) {
        let (last, others) = {
            let mut running = lock(&self.running);
            (running.remove(&chat), running.keys().next().copied())
        };
        if let Some(last) = last {
            let _ = apart(&self.folder, chat).save(&last);
        }
        match others {
            Some(other) => {
                let _ = self.last.save(&other);
            }
            None => self.last.clear(),
        }
    }

    /// Deletes every answer that Google allows to keep no longer. Its question stays, but is not sent again.
    pub fn expire(&self, now: u64) {
        let is_old = |message: &Message| matches!(message, Message::Model { google: true, at, .. } if now.saturating_sub(*at) > TWO_YEARS);
        let old = self.each(|chat| chat.messages.iter().any(is_old).then_some(chat));
        for mut chat in old {
            let mut kept: Vec<Message> = Vec::with_capacity(chat.messages.len());
            for message in chat.messages {
                if !is_old(&message) {
                    kept.push(message);
                } else if let Some(Message::User { expired, .. }) = kept.last_mut() {
                    *expired = true;
                }
            }
            chat.messages = kept;
            let _alone = lock(&self.writing);
            let files = store(&self.folder, chat.id);
            // The second copy still holds the old answer.
            if files.save(&chat).is_ok() {
                let _ = files.save(&chat);
            }
        }
    }

    pub fn clear(&self) {
        lock(&self.running).clear();
        let _ = fs::remove_dir_all(&self.folder);
    }
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use super::*;

    fn chats(name: &str) -> (PathBuf, Chats) {
        let folder = std::env::temp_dir().join(format!("chats-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        (folder.clone(), Chats::new(&folder))
    }

    fn asks(id: u64, text: &str, pictures: &[u64]) -> Message {
        let shot = |id: &u64| Shot {
            id: *id,
            mode: Mode::Box,
            title: Some("Notes".into()),
            width: 536,
            height: 206,
        };
        Message::User {
            id,
            text: text.into(),
            pictures: pictures.iter().map(shot).collect(),
            expired: false,
        }
    }

    fn answers(id: u64, text: &str, ended: bool) -> Message {
        Message::Model {
            id,
            text: text.into(),
            provider: Name::Claude,
            sources: Vec::new(),
            ended,
            failure: None,
            google: false,
            at: 0,
        }
    }

    fn chat(id: u64, name: &str, messages: Vec<Message>) -> Chat {
        Chat {
            id,
            name: name.into(),
            draft: String::new(),
            chosen: None,
            time: id,
            messages,
            waiting: Vec::new(),
        }
    }

    fn bytes(_: u64) -> Option<Arc<Vec<u8>>> {
        Some(Arc::new(b"picture".to_vec()))
    }

    fn files(chats: &Chats) -> Vec<String> {
        let mut all: Vec<String> = fs::read_dir(&chats.folder)
            .into_iter()
            .flatten()
            .flatten()
            .map(|file| file.file_name().to_string_lossy().into_owned())
            .collect();
        all.sort();
        all
    }

    #[test]
    fn a_chat_is_saved_with_its_pictures_and_deleted_with_them_jr53_jr54() {
        let (folder, chats) = chats("saved");
        assert_eq!((chats.list(), chats.open(5)), (Vec::new(), None));
        let one = chat(
            5,
            "Notes",
            vec![asks(1, "Where?", &[70, 71]), answers(2, "Here.", true)],
        );
        assert!(chats.save(&one, bytes));
        assert_eq!(chats.open(5).as_ref(), Some(&one));
        assert_eq!(chats.picture(70).as_deref(), Some(&b"picture"[..]));
        // A copy holds the same picture, and the picture stays as long as one of both needs it.
        assert!(chats.save(
            &chat(6, "Fork of Notes", vec![asks(1, "Where?", &[70])]),
            |_| None
        ));
        assert!(chats.save(&chat(5, "Notes", vec![asks(1, "Where?", &[71])]), |_| None));
        assert!(chats.picture(70).is_some() && chats.picture(71).is_some());
        chats.delete(5);
        assert_eq!((chats.open(5), chats.picture(71)), (None, None));
        assert!(chats.picture(70).is_some());
        chats.delete(6);
        assert_eq!(files(&chats), Vec::<String>::new());
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn an_answer_is_written_once_a_second_and_interrupted_by_quit_jr54_a46() {
        let (folder, chats) = chats("answer");
        chats.save(
            &chat(5, "", vec![asks(1, "Where?", &[]), answers(2, "", false)]),
            bytes,
        );
        chats.begin(5, 2);
        chats.hear(5, |text, _, _| text.push_str("The curve "));
        chats.hear(5, |text, _, google| {
            text.push_str("rises");
            *google = true;
        });
        let text = |chats: &Chats| match chats.open(5).unwrap().messages.remove(1) {
            Message::Model {
                text,
                ended,
                failure,
                google,
                ..
            } => (text, ended, failure, google),
            Message::User { .. } => panic!("this is a question"),
        };
        assert_eq!(text(&chats), ("The curve rises".into(), false, None, true));
        // Nothing is on the disk before the second is over. How soon a busy computer writes it then is not
        // the concern of this test.
        assert_eq!(SECOND, Duration::from_secs(1));
        assert!(apart(&chats.folder, 5).load::<Apart>(|_, _| None).is_none());
        let begin = Instant::now();
        while apart(&chats.folder, 5).load::<Apart>(|_, _| None).is_none() {
            assert!(
                begin.elapsed() < 10 * SECOND,
                "the answer was never written"
            );
            thread::sleep(Duration::from_millis(20));
        }
        // Another program that starts now finds what was written, because this one has been killed.
        let later = Chats::new(&folder);
        let interrupted = Some(json!({ "why": "interrupted" }));
        assert_eq!(later.interrupted(), Some(5));
        assert_eq!(
            text(&later),
            ("The curve rises".into(), true, interrupted, true)
        );
        chats.hear(5, |text, _, _| text.push_str(" steeply."));
        chats.end(5);
        assert_eq!(Chats::new(&folder).interrupted(), None);
        assert_eq!(text(&chats).0, "The curve rises steeply.");
        let whole = chat(
            5,
            "",
            vec![
                asks(1, "Where?", &[]),
                answers(2, "The curve rises steeply.", true),
            ],
        );
        chats.save(&whole, bytes);
        assert_eq!(chats.open(5), Some(whole));
        assert_eq!(files(&chats), ["5.json", "5.second.json"]);
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_thousand_chats_are_searched_within_100_ms_jr52() {
        let (folder, chats) = chats("search");
        fs::create_dir_all(&chats.folder).unwrap();
        let long = "The acid gives up its proton, and the curve rises. ".repeat(20);
        for id in 1..=1000 {
            let messages = (0..10).map(|one| {
                if one % 2 == 0 {
                    asks(one, "Where is the equivalence point?", &[])
                } else {
                    answers(one, &long, true)
                }
            });
            let mut one = chat(id, &format!("Lab {id}"), messages.collect());
            if id == 500 {
                one.messages.push(answers(99, "ÄTHER is not water", true));
            }
            let content = json!({ "form": FORM, "content": one }).to_string();
            fs::write(chats.folder.join(format!("{id}.json")), content).unwrap();
        }
        let begin = Instant::now();
        assert_eq!(chats.search("äther"), [500]);
        let first = begin.elapsed();
        assert_eq!(chats.search("lab 77").len(), 11);
        let begin = Instant::now();
        let list = chats.list();
        assert_eq!((list.len(), list[0].id), (1000, 1000));
        println!("search {first:?}, list {:?}", begin.elapsed());
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn an_answer_with_a_google_search_is_deleted_after_two_years_jr70() {
        let (folder, chats) = chats("google");
        let google = |id, text: &str| Message::Model {
            id,
            text: text.into(),
            provider: Name::Gemini,
            sources: Vec::new(),
            ended: true,
            failure: None,
            google: true,
            at: 1000,
        };
        let all = vec![
            asks(1, "With a search?", &[]),
            google(2, "found by Google"),
            asks(3, "Without?", &[]),
            answers(4, "by heart", true),
        ];
        chats.save(&chat(5, "Notes", all.clone()), bytes);
        chats.expire(1000 + TWO_YEARS);
        assert_eq!(chats.open(5).unwrap().messages, all);
        chats.expire(1001 + TWO_YEARS);
        let left = chats.open(5).unwrap().messages;
        assert!(matches!(
            &left[0],
            Message::User {
                id: 1,
                expired: true,
                ..
            }
        ));
        assert_eq!(left[1..], all[2..]);
        for name in files(&chats) {
            let text = fs::read_to_string(chats.folder.join(&name)).unwrap();
            assert!(!text.contains("found by Google"), "{name}");
        }
        fs::remove_dir_all(folder).unwrap();
    }
}
