use crate::float::{Result, Trouble};
use std::cell::{Cell, RefCell};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

/// Ends a calculation from outside, or when its time is over.
#[derive(Clone)]
pub struct Stop {
    canceled: Arc<AtomicBool>,
    end: Instant,
    calls: Cell<u32>,
}

impl Stop {
    pub fn after(time: Duration) -> Self {
        Self {
            canceled: Arc::default(),
            end: Instant::now() + time,
            calls: Cell::new(0),
        }
    }

    /// The switch that cancels this calculation.
    pub fn switch(&self) -> Arc<AtomicBool> {
        self.canceled.clone()
    }

    pub fn with(canceled: Arc<AtomicBool>, time: Duration) -> Self {
        Self {
            canceled,
            end: Instant::now() + time,
            calls: Cell::new(0),
        }
    }

    /// Reads the switch every time, but the clock, which costs more, only at times.
    pub fn check(&self) -> Result<()> {
        seen();
        if self.canceled.load(Ordering::Relaxed) {
            return Err(Trouble::Canceled);
        }
        let calls = self.calls.get().wrapping_add(1);
        self.calls.set(calls);
        if calls.is_multiple_of(16) {
            return self.check_now();
        }
        Ok(())
    }

    pub fn check_now(&self) -> Result<()> {
        seen();
        if self.canceled.load(Ordering::Relaxed) {
            return Err(Trouble::Canceled);
        }
        if Instant::now() >= self.end {
            return Err(Trouble::TooLong);
        }
        Ok(())
    }
}

thread_local! {
    static CURRENT: RefCell<Option<Stop>> = const { RefCell::new(None) };
    static CUT: Cell<bool> = const { Cell::new(false) };
}

/// Runs a calculation whose inner loops can ask whether it is over. A loop that breaks off leaves a
/// number without meaning, so the whole result is thrown away in this case.
pub fn guarded<T>(stop: &Stop, work: impl FnOnce() -> Result<T>) -> Result<T> {
    let outside = CURRENT.with(|current| current.replace(Some(stop.clone())));
    CUT.with(|cut| cut.set(false));
    let result = work();
    let cut = CUT.with(Cell::get);
    CURRENT.with(|current| current.replace(outside));
    if cut {
        stop.check_now()?;
        return Err(Trouble::TooLong);
    }
    result
}

fn cut_if(check: impl Fn(&Stop) -> Result<()>) -> bool {
    let over = CURRENT.with(|current| {
        current
            .borrow()
            .as_ref()
            .is_some_and(|stop| check(stop).is_err())
    });
    if over {
        CUT.with(|cut| cut.set(true));
    }
    over
}

/// Whether an inner loop should break off.
pub fn over() -> bool {
    cut_if(Stop::check_now)
}

/// The same question for very short steps.
pub fn over_soon() -> bool {
    was_cut() || cut_if(Stop::check)
}

/// Gives memory back in a thread of its own. Many small parts take longer than a calculation may go
/// on after a stop.
pub fn give_back<T: Send + 'static>(rest: T) {
    static WORK: OnceLock<Sender<Box<dyn Send>>> = OnceLock::new();
    let work = WORK.get_or_init(|| {
        let (sender, rests) = channel::<Box<dyn Send>>();
        std::thread::spawn(move || rests.into_iter().for_each(drop));
        sender
    });
    let _ = work.send(Box::new(rest));
}

/// Something heavy that is given back in the background, wherever the calculation breaks off.
#[derive(Default)]
pub struct Later<T: Default + Send + 'static>(T);

impl<T: Default + Send + 'static> Later<T> {
    pub fn take(mut self) -> T {
        std::mem::take(&mut self.0)
    }
}

impl<T: Default + Send + 'static> Drop for Later<T> {
    fn drop(&mut self) {
        give_back(std::mem::take(&mut self.0));
    }
}

impl<T: Default + Send + 'static> std::ops::Deref for Later<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}

impl<T: Default + Send + 'static> std::ops::DerefMut for Later<T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.0
    }
}

pub fn was_cut() -> bool {
    CUT.with(Cell::get)
}

#[cfg(not(feature = "test-questions"))]
fn seen() {}

#[cfg(feature = "test-questions")]
use questions::seen;

/// Counts the questions of a calculation, for the tests that it can end at any of them.
#[cfg(feature = "test-questions")]
pub mod questions {
    use super::Stop;
    use std::cell::{Cell, RefCell};
    use std::collections::BTreeMap;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::{Duration, Instant};

    const WORTH_KEEPING: Duration = Duration::from_micros(500);

    thread_local! {
        static LAST: Cell<Option<(u64, Instant)>> = const { Cell::new(None) };
        static LONG: RefCell<BTreeMap<u64, Duration>> = const { RefCell::new(BTreeMap::new()) };
        static END: RefCell<Option<(u64, Arc<AtomicBool>)>> = const { RefCell::new(None) };
        static CANCELED: Cell<Option<Instant>> = const { Cell::new(None) };
    }

    pub(super) fn seen() {
        let Some((number, last)) = LAST.get() else {
            return;
        };
        let time = last.elapsed();
        if time >= WORTH_KEEPING {
            LONG.with_borrow_mut(|long| long.insert(number, time));
        }
        END.with_borrow(|end| {
            if let Some((at, switch)) = end
                && *at == number
            {
                switch.store(true, Ordering::Relaxed);
                CANCELED.set(Some(Instant::now()));
            }
        });
        LAST.set(Some((number + 1, Instant::now())));
    }

    /// The number of questions, and the long stretches before them, each with its number.
    pub fn count(work: impl FnOnce()) -> (u64, BTreeMap<u64, Duration>) {
        LAST.set(Some((0, Instant::now())));
        work();
        seen();
        let count = LAST.take().map_or(0, |(number, _)| number);
        (count, LONG.take())
    }

    /// Cancels the calculation at the question with this number and tells how long it goes on.
    pub fn cancel_at(number: u64, stop: &Stop, work: impl FnOnce()) -> Duration {
        END.set(Some((number, stop.switch())));
        count(work);
        END.set(None);
        CANCELED
            .take()
            .map_or(Duration::ZERO, |begin| begin.elapsed())
    }
}
