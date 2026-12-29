use engine::{Above, Row, Stop, Trouble, paste};
use std::sync::atomic::Ordering;
use std::thread::{sleep, spawn};
use std::time::{Duration, Instant};

const SLOW: &[&str] = &[
    "\\sum_{n=1}^{9999999}\\sin\\left(n^{2}\\right)",
    "\\sum_{n=1}^{9999999}\\frac{1}{n^{2}}",
    "\\prod_{n=1}^{9999999}\\left(1+\\frac{1}{n^{3}}\\right)",
    "20000!/19998!",
    "nCr(39000, 19000)",
    "9999^9999",
    "(1+1/7)^(9999)",
    "sin(e^(20000))",
    "(x+1)^(100) = (x-2)^(99) + 3",
    "(x+a+b+c+π+√2+√3+√5)^(40) = 7",
    "(x^2+√2 x+√3 y+π)^(30) = x",
    "x^(100) - 7x^(51) + 3x^(17) = 11",
    "sin(20x)^(9) + cos(33x)^(8) = 1/3",
    "sin(20x + 1)^(5) + cos(33x)^(4) = 1/3",
    "sin(x^2) = 0",
    "sin(1/x) = 0",
    "sin(e^x) = 0",
    "cos(x^x) = x^(-20)",
    "x^9 - 4x^5 + e^x + arctan(x) + tanh(x) + ln(x) = 3",
    "\\int_{0}^{100}\\sin\\left(x^{2}\\right)\\cdot e^{\\cos\\left(7x\\right)}dx",
    "\\int_{0}^{\\infty}\\frac{\\sin\\left(x\\right)}{x^{2}+1}dx",
    "\\int_{0}^{1}\\sqrt{x}\\ln\\left(x\\right)\\cos\\left(40x\\right)dx",
    "stdev([1,...,9999])",
    "median([1,...,9999])",
    "[1,...,9999]^(2/3)",
    "floor(√(10^(300)+1))",
    "√2·√3-√6 = x",
    "|x-1|+|x-2|+|x-3|+|x-4|+|x-5|+|x-6| = 30",
    "√(x+1)+√(x+2)+√(x+3)+√(x+4) = 11",
    "sin(3x)+cos(7x) > 1/9",
    "x^6-5x^5+3x^3 < sin(x)",
    "\\frac{d}{dx}x^{3}\\frac{d}{dx}x^{3}\\frac{d}{dx}x^{3}\\frac{d}{dx}x^{3}\\frac{d}{dx}x^{3}\\frac{d}{dx}x^{3}\\frac{d}{dx}x^{3}\\frac{d}{dx}x^{3}\\frac{d}{dx}x^{3}\\frac{d}{dx}x^{3}\\frac{d}{dx}x^{3}\\frac{d}{dx}x^{3}\\frac{d}{dx}x^{3}\\frac{d}{dx}x^{3}\\frac{d}{dx}x^{3}\\frac{d}{dx}x^{3}\\frac{d}{dx}x^{3}\\frac{d}{dx}x^{3}\\frac{d}{dx}x^{3}\\frac{d}{dx}x^{3}\\frac{d}{dx}x^{3}\\frac{d}{dx}x^{3}\\frac{d}{dx}x^{3}\\frac{d}{dx}x^{3}",
    "√(√(√(√(√(√(√(√(√(√(√(√(√(√(√(√(√(√(√(√(x)))))))))))))))))))) = 1/3",
];

#[test]
fn a_calculation_ends_within_five_milliseconds_mr28() {
    let mut slowest = (0.0f64, "");
    for text in SLOW {
        let latex = if text.contains('\\') {
            (*text).to_string()
        } else {
            paste(text).concat()
        };
        for wait in [0, 1, 3, 7, 13, 29, 61, 140] {
            let stop = Stop::after(Duration::from_secs(20));
            let switch = stop.switch();
            let canceler = spawn(move || {
                sleep(Duration::from_millis(wait));
                switch.store(true, Ordering::Relaxed);
                Instant::now()
            });
            let above = Above::default();
            let row = Row {
                id: 0,
                above: &above,
                degrees: false,
                stop: &stop,
            };
            let statement = row.read(&latex).unwrap().unwrap();
            let result = row.outcome(&statement);
            let end = Instant::now();
            let canceled = canceler.join().unwrap();
            if matches!(result, Err(Trouble::Canceled)) {
                let time = end.saturating_duration_since(canceled).as_secs_f64() * 1000.0;
                if time > 2.0 {
                    println!("{time:.1} ms after {wait} ms: {text}");
                }
                if time > slowest.0 {
                    slowest = (time, text);
                }
            }
        }
    }
    println!("slowest end {:.2} ms: {}", slowest.0, slowest.1);
    assert!(slowest.0 < 5.0, "{slowest:?}");
}
