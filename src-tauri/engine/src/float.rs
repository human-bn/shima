use crate::number::{Fraction, abs, int, is_zero, multiplied, negative, power, whole_root};
use crate::stop::{over_soon, was_cut};

use num_bigint::BigInt;
use std::cell::RefCell;
use std::cmp::Ordering;

/// Why a calculation has no value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Trouble {
    Undefined,
    TooLarge,
    TooLong,
    Canceled,
    /// The digits do not suffice for a decision. The caller tries again with more.
    Unsure,
}

pub type Result<T> = std::result::Result<T, Trouble>;

/// The largest power of two that an intermediate result may reach.
pub const LARGEST: i64 = 400_000;

/// The exact number m · 2^e.
#[derive(Clone, Debug)]
pub struct Point {
    m: BigInt,
    e: i64,
}

impl Point {
    pub fn new(m: BigInt, e: i64) -> Self {
        if is_zero(&m) {
            Self { m, e: 0 }
        } else {
            Self { m, e }
        }
    }

    pub fn zero() -> Self {
        Self { m: int(0), e: 0 }
    }

    pub fn whole(value: BigInt) -> Self {
        Self::new(value, 0)
    }

    pub fn from_f64(value: f64) -> Self {
        assert!(value.is_finite(), "only finite numbers are points");
        let bits = value.to_bits();
        let exponent = ((bits >> 52) & 0x7ff) as i64;
        let part = (bits & ((1 << 52) - 1)) as i64;
        let (m, e) = if exponent == 0 {
            (part, -1074)
        } else {
            (part | (1 << 52), exponent - 1075)
        };
        let zeros = if m == 0 {
            0
        } else {
            i64::from(m.trailing_zeros())
        };
        Self::new(
            int(if value < 0.0 {
                -(m >> zeros)
            } else {
                m >> zeros
            }),
            e + zeros,
        )
    }

    /// A number nearby, for estimates only.
    pub fn estimate(&self) -> f64 {
        let bits = self.m.bits() as i64;
        let shift = (bits - 60).max(0);
        let m = i64::try_from(&self.m >> shift).unwrap_or(0) as f64;
        let e = (self.e + shift).clamp(-3000, 3000) as i32;
        m * 2f64.powi(e / 2) * 2f64.powi(e - e / 2)
    }

    pub fn is_zero(&self) -> bool {
        is_zero(&self.m)
    }

    pub fn is_negative(&self) -> bool {
        negative(&self.m)
    }

    pub fn is_positive(&self) -> bool {
        !self.is_zero() && !self.is_negative()
    }

    /// The value lies below 2^top. Zero has the smallest top.
    pub fn top(&self) -> i64 {
        if self.is_zero() {
            i64::MIN / 4
        } else {
            self.m.bits() as i64 + self.e
        }
    }

    pub fn round(&self, p: u32, up: bool) -> Self {
        let extra = self.m.bits() as i64 - i64::from(p);
        if extra <= 0 {
            return self.clone();
        }
        let m = if up {
            -(-&self.m >> extra)
        } else {
            &self.m >> extra
        };
        Self::new(m, self.e + extra)
    }

    pub fn neg(&self) -> Self {
        Self {
            m: -&self.m,
            e: self.e,
        }
    }

    pub fn abs(&self) -> Self {
        Self {
            m: abs(&self.m),
            e: self.e,
        }
    }

    pub fn shift(&self, by: i64) -> Self {
        Self::new(self.m.clone(), self.e + by)
    }

    pub fn add(&self, other: &Self, p: u32, up: bool) -> Self {
        if self.is_zero() {
            return other.round(p, up);
        }
        if other.is_zero() {
            return self.round(p, up);
        }
        let (large, low) = if self.top() >= other.top() {
            (self, other)
        } else {
            (other, self)
        };
        if low.top() < large.top() - i64::from(p) - 8 && low.top() < large.e - 2 {
            let lift = (i64::from(p) + 4 - large.m.bits() as i64).max(2);
            let m = &large.m << lift;
            let m = match (low.is_negative(), up) {
                (false, true) => m + 1,
                (true, false) => m - 1,
                _ => m,
            };
            return Self::new(m, large.e - lift).round(p, up);
        }
        let e = self.e.min(other.e);
        let sum = (&self.m << (self.e - e)) + (&other.m << (other.e - e));
        Self::new(sum, e).round(p, up)
    }

    pub fn sub(&self, other: &Self, p: u32, up: bool) -> Self {
        self.add(&other.neg(), p, up)
    }

    pub fn mul(&self, other: &Self, p: u32, up: bool) -> Self {
        Self::new(multiplied(&self.m, &other.m), self.e + other.e).round(p, up)
    }

    pub fn div(&self, other: &Self, p: u32, up: bool) -> Self {
        let lift = (i64::from(p) + 2 + other.m.bits() as i64 - self.m.bits() as i64).max(0);
        let top = &self.m << lift;
        let quotient = crate::number::floor_div(&top, &other.m);
        let exact = multiplied(&quotient, &other.m) == top;
        let m = if up && !exact { quotient + 1 } else { quotient };
        Self::new(m, self.e - lift - other.e).round(p, up)
    }

    /// Whether the number is so large or so close to zero that a fraction would take much memory.
    pub fn is_far(&self) -> bool {
        self.e.abs() > 20_000
    }

    /// The whole number and the power of two whose product it is.
    pub fn parts(&self) -> (&BigInt, i64) {
        (&self.m, self.e)
    }

    pub fn to_fraction(&self) -> Fraction {
        if self.e >= 0 {
            Fraction::whole(&self.m << self.e)
        } else {
            Fraction::halved(self.m.clone(), self.e.unsigned_abs())
        }
    }

    pub fn of_fraction(value: &Fraction, p: u32, up: bool) -> Self {
        Self::whole(value.top().clone()).div(&Self::whole(value.bottom().clone()), p, up)
    }

    pub fn floor(&self) -> BigInt {
        if self.e >= 0 {
            &self.m << self.e
        } else {
            &self.m >> -self.e
        }
    }

    /// The number times 2^w, rounded down.
    fn fixed(&self, w: i64) -> BigInt {
        let shift = self.e + w;
        if shift >= 0 {
            &self.m << shift
        } else {
            &self.m >> -shift
        }
    }
}

impl PartialEq for Point {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for Point {}

impl PartialOrd for Point {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Point {
    fn cmp(&self, other: &Self) -> Ordering {
        let sign = |point: &Self| i32::from(point.is_positive()) - i32::from(point.is_negative());
        let (one, two) = (sign(self), sign(other));
        if one != two || one == 0 {
            return one.cmp(&two);
        }
        let order = self.top().cmp(&other.top());
        if order != Ordering::Equal {
            return if one > 0 { order } else { order.reverse() };
        }
        let e = self.e.min(other.e);
        (&self.m << (self.e - e)).cmp(&(&other.m << (other.e - e)))
    }
}

/// All numbers from low to high. The true value always lies inside.
#[derive(Clone, Debug)]
pub struct Interval {
    pub low: Point,
    pub high: Point,
}

struct Constant(RefCell<Option<(i64, BigInt)>>);

impl Constant {
    fn fixed(&self, w: i64, make: impl Fn(i64) -> BigInt) -> BigInt {
        let mut cell = self.0.borrow_mut();
        if let Some((known, value)) = &*cell
            && *known >= w
        {
            return value >> (known - w);
        }
        let wide = w + w / 4 + 64;
        let value = make(wide);
        let result = &value >> (wide - w);
        if !was_cut() {
            *cell = Some((wide, value));
        }
        result
    }
}

thread_local! {
    static PI: Constant = const { Constant(RefCell::new(None)) };
    static LN2: Constant = const { Constant(RefCell::new(None)) };
}

/// The sum of 1/n^k/k over the odd k, with changing signs for the arc tangent.
fn series(n: i64, w: i64, changing: bool) -> BigInt {
    let square = int(n * n);
    let mut part = (int(1) << w) / n;
    let mut sum = part.clone();
    let mut k = 1i64;
    while !is_zero(&part) && !over_soon() {
        part /= &square;
        k += 2;
        let next = &part / k;
        if changing && k % 4 == 3 {
            sum -= next;
        } else {
            sum += next;
        }
    }
    sum
}

/// π · 2^w with an error of at most two units.
fn pi_fixed(w: i64) -> BigInt {
    PI.with(|pi| {
        pi.fixed(w, |w| {
            let w = w + 32;
            (series(5, w, true) * 16 - series(239, w, true) * 4) >> 32
        })
    })
}

/// ln(2) · 2^w with an error of at most two units.
fn ln2_fixed(w: i64) -> BigInt {
    LN2.with(|ln2| {
        ln2.fixed(w, |w| {
            let w = w + 32;
            (series(26, w, false) * 18 - series(4801, w, false) * 2 + series(8749, w, false) * 8)
                >> 32
        })
    })
}

fn around(middle: &BigInt, error: u32, e: i64, p: u32) -> Interval {
    let error = int(1) << error;
    Interval {
        low: Point::new(middle - &error, e).round(p, false),
        high: Point::new(middle + error, e).round(p, true),
    }
}

fn exp_point(x: &Point, p: u32) -> Result<Interval> {
    if x.is_zero() {
        return Ok(Interval::whole(1));
    }
    if x.top() > 40 {
        return if x.is_negative() {
            Ok(Interval {
                low: Point::zero(),
                high: Point::new(int(1), -(1 << 39)),
            })
        } else {
            Err(Trouble::TooLarge)
        };
    }
    let halvings = p.isqrt() / 2 + 4;
    let error = halvings + 16;
    let w = i64::from(p + error + 8);
    let fixed = x.fixed(w);
    let ln2 = ln2_fixed(w + 48);
    let k: BigInt = ((&fixed << 48) + (&ln2 >> 1)) / &ln2;
    let k = if negative(&fixed) { k - 1 } else { k };
    let rest = (fixed - ((&ln2 * &k) >> 48)) >> halvings;
    let k = i64::try_from(k).map_err(|_| Trouble::TooLarge)?;
    if k > LARGEST {
        return Err(Trouble::TooLarge);
    }
    let mut part = int(1) << w;
    let mut sum = part.clone();
    let mut n = 1i64;
    loop {
        part = ((part * &rest) >> w) / n;
        if part.bits() <= 1 || over_soon() {
            break;
        }
        sum += &part;
        n += 1;
    }
    for _ in 0..halvings {
        if over_soon() {
            break;
        }
        sum = (&sum * &sum) >> w;
    }
    Ok(around(&sum, error, k - w, p))
}

fn ln_point(x: &Point, p: u32) -> Interval {
    let mut shift = x.top();
    let mut m = x.shift(-shift);
    if m.estimate() < 0.7 {
        shift -= 1;
        m = m.shift(1);
    }
    let roots = p.isqrt() / 2 + 3;
    let error = roots + 20;
    let w = i64::from(p + error + 8);
    let mut y = m.fixed(w);
    for _ in 0..roots {
        if over_soon() {
            break;
        }
        y = (y << w).sqrt();
    }
    let one = int(1) << w;
    let z = ((&y - &one) << w) / (&y + &one);
    let square = (&z * &z) >> w;
    let mut part = z.clone();
    let mut sum = z;
    let mut k = 1i64;
    loop {
        part = (part * &square) >> w;
        k += 2;
        let next = &part / k;
        if next.bits() <= 1 || over_soon() {
            break;
        }
        sum += next;
    }
    let far = 64 - shift.unsigned_abs().leading_zeros();
    let ln2 = ln2_fixed(w + i64::from(far)) * shift;
    around(&((sum << (roots + 1)) + (ln2 >> far)), error, -w, p + far)
}

fn sin_cos_point(x: &Point, p: u32) -> Result<(Interval, Interval)> {
    if x.is_zero() {
        return Ok((Interval::whole(0), Interval::whole(1)));
    }
    if x.top() > LARGEST {
        return Err(Trouble::TooLarge);
    }
    let error = 16;
    let w = i64::from(p + error + 8);
    let more = x.top().max(0) + 8;
    let half = pi_fixed(w + more) >> 1;
    let fixed = x.fixed(w + more);
    let turns = crate::number::floor_div(&(&fixed + (&half >> 1)), &half);
    let rest = (fixed - &half * &turns) >> more;
    let square = (&rest * &rest) >> w;
    let one = int(1) << w;
    let (mut sin, mut cos) = (rest.clone(), one.clone());
    let (mut odd, mut even) = (rest, one);
    let mut n = 1i64;
    while (even.bits() > 1 || odd.bits() > 1) && !over_soon() {
        even = -((even * &square) >> w) / ((2 * n - 1) * (2 * n));
        odd = -((odd * &square) >> w) / ((2 * n) * (2 * n + 1));
        cos += &even;
        sin += &odd;
        n += 1;
    }
    let (sin, cos) = (around(&sin, error, -w, p), around(&cos, error, -w, p));
    let quarter =
        i64::try_from(&turns - (crate::number::floor_div(&turns, &int(4)) * 4)).unwrap_or(0);
    let (sin, cos) = match quarter {
        0 => (sin, cos),
        1 => (cos, sin.neg()),
        2 => (sin.neg(), cos.neg()),
        _ => (cos.neg(), sin),
    };
    Ok((sin.within_one(), cos.within_one()))
}

fn atan_point(x: &Point, p: u32) -> Interval {
    if x.is_zero() {
        return Interval::whole(0);
    }
    let roots = p.isqrt() / 2 + 3;
    let error = roots + 18;
    let w = i64::from(p + error + 8);
    let one = int(1) << w;
    let size = x.abs();
    let large = size.top() > 0;
    let mut y = if large {
        Point::whole(int(1))
            .div(&size, w as u32 + 4, false)
            .fixed(w)
    } else {
        size.fixed(w)
    };
    for _ in 0..roots {
        if over_soon() {
            break;
        }
        let length = ((&one + ((&y * &y) >> w)) << w).sqrt();
        y = (y << w) / (&one + length);
    }
    let square = (&y * &y) >> w;
    let mut part = y.clone();
    let mut sum = y;
    let mut k = 1i64;
    loop {
        part = -((part * &square) >> w);
        k += 2;
        let next = &part / k;
        if next.bits() <= 1 || over_soon() {
            break;
        }
        sum += next;
    }
    sum <<= roots;
    if large {
        sum = (pi_fixed(w) >> 1) - sum;
    }
    let result = around(&sum, error, -w, p);
    if x.is_negative() {
        result.neg()
    } else {
        result
    }
}

fn root_point(x: &Point, n: u32, p: u32, up: bool) -> Point {
    if x.is_zero() {
        return Point::zero();
    }
    let n = i64::from(n);
    let wanted = (i64::from(p) + 2) * n;
    let mut lift = (wanted - x.m.bits() as i64).max(0);
    lift += (x.e - lift).rem_euclid(n);
    let (root, exact) = whole_root(&(&x.m << lift), n as u32);
    let root = if up && !exact { root + 1 } else { root };
    Point::new(root, (x.e - lift) / n).round(p, up)
}

impl Interval {
    pub fn whole(value: i64) -> Self {
        let point = Point::whole(int(value));
        Self {
            low: point.clone(),
            high: point,
        }
    }

    pub fn point(value: Point) -> Self {
        Self {
            low: value.clone(),
            high: value,
        }
    }

    pub fn of_fraction(value: &Fraction, p: u32) -> Self {
        if value.is_whole() && value.top().bits() <= u64::from(p) {
            return Self::point(Point::whole(value.top().clone()));
        }
        Self {
            low: Point::of_fraction(value, p, false),
            high: Point::of_fraction(value, p, true),
        }
    }

    pub fn pi(p: u32) -> Self {
        let w = i64::from(p + 8);
        around(&pi_fixed(w), 2, -w, p)
    }

    pub fn e(p: u32) -> Self {
        exp_point(&Point::whole(int(1)), p).unwrap_or_else(|_| Self::whole(3))
    }

    pub fn has_zero(&self) -> bool {
        !self.low.is_positive() && !self.high.is_negative()
    }

    pub fn is_zero(&self) -> bool {
        self.low.is_zero() && self.high.is_zero()
    }

    pub fn is_positive(&self) -> bool {
        self.low.is_positive()
    }

    pub fn is_negative(&self) -> bool {
        self.high.is_negative()
    }

    /// The sign, if all numbers of the interval have the same one.
    pub fn sign(&self) -> Option<i32> {
        if self.is_positive() {
            Some(1)
        } else if self.is_negative() {
            Some(-1)
        } else if self.is_zero() {
            Some(0)
        } else {
            None
        }
    }

    pub fn holds(&self, value: &Point) -> bool {
        self.low <= *value && *value <= self.high
    }

    pub fn meets(&self, other: &Self) -> bool {
        self.low <= other.high && other.low <= self.high
    }

    pub fn meet(&self, other: &Self) -> Option<Self> {
        let low = self.low.clone().max(other.low.clone());
        let high = self.high.clone().min(other.high.clone());
        (low <= high).then_some(Self { low, high })
    }

    pub fn join(&self, other: &Self) -> Self {
        Self {
            low: self.low.clone().min(other.low.clone()),
            high: self.high.clone().max(other.high.clone()),
        }
    }

    pub fn width(&self) -> Point {
        self.high.sub(&self.low, 32, true)
    }

    pub fn middle(&self, p: u32) -> Point {
        self.low.add(&self.high, p, false).shift(-1)
    }

    /// The largest distance of a number of the interval from zero lies below 2^top.
    pub fn top(&self) -> i64 {
        self.low.top().max(self.high.top())
    }

    pub fn estimate(&self) -> f64 {
        self.middle(64).estimate()
    }

    pub fn neg(&self) -> Self {
        Self {
            low: self.high.neg(),
            high: self.low.neg(),
        }
    }

    pub fn abs(&self) -> Self {
        if !self.low.is_negative() {
            self.clone()
        } else if !self.high.is_positive() {
            self.neg()
        } else {
            Self {
                low: Point::zero(),
                high: self.low.neg().max(self.high.clone()),
            }
        }
    }

    pub fn shift(&self, by: i64) -> Self {
        Self {
            low: self.low.shift(by),
            high: self.high.shift(by),
        }
    }

    fn within_one(&self) -> Self {
        let one = Point::whole(int(1));
        Self {
            low: self.low.clone().max(one.neg()),
            high: self.high.clone().min(one),
        }
    }

    pub fn add(&self, other: &Self, p: u32) -> Self {
        Self {
            low: self.low.add(&other.low, p, false),
            high: self.high.add(&other.high, p, true),
        }
    }

    pub fn sub(&self, other: &Self, p: u32) -> Self {
        Self {
            low: self.low.sub(&other.high, p, false),
            high: self.high.sub(&other.low, p, true),
        }
    }

    /// Every long calculation passes here or through the division, so both ask whether it is over.
    pub fn mul(&self, other: &Self, p: u32) -> Self {
        if over_soon() {
            return self.clone();
        }
        let pairs = match (
            self.low.is_negative(),
            self.high.is_positive(),
            other.low.is_negative(),
            other.high.is_positive(),
        ) {
            (false, _, false, _) => [(&self.low, &other.low, &self.high, &other.high)],
            (false, _, _, false) => [(&self.high, &other.low, &self.low, &other.high)],
            (_, false, false, _) => [(&self.low, &other.high, &self.high, &other.low)],
            (_, false, _, false) => [(&self.high, &other.high, &self.low, &other.low)],
            _ => {
                let low = self
                    .low
                    .mul(&other.high, p, false)
                    .min(self.high.mul(&other.low, p, false));
                let low = low
                    .min(self.low.mul(&other.low, p, false))
                    .min(self.high.mul(&other.high, p, false));
                let high =
                    self.low
                        .mul(&other.low, p, true)
                        .max(self.high.mul(&other.high, p, true));
                let high = high
                    .max(self.low.mul(&other.high, p, true))
                    .max(self.high.mul(&other.low, p, true));
                return Self { low, high };
            }
        };
        let (a, b, c, d) = pairs[0];
        Self {
            low: a.mul(b, p, false),
            high: c.mul(d, p, true),
        }
    }

    pub fn inverse(&self, p: u32) -> Result<Self> {
        if self.is_zero() {
            return Err(Trouble::Undefined);
        }
        if self.has_zero() {
            return Err(Trouble::Unsure);
        }
        let one = Point::whole(int(1));
        Ok(Self {
            low: one.div(&self.high, p, false),
            high: one.div(&self.low, p, true),
        })
    }

    pub fn div(&self, other: &Self, p: u32) -> Result<Self> {
        if other.is_zero() {
            return Err(Trouble::Undefined);
        }
        if other.has_zero() {
            return Err(Trouble::Unsure);
        }
        if over_soon() {
            return Ok(self.clone());
        }
        let quotients = [
            (&self.low, &other.low),
            (&self.low, &other.high),
            (&self.high, &other.low),
            (&self.high, &other.high),
        ];
        let low = quotients.iter().map(|(a, b)| a.div(b, p, false)).min();
        let high = quotients.iter().map(|(a, b)| a.div(b, p, true)).max();
        low.zip(high)
            .map(|(low, high)| Self { low, high })
            .ok_or(Trouble::Undefined)
    }

    pub fn power(&self, exponent: u64, p: u32) -> Result<Self> {
        if exponent == 0 {
            return Ok(Self::whole(1));
        }
        let base = if exponent.is_multiple_of(2) {
            self.abs()
        } else {
            self.clone()
        };
        let size = base.top();
        if size > 1 && (size - 1).saturating_mul(exponent.min(1 << 40) as i64) > LARGEST {
            let least = base.abs().low.top();
            if least > 1 {
                return Err(Trouble::TooLarge);
            }
        }
        let w = p + 2 * (64 - exponent.leading_zeros()) + 8;
        let end = |point: &Point, up: bool| {
            let mut result: Option<Self> = None;
            let mut square = Self::point(point.clone());
            let mut rest = exponent;
            loop {
                if rest & 1 == 1 {
                    result =
                        Some(result.map_or_else(|| square.clone(), |known| known.mul(&square, w)));
                }
                rest >>= 1;
                if rest == 0 {
                    break;
                }
                square = square.mul(&square, w);
                if square.high.top() > 4 * LARGEST {
                    return Err(Trouble::TooLarge);
                }
            }
            let result = result.unwrap_or_else(|| Self::whole(1));
            Ok(if up {
                result.high.round(p, true)
            } else {
                result.low.round(p, false)
            })
        };
        Ok(Self {
            low: end(&base.low, false)?,
            high: end(&base.high, true)?,
        })
    }

    /// The root of numbers that are not negative.
    pub fn root(&self, n: u32, p: u32) -> Self {
        Self {
            low: root_point(&self.low, n, p, false),
            high: root_point(&self.high, n, p, true),
        }
    }

    pub fn exp(&self, p: u32) -> Result<Self> {
        let low = exp_point(&self.low, p)?;
        if self.low == self.high {
            return Ok(low);
        }
        Ok(Self {
            low: low.low,
            high: exp_point(&self.high, p)?.high,
        })
    }

    pub fn ln(&self, p: u32) -> Result<Self> {
        if !self.high.is_positive() {
            return Err(Trouble::Undefined);
        }
        if !self.low.is_positive() {
            return Err(Trouble::Unsure);
        }
        let low = ln_point(&self.low, p);
        if self.low == self.high {
            return Ok(low);
        }
        Ok(Self {
            low: low.low,
            high: ln_point(&self.high, p).high,
        })
    }

    fn widened(&self, by: &Point, p: u32) -> Self {
        Self {
            low: self.low.sub(by, p, false),
            high: self.high.add(by, p, true),
        }
    }

    pub fn sin_cos(&self, p: u32) -> Result<(Self, Self)> {
        let middle = self.middle(p + self.top().clamp(0, LARGEST) as u32 + 8);
        let (sin, cos) = sin_cos_point(&middle, p)?;
        let far = self
            .high
            .sub(&middle, 32, true)
            .max(middle.sub(&self.low, 32, true));
        Ok((
            sin.widened(&far, p).within_one(),
            cos.widened(&far, p).within_one(),
        ))
    }

    pub fn atan(&self, p: u32) -> Self {
        let low = atan_point(&self.low, p);
        if self.low == self.high {
            return low;
        }
        Self {
            low: low.low,
            high: atan_point(&self.high, p).high,
        }
    }

    /// The values that are at least zero, for roots at the edge of what is defined.
    pub fn at_least_zero(&self) -> Self {
        let zero = Point::zero();
        Self {
            low: self.low.clone().max(zero.clone()),
            high: self.high.clone().max(zero),
        }
    }
}

/// The digits of a number, rounded half away from zero: sign, digits and the place of the first one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Digits {
    pub negative: bool,
    pub digits: String,
    pub first: i64,
}

impl Digits {
    pub fn to_fraction(&self) -> Fraction {
        let digits: BigInt = self.digits.parse().unwrap_or_default();
        let lift = self.first + 1 - self.digits.len() as i64;
        let ten = power(&int(10), lift.unsigned_abs());
        let size = if lift >= 0 {
            Fraction::whole(digits * ten)
        } else {
            Fraction::new(digits, ten)
        };
        if self.negative { -&size } else { size }
    }
}

fn log10_floor(value: &Fraction) -> i64 {
    let bits = value.top().bits() as f64 - value.bottom().bits() as f64;
    let mut guess = (bits * std::f64::consts::LOG10_2).floor() as i64;
    let at_least = |exponent: i64| {
        if exponent >= 0 {
            *value.top() >= value.bottom() * power(&int(10), exponent as u64)
        } else {
            value.top() * power(&int(10), exponent.unsigned_abs()) >= *value.bottom()
        }
    };
    while !at_least(guess) {
        guess -= 1;
    }
    while at_least(guess + 1) {
        guess += 1;
    }
    guess
}

pub fn digits(value: &Fraction, count: u32) -> Digits {
    if value.is_zero() {
        return Digits {
            negative: false,
            digits: "0".into(),
            first: 0,
        };
    }
    let size = value.abs();
    if over_soon() {
        return digits(&Fraction::zero(), count);
    }
    let mut first = log10_floor(&size);
    let lift = i64::from(count) - 1 - first;
    let (top, bottom) = if lift >= 0 {
        (
            size.top() * power(&int(10), lift as u64),
            size.bottom().clone(),
        )
    } else {
        (
            size.top().clone(),
            size.bottom() * power(&int(10), lift.unsigned_abs()),
        )
    };
    let rounded: BigInt = (top * 2 + &bottom) / (bottom * 2);
    let mut digits = rounded.to_string();
    if digits.len() > count as usize {
        first += 1;
    }
    digits.truncate(digits.trim_end_matches('0').len());
    Digits {
        negative: value.is_negative(),
        digits,
        first,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(interval: &Interval, text: &str) {
        let found = digits(&interval.middle(400).to_fraction(), text.len() as u32 - 1);
        let wanted = text.replace('.', "");
        assert!(
            wanted
                .trim_start_matches('0')
                .starts_with(&found.digits[..found.digits.len() - 1]),
            "{found:?} {text}"
        );
        assert!(
            interval.width().top() < -300,
            "{:?}",
            interval.width().top()
        );
    }

    #[test]
    fn known_constants_and_functions() {
        let two = Interval::whole(2);
        close(
            &Interval::pi(330),
            "3.14159265358979323846264338327950288419716939937510",
        );
        close(
            &Interval::e(330),
            "2.71828182845904523536028747135266249775724709369995",
        );
        close(
            &two.ln(330).unwrap(),
            "0.693147180559945309417232121458176568075500134360255254",
        );
        close(
            &two.root(2, 330),
            "1.41421356237309504880168872420969807856967187537694",
        );
        close(
            &two.sin_cos(330).unwrap().0,
            "0.909297426825681695396019865911744842702254971447890268",
        );
        close(
            &two.atan(330),
            "1.10714871779409050301706546017853704007004764540143",
        );
        close(
            &Interval::whole(10).exp(330).unwrap(),
            "22026.4657948067165169579006452842443663535126185567811",
        );
    }

    #[test]
    fn digits_are_rounded_half_away_from_zero() {
        let look = |top, bottom| {
            let Digits {
                negative,
                digits,
                first,
            } = digits(&Fraction::of(top, bottom), 6);
            (negative, digits, first)
        };
        assert_eq!(look(1, 3), (false, "333333".into(), -1));
        assert_eq!(look(2, 4), (false, "5".into(), -1));
        assert_eq!(look(1_000_000, 3), (false, "333333".into(), 5));
        assert_eq!(look(-1_234_565, 10), (true, "123457".into(), 5));
        assert_eq!(look(9_999_999, 10), (false, "1".into(), 6));
        for value in [
            Fraction::of(-49, 4),
            Fraction::of(1, 800),
            Fraction::whole(70_000),
            Fraction::whole(0),
        ] {
            assert_eq!(digits(&value, 6).to_fraction(), value);
        }
        assert_ne!(
            digits(&Fraction::of(1, 3), 6).to_fraction(),
            Fraction::of(1, 3)
        );
    }
}
