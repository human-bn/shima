use std::{
    fs,
    path::Path,
    sync::atomic::Ordering,
    thread::{self, Thread},
    time::Duration,
};

use tauri::{AppHandle, Manager};

use super::{
    Folder, Order, Program, apply, epoch, on_main, start_again, system, take_shortcut, tell,
};
use crate::{
    chats::Desk,
    crash, details, gate, keyring,
    math::Rows,
    notes, settings,
    updates::{Source, Updates},
};

const DAY: f64 = 24.0 * 60.0 * 60.0 * 1000.0;
const HOUR: Duration = Duration::from_secs(60 * 60);

/// The thread that waits until a day has passed.
pub struct Clock(Thread);

pub fn begin(app: &AppHandle, folder: &Path) {
    let (changed, ready) = (app.clone(), app.clone());
    let source = source();
    let version = app.package_info().version.to_string();
    let updates = Updates::new(
        folder,
        [version, system::version()],
        source,
        &app.state::<notes::Held>(),
        move || super::tell_soon(&changed),
        move |waiting| {
            ready
                .state::<notes::Held>()
                .change(|notes| notes.update = waiting);
        },
    );
    app.manage(updates);
    let handle = app.clone();
    let clock = thread::Builder::new().name("day".into()).spawn(move || {
        loop {
            on_main(&handle, look_after);
            // The clock of the computer can change, and it can sleep. So a day is at most waited
            // for in hours, and nothing else happens in them.
            thread::park_timeout(HOUR);
        }
    });
    if let Ok(clock) = clock {
        app.manage(Clock(clock.thread().clone()));
    }
}

fn source() -> Source {
    #[cfg(feature = "test-entrance")]
    if let Ok(source) = std::env::var("TEST_UPDATES") {
        return serde_json::from_str(&source).unwrap_or_default();
    }
    serde_json::from_str(env!("UPDATES")).unwrap_or_default()
}

/// Wakes the clock, for example because the program was closed or its work is done.
pub fn remind(app: &AppHandle) {
    if let Some(clock) = app.try_state::<Clock>() {
        clock.0.unpark();
    }
}

pub fn is_quiet(app: &AppHandle) -> bool {
    let program = app.state::<Program>();
    program.ready.load(Ordering::Acquire)
        && !program.is_open()
        && !program.tray.load(Ordering::Acquire)
        && !app.state::<gate::Works>().is_busy()
}

/// Once a day, while the program is closed and nothing runs: the update and the time of the history.
pub fn look_after(app: &AppHandle) {
    let notes = app.state::<notes::Held>();
    let checked = notes.now().checked as f64;
    let now = epoch() + app.state::<Program>().shift.load(Ordering::Acquire) as f64;
    // A clock that was set back must not stop the checks for years.
    let over = now - checked >= DAY || checked > now;
    if !over || !is_quiet(app) {
        return;
    }
    notes.change(|notes| notes.checked = now as u64);
    if app.state::<Rows>().forget_old() {
        super::tell_cleared(app);
    }
    super::converting::clear_old(app);
    app.state::<Updates>().check(false);
    let now = epoch() as u64;
    app.state::<Desk>().later(move |chats| chats.expire(now));
}

pub fn restart_to_update(app: &AppHandle) {
    let updates = app.state::<Updates>().inner().clone();
    let waiting = app.state::<notes::Held>().now().update;
    let handle = app.clone();
    let builder = thread::Builder::new().name("install".into());
    let _ = builder.spawn(move || {
        let Some(file) = updates.ready(waiting) else {
            return;
        };
        if system::install(&file) {
            updates.forget();
            handle
                .state::<notes::Held>()
                .change(|notes| notes.update = None);
            // The installer of Windows starts the new version by itself.
            on_main(
                &handle,
                if cfg!(windows) {
                    end_for_update
                } else {
                    start_again
                },
            );
        } else {
            updates.fail();
        }
    });
}

fn end_for_update(app: &AppHandle) {
    super::remember_view(app);
    app.exit(0);
}

const MARK: &str = "deleting";

/// Deletes everything that the program has saved. A mark stays until the end, so that a deletion that
/// was interrupted is finished at the next start.
pub fn delete_all(app: &AppHandle) {
    let folder = app.state::<Folder>().0.clone();
    let _ = fs::write(folder.join(MARK), b"");
    app.state::<gate::Works>().stop_all();
    app.state::<Rows>().clear();
    app.state::<details::Held>().clear();
    app.state::<keyring::Held>().clear();
    app.state::<crate::local::Held>().clear();
    super::converting::forget(app);
    app.state::<Desk>().now(|chats| chats.clear());
    app.state::<Updates>().forget();
    let settings = app.state::<settings::Held>().clear();
    app.state::<notes::Held>()
        .change(|notes| *notes = notes::Notes::after_deletion());
    wipe(&folder, &app.config().identifier);
    app.state::<notes::Held>().save();
    let _ = fs::remove_file(folder.join(MARK));
    app.state::<Rows>().follow_settings(&settings);
    let _ = take_shortcut(app, &settings.shortcut);
    apply(app, &settings);
    system::login(app, settings.login);
    tell(app);
    app.state::<Program>().send(Order::Empty);
}

/// What is needed while the program runs, and nothing that the user has made.
const KEPT: [&str; 3] = ["running", "open", MARK];

fn wipe(folder: &Path, identifier: &str) {
    for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
        let path = entry.path();
        if KEPT.iter().any(|name| entry.file_name() == *name) {
            continue;
        }
        let _ = if path.is_dir() {
            fs::remove_dir_all(&path)
        } else {
            fs::remove_file(&path)
        };
    }
    system::clear_secrets(identifier);
}

/// Runs before anything is read. The rest of an interrupted deletion must not come back.
pub fn finish_deletion(folder: &Path, identifier: &str) {
    if folder.join(MARK).exists() {
        wipe(folder, identifier);
        let notes = notes::Held::new(folder);
        notes.change(|notes| *notes = notes::Notes::after_deletion());
        let _ = fs::remove_file(folder.join(MARK));
    }
}

pub fn watch_crashes(app: &AppHandle, folder: &Path) {
    let version = app.package_info().version.to_string();
    crash::watch(folder, &version, &system::version());
}
