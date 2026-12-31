//! After long use, WebKit does not give back all memory of the page, not even while the program is
//! closed. Then the page starts anew. The old one hands over first what only it knows.

use std::{
    sync::{
        Mutex,
        atomic::Ordering,
        mpsc::{Receiver, RecvTimeoutError, Sender, channel},
    },
    thread,
    time::Duration,
};

use tauri::{AppHandle, Manager};

use super::{Order, Program, care, held, on_main, return_to_start, system};

/// The closed program may use 120 MB. The page starts anew a little before that.
const MOST: u64 = 110 << 20;
const REST: Duration = Duration::from_secs(60);
/// How long nobody may have touched the computer, so that no opening falls into the new start.
const CALM: f64 = 2.0;
const SOON: Duration = Duration::from_secs(3);
/// A page that does not answer in this time goes on as it is.
const ANSWER: Duration = Duration::from_secs(5);

/// Hears of every rest of the closed program.
pub struct Rests(Mutex<Sender<()>>);

enum Next {
    Nothing,
    Again(Duration),
    /// The page was asked after this use.
    Asked(u64),
}

pub fn begin(app: &AppHandle) {
    let (sender, rests) = channel();
    let handle = app.clone();
    let thread = thread::Builder::new().name("rest".into());
    if thread.spawn(move || follow(&handle, &rests)).is_ok() {
        app.manage(Rests(Mutex::new(sender)));
    }
}

pub fn rested(app: &AppHandle) {
    if let Some(rests) = app.try_state::<Rests>() {
        let _ = held(&rests.0).send(());
    }
}

fn follow(app: &AppHandle, rests: &Receiver<()>) {
    let (most, rest) = limits();
    let mut wait = None;
    // The page starts anew at most once after each use.
    let mut last = app.state::<Program>().run.load(Ordering::Acquire);
    loop {
        let heard = match wait {
            None => rests.recv().map_err(|_| RecvTimeoutError::Disconnected),
            Some(time) => rests.recv_timeout(time),
        };
        wait = match heard {
            Ok(()) => Some(rest),
            Err(RecvTimeoutError::Disconnected) => return,
            Err(RecvTimeoutError::Timeout) => {
                match on_main_now(app, move |app| look(app, most, last)) {
                    Some(Next::Again(time)) => Some(time.min(rest)),
                    Some(Next::Asked(run)) => {
                        last = run;
                        // The new page comes to rest as well. If the program was used meanwhile, that rest
                        // counts like every other.
                        if rests.recv_timeout(ANSWER).is_ok() {
                            Some(rest)
                        } else {
                            on_main(app, |app| {
                                if care::is_quiet(app) {
                                    return_to_start(app);
                                }
                            });
                            None
                        }
                    }
                    _ => None,
                }
            }
        };
    }
}

fn limits() -> (u64, Duration) {
    #[cfg(feature = "test-entrance")]
    if let Ok(limits) = std::env::var("TEST_RENEWAL") {
        let mut numbers = limits.split(' ').filter_map(|number| number.parse().ok());
        if let (Some(most), Some(rest)) = (numbers.next(), numbers.next()) {
            return (most << 20, Duration::from_millis(rest));
        }
    }
    (MOST, REST)
}

fn on_main_now<Answer: Send + 'static>(
    app: &AppHandle,
    work: impl FnOnce(&AppHandle) -> Answer + Send + 'static,
) -> Option<Answer> {
    let (sender, receiver) = channel();
    on_main(app, move |app| {
        let _ = sender.send(work(app));
    });
    receiver.recv().ok()
}

fn look(app: &AppHandle, most: u64, last: u64) -> Next {
    let program = app.state::<Program>();
    let run = program.run.load(Ordering::Acquire);
    if run == last || program.is_open() || system::memory(app).is_none_or(|memory| memory <= most) {
        return Next::Nothing;
    }
    // While the display sleeps, a page draws nothing, and work must not lose its page.
    if !care::is_quiet(app) || system::display_sleeps() {
        return Next::Again(REST);
    }
    if system::seconds_without_input() < CALM {
        return Next::Again(SOON);
    }
    system::wake(app);
    program.send(Order::HandOver);
    Next::Asked(run)
}

pub fn handed_over(app: &AppHandle, kept: String) {
    if !care::is_quiet(app) {
        return;
    }
    *held(&app.state::<Program>().kept) = Some(kept);
    system::end_page(app);
}
