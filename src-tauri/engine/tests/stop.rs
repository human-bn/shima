mod slow;

use engine::{Above, Stop, Trouble};
use slow::{SLOW, latex, outcome};
use std::sync::atomic::Ordering;
use std::thread::{sleep, spawn};
use std::time::{Duration, Instant};

const LIMIT: f64 = 5.0;

/// Runs a row to its end and tells whether it was canceled.
fn canceled(latex: &str, stop: &Stop) -> bool {
    matches!(
        outcome(latex, &Above::default(), stop),
        Err(Trouble::Canceled)
    )
}

/// How long a row goes on after another thread has stopped it, in milliseconds.
fn end(latex: &str, wait: u64) -> f64 {
    let stop = Stop::after(Duration::from_secs(20));
    let switch = stop.switch();
    let canceler = spawn(move || {
        sleep(Duration::from_millis(wait));
        switch.store(true, Ordering::Relaxed);
        Instant::now()
    });
    let early = canceled(latex, &stop);
    let end = Instant::now();
    let begin = canceler.join().unwrap();
    if early {
        end.saturating_duration_since(begin).as_secs_f64() * 1000.0
    } else {
        0.0
    }
}

/// All rows are measured and then all of them again. The shorter time counts, because a pause of the
/// computer itself is no fault of the calculation. `questions` proves the same at every question.
#[test]
fn a_calculation_ends_within_five_milliseconds_mr28() {
    let pass = || -> Vec<(f64, u64, &str)> {
        let moments = [0, 1, 3, 7, 13, 29, 61, 140];
        let rows = SLOW.iter().map(|text| (latex(text), *text));
        rows.flat_map(|(latex, text)| moments.map(|wait| (end(&latex, wait), wait, text)))
            .collect()
    };
    let (one, two) = (pass(), pass());
    let both = one.iter().zip(&two).map(|(a, b)| (a.0.min(b.0), a.1, a.2));
    let slowest = both.max_by(|a, b| a.0.total_cmp(&b.0)).unwrap();
    println!(
        "slowest end {:.2} ms after {} ms: {}",
        slowest.0, slowest.1, slowest.2
    );
    assert!(slowest.0 < LIMIT, "{slowest:?}");
}
