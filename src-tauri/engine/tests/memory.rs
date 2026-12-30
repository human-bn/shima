mod slow;

use engine::{Above, Stop, paste};
use slow::{SLOW, latex, outcome};
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::thread::sleep;
use std::time::Duration;

/// The memory of this process in megabytes, as the system counts it.
fn memory() -> u64 {
    let id = std::process::id();
    let run = |program: &str, inputs: &[String]| {
        let output = Command::new(program).args(inputs).output().unwrap();
        String::from_utf8_lossy(&output.stdout).into_owned()
    };
    if cfg!(windows) {
        let list = run(
            "tasklist",
            &[
                "/fi".into(),
                format!("PID eq {id}"),
                "/fo".into(),
                "csv".into(),
                "/nh".into(),
            ],
        );
        let last = list
            .trim()
            .rsplit(",\"")
            .next()
            .unwrap_or_default()
            .to_string();
        let digits: String = last.chars().filter(char::is_ascii_digit).collect();
        digits.parse::<u64>().unwrap() / 1024
    } else {
        run(
            "ps",
            &["-o".into(), "rss=".into(), "-p".into(), id.to_string()],
        )
        .trim()
        .parse::<u64>()
        .unwrap()
            / 1024
    }
}

/// Rows that once took far more memory than their answer is worth.
const HEAVY: &[&str] = &[
    "\\cos\\left(x^{x}\\right)=x^{e-20}",
    "\\cos\\left(x^{x}\\right)=x^{-20\\pi }",
    "9^(-9^9)",
    "x^3 - x = 10^(-10^8)",
];

#[test]
fn no_row_takes_much_memory() {
    let (most, done) = (AtomicU64::new(0), AtomicBool::new(false));
    let before = memory();
    std::thread::scope(|scope| {
        scope.spawn(|| {
            while !done.load(Ordering::Relaxed) {
                most.fetch_max(memory(), Ordering::Relaxed);
                sleep(Duration::from_millis(15));
            }
        });
        for text in HEAVY.iter().chain(SLOW) {
            let text = if text.contains('\\') {
                (*text).to_string()
            } else {
                paste(text).concat()
            };
            let _ = outcome(
                &latex(&text),
                &Above::default(),
                &Stop::after(Duration::from_millis(700)),
            );
        }
        done.store(true, Ordering::Relaxed);
    });
    let more = most.load(Ordering::Relaxed).saturating_sub(before);
    println!("{more} MB more than before");
    assert!(more < 100, "{more} MB");
}
