use engine::{Above, Row, Stop, paste};
use std::time::{Duration, Instant};

const ARITHMETIC: &[&str] = &[
    "3/4 + 1/3",
    "1201 + 210(1010)",
    "5000(1 + 0.045/12)^(12·10)",
    "12·9.81",
    "2^10",
    "√144",
    "√2·√8",
    "5!",
    "nCr(49, 6)",
    "sin(π/6)",
    "cos(1)",
    "ln(20)",
    "log(1000)",
    "e^2",
    "9.81·3.2^2/2",
    "(1+√5)/2",
    "17 mod 5",
    "|3-7|",
    "1/7 + 2/9 - 3/11",
    "2^5000",
    "6.022·10^23/18",
    "arctan(1)·4",
    "cbrt(27)",
    "7/8 + 1/4",
    "√(3^2+4^2)",
    "100·1.05^30",
    "0.1 + 0.2",
    "sinh(1)",
    "gcd(84, 36)",
    "lcm(12, 18)",
    "mean(3, 4, 8)",
    "stdev([2, 4, 4, 4, 5, 5, 7, 9])",
    "floor(7.8)",
    "round(2.345·100)/100",
    "tan(π/5)",
    "30!/28!",
    "(2/3)^5",
    "4^(3/2)",
    "10^(-3)",
    "π·6.4^2",
];

fn time(rows: &str) -> f64 {
    let mut above = Above::default();
    let begin = Instant::now();
    for (id, text) in rows.split(" ; ").enumerate() {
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
        let statement = row
            .read(&latex)
            .unwrap()
            .unwrap_or_else(|| panic!("{text}"));
        let (_, effect) = row.outcome(&statement).unwrap();
        above.apply(&effect);
    }
    begin.elapsed().as_secs_f64() * 1000.0
}

/// 500 typical exercises: 250 calculations and 250 equations from school.
#[test]
fn answers_come_in_time_mr30() {
    let numbers = (0..250).map(|n| {
        let text = ARITHMETIC[n % ARITHMETIC.len()];
        if n < ARITHMETIC.len() {
            text.to_string()
        } else {
            format!("{text} + {n}/7")
        }
    });
    let mut calculations: Vec<f64> = numbers.map(|text| time(&text)).collect();
    let school = [
        "linear",
        "quadratic",
        "factored",
        "fractions",
        "roots",
        "absolute values",
        "exponentials",
        "logarithms",
        "waves",
        "systems",
        "inequalities",
        "polynomial",
    ];
    let lines = include_str!("equations.tsv")
        .lines()
        .map(|line| line.split('\t').collect::<Vec<_>>());
    let mut equations: Vec<f64> = lines
        .filter(|parts| school.contains(&parts[0]))
        .take(250)
        .map(|parts| time(parts[1]))
        .collect();
    for (name, times, limit) in [
        ("arithmetic", &mut calculations, 16.0),
        ("equations", &mut equations, 100.0),
    ] {
        assert_eq!(times.len(), 250);
        times.sort_by(f64::total_cmp);
        println!(
            "{name}: median {:.2} ms, 95 of 100 {:.2} ms, slowest {:.1} ms",
            times[125], times[237], times[249]
        );
        assert!(times[237] <= limit, "{name}: {:.1} ms", times[237]);
    }
}
