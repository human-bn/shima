mod slow;

use engine::{Above, Stop, questions};
use slow::{SLOW, latex, outcome};
use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};
use std::thread::{available_parallelism, spawn};
use std::time::{Duration, Instant};

const LIMIT: f64 = 5.0;

static ALONE: Mutex<()> = Mutex::new(());

type Times = BTreeMap<u64, Duration>;

/// Runs in a new thread, because a thread keeps π and ln(2).
fn alone<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> T {
    spawn(work).join().unwrap()
}

/// The long times between two questions, each with the number of the question.
fn stretches(text: &'static str, _: Option<&Times>) -> Times {
    alone(move || {
        let stop = Stop::after(Duration::from_millis(1500));
        questions::count(|| drop(outcome(&latex(text), &Above::default(), &stop))).1
    })
}

/// The times from a stop to the end of the calculation, at many questions of the row.
fn ends(text: &'static str, before: Option<&Times>) -> Times {
    let numbers: Vec<u64> = before.map_or_else(
        || {
            let begin = Instant::now();
            let stop = Stop::after(Duration::from_millis(400));
            let (count, _) =
                questions::count(|| drop(outcome(&latex(text), &Above::default(), &stop)));
            let places = 1500 / (begin.elapsed().as_millis() as u64 + 1);
            let step = (count / places.clamp(6, 200)).max(1) as usize;
            (0..count).step_by(step).collect()
        },
        |before| before.keys().copied().collect(),
    );
    let end = |number| {
        alone(move || {
            let stop = Stop::after(Duration::from_secs(20));
            questions::cancel_at(number, &stop, || {
                drop(outcome(&latex(text), &Above::default(), &stop));
            })
        })
    };
    numbers
        .into_iter()
        .map(|number| (number, end(number)))
        .collect()
}

/// Measures all rows and then all of them again. Of the same question, the shorter time counts,
/// because a pause of the computer itself is no fault of the calculation.
fn slowest(what: &str, measure: fn(&'static str, Option<&Times>) -> Times) {
    // Too many calculations at once would measure the waiting for a processor.
    let _alone = ALONE.lock().unwrap_or_else(PoisonError::into_inner);
    let half = available_parallelism().map_or(1, |cores| (cores.get() / 2).max(1));
    let lanes: Vec<_> = (0..half)
        .map(|lane| {
            spawn(move || {
                let rows = || SLOW.iter().skip(lane).step_by(half);
                let first: Vec<Times> = rows().map(|text| measure(text, None)).collect();
                rows()
                    .zip(first)
                    .map(|(text, one)| {
                        let two = measure(text, Some(&one));
                        let both = one
                            .iter()
                            .filter_map(|(number, time)| Some(*time.min(two.get(number)?)));
                        (both.max().unwrap_or_default(), *text)
                    })
                    .collect::<Vec<_>>()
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
    slowest("longest stretch", stretches);
}

#[test]
fn a_stop_at_any_question_ends_soon_mr28() {
    slowest("longest end", ends);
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
