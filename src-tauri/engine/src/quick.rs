use crate::float::Point;
use crate::number::{Fraction, to_i64};
use crate::read::Name;
use crate::stop::{Stop, over_soon};
use crate::tree::{E, Op, X};
use crate::value::Attempt;
use std::collections::HashMap;
use std::f64::consts::PI;
use std::sync::Arc;

/// Numbers from low to high, rounded outwards. It is fast, and it still never loses a value.
#[derive(Clone, Copy, Debug)]
pub struct Range {
    pub low: f64,
    pub high: f64,
}

const ALL: Range = Range {
    low: f64::NEG_INFINITY,
    high: f64::INFINITY,
};
const ZERO: Range = Range {
    low: 0.0,
    high: 0.0,
};
const ONE: Range = Range {
    low: 1.0,
    high: 1.0,
};

fn down(x: f64) -> f64 {
    if x == f64::INFINITY {
        f64::MAX
    } else {
        x.next_down()
    }
}

fn up(x: f64) -> f64 {
    if x == f64::NEG_INFINITY {
        f64::MIN
    } else {
        x.next_up()
    }
}

/// Room for the errors of the functions of the system, which stay far below this.
fn wide(low: f64, high: f64) -> Range {
    let room = |x: f64| x.abs() * 2e-15 + 1e-300;
    Range {
        low: down(low - room(low)),
        high: up(high + room(high)),
    }
}

fn times(a: f64, b: f64) -> f64 {
    if a == 0.0 || b == 0.0 { 0.0 } else { a * b }
}

impl Range {
    pub fn new(low: f64, high: f64) -> Self {
        Self { low, high }
    }

    pub fn at(x: f64) -> Self {
        Self { low: x, high: x }
    }

    pub fn of(low: &Point, high: &Point) -> Self {
        let edge = |point: &Point| point.estimate();
        let (a, b) = (edge(low), edge(high));
        if low == high && a.is_finite() && Point::from_f64(a) == *low {
            Self::at(a)
        } else {
            wide(a, b)
        }
    }

    pub fn has(&self, x: f64) -> bool {
        self.low <= x && x <= self.high
    }

    pub fn has_zero(&self) -> bool {
        self.has(0.0)
    }

    pub fn width(&self) -> f64 {
        self.high - self.low
    }

    pub fn middle(&self) -> f64 {
        self.low + (self.high - self.low) / 2.0
    }

    pub fn meet(&self, other: Self) -> Option<Self> {
        let both = Self {
            low: self.low.max(other.low),
            high: self.high.min(other.high),
        };
        (both.low <= both.high).then_some(both)
    }

    fn join(&self, other: Self) -> Self {
        Self {
            low: self.low.min(other.low),
            high: self.high.max(other.high),
        }
    }

    fn neg(self) -> Self {
        Self {
            low: -self.high,
            high: -self.low,
        }
    }

    pub fn add(self, other: Self) -> Self {
        let exact = |x: f64, y: f64| x == 0.0 || y == 0.0;
        let low = self.low + other.low;
        let high = self.high + other.high;
        Self {
            low: if low.is_nan() {
                f64::NEG_INFINITY
            } else if exact(self.low, other.low) {
                low
            } else {
                down(low)
            },
            high: if high.is_nan() {
                f64::INFINITY
            } else if exact(self.high, other.high) {
                high
            } else {
                up(high)
            },
        }
    }

    pub fn sub(self, other: Self) -> Self {
        self.add(other.neg())
    }

    pub fn mul(self, other: Self) -> Self {
        let products = [
            times(self.low, other.low),
            times(self.low, other.high),
            times(self.high, other.low),
            times(self.high, other.high),
        ];
        let low = products.iter().copied().fold(f64::INFINITY, f64::min);
        let high = products.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        Self {
            low: if low == 0.0 { low } else { down(low) },
            high: if high == 0.0 { high } else { up(high) },
        }
        .kept_zero(self, other)
    }

    /// A product that is exactly zero stays exactly zero.
    fn kept_zero(self, one: Self, two: Self) -> Self {
        let zero = |range: Self| range.low == 0.0 && range.high == 0.0;
        if zero(one) || zero(two) { ZERO } else { self }
    }

    fn inverse(self) -> Option<Self> {
        if self.low == 0.0 && self.high == 0.0 {
            return None;
        }
        if self.low < 0.0 && self.high > 0.0 {
            return Some(ALL);
        }
        let low = if self.high == 0.0 {
            f64::NEG_INFINITY
        } else {
            down(1.0 / self.high)
        };
        let high = if self.low == 0.0 {
            f64::INFINITY
        } else {
            up(1.0 / self.low)
        };
        Some(Self { low, high })
    }

    fn whole_power(self, n: i64) -> Option<Self> {
        if n == 0 {
            return Some(ONE);
        }
        if n < 0 {
            return self.inverse()?.whole_power(n.checked_neg()?);
        }
        let power = |x: f64| x.powf(n as f64);
        if n % 2 == 1 {
            return Some(wide(power(self.low), power(self.high)));
        }
        let (low, high) = if self.has_zero() {
            (0.0, self.low.abs().max(self.high))
        } else {
            (
                self.low.abs().min(self.high.abs()),
                self.low.abs().max(self.high.abs()),
            )
        };
        let result = wide(power(low), power(high));
        Some(Self {
            low: result.low.max(0.0),
            high: result.high,
        })
    }

    fn exp(self) -> Self {
        let result = wide(self.low.exp(), self.high.exp());
        Self {
            low: result.low.max(0.0),
            high: result.high,
        }
    }

    fn wave(self, cos: bool) -> Self {
        if !(self.low.abs() < 1e12 && self.high.abs() < 1e12) || self.width() >= 6.3 {
            return Self {
                low: -1.0,
                high: 1.0,
            };
        }
        let shift = if cos { 0.0 } else { 0.25 };
        let turn = |x: f64| x / (2.0 * PI) - shift;
        let room = 1e-3f64.min(1e-14 * (self.low.abs().max(self.high.abs()) + 1.0));
        let meets = |offset: f64| {
            let (low, high) = (
                turn(self.low) - offset - room,
                turn(self.high) - offset + room,
            );
            high.floor() > low.floor() || low == low.floor()
        };
        let value = |x: f64| if cos { x.cos() } else { x.sin() };
        let (a, b) = (value(self.low), value(self.high));
        let result = wide(a.min(b) - 1e-16, a.max(b) + 1e-16);
        Self {
            low: if meets(0.5) {
                -1.0
            } else {
                result.low.max(-1.0)
            },
            high: if meets(0.0) {
                1.0
            } else {
                result.high.min(1.0)
            },
        }
    }
}

/// The value with its first and second slope on a whole stretch.
#[derive(Clone, Copy, Debug)]
pub struct Jet {
    pub value: Range,
    pub first: Range,
    pub second: Range,
    /// Whether the value exists everywhere on the stretch and has no jump there.
    pub sure: bool,
}

#[derive(Debug)]
enum Step {
    Constant(Range),
    Letter,
    /// The second letter, which stands still while the slopes of the first one are taken.
    Other,
    Sum(Vec<usize>),
    Product(Vec<usize>),
    Whole(usize, i64),
    Part(usize, i64, i64),
    Exp(usize),
    Power(usize, usize),
    Call(Op, usize),
    Where(usize, usize),
}

/// A formula with one or two letters, ready to be calculated many times.
#[derive(Debug)]
pub struct Quick(Vec<Step>);

struct Builder<'a> {
    name: &'a Name,
    other: Option<&'a Name>,
    stop: &'a Stop,
    steps: Vec<Step>,
    known: HashMap<*const E, usize>,
}

impl Builder<'_> {
    fn constant(&self, x: &X) -> Option<Range> {
        let mut attempt = Attempt::new(80, self.stop);
        let value = attempt.value(x).ok()?.interval(80);
        Some(Range::of(&value.low, &value.high))
    }

    fn put(&mut self, x: &X) -> Option<usize> {
        if over_soon() {
            return None;
        }
        if let Some(place) = self.known.get(&Arc::as_ptr(x)) {
            return Some(*place);
        }
        let step = if !x.has(self.name) && !self.other.is_some_and(|other| x.has(other)) {
            Step::Constant(match &**x {
                E::Number(value) if value.is_whole() && value.top().bits() < 53 => {
                    Range::at(value.to_i64()? as f64)
                }
                _ => self.constant(x)?,
            })
        } else {
            match &**x {
                E::Letter(name) if name == self.name => Step::Letter,
                E::Letter(_) => Step::Other,
                E::Sum(parts) => Step::Sum(
                    parts
                        .iter()
                        .map(|part| self.put(part))
                        .collect::<Option<_>>()?,
                ),
                E::Product(parts) => Step::Product(
                    parts
                        .iter()
                        .map(|part| self.put(part))
                        .collect::<Option<_>>()?,
                ),
                E::Power(base, exponent) => match (&**base, &**exponent) {
                    (E::Euler, _) => Step::Exp(self.put(exponent)?),
                    (_, E::Number(value)) => self.fixed_power(base, value)?,
                    _ => Step::Power(self.put(base)?, self.put(exponent)?),
                },
                E::Call(Op::Factorial, _) => return None,
                E::Call(op, inner) => Step::Call(*op, self.put(inner)?),
                E::Where(one, two) => Step::Where(self.put(one)?, self.put(two)?),
                _ => return None,
            }
        };
        self.steps.push(step);
        self.known.insert(Arc::as_ptr(x), self.steps.len() - 1);
        Some(self.steps.len() - 1)
    }

    fn fixed_power(&mut self, base: &X, value: &Fraction) -> Option<Step> {
        let (top, bottom) = (to_i64(value.top())?, to_i64(value.bottom())?);
        if top.abs() > 1 << 40 || bottom > 1 << 40 {
            return None;
        }
        let base = self.put(base)?;
        Some(if bottom == 1 {
            Step::Whole(base, top)
        } else {
            Step::Part(base, top, bottom)
        })
    }
}

impl Jet {
    fn constant(value: Range) -> Self {
        Self {
            value,
            first: ZERO,
            second: ZERO,
            sure: true,
        }
    }

    /// The chain rule for a function with the given value and slopes.
    fn through(self, value: Range, first: Range, second: Range, sure: bool) -> Self {
        Self {
            value,
            first: first.mul(self.first),
            second: second
                .mul(self.first.whole_power(2).unwrap_or(ALL))
                .add(first.mul(self.second)),
            sure: sure && self.sure,
        }
    }

    fn mul(self, other: Self) -> Self {
        let two = Range::at(2.0);
        Self {
            value: self.value.mul(other.value),
            first: self.first.mul(other.value).add(self.value.mul(other.first)),
            second: self
                .second
                .mul(other.value)
                .add(two.mul(self.first).mul(other.first))
                .add(self.value.mul(other.second)),
            sure: self.sure && other.sure,
        }
    }

    fn part(self, top: i64, bottom: i64) -> Option<Self> {
        let exponent = wide(top as f64 / bottom as f64, top as f64 / bottom as f64);
        let odd = bottom % 2 == 1;
        let power = |x: Range, less: i64| -> Range {
            let by = top - less * bottom;
            let end = |x: f64| x.powf(by as f64 / bottom as f64);
            let (a, b) = (end(x.low), end(x.high));
            let result = wide(a.min(b), a.max(b));
            Range {
                low: result.low.max(0.0),
                high: result.high,
            }
        };
        let all = |x: Range, minus: bool| {
            let sign = |range: Range, less: i64| {
                if minus && (top - less * bottom) % 2 != 0 {
                    range.neg()
                } else {
                    range
                }
            };
            let one = sign(power(x, 1), 1);
            let two = sign(power(x, 2), 2);
            let less = exponent.sub(ONE);
            (
                sign(power(x, 0), 0),
                exponent.mul(one),
                exponent.mul(less).mul(two),
            )
        };
        let positive = self.value.meet(Range::new(0.0, f64::INFINITY));
        let negative = self
            .value
            .meet(Range::new(f64::NEG_INFINITY, 0.0))
            .filter(|_| odd);
        let sure =
            if odd { true } else { self.value.low >= 0.0 } && (top > 0 || !self.value.has_zero());
        let parts = match (
            positive.map(|x| all(x, false)),
            negative.map(|x| all(x.neg(), true)),
        ) {
            (Some(a), Some(b)) => (a.0.join(b.0), a.1.join(b.1), a.2.join(b.2)),
            (Some(a), None) | (None, Some(a)) => a,
            (None, None) => return None,
        };
        Some(self.through(parts.0, parts.1, parts.2, sure))
    }

    fn ln(self) -> Option<Self> {
        let x = self
            .value
            .meet(Range::new(0.0, f64::INFINITY))
            .filter(|x| x.high > 0.0)?;
        let end = |x: f64| if x == 0.0 { f64::NEG_INFINITY } else { x.ln() };
        let value = wide(end(x.low) - 1e-16, end(x.high) + 1e-16);
        let one = x.inverse()?;
        let one = Range {
            low: one.low.max(0.0),
            high: one.high,
        };
        Some(self.through(value, one, one.whole_power(2)?.neg(), self.value.low > 0.0))
    }

    fn exp(self) -> Self {
        let value = self.value.exp();
        self.through(value, value, value, true)
    }

    fn call(self, op: Op) -> Option<Self> {
        let x = self.value;
        let square = |x: Range| x.whole_power(2).unwrap_or(ALL);
        Some(match op {
            Op::Sin => {
                let (sin, cos) = (x.wave(false), x.wave(true));
                self.through(sin, cos, sin.neg(), true)
            }
            Op::Cos => {
                let (sin, cos) = (x.wave(false), x.wave(true));
                self.through(cos, sin.neg(), cos.neg(), true)
            }
            Op::Tan => {
                let cos = x.wave(true);
                if cos.has_zero() {
                    return Some(self.through(ALL, Range::new(1.0, f64::INFINITY), ALL, false));
                }
                let value = wide(x.low.tan(), x.high.tan());
                let first = ONE.add(square(value));
                self.through(value, first, Range::at(2.0).mul(value).mul(first), true)
            }
            Op::Asin | Op::Acos => {
                let inside = x.meet(Range::new(-1.0, 1.0))?;
                let sure = x.low >= -1.0 && x.high <= 1.0;
                let height = ONE.sub(square(inside));
                let height = Range {
                    low: height.low.max(0.0),
                    high: height.high.min(1.0),
                };
                let end = |x: f64| {
                    if x == 0.0 {
                        f64::INFINITY
                    } else {
                        up(1.0 / x.sqrt())
                    }
                };
                let first = Range {
                    low: down(1.0 / height.high.sqrt()),
                    high: end(height.low),
                };
                let second = inside.mul(first.whole_power(3)?);
                if op == Op::Asin {
                    let value = wide(inside.low.asin(), inside.high.asin());
                    self.through(value, first, second, sure)
                } else {
                    let value = wide(inside.high.acos(), inside.low.acos());
                    self.through(value, first.neg(), second.neg(), sure)
                }
            }
            Op::Atan => {
                let first = ONE.add(square(x)).inverse()?;
                let second = Range::at(-2.0).mul(x).mul(square(first));
                self.through(wide(x.low.atan(), x.high.atan()), first, second, true)
            }
            Op::Sinh | Op::Cosh => {
                let sinh = wide(x.low.sinh(), x.high.sinh());
                let ends = wide(
                    x.low.cosh().min(x.high.cosh()),
                    x.low.cosh().max(x.high.cosh()),
                );
                let cosh = Range {
                    low: if x.has_zero() { 1.0 } else { ends.low.max(1.0) },
                    high: ends.high,
                };
                if op == Op::Sinh {
                    self.through(sinh, cosh, sinh, true)
                } else {
                    self.through(cosh, sinh, cosh, true)
                }
            }
            Op::Tanh => {
                let value = wide(x.low.tanh(), x.high.tanh());
                let first = ONE.sub(square(value));
                self.through(value, first, Range::at(-2.0).mul(value).mul(first), true)
            }
            Op::Ln => return self.ln(),
            Op::Abs => {
                if x.low >= 0.0 {
                    self
                } else if x.high <= 0.0 {
                    self.through(x.neg(), Range::at(-1.0), ZERO, true)
                } else {
                    let value = Range::new(0.0, (-x.low).max(x.high));
                    let result = self.through(value, Range::new(-1.0, 1.0), ZERO, true);
                    Self {
                        second: ALL,
                        ..result
                    }
                }
            }
            Op::Sign => {
                let sign = |x: f64| if x == 0.0 { 0.0 } else { x.signum() };
                let value = Range::new(sign(x.low), sign(x.high));
                let jump = value.width() > 0.0;
                let result = self.through(value, ZERO, ZERO, !jump);
                if jump {
                    Self {
                        first: ALL,
                        second: ALL,
                        ..result
                    }
                } else {
                    result
                }
            }
            Op::Floor => {
                let value = Range::new(x.low.floor(), x.high.floor());
                let jump = value.width() != 0.0;
                let result = self.through(value, ZERO, ZERO, !jump);
                if jump {
                    Self {
                        first: ALL,
                        second: ALL,
                        ..result
                    }
                } else {
                    result
                }
            }
            Op::Factorial => return None,
        })
    }
}

impl Quick {
    pub fn new(x: &X, name: &Name, stop: &Stop) -> Option<Self> {
        Self::of_two(x, name, None, stop)
    }

    pub fn of_two(x: &X, name: &Name, other: Option<&Name>, stop: &Stop) -> Option<Self> {
        let mut builder = Builder {
            name,
            other,
            stop,
            steps: Vec::new(),
            known: HashMap::new(),
        };
        builder.put(x)?;
        (builder.steps.len() < 4000).then_some(Self(builder.steps))
    }

    /// The number of steps, which tells how much memory it needs.
    pub fn length(&self) -> usize {
        self.0.len()
    }

    /// The value on a whole stretch, or nothing if the formula has no value anywhere there.
    pub fn on(&self, x: Range) -> Option<Jet> {
        self.over(x, ZERO)
    }

    /// The value for two whole stretches. The slopes belong to the first letter.
    pub fn over(&self, x: Range, other: Range) -> Option<Jet> {
        if over_soon() {
            return None;
        }
        let mut jets: Vec<Jet> = Vec::with_capacity(self.0.len());
        for step in &self.0 {
            let jet = match step {
                Step::Constant(value) => Jet::constant(*value),
                Step::Letter => Jet {
                    value: x,
                    first: ONE,
                    second: ZERO,
                    sure: true,
                },
                Step::Other => Jet::constant(other),
                Step::Sum(parts) => {
                    let mut sum = Jet::constant(ZERO);
                    for part in parts {
                        let part = jets[*part];
                        sum = Jet {
                            value: sum.value.add(part.value),
                            first: sum.first.add(part.first),
                            second: sum.second.add(part.second),
                            sure: sum.sure && part.sure,
                        };
                    }
                    sum
                }
                Step::Product(parts) => {
                    let mut product = Jet::constant(ONE);
                    for part in parts {
                        product = product.mul(jets[*part]);
                    }
                    product
                }
                Step::Whole(base, n) => {
                    let base = jets[*base];
                    let value = base.value.whole_power(*n)?;
                    let factor = Range::at(*n as f64);
                    let first = if *n == 1 {
                        ONE
                    } else {
                        factor.mul(base.value.whole_power(n - 1).unwrap_or(ALL))
                    };
                    let second = match *n {
                        1 => ZERO,
                        2 => Range::at(2.0),
                        _ => {
                            let factor = Range::at((n * (n - 1)) as f64);
                            factor.mul(base.value.whole_power(n - 2).unwrap_or(ALL))
                        }
                    };
                    base.through(value, first, second, *n > 0 || !base.value.has_zero())
                }
                Step::Part(base, top, bottom) => jets[*base].part(*top, *bottom)?,
                Step::Exp(inner) => jets[*inner].exp(),
                Step::Power(base, exponent) => {
                    let (base, exponent) = (jets[*base], jets[*exponent]);
                    // At zero and below, single values can exist that the rule with ln does not know.
                    if base.value.low <= 0.0 {
                        Jet {
                            value: ALL,
                            first: ALL,
                            second: ALL,
                            sure: false,
                        }
                    } else {
                        exponent.mul(base.ln()?).exp()
                    }
                }
                Step::Call(op, inner) => jets[*inner].call(*op)?,
                Step::Where(one, two) => {
                    let sure = jets[*one].sure && jets[*two].sure;
                    Jet { sure, ..jets[*one] }
                }
            };
            if jet.value.low.is_nan() || jet.value.high.is_nan() {
                jets.push(Jet {
                    value: ALL,
                    first: ALL,
                    second: ALL,
                    sure: false,
                });
            } else {
                let safe = |range: Range| {
                    if range.low.is_nan() || range.high.is_nan() {
                        ALL
                    } else {
                        range
                    }
                };
                jets.push(Jet {
                    first: safe(jet.first),
                    second: safe(jet.second),
                    ..jet
                });
            }
        }
        jets.pop()
    }

    /// The value at one point as fast as possible, or no number where the formula has none.
    pub fn at(&self, x: f64, other: f64, values: &mut Vec<f64>) -> f64 {
        values.clear();
        for step in &self.0 {
            let value = match step {
                Step::Constant(value) => value.middle(),
                Step::Letter => x,
                Step::Other => other,
                Step::Sum(parts) => parts.iter().map(|part| values[*part]).sum(),
                Step::Product(parts) => parts.iter().map(|part| values[*part]).product(),
                Step::Whole(base, n) => match i32::try_from(*n) {
                    Ok(n) => values[*base].powi(n),
                    Err(_) => values[*base].powf(*n as f64),
                },
                Step::Part(base, top, bottom) => {
                    let base = values[*base];
                    let size = base.abs().powf(*top as f64 / *bottom as f64);
                    match (base < 0.0, bottom % 2 == 1, top % 2 == 0) {
                        (false, _, _) | (true, true, true) => size,
                        (true, true, false) => -size,
                        (true, false, _) => f64::NAN,
                    }
                }
                Step::Exp(inner) => values[*inner].exp(),
                Step::Power(base, exponent) => {
                    let (base, exponent) = (values[*base], values[*exponent]);
                    if base > 0.0 || (base == 0.0 && exponent > 0.0) {
                        base.powf(exponent)
                    } else {
                        f64::NAN
                    }
                }
                Step::Call(op, inner) => {
                    let x = values[*inner];
                    match op {
                        Op::Sin => x.sin(),
                        Op::Cos => x.cos(),
                        Op::Tan => x.tan(),
                        Op::Asin => x.asin(),
                        Op::Acos => x.acos(),
                        Op::Atan => x.atan(),
                        Op::Sinh => x.sinh(),
                        Op::Cosh => x.cosh(),
                        Op::Tanh => x.tanh(),
                        Op::Ln if x > 0.0 => x.ln(),
                        Op::Abs => x.abs(),
                        Op::Sign if x == 0.0 => 0.0,
                        Op::Sign => x.signum(),
                        Op::Floor => x.floor(),
                        Op::Ln | Op::Factorial => f64::NAN,
                    }
                }
                Step::Where(one, two) if values[*two].is_nan() => values[*two] + values[*one],
                Step::Where(one, _) => values[*one],
            };
            values.push(if value.is_finite() { value } else { f64::NAN });
        }
        values.pop().unwrap_or(f64::NAN)
    }
}
