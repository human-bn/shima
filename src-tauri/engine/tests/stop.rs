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

#[test]
fn a_calculation_ends_within_five_milliseconds_mr28() {
    let mut slowest = (0.0f64, "");
    for text in SLOW {
        let latex = latex(text);
        for wait in [0, 1, 3, 7, 13, 29, 61, 140] {
            let stop = Stop::after(Duration::from_secs(20));
            let switch = stop.switch();
            let canceler = spawn(move || {
                sleep(Duration::from_millis(wait));
                switch.store(true, Ordering::Relaxed);
                Instant::now()
            });
            let early = canceled(&latex, &stop);
            let end = Instant::now();
            let begin = canceler.join().unwrap();
            if early {
                let time = end.saturating_duration_since(begin).as_secs_f64() * 1000.0;
                if time > 2.0 {
                    println!("{time:.1} ms after {wait} ms: {text}");
                }
                if time > slowest.0 {
                    slowest = (time, text);
                }
            }
        }
    }
    println!("slowest end {:.2} ms: {}", slowest.0, slowest.1);
    assert!(slowest.0 < LIMIT, "{slowest:?}");
}
