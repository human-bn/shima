//! Connects File Converter with the program: files that are dropped or chosen, the folder of the results,
//! and what the right-click panel shows. The page never learns where a file lies.

use std::{
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread::{sleep, spawn},
    time::Duration,
};

use converter::kinds::Kind;
use serde_json::{Value, json};
use tauri::{AppHandle, DragDropEvent, Manager};

use super::{Program, held, on_main, system, tell_soon};
use crate::{
    apps::History,
    convert::{
        Parts,
        work::{News, Now, Work},
    },
    details::{self, Button, Detail},
    gate,
    look::LOOK,
    settings,
    texts::TEXTS,
};

pub const APP: &str = "converter";
/// The names of the lines in the right-click panel.
const RUNS: &str = "runs";
const DONE: &str = "done";

pub fn begin(app: &AppHandle, folder: &Path, boot: String) {
    let handle = app.clone();
    let telling = Arc::new(AtomicBool::new(false));
    let tell = move |news: Value| {
        if news.get("soon").is_none() {
            send(&handle, news);
            return;
        }
        // Many small steps are told at once, a moment later.
        if telling.swap(true, Ordering::AcqRel) {
            return;
        }
        let (app, telling) = (handle.clone(), telling.clone());
        spawn(move || {
            sleep(Duration::from_millis(LOOK.times.follow.into()));
            telling.store(false, Ordering::Release);
            let facts = app.state::<Arc<Work>>().facts();
            send(&app, json!({ "facts": facts }));
        });
    };
    let work = Work::new(
        folder,
        Parts::new(parts()),
        usual(app, folder),
        boot,
        Box::new(tell),
    );
    app.manage(Arc::new(work));
}

fn parts() -> PathBuf {
    #[cfg(feature = "test-entrance")]
    if let Some(folder) = std::env::var_os("TEST_PARTS") {
        return folder.into();
    }
    let own = std::env::current_exe().unwrap_or_default();
    own.parent().unwrap_or(&own).to_owned()
}

/// Results go to Downloads until the user chooses another folder. A test never writes there.
#[cfg(not(feature = "test-entrance"))]
fn usual(app: &AppHandle, folder: &Path) -> PathBuf {
    app.path()
        .download_dir()
        .unwrap_or_else(|_| folder.to_owned())
}

#[cfg(feature = "test-entrance")]
fn usual(_: &AppHandle, folder: &Path) -> PathBuf {
    let own = folder.join("Downloads");
    let _ = std::fs::create_dir_all(&own);
    own
}

fn send(app: &AppHandle, news: Value) {
    if let Some(page) = &*held(&app.state::<Program>().files) {
        let _ = page.send(news);
    }
    show_details(app);
}

/// The right-click panel shows the running work also while the page sleeps.
fn show_details(app: &AppHandle) {
    let program = app.state::<Program>();
    let work = app.state::<Arc<Work>>();
    if program.is_open() && *held(&program.view) == APP {
        // The user sees the results themselves.
        work.seen();
    }
    let news = work.news();
    let words = &TEXTS.files;
    let line = |id: &str, kind, name: String| Detail {
        id: id.into(),
        kind,
        name,
        value: None,
        copy: None,
        percent: None,
        button: None,
    };
    let works = app.state::<gate::Works>();
    let handle = app.clone();
    works.end(APP, RUNS);
    works.end(APP, DONE);
    let all = match news {
        News::Nothing => Vec::new(),
        News::Runs {
            done,
            all,
            to,
            share,
        } => {
            works.start(
                APP,
                RUNS,
                Box::new(move || handle.state::<Arc<Work>>().stop()),
            );
            let name = words
                .runs
                .replace("{done}", &(done + 1).min(all).to_string());
            let name = name.replace("{all}", &all.to_string());
            vec![Detail {
                percent: Some((share * 100.0) as u8),
                button: Some(Button::Stop),
                ..line(RUNS, details::Kind::Progress, named(&name, to))
            }]
        }
        News::Over { done, to, failed } => {
            let mut lines: Vec<_> = failed
                .into_iter()
                .map(|(id, name, now)| Detail {
                    value: Some(reason(now).into()),
                    ..line(&id.to_string(), details::Kind::Failed, name)
                })
                .collect();
            if done > 0 {
                works.start(APP, DONE, Box::new(move || show(&handle)));
                let words = if done == 1 { &words.one } else { &words.done };
                let name = named(&words.replace("{count}", &done.to_string()), to);
                let own = Detail {
                    button: Some(Button::Folder),
                    ..line(DONE, details::Kind::Done, name)
                };
                lines.insert(0, own);
            }
            lines
        }
    };
    if app.state::<details::Held>().set(APP, all) {
        tell_soon(app);
    }
}

fn named(words: &str, to: Kind) -> String {
    words.replace("{type}", &to.word().to_uppercase())
}

fn reason(now: Now) -> &'static str {
    let words = &TEXTS.files;
    match now {
        Now::Unsupported => &words.unsupported,
        Now::Password => &words.password_needed,
        Now::Slow => &words.slow,
        Now::Unsaved => &words.unsaved,
        _ => &words.damaged,
    }
}

/// The user looks at the results now, so the panel has nothing new to tell.
pub fn seen(app: &AppHandle) {
    app.state::<Arc<Work>>().seen();
    show_details(app);
}

pub fn clear_old(app: &AppHandle) {
    let settings = app.state::<settings::Held>().now();
    let history = settings.own.get(APP).and_then(|own| own.get("history"));
    let history = history.and_then(|own| serde_json::from_value::<History>(own.clone()).ok());
    if let Some(history) = history {
        let work = app.state::<Arc<Work>>();
        work.clear_old(|age, was_off| history.is_over(age, was_off));
    }
}

/// Files are moved over the window. Only File Converter takes them, and only while it is on display.
pub fn drag(app: &AppHandle, event: &DragDropEvent) {
    let program = app.state::<Program>();
    let is_own = program.is_open() && *held(&program.view) == APP;
    match event {
        DragDropEvent::Enter { paths, .. } if is_own => hold(app, paths.clone()),
        DragDropEvent::Drop { paths, .. } if is_own => add(app, paths.clone()),
        DragDropEvent::Leave | DragDropEvent::Drop { .. } => app.state::<Arc<Work>>().hold(None),
        _ => {}
    }
}

/// Looking into a large folder takes a moment, and the window has to go on in the meantime.
pub fn hold(app: &AppHandle, places: Vec<PathBuf>) {
    let work = app.state::<Arc<Work>>().inner().clone();
    spawn(move || work.hold(Some(&places)));
}

pub fn add(app: &AppHandle, places: Vec<PathBuf>) {
    let work = app.state::<Arc<Work>>().inner().clone();
    spawn(move || work.add(&places));
}

pub fn choose_files(app: &AppHandle) {
    on_main(app, |app| {
        let own = app.clone();
        system::choose_files(false, move |places| add(&own, places));
    });
}

pub fn choose_folder(app: &AppHandle) {
    on_main(app, |app| {
        let own = app.clone();
        system::choose_files(true, move |places| {
            if let Some(folder) = places.into_iter().next() {
                own.state::<Arc<Work>>().set_folder(folder);
                tell_soon(&own);
            }
        });
    });
}

/// Opens the folder with the newest results selected.
pub fn show(app: &AppHandle) {
    let (folder, results) = app.state::<Arc<Work>>().newest();
    on_main(app, move |app| system::show_files(app, &folder, &results));
}

/// Everything of this app is gone, also the chosen folder. The results on the disk stay.
pub fn forget(app: &AppHandle) {
    app.state::<Arc<Work>>().forget();
}
