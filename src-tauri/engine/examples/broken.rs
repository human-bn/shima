use engine::{Above, Line, Math, Row, Stop, paste};
use std::collections::BTreeMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

/// Since when a thread works on a sheet.
type Work = Option<(Instant, Vec<String>)>;

struct Chance(u64);

impl Chance {
    fn below(&mut self, limit: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 20) as usize % limit.max(1)
    }

    fn pick<'a>(&mut self, list: &[&'a str]) -> &'a str {
        list[self.below(list.len())]
    }
}

const PIECES: &[&str] = &[
    "x",
    "y",
    "a",
    "k",
    "t",
    "f",
    "g",
    "e",
    "i",
    "d",
    "n",
    "\\pi ",
    "\\theta ",
    "\\tau ",
    "\\infty ",
    "v_{0}",
    "x_{1}",
    "_",
    "^",
    "0",
    "1",
    "2",
    "3",
    "9",
    "10",
    "0.5",
    ".",
    "..",
    "...",
    "1000000",
    "99999999999999999999",
    "0.000000001",
    "+",
    "-",
    "\\cdot ",
    "\\div ",
    "/",
    "*",
    "=",
    "<",
    ">",
    "\\le ",
    "\\ge ",
    "\\ne ",
    "\\left(",
    "\\right)",
    "\\left[",
    "\\right]",
    "\\left|",
    "\\right|",
    "\\right.",
    "(",
    ")",
    "[",
    "]",
    "{",
    "}",
    "|",
    ",",
    "!",
    "\\frac{",
    "}{",
    "}",
    "^{",
    "_{",
    "\\sqrt{",
    "\\sqrt[3]{",
    "\\sqrt[",
    "\\sin ",
    "\\cos\\left(",
    "\\tan ",
    "\\ln ",
    "\\log_{",
    "\\log_{2}",
    "\\exp ",
    "\\arcsin ",
    "\\sinh ",
    "\\operatorname{abs}",
    "\\operatorname{mean}\\left(",
    "\\operatorname{",
    "\\operatorname{floor}",
    "\\operatorname{mod}\\left(",
    "\\operatorname{gcd}\\left(",
    "\\operatorname{nCr}\\left(",
    "\\operatorname{round}",
    "\\operatorname{sign}",
    "\\int_{0}^{1}",
    "\\int_{",
    "dx",
    "\\sum_{n=1}^{10}",
    "\\sum_{n=",
    "\\prod_{n=1}^{5}",
    "\\frac{d}{dx}",
    " ",
    "\\ ",
    "\\",
    "\\unknown",
    "²",
    "√",
    "½",
    "π",
    "≤",
    "∫",
    "😀",
    "é",
    "\u{0}",
    "\u{200b}",
    "漢",
    "\\min\\left(",
    "\\max\\left(",
    "\\operatorname{stdev}\\left(",
    "\\operatorname{total}\\left(",
];

const ROWS: &[&str] = &[
    "x^{2}-9=0",
    "\\frac{5}{3210}x+1.2=x^{2}-4x",
    "k=2.5",
    "3k+2",
    "L=\\left[1,2,3\\right]",
    "L^{2}",
    "f\\left(x\\right)=x^{2}-4",
    "f\\left(3\\right)",
    "x+y=5",
    "x-y=1",
    "\\sin\\left(10x\\right)=0",
    "\\left|x-1\\right|\\le 2",
    "\\int_{0}^{1}x^{2}dx",
    "\\sum_{n=1}^{10}n^{2}",
    "x^{9}-4x^{5}+e^{x}=3",
    "9^{9^{9}}",
    "\\frac{8}{0}",
    "\\sqrt{x}",
    "y=2x+1",
    "R=\\frac{v^{2}\\sin\\left(2a\\right)}{g}",
    "\\operatorname{median}\\left(L\\right)",
    "x^{2}\\ge 9",
    "a_{1}+b=2",
    "\\cos\\left(x^{x}\\right)=x^{-20}",
    "\\ln\\left(x\\right)+\\ln\\left(x-1\\right)=2",
    "\\sqrt{x+3}=x-3",
    "\\left[1,...,12\\right]",
    "\\frac{d}{dx}x^{3}",
    "2^{x}=3^{x-1}",
    "-3<x<4",
];

fn text(chance: &mut Chance) -> String {
    let mut out = match chance.below(4) {
        0 => String::new(),
        _ => chance.pick(ROWS).to_string(),
    };
    for _ in 0..chance.below(if out.is_empty() { 14 } else { 4 }) {
        let places: Vec<usize> = out
            .char_indices()
            .map(|(at, _)| at)
            .chain([out.len()])
            .collect();
        let at = places[chance.below(places.len())];
        match chance.below(5) {
            0 if at < out.len() => {
                out.remove(at);
            }
            1 if at < out.len() => {
                let end = places[chance.below(places.len())];
                out.replace_range(at.min(end)..at.max(end), "");
            }
            2 => {
                let copy = out.clone();
                out.insert_str(at, &copy);
            }
            _ => out.insert_str(at, chance.pick(PIECES)),
        }
    }
    if chance.below(400) == 0 {
        out = out.repeat(1 + chance.below(60));
    }
    if chance.below(900) == 0 {
        let open = chance.pick(&[
            "\\left(",
            "\\sqrt{",
            "^{",
            "-",
            "\\frac{1}{",
            "\\sin ",
            "|",
            "[",
            "!",
        ]);
        out = open.repeat(1 + chance.below(3000)) + &out;
    }
    out
}

/// Feeds the engine with random and broken rows for the given number of minutes.
fn main() {
    let number = |place: usize, other: f64| {
        std::env::args()
            .nth(place)
            .and_then(|text| text.parse().ok())
            .unwrap_or(other)
    };
    let (minutes, seed) = (number(1, 1.0), number(2, 1.0) as u64);
    let end = Instant::now() + Duration::from_secs_f64(minutes * 60.0);
    let kinds: Mutex<BTreeMap<String, usize>> = Mutex::default();
    let (count, crashes, late) = (AtomicU64::new(0), AtomicUsize::new(0), AtomicUsize::new(0));
    std::panic::set_hook(Box::new(|_| {}));
    // What each thread works on, so that a row without an end can be named.
    let current: [Mutex<Work>; 3] = Default::default();
    std::thread::scope(|scope| {
        for thread in 0..3u64 {
            let (kinds, count, crashes, late, current) =
                (&kinds, &count, &crashes, &late, &current[thread as usize]);
            let work = move || {
                let mut chance = Chance(
                    seed.wrapping_mul(0x9E37_79B9_7F4A_7C15)
                        ^ (thread + 1).wrapping_mul(0xD1B5_4A32_D192_ED03)
                        | 1,
                );
                while Instant::now() < end {
                    let mut above = Above::default();
                    let mut sheet = Vec::new();
                    for id in 0..=chance.below(5) as u64 {
                        let text = text(&mut chance);
                        let limit = Duration::from_millis(250);
                        let begin = Instant::now();
                        sheet.push(text.clone());
                        *current.lock().expect("no panic here") = Some((begin, sheet.clone()));
                        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                            let pasted = paste(&text);
                            let stop = Stop::after(limit);
                            let degrees = id % 2 == 1;
                            let row = Row {
                                id,
                                above: &above,
                                degrees,
                                stop: &stop,
                            };
                            let from = if id == 3 {
                                pasted.first().cloned().unwrap_or_default()
                            } else {
                                text.clone()
                            };
                            match row.read(&from) {
                                Ok(Some(statement)) => row.outcome(&statement).ok(),
                                _ => None,
                            }
                        }));
                        let time = begin.elapsed();
                        *current.lock().expect("no panic here") = None;
                        count.fetch_add(1, Ordering::Relaxed);
                        if time > limit + Duration::from_millis(40)
                            && late.fetch_add(1, Ordering::Relaxed) < 20
                        {
                            println!("LATE {:.0} ms: {:.300}", time.as_secs_f64() * 1000.0, text);
                        }
                        match result {
                            Err(reason) => {
                                let why = reason.downcast_ref::<String>().cloned().or_else(|| {
                                    reason.downcast_ref::<&str>().map(ToString::to_string)
                                });
                                if crashes.fetch_add(1, Ordering::Relaxed) < 40 {
                                    println!("CRASH {}: {:.300}", why.unwrap_or_default(), text);
                                }
                            }
                            Ok(Some((outcome, effect))) => {
                                let kind = format!("{:?}", outcome.answer);
                                let kind = if kind.starts_with("Word") {
                                    kind
                                } else {
                                    kind.split([' ', '(']).next().unwrap_or("").to_string()
                                };
                                *kinds
                                    .lock()
                                    .expect("no panic here")
                                    .entry(kind)
                                    .or_default() += 1;
                                above.apply(&effect);
                            }
                            Ok(None) => {
                                *kinds
                                    .lock()
                                    .expect("no panic here")
                                    .entry("cannot be read".into())
                                    .or_default() += 1
                            }
                        }
                    }
                }
            };
            std::thread::Builder::new()
                .stack_size(16 << 20)
                .spawn_scoped(scope, work)
                .expect("a thread");
        }
        scope.spawn(|| {
            while Instant::now() < end + Duration::from_secs(3) {
                std::thread::sleep(Duration::from_millis(500));
                for place in &current {
                    if let Some((begin, sheet)) = &*place.lock().expect("no panic here")
                        && begin.elapsed() > Duration::from_secs(4)
                    {
                        println!("ENDLESS {sheet:?}");
                        std::process::exit(2);
                    }
                }
            }
        });
        // The whole sheet with its own threads, edited faster than it can calculate.
        scope.spawn(|| {
            let mut chance = Chance(seed.wrapping_mul(77) | 1);
            let math = Math::new(|_| {});
            let mut lines: Vec<Line> = Vec::new();
            let mut change = 0;
            while Instant::now() < end {
                change += 1;
                let id = chance.below(30) as u64;
                match lines.iter().position(|line| line.id == id) {
                    Some(place) if chance.below(3) == 0 => {
                        lines.remove(place);
                    }
                    Some(place) => lines[place].text = text(&mut chance),
                    None => {
                        let place = chance.below(lines.len() + 1);
                        lines.insert(
                            place,
                            Line {
                                id,
                                text: text(&mut chance),
                            },
                        );
                    }
                }
                math.set(lines.clone(), change % 7 == 0, change);
                std::thread::sleep(Duration::from_millis(chance.below(12) as u64));
            }
        });
    });
    println!(
        "{} rows, {} crashes, {} late",
        count.load(Ordering::Relaxed),
        crashes.load(Ordering::Relaxed),
        late.load(Ordering::Relaxed)
    );
    for (kind, count) in kinds.into_inner().expect("no panic") {
        println!("  {kind:<24} {count}");
    }
    std::process::exit(i32::from(
        crashes.load(Ordering::Relaxed) + late.load(Ordering::Relaxed) > 0,
    ));
}
