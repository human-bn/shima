//! 5,000 equations with known solutions. tests/truth/equations.py builds them from their solutions.

use engine::{Above, Answer, Fraction, Part, Row, Shown, Stop, paste, same_number};
use std::collections::BTreeMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

fn number(text: &str) -> Fraction {
    let (minus, text) = text
        .strip_prefix('-')
        .map_or((false, text), |rest| (true, rest));
    let (text, power) = text.split_once('e').unwrap_or((text, "0"));
    let (whole, part) = text.split_once('.').unwrap_or((text, ""));
    let top = Fraction::new(format!("{whole}{part}").parse().unwrap(), 1.into());
    let shift = power.parse::<i64>().unwrap() - part.len() as i64;
    let value = &top * &Fraction::of(10, 1).power(shift).unwrap();
    if minus { -&value } else { value }
}

/// The word, if the engine only gives up. Everything else that differs is a wrong answer.
fn judge(answer: &Answer, wanted: &str) -> Result<Option<String>, String> {
    let fits = |shown: &Shown, wanted: &str| same_number(shown, &number(wanted));
    let wrong = || Err(format!("{answer:?} instead of {wanted}"));
    match answer {
        Answer::Word(word) => {
            let word = format!("{word:?}");
            if word == wanted || matches!(word.as_str(), "Graph" | "TooLong") {
                Ok(Some(word))
            } else {
                wrong()
            }
        }
        Answer::Values(groups) => {
            let parts: Vec<(&str, &str)> = wanted
                .split('|')
                .filter_map(|part| part.split_once('='))
                .collect();
            let fine = parts.len() == groups.len()
                && groups.iter().zip(parts).all(|(group, (name, values))| {
                    let values: Vec<&str> = values.split(',').collect();
                    group.name.as_deref() == Some(name)
                        && group.values.len() == values.len()
                        && group.values.iter().zip(values).all(|(part, value)| matches!(part, Part::Value(shown) if fits(shown, value)))
                });
            if fine { Ok(None) } else { wrong() }
        }
        Answer::Ranges { stretches, .. } => {
            let parts: Vec<Vec<&str>> = wanted
                .split(" or ")
                .map(|part| part.split(' ').collect())
                .collect();
            let end = |end: &Option<(Shown, bool)>, wanted: &str| match end {
                None => wanted == "none",
                Some((shown, own)) => {
                    wanted.starts_with(if *own { '=' } else { '!' }) && fits(shown, &wanted[1..])
                }
            };
            let fine = parts.len() == stretches.len()
                && stretches.iter().zip(parts).all(|(stretch, part)| {
                    end(&stretch.low, part[0]) && end(&stretch.high, part[1])
                });
            if fine { Ok(None) } else { wrong() }
        }
        _ => wrong(),
    }
}

#[test]
fn not_one_wrong_answer_mr23_mr24_mr25() {
    let lines: Vec<&str> = include_str!("equations.tsv").lines().collect();
    assert_eq!(lines.len(), 5000);
    let next = AtomicUsize::new(0);
    let words: Mutex<BTreeMap<String, usize>> = Mutex::default();
    let wrong: Mutex<Vec<String>> = Mutex::default();
    let times: Mutex<Vec<f64>> = Mutex::default();
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                while let Some(line) = lines.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let parts: Vec<&str> = line.split('\t').collect();
                    let mut above = Above::default();
                    let mut answer = Answer::Nothing;
                    let begin = Instant::now();
                    for (id, text) in parts[1].split(" ; ").enumerate() {
                        let latex = if text.contains('\\') {
                            text.to_string()
                        } else {
                            paste(text).concat()
                        };
                        let stop = Stop::after(Duration::from_secs(10));
                        let row = Row {
                            id: id as u64,
                            above: &above,
                            degrees: false,
                            stop: &stop,
                        };
                        let statement = row.read(&latex).unwrap().unwrap();
                        let (outcome, effect) = row.outcome(&statement).unwrap();
                        answer = outcome.answer;
                        above.apply(&effect);
                    }
                    times
                        .lock()
                        .unwrap()
                        .push(begin.elapsed().as_secs_f64() * 1000.0);
                    match judge(&answer, parts[2]) {
                        Ok(None) => {}
                        Ok(Some(word)) => *words.lock().unwrap().entry(word).or_default() += 1,
                        Err(reason) => wrong
                            .lock()
                            .unwrap()
                            .push(format!("{}: {reason}", parts[1])),
                    }
                }
            });
        }
    });
    let mut times = times.into_inner().unwrap();
    times.sort_by(f64::total_cmp);
    println!("words {:?}", words.lock().unwrap());
    println!(
        "median {:.2} ms, 95 of 100 {:.1} ms, slowest {:.0} ms",
        times[2500], times[4750], times[4999]
    );
    let wrong = wrong.into_inner().unwrap();
    assert!(
        wrong.is_empty(),
        "{} wrong: {:#?}",
        wrong.len(),
        &wrong[..wrong.len().min(20)]
    );
    assert!(words.lock().unwrap().get("Graph").copied().unwrap_or(0) <= 6);
}
