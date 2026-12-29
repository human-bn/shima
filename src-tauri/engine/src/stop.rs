use crate::float::{Result, Trouble};
use std::cell::{Cell, RefCell};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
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

    pub fn check(&self) -> Result<()> {
        let calls = self.calls.get().wrapping_add(1);
        self.calls.set(calls);
        if calls.is_multiple_of(16) {
            return self.check_now();
        }
        Ok(())
    }

    pub fn check_now(&self) -> Result<()> {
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
    static CALLS: Cell<u32> = const { Cell::new(0) };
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

/// Whether an inner loop should break off.
pub fn over() -> bool {
    let over = CURRENT.with(|current| {
        current
            .borrow()
            .as_ref()
            .is_some_and(|stop| stop.check_now().is_err())
    });
    if over {
        CUT.with(|cut| cut.set(true));
    }
    over
}

/// The same question for very short steps. Most of them do not look at the clock.
pub fn over_soon() -> bool {
    let calls = CALLS.with(Cell::get).wrapping_add(1);
    CALLS.with(|cell| cell.set(calls));
    was_cut() || calls.is_multiple_of(64) && over()
}

pub fn was_cut() -> bool {
    CUT.with(Cell::get)
}
