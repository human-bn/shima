mod slow;

use engine::{Above, Stop, questions};
use slow::{SLOW, latex, outcome};
use std::sync::{Mutex, PoisonError};
use std::thread::{available_parallelism, spawn};
use std::time::{Duration, Instant};

const LIMIT: f64 = 5.0;

static ALONE: Mutex<()> = Mutex::new(());

/// Runs the same work twice, each time in a new thread, because a thread keeps π and ln(2). The
/// shorter time counts wherever this is used, so that a pause of the computer does not count.
fn twice<T: Send + 'static>(work: impl Fn() -> T + Clone + Send + 'static) -> (T, T) {
    let again = work.clone();
    (spawn(work).join().unwrap(), spawn(again).join().unwrap())
}

/// The longest time between two questions.
fn stretch(text: &'static str) -> Duration {
    let (one, two) = twice(move || {
        let stop = Stop::after(Duration::from_millis(1500));
        questions::count(|| drop(outcome(&latex(text), &Above::default(), &stop))).1
    });
    one.iter()
        .filter_map(|(number, time)| Some(*time.min(two.get(number)?)))
        .max()
        .unwrap_or_default()
}

/// The longest time from a stop to the end of the calculation, at many questions of the row.
fn end(text: &'static str) -> Duration {
    let begin = Instant::now();
    let stop = Stop::after(Duration::from_millis(400));
    let (count, _) = questions::count(|| drop(outcome(&latex(text), &Above::default(), &stop)));
    let places = 1500 / (begin.elapsed().as_millis() as u64 + 1);
    let step = (count / places.clamp(6, 200)).max(1) as usize;
    let ends = (0..count).step_by(step).map(|number| {
        let (one, two) = twice(move || {
            let stop = Stop::after(Duration::from_secs(20));
            questions::cancel_at(number, &stop, || {
                drop(outcome(&latex(text), &Above::default(), &stop));
            })
        });
        one.min(two)
    });
    ends.max().unwrap_or_default()
}

fn slowest(what: &str, measure: fn(&'static str) -> Duration) {
    // Too many calculations at once would measure the waiting for a processor.
    let _alone = ALONE.lock().unwrap_or_else(PoisonError::into_inner);
    let half = available_parallelism().map_or(1, |cores| (cores.get() / 2).max(1));
    let lanes: Vec<_> = (0..half)
        .map(|lane| {
            spawn(move || {
                let rows = SLOW.iter().skip(lane).step_by(half);
                rows.map(|text| (measure(text), *text)).collect::<Vec<_>>()
            })
        })
        .collect();
    let mut all: Vec<_> = lanes
        .into_iter()
        .flat_map(|lane| lane.join().unwrap())
        .map(|(time, text)| (time.as_secs_f64() * 1000.0, text))
        .collect();
    all.sort_by(|one, two| two.0.total_cmp(&one.0));
    for (time, text) in &all[..4] {
        println!("{what} {time:.2} ms: {text}");
    }
    assert!(all[0].0 < LIMIT, "{what}: {:?}", all[0]);
}

#[test]
fn no_stretch_is_long_mr28() {
    slowest("longest stretch", stretch);
}

#[test]
fn a_stop_at_any_question_ends_soon_mr28() {
    slowest("longest end", end);
}

/// A row below uses the digits of the row above and asks for more of them. Wherever it is cut
/// off, the next calculation gives the right answer.
#[test]
fn a_canceled_row_leaves_nothing_behind_mr28() {
    let calm = || Stop::after(Duration::from_secs(20));
    for (first, second) in [
        ("x^5 - x = 1", "sin(10^(60) x)"),
        ("k = √(2)+π^(√(3))", "10^(80) k - floor(10^(80) k)"),
        ("x = cos(x)", "x^(200) 10^(30)"),
        ("k = ln(π)+arctan(√(2))", "sin(10^(700) k)"),
        ("x^3 + x = e^(1/3)", "10^(700) x - floor(10^(700) x)"),
    ] {
        let (first, second) = (latex(first), latex(second));
        let above = || {
            let mut above = Above::default();
            let (_, effect) = outcome(&first, &above, &calm()).unwrap();
            above.apply(&effect);
            above
        };
        let right = outcome(&second, &above(), &calm()).unwrap().0;
        let fresh = above();
        let (count, _) = questions::count(|| drop(outcome(&second, &fresh, &calm())));
        for number in (0..count).step_by((count as usize / 400).max(1)) {
            let (used, stop) = (above(), calm());
            questions::cancel_at(number, &stop, || drop(outcome(&second, &used, &stop)));
            let again = outcome(&second, &used, &calm()).unwrap().0;
            assert_eq!(again, right, "cut off at {number} of {count}: {second}");
        }
    }
}
