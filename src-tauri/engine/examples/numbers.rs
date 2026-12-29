use engine::{Fraction, Interval, Point};
use std::io::BufRead;

/// Answers lines such as "exp 3/7 200" with the ends of the interval, for a comparison with other programs.
fn main() {
    for line in std::io::stdin().lock().lines() {
        let line = line.expect("a line");
        let parts: Vec<&str> = line.split(' ').collect();
        let number = |text: &str| {
            let (top, bottom) = text.split_once('/').unwrap_or((text, "1"));
            Fraction::new(
                top.parse().expect("a number"),
                bottom.parse().expect("a number"),
            )
        };
        let p: u32 = parts[2].parse().expect("digits");
        let x = Interval::of_fraction(&number(parts[1]), p);
        let result = match parts[0] {
            "exp" => x.exp(p),
            "ln" => x.ln(p),
            "sin" => x.sin_cos(p).map(|both| both.0),
            "cos" => x.sin_cos(p).map(|both| both.1),
            "atan" => Ok(x.atan(p)),
            "sqrt" => Ok(x.root(2, p)),
            "cbrt" => Ok(x.root(3, p)),
            "pow" => x.power(u64::from(p) % 60, p),
            _ => x.inverse(p),
        };
        let show = |point: &Point| point.to_fraction().to_string();
        match result {
            Ok(found) => println!("{} {}", show(&found.low), show(&found.high)),
            Err(trouble) => println!("{trouble:?}"),
        }
    }
}
