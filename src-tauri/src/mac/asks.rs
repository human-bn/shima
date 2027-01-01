//! macOS asks the user in a window of its own, and the program stands above all other windows. So it steps
//! behind such a window, and above all others again as soon as the question is answered.

use std::{
    ffi::c_void,
    sync::{Mutex, MutexGuard, OnceLock, PoisonError},
    thread,
    time::{Duration, Instant},
};

use objc2_core_foundation::{CFArray, CFDictionary, CFNumber, CFRetained, CFString, CFType};
use objc2_core_graphics::{
    CGWindowListCopyWindowInfo, CGWindowListOption, kCGWindowNumber, kCGWindowOwnerPID,
};

use super::panel::{self, Panel};

/// The programs of macOS that ask: for the recording of the screen, for folders and the local network, for
/// the Keychain, and for everything else.
const ASKS: [&str; 4] = [
    "universalAccessAuthWarn",
    "UserNotificationCenter",
    "SecurityAgent",
    "CoreServicesUIAgent",
];
const SETTINGS: &str = "System Settings";
/// A question can appear a moment after the work that needs its answer.
const LATE: Duration = Duration::from_secs(3);
const STEP: Duration = Duration::from_millis(100);
const SLOW: Duration = Duration::from_millis(500);

struct Watch {
    /// How much work is going on that macOS may ask about.
    work: usize,
    until: Option<Instant>,
    /// System Settings, if a question has led there.
    led: Option<i32>,
    /// Questions that stood there before. They have nothing to do with the program.
    old: Vec<isize>,
    is_running: bool,
}

static WATCH: Mutex<Watch> = Mutex::new(Watch {
    work: 0,
    until: None,
    led: None,
    old: Vec::new(),
    is_running: false,
});

fn held() -> MutexGuard<'static, Watch> {
    WATCH.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The file name of the program of a process.
fn name(process: i32) -> Option<String> {
    unsafe extern "C" {
        fn proc_pidpath(process: i32, path: *mut c_void, size: u32) -> i32;
    }
    let mut path = [0u8; 4096];
    let length = unsafe { proc_pidpath(process, path.as_mut_ptr().cast(), path.len() as u32) };
    let path = std::str::from_utf8(path.get(..usize::try_from(length).ok()?)?).ok()?;
    Some(path.rsplit('/').next()?.to_owned())
}

/// A test plays both with programs of its own.
#[cfg(feature = "test-entrance")]
fn played(at: usize) -> Option<String> {
    let names = std::env::var("TEST_ASKS").ok()?;
    names.split(' ').nth(at).map(ToOwned::to_owned)
}

fn is_asking(process: i32) -> bool {
    name(process).is_some_and(|name| {
        #[cfg(feature = "test-entrance")]
        if played(0).as_ref() == Some(&name) {
            return true;
        }
        ASKS.contains(&&*name)
    })
}

pub fn is_settings(process: i32) -> bool {
    name(process).is_some_and(|name| {
        #[cfg(feature = "test-entrance")]
        if played(1).as_ref() == Some(&name) {
            return true;
        }
        name == SETTINGS
    })
}

/// The windows of all processes that fit, the front one first.
fn windows_of(fits: impl Fn(i32) -> bool) -> Vec<isize> {
    let all = CGWindowListCopyWindowInfo(CGWindowListOption::OptionOnScreenOnly, 0);
    let Some(all) = all else {
        return Vec::new();
    };
    let all: CFRetained<CFArray<CFDictionary<CFString, CFType>>> =
        unsafe { CFRetained::cast_unchecked(all) };
    all.iter()
        .filter_map(|window| {
            let number = |name: &CFString| window.get(name)?.downcast_ref::<CFNumber>()?.as_i64();
            let (owner, own) = unsafe { (kCGWindowOwnerPID, kCGWindowNumber) };
            if !fits(number(owner)? as i32) {
                return None;
            }
            Some(number(own)? as isize)
        })
        .collect()
}

/// The window in which macOS asks about the work of the program.
fn question() -> Option<isize> {
    let all = windows_of(is_asking);
    let old = &held().old;
    all.into_iter().find(|window| !old.contains(window))
}

type Work = Box<dyn FnOnce() + Send>;
static MAIN: OnceLock<Box<dyn Fn(Work) + Send + Sync>> = OnceLock::new();

/// Only the main thread may move a window.
pub fn begin(on_main: impl Fn(Work) + Send + Sync + 'static) {
    let _ = MAIN.set(Box::new(on_main));
}

pub fn on_panel(work: impl FnOnce(&Panel) + Send + 'static) {
    if let Some(on_main) = MAIN.get() {
        on_main(Box::new(move || {
            panel::with(work);
        }));
    }
}

fn look() {
    let mut was_asked = false;
    loop {
        // Most work ends before this, and then nobody was asked.
        let led = held().led;
        thread::sleep(if led.is_some() { SLOW } else { STEP });
        if let Some(settings) = led {
            if windows_of(|process| process == settings).is_empty() {
                on_panel(move |panel| panel.left(settings));
                held().led = None;
            }
        } else if !was_asked {
            let mut watch = held();
            if watch.work == 0 && watch.until.is_none_or(|until| until < Instant::now()) {
                watch.is_running = false;
                return;
            }
        }
        let asked = question();
        if let Some(window) = asked {
            on_panel(move |panel| panel.stand_behind(window));
        } else if was_asked {
            on_panel(Panel::answered);
            held().until = Some(Instant::now() + LATE);
        }
        was_asked = asked.is_some();
    }
}

/// The question has led to System Settings, or the user has left them.
pub fn lead(settings: Option<i32>) {
    held().led = settings;
}

fn watch(mut watch: MutexGuard<Watch>) {
    if !watch.is_running {
        watch.old = windows_of(is_asking);
        let thread = thread::Builder::new().name("asks".into());
        watch.is_running = thread.spawn(look).is_ok();
    }
}

/// Does work that waits for the answer, if macOS asks the user.
pub fn during<T>(work: impl FnOnce() -> T) -> T {
    let mut held_now = held();
    held_now.work += 1;
    watch(held_now);
    #[cfg(feature = "test-entrance")]
    wait_like_macos();
    let result = work();
    held().work -= 1;
    result
}

/// Work has begun that goes on by itself while macOS asks.
pub fn soon() {
    let mut held_now = held();
    held_now.until = Some(Instant::now() + LATE);
    watch(held_now);
}

/// Whether macOS has asked a moment ago, or may still ask.
pub fn is_recent() -> bool {
    held().is_running
}

/// A test wants macOS to ask about the next work.
#[cfg(feature = "test-entrance")]
pub static NEXT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// macOS holds such work until the user has answered.
#[cfg(feature = "test-entrance")]
fn wait_like_macos() {
    if !NEXT.swap(false, std::sync::atomic::Ordering::AcqRel) {
        return;
    }
    let begin = Instant::now();
    for wanted in [true, false] {
        while question().is_some() != wanted && begin.elapsed() < LATE * 5 {
            thread::sleep(STEP);
        }
    }
}
