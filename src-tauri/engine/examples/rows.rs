use engine::{Above, Answer, Part, Row, Stop, Word, paste};
use std::io::BufRead;
use std::time::{Duration, Instant};

fn show(answer: &Answer) -> String {
    let part = |part: &Part| match part {
        Part::Value(shown) => match &shown.fraction {
            Some((top, bottom)) => format!("[{}|{top}/{bottom}]", shown.text),
            None => format!("[{}]", shown.text),
        },
        Part::Undefined => "undefined".into(),
    };
    match answer {
        Answer::Nothing => String::new(),
        Answer::Word(word) => format!("{word:?}"),
        Answer::Values(groups) => {
            let group = |group: &engine::Group| {
                let values: Vec<String> = group.values.iter().map(part).collect();
                format!(
                    "{}= {}",
                    group
                        .name
                        .as_ref()
                        .map_or(String::new(), |name| format!("{name} ")),
                    values.join(" ")
                )
            };
            groups.iter().map(group).collect::<Vec<_>>().join("  ")
        }
        Answer::List(values) => format!(
            "= [{}]",
            values
                .iter()
                .map(|value| value.text.clone())
                .collect::<Vec<_>>()
                .join(", ")
        ),
        Answer::Ranges { name, stretches } => {
            let show = |stretch: &engine::Stretch| {
                let low = stretch.low.as_ref().map(|(value, own)| {
                    format!("{} {} ", value.text, if *own { "≤" } else { "<" })
                });
                let high = stretch.high.as_ref().map(|(value, own)| {
                    format!(" {} {}", if *own { "≤" } else { "<" }, value.text)
                });
                format!(
                    "[{}{name}{}]",
                    low.unwrap_or_default(),
                    high.unwrap_or_default()
                )
            };
            stretches.iter().map(show).collect::<Vec<_>>().join(" or ")
        }
    }
}

/// Reads rows as plain text or LaTeX. An empty line begins a new sheet.
fn main() {
    let degrees = std::env::args().any(|word| word == "degrees");
    let mut above = Above::default();
    let mut place = 0u64;
    for line in std::io::stdin().lock().lines() {
        let line = line.expect("a line");
        if line.trim().is_empty() {
            above = Above::default();
            println!();
            continue;
        }
        let stop = Stop::after(Duration::from_secs(10));
        let begin = Instant::now();
        let latex = if line.contains('\\') {
            line.clone()
        } else {
            paste(&line).concat()
        };
        let row = Row {
            id: place,
            above: &above,
            degrees,
            stop: &stop,
        };
        let (outcome, effect) = match row.read(&latex) {
            Ok(Some(statement)) => row.outcome(&statement).expect("not canceled"),
            Ok(None) => continue,
            Err(_) => {
                println!("{line:<44} {:?}", Word::Incomplete);
                continue;
            }
        };
        let time = begin.elapsed().as_secs_f64() * 1000.0;
        let more = format!(
            "{}{}",
            if outcome.drawn { " ~" } else { "" },
            if outcome.offers.is_empty() {
                String::new()
            } else {
                format!(" slider {}", outcome.offers.join(","))
            }
        );
        println!("{line:<44} {}{more}   {time:.1} ms", show(&outcome.answer));
        above.apply(&effect);
        place += 1;
    }
}
