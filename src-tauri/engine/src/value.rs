use crate::float::{Digits, Interval, LARGEST, Point, Result, Trouble, digits};
use crate::number::{Fraction, gcd, int, is_zero, multiplied};
use crate::read::{Fold, Name};
use crate::stop::{Stop, over_soon, was_cut};
use crate::tree::{E, Kind, Known, Op, Two, X, with_pi};
use num_bigint::BigInt;

/// From this many bits on, a fraction becomes a number with a known largest error.
const EXACT: u64 = 140_000;
const STEPS: [u32; 9] = [64, 112, 200, 400, 800, 1600, 2600, 3400, 6800];
/// From this step on, more than 1,000 digits are known.
const THOUSAND: u32 = 3400;
/// A number that is still this small after 1,000 digits counts as zero.
const NOTHING: i64 = -3000;
const LONGEST_FOLD: i64 = 10_000_000;
/// Below this power of two, a number is not written out as a fraction any more.
const FARTHEST: i64 = -300_000;

#[derive(Clone, Debug)]
pub enum Value {
    Exact(Fraction),
    Near(Interval),
}

impl Value {
    pub fn interval(&self, p: u32) -> Interval {
        match self {
            Self::Exact(value) => Interval::of_fraction(value, p),
            Self::Near(value) => value.clone(),
        }
    }

    fn sign(&self) -> Option<i32> {
        match self {
            Self::Exact(value) => {
                Some(i32::from(value.is_positive()) - i32::from(value.is_negative()))
            }
            Self::Near(value) => value.sign(),
        }
    }
}

/// One attempt with a certain number of digits.
pub struct Attempt<'a> {
    pub p: u32,
    pub last: bool,
    pub stop: &'a Stop,
    letters: Vec<(Name, Value)>,
}

/// Tries with more and more digits until the answer is certain.
pub fn certain<T>(stop: &Stop, mut work: impl FnMut(&mut Attempt) -> Result<T>) -> Result<T> {
    for p in STEPS {
        let last = p >= THOUSAND;
        let mut attempt = Attempt {
            p,
            last,
            stop,
            letters: Vec::new(),
        };
        let result = work(&mut attempt);
        if was_cut() {
            return Err(Trouble::Canceled);
        }
        match result {
            Err(Trouble::Unsure) => {}
            result => return result,
        }
    }
    Err(Trouble::TooLong)
}

impl<'a> Attempt<'a> {
    pub fn new(p: u32, stop: &'a Stop) -> Self {
        Self {
            p,
            last: false,
            stop,
            letters: Vec::new(),
        }
    }

    pub fn with(&mut self, name: &Name, value: Value) -> &mut Self {
        self.letters.push((name.clone(), value));
        self
    }

    /// Whether the interval counts as zero, because even the last step cannot tell it apart.
    fn nothing(&self, value: &Interval) -> bool {
        self.last && value.has_zero() && value.top() < NOTHING
    }

    pub fn sign(&mut self, x: &X) -> Result<i32> {
        let value = self.value(x)?;
        self.sign_of(&value)
    }

    fn sign_of(&self, value: &Value) -> Result<i32> {
        match value.sign() {
            Some(sign) => Ok(sign),
            None if self.nothing(&value.interval(self.p)) => Ok(0),
            None => Err(Trouble::Unsure),
        }
    }

    /// The whole number that this is, or an error if it lies between two.
    fn whole(&mut self, x: &X) -> Result<BigInt> {
        match self.value(x)? {
            Value::Exact(value) if value.is_whole() => Ok(value.top().clone()),
            Value::Exact(_) => Err(Trouble::Undefined),
            Value::Near(value) => {
                let whole = value.high.floor();
                let point = Point::whole(whole.clone());
                if !value.holds(&point) {
                    return Err(Trouble::Undefined);
                }
                let far = value.sub(&Interval::point(point), self.p);
                if self.nothing(&far) {
                    Ok(whole)
                } else {
                    Err(Trouble::Unsure)
                }
            }
        }
    }

    pub fn value(&mut self, x: &X) -> Result<Value> {
        if self.p > 1000 {
            self.stop.check_now()?;
        }
        self.stop.check()?;
        let p = self.p;
        match &**x {
            E::Number(value) => Ok(Value::Exact(value.clone())),
            E::Pi => Ok(Value::Near(Interval::pi(p))),
            E::Euler => Ok(Value::Near(Interval::e(p))),
            E::Letter(name) => {
                let found = self.letters.iter().rev().find(|(known, _)| known == name);
                found
                    .map(|(_, value)| value.clone())
                    .ok_or(Trouble::Undefined)
            }
            E::Sum(parts) => {
                let mut exact = Fraction::zero();
                let mut near: Option<Interval> = None;
                for part in parts {
                    match self.value(part)? {
                        Value::Exact(value) => exact = &exact + &value,
                        Value::Near(value) => {
                            near = Some(near.map_or(value.clone(), |sum| sum.add(&value, p)))
                        }
                    }
                }
                Ok(match near {
                    None => self.shorter(exact),
                    Some(near) if exact.is_zero() => Value::Near(near),
                    Some(near) => Value::Near(near.add(&Interval::of_fraction(&exact, p), p)),
                })
            }
            E::Product(parts) => {
                let mut exact = Fraction::one();
                let mut near: Option<Interval> = None;
                for part in parts {
                    match self.value(part)? {
                        Value::Exact(value) => {
                            exact = &exact * &value;
                            if exact.bits() > EXACT {
                                let value = Interval::of_fraction(&exact, p);
                                near =
                                    Some(near.map_or(value.clone(), |known| known.mul(&value, p)));
                                exact = Fraction::one();
                            }
                        }
                        Value::Near(value) => {
                            near = Some(near.map_or(value.clone(), |known| known.mul(&value, p)))
                        }
                    }
                }
                match near {
                    None => Ok(Value::Exact(exact)),
                    Some(_) if exact.is_zero() => Ok(Value::Exact(exact)),
                    Some(near) => self.sized(near.mul(&Interval::of_fraction(&exact, p), p)),
                }
            }
            E::Power(base, exponent) => self.power(base, exponent),
            E::Call(op, inner) => self.call(*op, inner),
            E::Pair(two, one, other) => {
                let (one, other) = (self.whole(one)?, self.whole(other)?);
                self.pair(*two, &one, &other)
            }
            E::Fold {
                kind,
                name,
                from,
                to,
                body,
            } => self.fold(*kind, name, from, to, body),
            E::Integral {
                name,
                from,
                to,
                body,
            } => {
                let value = crate::calculus::integral(self, name, from, to, body)?;
                Ok(value)
            }
            E::Where(one, two) => {
                self.value(two)?;
                self.value(one)
            }
            E::Known(known) => self.known(known),
        }
    }

    fn sized(&self, value: Interval) -> Result<Value> {
        if value.top() > LARGEST {
            Err(Trouble::TooLarge)
        } else {
            Ok(Value::Near(value))
        }
    }

    fn shorter(&self, value: Fraction) -> Value {
        if value.bits() > EXACT {
            Value::Near(Interval::of_fraction(&value, self.p))
        } else {
            Value::Exact(value)
        }
    }

    fn known(&mut self, known: &Known) -> Result<Value> {
        let cached = known
            .cache
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone();
        if let Some((p, value)) = cached
            && (p >= self.p || matches!(value, Value::Exact(_)))
        {
            return Ok(value);
        }
        let value = match &known.kind {
            Kind::Value(x) => {
                let letters = std::mem::take(&mut self.letters);
                let value = self.value(x);
                self.letters = letters;
                value?
            }
            Kind::Root {
                formula,
                slope,
                name,
                near,
            } => {
                let near = crate::solve::refine(formula, slope, name, near, self.p, self.stop)?;
                Value::Near(near)
            }
        };
        // Digits that were cut off must never reach the rows below.
        if was_cut() {
            return Err(Trouble::Canceled);
        }
        let mut cache = known
            .cache
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        *cache = Some((self.p, value.clone()));
        Ok(value)
    }

    fn power(&mut self, base: &X, exponent: &X) -> Result<Value> {
        let p = self.p;
        let exponent = self.value(exponent)?;
        if matches!(**base, E::Euler) {
            return match exponent {
                Value::Exact(value) if value.is_zero() => Ok(Value::Exact(Fraction::one())),
                value => self.sized(value.interval(p + 40).exp(p)?),
            };
        }
        let base = self.value(base)?;
        let Value::Exact(exponent) = exponent else {
            return match (&base, self.sign_of(&base)?) {
                (Value::Exact(base), _) if base.is_one() => Ok(Value::Exact(Fraction::one())),
                (_, 0) if self.sign_of(&exponent)? > 0 => Ok(Value::Exact(Fraction::zero())),
                (_, sign) if sign <= 0 => Err(Trouble::Undefined),
                _ => {
                    let exponent = exponent
                        .interval(p)
                        .mul(&base.interval(p).ln(p + 40)?, p + 40);
                    self.sized(exponent.exp(p)?)
                }
            };
        };
        if exponent.is_zero() {
            return Ok(Value::Exact(Fraction::one()));
        }
        if let Value::Exact(base) = &base {
            if base.is_zero() {
                return if exponent.is_negative() {
                    Err(Trouble::Undefined)
                } else {
                    Ok(Value::Exact(Fraction::zero()))
                };
            }
            if base.is_one() {
                return Ok(Value::Exact(Fraction::one()));
            }
            if let (Some(times), Some(n)) = (
                crate::number::to_i64(exponent.top()),
                crate::number::to_i64(exponent.bottom()),
            ) {
                let small =
                    n <= 64 && base.bits().saturating_mul(times.unsigned_abs()) / n as u64 <= EXACT;
                let root = || {
                    if n == 1 {
                        Some(base.clone())
                    } else {
                        base.root(n as u32)
                    }
                };
                if small && let Some(value) = root().and_then(|root| root.power(times)) {
                    return Ok(Value::Exact(value));
                }
            }
        }
        self.near_power(&base, &exponent)
    }

    fn near_power(&mut self, base: &Value, exponent: &Fraction) -> Result<Value> {
        let p = self.p;
        let whole = exponent.is_whole();
        let near = base.interval(p + 8);
        let sign = if whole && !exponent.is_negative() && !matches!(base, Value::Exact(_)) {
            near.sign()
        } else {
            Some(self.sign_of(base)?)
        };
        if sign == Some(0) {
            return if exponent.is_negative() {
                Err(Trouble::Undefined)
            } else {
                Ok(Value::Exact(Fraction::zero()))
            };
        }
        let odd = |value: &BigInt| crate::number::is_odd(value);
        if !whole && sign == Some(-1) && !odd(exponent.bottom()) {
            return Err(Trouble::Undefined);
        }
        let minus = !whole && sign == Some(-1) || whole && sign == Some(-1);
        let changes = minus && odd(exponent.top());
        let size = if sign.is_some() { near.abs() } else { near };
        let bits = exponent.bits();
        let result = match (
            crate::number::to_i64(exponent.top()),
            crate::number::to_i64(exponent.bottom()),
        ) {
            (Some(times), Some(n))
                if bits < 40 && n <= 64 && (n == 1 || n * i64::from(p) < 16_000) =>
            {
                let lower = if n == 1 {
                    size
                } else {
                    size.root(n as u32, p + 8)
                };
                let lower = if times < 0 {
                    lower.inverse(p + 8)?
                } else {
                    lower
                };
                lower.power(times.unsigned_abs(), p)?
            }
            _ if sign.is_none() => return Err(Trouble::Unsure),
            _ => {
                let more = p + 40;
                let times = Interval::of_fraction(exponent, more + bits.min(4000) as u32);
                times.mul(&size.ln(more)?, more).exp(p)?
            }
        };
        self.sized(if changes { result.neg() } else { result })
    }

    fn call(&mut self, op: Op, inner: &X) -> Result<Value> {
        if matches!(op, Op::Sin | Op::Cos | Op::Tan) {
            return self.turning(op, inner);
        }
        let p = self.p;
        let value = self.value(inner)?;
        if let Value::Exact(x) = &value {
            let zero = x.is_zero();
            match op {
                Op::Abs => return Ok(Value::Exact(x.abs())),
                Op::Sign => {
                    return Ok(Value::Exact(Fraction::whole(i64::from(
                        value.sign().unwrap_or(0),
                    ))));
                }
                Op::Floor => return Ok(Value::Exact(Fraction::whole(x.floor()))),
                Op::Asin | Op::Atan | Op::Sinh | Op::Tanh if zero => return Ok(value),
                Op::Cosh if zero => return Ok(Value::Exact(Fraction::one())),
                Op::Ln if x.is_one() => return Ok(Value::Exact(Fraction::zero())),
                _ => {}
            }
        }
        let near = match &value {
            Value::Exact(x) => Interval::of_fraction(x, p + 16),
            Value::Near(x) => x.clone(),
        };
        Ok(match op {
            Op::Abs => Value::Near(near.abs()),
            Op::Sign => Value::Exact(Fraction::whole(i64::from(self.sign_of(&value)?))),
            Op::Floor => {
                let (low, high) = (near.low.floor(), near.high.floor());
                if low != high {
                    let edge = Interval::point(Point::whole(high.clone()));
                    if !self.nothing(&near.sub(&edge, p)) {
                        return Err(Trouble::Unsure);
                    }
                }
                Value::Exact(Fraction::whole(high))
            }
            Op::Ln => {
                if self.sign_of(&value)? <= 0 {
                    return Err(Trouble::Undefined);
                }
                Value::Near(near.ln(p)?)
            }
            Op::Atan => Value::Near(near.atan(p)),
            Op::Asin | Op::Acos => {
                let angle = self.asin(&near)?;
                let half = Interval::pi(p).shift(-1);
                Value::Near(if op == Op::Asin {
                    angle
                } else {
                    half.sub(&angle, p)
                })
            }
            Op::Sinh | Op::Cosh => {
                let (up, down) = (near.exp(p + 8)?, near.neg().exp(p + 8)?);
                let both = if op == Op::Sinh {
                    up.sub(&down, p)
                } else {
                    up.add(&down, p)
                };
                return self.sized(both.shift(-1));
            }
            Op::Tanh => {
                let one = Interval::whole(1);
                let end = |x: &Interval| -> Result<Interval> {
                    let small = x.abs().shift(1).neg().exp(p + 8)?;
                    let value = one.sub(&small, p + 8).div(&one.add(&small, p + 8), p)?;
                    Ok(if x.low.is_negative() {
                        value.neg()
                    } else {
                        value
                    })
                };
                let low = end(&Interval::point(near.low.clone()))?;
                let high = end(&Interval::point(near.high.clone()))?;
                Value::Near(low.join(&high))
            }
            Op::Factorial => {
                let n = self.whole(inner)?;
                return self.factorial(&n);
            }
            Op::Sin | Op::Cos | Op::Tan => return Err(Trouble::Undefined),
        })
    }

    fn asin(&self, x: &Interval) -> Result<Interval> {
        let p = self.p;
        let one = Point::whole(int(1));
        if x.low > one || x.high < one.neg() {
            return Err(Trouble::Undefined);
        }
        let mut x = x.clone();
        if x.high > one || x.low < one.neg() {
            let edge = if x.high > one {
                x.sub(&Interval::whole(1), p)
            } else {
                x.add(&Interval::whole(1), p)
            };
            if !self.nothing(&edge) {
                return Err(Trouble::Unsure);
            }
            x = Interval {
                low: x.low.max(one.neg()),
                high: x.high.min(one.clone()),
            };
        }
        let end = |point: &Point| -> Result<Interval> {
            if point.abs() == one {
                let half = Interval::pi(p).shift(-1);
                return Ok(if point.is_negative() {
                    half.neg()
                } else {
                    half
                });
            }
            let x = Interval::point(point.clone());
            let more = 2 * p + 16;
            let height = Interval::whole(1)
                .sub(&x.mul(&x, 2 * more), 2 * more)
                .root(2, more);
            Ok(x.div(&height, p + 8)?.atan(p))
        };
        let (low, high) = (end(&x.low)?, end(&x.high)?);
        Ok(Interval {
            low: low.low,
            high: high.high,
        })
    }

    fn turning(&mut self, op: Op, inner: &X) -> Result<Value> {
        let p = self.p;
        if let Some((rest, turns)) = with_pi(inner)
            && rest.is_zero()
        {
            let two = Fraction::whole(2);
            let part = &turns - &(&two * &Fraction::whole((&turns / &two).floor()));
            if op == Op::Tan {
                let part = if part >= Fraction::one() {
                    &part - &Fraction::one()
                } else {
                    part.clone()
                };
                for (top, bottom, value) in [
                    (0, 1, Some(0)),
                    (1, 4, Some(1)),
                    (1, 2, None),
                    (3, 4, Some(-1)),
                ] {
                    if part == Fraction::of(top, bottom) {
                        return value
                            .map(|value| Value::Exact(Fraction::whole(value)))
                            .ok_or(Trouble::Undefined);
                    }
                }
            } else {
                let sixth = if op == Op::Sin {
                    &part * &Fraction::whole(6)
                } else {
                    &(&part * &Fraction::whole(6)) + &Fraction::whole(3)
                };
                if let Some(sixth) = sixth.to_i64() {
                    let value = match sixth.rem_euclid(12) {
                        0 | 6 => Some(0),
                        1 | 5 => Some(1),
                        3 => Some(2),
                        7 | 11 => Some(-1),
                        9 => Some(-2),
                        _ => None,
                    };
                    if let Some(value) = value {
                        return Ok(Value::Exact(Fraction::of(value, 2)));
                    }
                }
            }
            let angle = Interval::pi(p + 16).mul(&Interval::of_fraction(&part, p + 16), p + 16);
            return self.turned(op, &angle);
        }
        let angle = match self.value(inner)? {
            Value::Exact(x) if x.is_zero() => {
                return Ok(Value::Exact(Fraction::whole(i64::from(op == Op::Cos))));
            }
            Value::Exact(x) => {
                let far = x.top().bits().saturating_sub(x.bottom().bits());
                Interval::of_fraction(&x, p + 16 + far as u32)
            }
            Value::Near(x) => x,
        };
        self.turned(op, &angle)
    }

    fn turned(&self, op: Op, angle: &Interval) -> Result<Value> {
        let p = self.p;
        let (sin, cos) = angle.sin_cos(p + 8)?;
        Ok(Value::Near(match op {
            Op::Sin => sin,
            Op::Cos => cos,
            _ if self.nothing(&cos) => return Err(Trouble::Undefined),
            _ => sin.div(&cos, p)?,
        }))
    }

    fn factorial(&self, n: &BigInt) -> Result<Value> {
        let n = i64::try_from(n).map_err(|_| {
            if n > &int(0) {
                Trouble::TooLarge
            } else {
                Trouble::Undefined
            }
        })?;
        if n < 0 {
            return Err(Trouble::Undefined);
        }
        if n > 40_000 {
            return Err(Trouble::TooLarge);
        }
        Ok(Value::Exact(Fraction::whole(self.falling(1, n)?)))
    }

    /// The product of all whole numbers from low to high.
    fn falling(&self, low: i64, high: i64) -> Result<BigInt> {
        self.stop.check()?;
        if high - low < 16 {
            return Ok((low..=high).fold(int(1), |product, n| product * n));
        }
        let middle = low + (high - low) / 2;
        Ok(multiplied(
            &self.falling(low, middle)?,
            &self.falling(middle + 1, high)?,
        ))
    }

    /// The product of numbers, from pairs of about the same length.
    fn joined(&self, factors: &[BigInt]) -> Result<BigInt> {
        self.stop.check()?;
        Ok(match factors {
            [] => int(1),
            [only] => only.clone(),
            _ => {
                let (one, two) = factors.split_at(factors.len() / 2);
                multiplied(&self.joined(one)?, &self.joined(two)?)
            }
        })
    }

    /// n over k without one long division, from its primes or step by step.
    fn choices(&self, n: i64, k: i64) -> Result<BigInt> {
        if n > 1_000_000 {
            return (1..=k).try_fold(int(1), |known, step| {
                self.stop.check()?;
                Ok(known * (n - k + step) / step)
            });
        }
        let mut open = vec![true; n as usize + 1];
        let mut factors = Vec::new();
        for prime in 2..=n {
            if !open[prime as usize] {
                continue;
            }
            self.stop.check()?;
            for other in (prime * prime..=n).step_by(prime as usize) {
                open[other as usize] = false;
            }
            let (mut power, mut times) = (prime, 0);
            while power <= n {
                times += n / power - k / power - (n - k) / power;
                power *= prime;
            }
            if times > 0 {
                factors.push(crate::number::power(&int(prime), times as u64));
            }
        }
        self.joined(&factors)
    }

    fn pair(&self, two: Two, one: &BigInt, other: &BigInt) -> Result<Value> {
        let result = match two {
            Two::Gcd => gcd(one, other),
            Two::Lcm if is_zero(one) || is_zero(other) => int(0),
            Two::Lcm => crate::number::abs(&(one / gcd(one, other) * other)),
            Two::Choose | Two::Permute => {
                let n = i64::try_from(one).map_err(|_| Trouble::TooLarge)?;
                if n < 0 {
                    return Err(Trouble::Undefined);
                }
                if crate::number::negative(other) || other > one {
                    return Ok(Value::Exact(Fraction::zero()));
                }
                let mut k = i64::try_from(other).map_err(|_| Trouble::TooLarge)?;
                if two == Two::Choose {
                    k = k.min(n - k);
                }
                if k > 40_000 {
                    return Err(Trouble::TooLarge);
                }
                let least = if two == Two::Choose {
                    n as f64 / k.max(1) as f64
                } else {
                    (n - k + 1) as f64
                };
                if k as f64 * least.log2() > LARGEST as f64 {
                    return Err(Trouble::TooLarge);
                }
                if two == Two::Choose {
                    self.choices(n, k)?
                } else {
                    self.falling(n - k + 1, n)?
                }
            }
        };
        Ok(Value::Exact(Fraction::whole(result)))
    }

    fn fold(&mut self, kind: Fold, name: &Name, from: &X, to: &X, body: &X) -> Result<Value> {
        let (from, to) = (self.whole(from)?, self.whole(to)?);
        let sum = kind == Fold::Sum;
        let first = i64::try_from(&from).map_err(|_| Trouble::TooLong)?;
        let last = i64::try_from(&to).map_err(|_| {
            if to > from {
                Trouble::TooLong
            } else {
                Trouble::Undefined
            }
        })?;
        if last.saturating_sub(first) >= LONGEST_FOLD {
            return Err(Trouble::TooLong);
        }
        let p = self.p + 24;
        let mut exact = if sum {
            Fraction::zero()
        } else {
            Fraction::one()
        };
        let mut near: Option<Interval> = None;
        let place = self.letters.len();
        self.letters
            .push((name.clone(), Value::Exact(Fraction::zero())));
        let mut result = Ok(());
        for n in first..=last {
            self.letters[place].1 = Value::Exact(Fraction::whole(n));
            let value = match self.value(body) {
                Ok(value) => value,
                Err(trouble) => {
                    result = Err(trouble);
                    break;
                }
            };
            let join = |near: &Option<Interval>, value: &Interval| match near {
                None => value.clone(),
                Some(known) if sum => known.add(value, p),
                Some(known) => known.mul(value, p),
            };
            match value {
                Value::Exact(value) => {
                    exact = if sum {
                        &exact + &value
                    } else {
                        &exact * &value
                    };
                    if exact.bits() > if last - first > 2000 { 256 } else { EXACT / 4 } {
                        near = Some(join(&near, &Interval::of_fraction(&exact, p)));
                        exact = if sum {
                            Fraction::zero()
                        } else {
                            Fraction::one()
                        };
                    }
                }
                Value::Near(value) => near = Some(join(&near, &value)),
            }
            if near.as_ref().is_some_and(|value| value.top() > LARGEST) {
                result = Err(Trouble::TooLarge);
                break;
            }
        }
        self.letters.truncate(place);
        result?;
        Ok(match near {
            None => self.shorter(exact),
            Some(near) if sum => Value::Near(near.add(&Interval::of_fraction(&exact, p), p)),
            Some(_) if exact.is_zero() => Value::Exact(exact),
            Some(near) => Value::Near(near.mul(&Interval::of_fraction(&exact, p), p)),
        })
    }
}

/// The sign of a formula without letters. A value that cannot be told from zero counts as zero.
pub fn sign(x: &X, stop: &Stop) -> Result<i32> {
    certain(stop, |attempt| attempt.sign(x))
}

/// An interval with at least the wanted number of right digits.
pub fn near(x: &X, bits: u32, stop: &Stop) -> Result<Interval> {
    certain(stop, |attempt| {
        let value = attempt.value(x)?.interval(attempt.p);
        let fine = value.width().top() <= value.top() - i64::from(bits)
            || value.is_zero()
            || attempt.nothing(&value);
        if fine {
            Ok(value)
        } else {
            Err(Trouble::Unsure)
        }
    })
}

impl Attempt<'_> {
    /// Numbers with very many zeros after the point. Their logarithm gives the place of the first digit.
    fn tiny_digits(&self, near: &Interval, count: u32) -> Result<Digits> {
        let p = self.p + 80;
        let ten = Interval::whole(10).ln(p)?;
        let place = near.abs().ln(p)?.div(&ten, p)?;
        let first = place.low.floor();
        if place.high.floor() != first {
            return Err(Trouble::Unsure);
        }
        let part = place
            .sub(&Interval::point(Point::whole(first.clone())), p)
            .mul(&ten, p)
            .exp(p)?;
        let (low, high) = (
            digits(&part.low.to_fraction(), count),
            digits(&part.high.to_fraction(), count),
        );
        if low != high {
            return Err(Trouble::Unsure);
        }
        let first = i64::try_from(first).map_err(|_| Trouble::TooLarge)? + low.first;
        Ok(Digits {
            negative: near.is_negative(),
            digits: low.digits,
            first,
        })
    }

    pub fn digits(&self, value: &Value, count: u32) -> Result<Digits> {
        let near = match value {
            Value::Exact(value) => return Ok(digits(value, count)),
            Value::Near(near) => near,
        };
        if self.nothing(near) {
            return Ok(digits(&Fraction::zero(), count));
        }
        if near.has_zero() || near.width().top() > near.top() - 4 {
            return Err(Trouble::Unsure);
        }
        if near.top() < FARTHEST {
            return self.tiny_digits(near, count);
        }
        let (low, high) = (
            digits(&near.low.to_fraction(), count),
            digits(&near.high.to_fraction(), count),
        );
        if low == high {
            return Ok(low);
        }
        if !self.last || near.width().top() > near.top() + NOTHING {
            return Err(Trouble::Unsure);
        }
        // The value lies on the border between two roundings, as an exact number does.
        let many = digits(&near.middle(self.p).to_fraction(), 900);
        if over_soon() {
            return Ok(many);
        }
        let text = format!("{}{}", if many.negative { "-" } else { "" }, many.digits);
        let top: BigInt = text.parse().map_err(|_| Trouble::Undefined)?;
        let shift = many.first + 1 - many.digits.len() as i64;
        let exact =
            &Fraction::whole(top) * &Fraction::whole(10).power(shift).ok_or(Trouble::Undefined)?;
        Ok(digits(&exact, count))
    }
}
