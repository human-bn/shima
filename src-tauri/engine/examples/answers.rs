use engine::{Above, Answer, Part, Row, Stop, paste};
use std::io::{BufRead, Write};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

fn show(answer: &Answer) -> String {
    match answer {
        Answer::Nothing => "nothing".into(),
        Answer::Word(word) => format!("{word:?}"),
        Answer::Values(groups) => {
            let part = |part: &Part| match part {
                Part::Value(shown) => shown.copy.clone(),
                Part::Undefined => "undefined".into(),
            };
            let group = |group: &engine::Group| {
                let values: Vec<String> = group.values.iter().map(part).collect();
                format!(
                    "{}={}",
                    group.name.clone().unwrap_or_default(),
                    values.join(",")
                )
            };
            groups.iter().map(group).collect::<Vec<_>>().join("|")
        }
        Answer::List(values) => format!(
            "[{}]",
            values
                .iter()
                .map(|value| value.copy.clone())
                .collect::<Vec<_>>()
                .join(",")
        ),
        Answer::Ranges { stretches, .. } => {
            let end = |end: &Option<(engine::Shown, bool)>| {
                end.as_ref().map_or("none".into(), |(value, own)| {
                    format!("{}{}", if *own { '=' } else { '!' }, value.copy)
                })
            };
            let all: Vec<String> = stretches
                .iter()
                .map(|part| format!("{} {}", end(&part.low), end(&part.high)))
                .collect();
            format!("range:{}", all.join(" or "))
        }
    }
}

/// Answers every line by itself. The rows of one sheet stand between " ; ", and the last one counts.
fn main() {
    let lines: Vec<String> = std::io::stdin()
        .lock()
        .lines()
        .map(|line| line.expect("a line"))
        .collect();
    let seconds = std::env::args()
        .nth(1)
        .and_then(|text| text.parse().ok())
        .unwrap_or(10.0);
    let next = AtomicUsize::new(0);
    let answers: Mutex<Vec<String>> = Mutex::new(vec![String::new(); lines.len()]);
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                loop {
                    let place = next.fetch_add(1, Ordering::Relaxed);
                    let Some(line) = lines.get(place) else { break };
                    let mut above = Above::default();
                    let mut last = String::new();
                    for (n, text) in line.split(" ; ").enumerate() {
                        let latex = if text.contains('\\') {
                            text.to_string()
                        } else {
                            paste(text).concat()
                        };
                        let stop = Stop::after(Duration::from_secs_f64(seconds));
                        let row = Row {
                            id: n as u64,
                            above: &above,
                            degrees: false,
                            stop: &stop,
                        };
                        last = match row.read(&latex) {
                            Ok(Some(statement)) => {
                                let (outcome, effect) =
                                    row.outcome(&statement).expect("never canceled");
                                above.apply(&effect);
                                show(&outcome.answer)
                            }
                            Ok(None) => "empty".into(),
                            Err(word) => format!("{word:?}"),
                        };
                    }
                    answers.lock().expect("no panic")[place] = last;
                }
            });
        }
    });
    let mut out = std::io::stdout().lock();
    for (line, answer) in lines.iter().zip(answers.into_inner().expect("no panic")) {
        writeln!(out, "{line}\t{answer}").expect("a place to write");
    }
}
