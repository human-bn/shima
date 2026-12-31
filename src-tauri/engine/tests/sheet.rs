use engine::{Answer, Line, Math, Outcome, Part, Report, Word};
use std::collections::HashMap;
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

struct Sheet {
    math: Math,
    news: Receiver<Vec<Report>>,
    known: HashMap<u64, Outcome>,
    change: u64,
    /// The rows whose answer is still to come.
    open: Vec<u64>,
}

impl Sheet {
    fn new() -> Self {
        let (sender, news) = channel();
        let math = Math::new(move |reports| sender.send(reports).unwrap_or_default());
        Self {
            math,
            news,
            known: HashMap::new(),
            change: 0,
            open: Vec::new(),
        }
    }

    fn set(&mut self, rows: &[(u64, &str)]) -> Vec<u64> {
        self.change += 1;
        let lines = rows
            .iter()
            .map(|(id, text)| Line {
                id: *id,
                text: engine::paste(text).concat(),
            })
            .collect();
        self.open = self.math.set(lines, false, self.change);
        self.open.clone()
    }

    /// Waits for every open row, and then until nothing new comes.
    fn settle(&mut self) {
        let end = Instant::now() + Duration::from_secs(15);
        loop {
            let wait = if self.open.is_empty() || Instant::now() > end {
                Duration::from_millis(40)
            } else {
                Duration::from_secs(1)
            };
            match self.news.recv_timeout(wait) {
                Ok(reports) => {
                    for report in reports {
                        self.open.retain(|id| *id != report.id);
                        self.known.insert(report.id, report.outcome);
                    }
                }
                Err(_) if self.open.is_empty() || Instant::now() > end => return,
                Err(_) => {}
            }
        }
    }

    fn look(&self, id: u64) -> String {
        show(&self.known[&id])
    }
}

fn show(outcome: &Outcome) -> String {
    let mut text = match &outcome.answer {
        Answer::Nothing => String::new(),
        Answer::Word(word) => format!("{word:?}"),
        Answer::Values(groups) => {
            let part = |part: &Part| match part {
                Part::Value(shown) => shown.text.clone(),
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
            groups.iter().map(group).collect::<Vec<_>>().join(" ")
        }
        Answer::List(values) => format!(
            "[{}]",
            values
                .iter()
                .map(|value| value.text.clone())
                .collect::<Vec<_>>()
                .join(", ")
        ),
        Answer::Ranges { stretches, .. } => {
            let ends = stretches.iter().flat_map(|one| [&one.low, &one.high]);
            let ends = ends.flatten().map(|(end, _)| end.text.clone());
            format!(
                "{} stretches {}",
                stretches.len(),
                ends.collect::<Vec<_>>().join(" ")
            )
        }
    };
    if outcome.drawn {
        text.push('~');
    }
    if !outcome.offers.is_empty() {
        text.push_str(&format!(" offers {}", outcome.offers.join(",")));
    }
    text
}

/// All answers of a sheet, one for each row.
fn answers(rows: &[&str]) -> Vec<String> {
    let mut sheet = Sheet::new();
    let rows: Vec<(u64, &str)> = rows
        .iter()
        .enumerate()
        .map(|(n, row)| (n as u64 + 1, *row))
        .collect();
    sheet.set(&rows);
    sheet.settle();
    rows.iter().map(|(id, _)| sheet.look(*id)).collect()
}

fn last(rows: &[&str]) -> String {
    answers(rows).pop().unwrap()
}

#[test]
fn names_products_and_signs_mr13_mr14_mr15() {
    assert_eq!(last(&["x = 3", "2x"]), "=6");
    assert_eq!(last(&["x = 3", "3(x + 1)"]), "=12");
    assert_eq!(last(&["x = 3", "y = 5", "xy"]), "=15");
    assert_eq!(last(&["v_0 = 7", "v = 2", "v_0 v"]), "=14");
    assert_eq!(last(&["1,5"]), "=1,5");
    assert_eq!(last(&["1.5 + 0"]), "=1.5");
    assert_eq!(last(&["a = 2", "A = 3", "a + 10A"]), "=32");
}

#[test]
fn the_closest_row_above_gives_a_letter_its_meaning_mr16() {
    assert_eq!(
        answers(&["a = 1", "a + 1", "a = 5", "a + 1", "b = a", "a = 7", "b"])[1..],
        ["=2", "", "=6", "=5", "", "=5"]
    );
    // 100 sheets whose letters are defined again and again, compared with a simple reference.
    let mut seed = 7u64;
    let mut chance = |below: u64| {
        seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (seed >> 33) % below
    };
    for _ in 0..100 {
        let mut meaning: HashMap<char, i64> = HashMap::new();
        let mut rows = Vec::new();
        let mut wanted = Vec::new();
        for _ in 0..12 {
            let letter = ['a', 'b', 'c'][chance(3) as usize];
            let other = ['a', 'b', 'c'][chance(3) as usize];
            let number = chance(9) as i64 + 1;
            match (chance(3), meaning.get(&other).copied()) {
                (0, _) => {
                    rows.push(format!("{letter} = {number}"));
                    wanted.push(String::new());
                    meaning.insert(letter, number);
                }
                (1, Some(value)) if letter != other => {
                    rows.push(format!("{letter} = {other} + {number}"));
                    wanted.push(format!("={}", value + number));
                    meaning.insert(letter, value + number);
                }
                (_, value) => {
                    rows.push(format!("{number}{other}"));
                    wanted.push(value.map_or(format!("Undefined offers {other}"), |value| {
                        format!("={}", value * number)
                    }));
                }
            }
        }
        let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
        assert_eq!(answers(&rows), wanted, "{rows:?}");
    }
}

#[test]
fn undefined_letters_mr17() {
    assert_eq!(
        answers(&["k + 1", "k = 2", "k + 1"]),
        ["Undefined offers k", "", "=3"]
    );
    assert_eq!(
        answers(&["3x^2 - 5x", "x + 1", "y = 2x + 1", "x = 3", "y = 2"]),
        ["~", "~", "~", "~", "~"]
    );
    assert_eq!(last(&["R = v^2 sin(2a)/g"]), "Undefined offers a,g,v");
    assert_eq!(last(&["y = kx^2 - 4"]), "Undefined offers k");
}

#[test]
fn an_equation_solves_its_own_unknown_fresh_mr21() {
    assert_eq!(
        answers(&["x^2 = 9", "2x + 1", "x^2 = 16", "x"]),
        ["x=−3,3~", "=−5,7", "x=−4,4~", "=−4,4"]
    );
}

#[test]
fn the_table_of_equations() {
    assert_eq!(answers(&["a = 2", "a x = 7"]), ["", "x=3.5~"]);
    assert_eq!(answers(&["a = 2", "x = 3", "a x = 7"]), ["", "~", "x=3.5~"]);
    assert_eq!(answers(&["x + y = 5"]), ["~"]);
    assert_eq!(answers(&["k x = 4"]), [" offers k"]);
    assert_eq!(answers(&["y = 2x + 1", "y = x^2 - 4"]), ["~", "~"]);
    assert_eq!(answers(&["x = 3", "x + y = 5"]), ["~", "y=2~"]);
    assert_eq!(answers(&["5 = 7", "5 = 5"]), ["NeverTrue", "EveryNumber"]);
}

#[test]
fn systems_over_several_rows_mr22() {
    assert_eq!(
        answers(&["x + y = 5", "x - y = 1", "x"]),
        ["~", "x=3 y=2~", "=3"]
    );
    assert_eq!(
        answers(&["x + y = 5", "3/4 + 1/4", "x - y = 1"]),
        ["~", "=1", "x=3 y=2~"]
    );
    let three = answers(&["a + b + c = 6", "a - b = 0", "a + b - c = 0"]);
    assert_eq!(three, [" offers a,b,c", " offers a,b", "a=1.5 b=1.5 c=3"]);
    // As on FilmMath, step 3: the roots of an equation above do not count as a definition here.
    assert_eq!(
        answers(&["x^2 = 9", "x + y = 5", "x - y = 1"]),
        ["x=−3,3~", "~", "x=3 y=2~"]
    );
    assert_eq!(last(&["x^2 + y^2 = 25", "x - y = 1", "x y"]), "=12");
}

#[test]
fn a_row_below_uses_every_root_mr26() {
    assert_eq!(
        answers(&["x^2 = 9", "√(x)", "x^2 + 1", "2x"]),
        ["x=−3,3~", "=undefined,1.73205", "=10", "=−6,6"]
    );
}

#[test]
fn lists_and_functions() {
    assert_eq!(
        answers(&[
            "L = [1, 2, 3]",
            "L^2",
            "mean(L)",
            "median(L)",
            "stdev(L)",
            "total(L)"
        ]),
        ["", "[1, 4, 9]", "=2", "=2", "=1", "=6"]
    );
    assert_eq!(answers(&["f(x) = x^2 - 4", "f(3)"]), ["", "=5"]);
    assert_eq!(
        last(&["[1, ..., 12]"]),
        "[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]"
    );
}

#[test]
fn the_fraction_button_mr34() {
    let fraction = |rows: &[&str]| {
        let mut sheet = Sheet::new();
        let rows: Vec<(u64, &str)> = rows
            .iter()
            .enumerate()
            .map(|(n, row)| (n as u64 + 1, *row))
            .collect();
        sheet.set(&rows);
        sheet.settle();
        match &sheet.known[&(rows.len() as u64)].answer {
            Answer::Values(groups) => match &groups[0].values[0] {
                Part::Value(shown) => shown
                    .fraction
                    .clone()
                    .map(|(top, bottom)| format!("{top}/{bottom}")),
                Part::Undefined => None,
            },
            _ => None,
        }
    };
    assert_eq!(fraction(&["3/4 + 1/3"]).as_deref(), Some("13/12"));
    assert_eq!(fraction(&["7/8 + 1/4"]).as_deref(), Some("9/8"));
    assert_eq!(fraction(&["-1/9999"]).as_deref(), Some("-1/9999"));
    assert_eq!(fraction(&["(√2)^2/3"]).as_deref(), Some("2/3"));
    assert_eq!(fraction(&["1/10001"]), None);
    assert_eq!(fraction(&["4/2"]), None);
    assert_eq!(fraction(&["π/2"]), None);
    // Without a typed fraction, only a rounded number has the button.
    assert_eq!(fraction(&["12·9.81"]), None);
    assert_eq!(fraction(&["0.1 + 0.2"]), None);
    assert_eq!(fraction(&["1234567.5"]).as_deref(), Some("2469135/2"));
    assert_eq!(fraction(&["3^(-3)"]).as_deref(), Some("1/27"));
    assert_eq!(fraction(&["3x = 1"]).as_deref(), Some("1/3"));
    assert_eq!(fraction(&["8x = 1"]), None);
    assert_eq!(fraction(&["10001x = 1"]), None);
    assert_eq!(fraction(&["√2"]), None);
    assert_eq!(fraction(&["(√3)^(-2)"]).as_deref(), Some("1/3"));
    // A typed fraction has it also if the number is not rounded.
    assert_eq!(fraction(&["1/4 + 1/4"]).as_deref(), Some("1/2"));
}

#[test]
fn an_endless_equation_ends_and_can_be_edited_mr27() {
    let mut sheet = Sheet::new();
    sheet.set(&[
        (
            1,
            "\\sum_{n=1}^{9999999}\\sin\\left(n^{2}\\right)\\cdot e^{\\cos\\left(n\\right)}",
        ),
        (2, "1 + 1"),
    ]);
    let begin = Instant::now();
    let first = sheet.news.recv_timeout(Duration::from_secs(1)).unwrap();
    assert_eq!((first[0].id, show(&first[0].outcome)), (2, "=2".into()));
    let slow = sheet.news.recv_timeout(Duration::from_secs(12)).unwrap();
    assert_eq!(
        (slow[0].id, &slow[0].outcome.answer),
        (1, &Answer::Word(Word::TooLong))
    );
    let time = begin.elapsed().as_secs_f64();
    assert!((9.5..10.5).contains(&time), "{time}");
    sheet.set(&[(1, "2 + 2"), (2, "1 + 1")]);
    sheet.settle();
    assert_eq!(sheet.look(1), "=4");
}

#[test]
fn only_rows_that_use_a_change_are_calculated_again_mr29() {
    let mut sheet = Sheet::new();
    let mut rows: Vec<(u64, String)> = vec![(1, "a = 1".into()), (2, "b = 2".into())];
    for n in 3..=200 {
        rows.push((n, format!("{} + {n}", if n % 40 == 0 { "a" } else { "b" })));
    }
    let look = |rows: &[(u64, String)]| {
        rows.iter()
            .map(|(id, text)| (*id, text.clone()))
            .collect::<Vec<_>>()
    };
    let set = |sheet: &mut Sheet, rows: &[(u64, String)]| {
        let rows = look(rows);
        let rows: Vec<(u64, &str)> = rows.iter().map(|(id, text)| (*id, text.as_str())).collect();
        sheet.set(&rows);
        sheet.settle();
    };
    set(&mut sheet, &rows);
    assert_eq!(sheet.math.calculated(), 200);
    rows[0].1 = "a = 9".into();
    set(&mut sheet, &rows);
    assert_eq!(sheet.math.calculated(), 200 + 1 + 5);
    assert_eq!(
        (sheet.look(40), sheet.look(41)),
        ("=49".into(), "=43".into())
    );
    rows.insert(2, (300, "7 + 7".into()));
    set(&mut sheet, &rows);
    assert_eq!(sheet.math.calculated(), 200 + 1 + 5 + 1);
}

#[test]
fn powers_beyond_all_counting_never_crash() {
    for row in [
        "2sin(x)^(99999999999999999999) = 3^(x-1)",
        "(x+1)^(99999999999999999999) = 2",
        "(x+1)^(200) = x",
        "|x+1|^(10^30) = 7",
        "(1+√2)^(10^40)",
        "(x+y)^(10^25)",
    ] {
        assert!(!answers(&[row]).is_empty(), "{row}");
    }
}

#[test]
fn functions_inside_functions_never_crash() {
    let mut rows = vec!["f(x) = sin(x) + 1".to_string()];
    for name in ['g', 'h', 'k', 'm', 'p', 'q', 'r', 's', 't', 'u', 'v', 'w'] {
        let below = rows.last().and_then(|row| row.chars().next()).unwrap();
        rows.push(format!("{name}(x) = {below}({below}({below}(x)))"));
    }
    rows.push("w(1)".into());
    let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
    let found = answers(&rows);
    assert_eq!(found.last().unwrap(), "TooLong");
}

#[test]
fn every_open_row_is_reported_even_if_its_answer_stays_mr27() {
    let mut sheet = Sheet::new();
    sheet.set(&[(1, "k = 2"), (2, "3k")]);
    sheet.settle();
    for rows in [[(2, "3k"), (1, "k = 2")], [(1, "k = 2"), (2, "3k")]] {
        sheet.known.clear();
        let open = sheet.set(&rows);
        sheet.settle();
        assert!(!open.is_empty());
        for id in open {
            assert!(sheet.known.contains_key(&id), "row {id} was never reported");
        }
    }
}

#[test]
fn choices_are_right_for_small_and_large_numbers() {
    let mut triangle = vec![1u128];
    let mut rows = Vec::new();
    for n in 1..=60usize {
        triangle = (0..=n)
            .map(|k| k.checked_sub(1).map_or(0, |k| triangle[k]) + triangle.get(k).unwrap_or(&0))
            .collect();
        rows.extend([0, 1, n / 3, n / 2, n].map(|k| format!("nCr({n}, {k}) - {}", triangle[k])));
    }
    let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
    assert_eq!(answers(&rows), vec!["=0"; rows.len()]);
    assert_eq!(
        answers(&["nCr(39000, 19000) / nCr(39000, 18999) - 20001/19000"]),
        ["=0"]
    );
    assert_eq!(answers(&["nCr(2000000, 3) - 1333331333334000000"]), ["=0"]);
    assert_eq!(
        answers(&["nCr(10^(15), 30000)", "nPr(10^(15), 39000)"]),
        ["TooLarge", "TooLarge"]
    );
}

#[test]
fn inequalities_know_every_family_of_endless_roots() {
    for (row, wanted) in [
        ("cosh(√(6)·sin(x)) < 4", "Endless"),
        ("cosh(2·sin(x)) < 3", "Endless"),
        ("cosh(2·sin(x)) > 3", "Endless"),
        ("e^(2sin(x)) + e^(-2sin(x)) < 6", "Endless"),
        ("cosh(2·sin(x)) < 1/2", "NoSolution"),
        ("cosh(2·sin(x)) < 9", "EveryNumber"),
        ("(sin(2x) - 1/2)(sin(3x) - 1/3) < 0", "Endless"),
        ("(sin(x) - 1/2)(sin(x) + 1/3) < 0", "Endless"),
        ("(x - 1)^2 (sin(x) - 2) < 0", "x!=1"),
    ] {
        let found = answers(&[row]).remove(0).trim_end_matches('~').to_string();
        if wanted == "x!=1" {
            assert!(
                !["NoSolution", "EveryNumber", "Endless"].contains(&found.as_str()),
                "{row}: {found}"
            );
        } else {
            assert_eq!(found, wanted, "{row}");
        }
    }
}

/// Solutions can lie farther out than any number of the screen, or closer to zero.
#[test]
fn solutions_far_out_and_close_to_zero_are_never_lost() {
    for row in [
        "ln(x) > 100000",
        "ln(x) < 100000",
        "log(x) > 10001",
        "ln(ln(x)) > 12",
        "x^0.00001 > 3",
        "x^0.000000001 > 3",
        "x^0.000000001 = 3",
        "√(x) > 10^6000",
        "1/ln(x) < 0.00001",
    ] {
        assert_eq!(answers(&[row]).remove(0), "TooLarge", "{row}");
    }
    for (row, digits) in [
        ("log(x) > 9999", "10^9999"),
        ("x^0.0001 > 3", "10^4771"),
        ("x^(-0.001) = 23000", "10^−4362"),
        ("x^(-0.001) - x = 23000", "10^−4362"),
        ("x^(-0.001) - x < 23000", "10^−4362"),
        ("x^(-0.001) - x > 23000", "10^−4362"),
        ("x^0.001 + √(x) = 1/10^9", "10^−9000"),
        ("18x^0.000000001 ≥ 9", "10^−301029996"),
    ] {
        let found = answers(&[row]).remove(0);
        assert!(found.contains(digits), "{row}: {found}");
    }
}
