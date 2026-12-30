use engine::{Above, Effect, Outcome, Row, Stop, Trouble, paste};

pub const SLOW: &[&str] = &[
    "\\sum_{n=1}^{9999999}\\sin\\left(n^{2}\\right)",
    "\\sum_{n=1}^{9999999}\\frac{1}{n^{2}}",
    "\\prod_{n=1}^{9999999}\\left(1+\\frac{1}{n^{3}}\\right)",
    "20000!/19998!",
    "nCr(39000, 19000)",
    "9999^9999",
    "2^{x} = 3^{x-99991}",
    "x^{2} ≥ 9x^{0.000000001}·2 ≥ 9",
    "x^{-0.001} - x < 23000",
    "\\sqrt{\\sinh\\left(x\\right)+3} = x-3",
    "x^{9} - 4x^{5} + e^{x^{9}-4x^{5}+3x e^{x}} = 3",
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

pub fn latex(text: &str) -> String {
    if text.contains('\\') {
        text.to_string()
    } else {
        paste(text).concat()
    }
}

pub fn outcome(latex: &str, above: &Above, stop: &Stop) -> Result<(Outcome, Effect), Trouble> {
    let row = Row {
        id: 0,
        above,
        degrees: false,
        stop,
    };
    row.outcome(&row.read(latex).unwrap().unwrap())
}
