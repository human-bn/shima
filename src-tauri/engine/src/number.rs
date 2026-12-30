use crate::stop::over_soon;
use num_bigint::{BigInt, Sign};
use std::cmp::Ordering;
use std::ops::{Add, Div, Mul, Neg, Sub};

pub fn int(value: i64) -> BigInt {
    BigInt::from(value)
}

pub fn is_zero(value: &BigInt) -> bool {
    value.sign() == Sign::NoSign
}

pub fn is_one(value: &BigInt) -> bool {
    value.sign() == Sign::Plus && value.bits() == 1
}

pub fn negative(value: &BigInt) -> bool {
    value.sign() == Sign::Minus
}

pub fn abs(value: &BigInt) -> BigInt {
    BigInt::from(value.magnitude().clone())
}

pub fn is_odd(value: &BigInt) -> bool {
    value.bit(0)
}

fn small(value: &BigInt) -> Option<u64> {
    if value.bits() > 64 {
        return None;
    }
    Some(value.iter_u64_digits().next().unwrap_or(0))
}

fn small_gcd(mut one: u64, mut two: u64) -> u64 {
    while two != 0 {
        (one, two) = (two, one % two);
    }
    one
}

/// The greatest common divisor after Lehmer. Most steps need only the leading 62 bits.
pub fn gcd(one: &BigInt, two: &BigInt) -> BigInt {
    let (mut large, mut low) = (abs(one), abs(two));
    if large < low {
        std::mem::swap(&mut large, &mut low);
    }
    loop {
        if is_zero(&low) {
            return large;
        }
        if let (Some(one), Some(two)) = (small(&large), small(&low)) {
            return BigInt::from(small_gcd(one, two));
        }
        let shift = large.bits().saturating_sub(62);
        let top = i128::from(small(&(&large >> shift)).unwrap_or(0));
        let next = i128::from(small(&(&low >> shift)).unwrap_or(0));
        let (mut x, mut y) = (top, next);
        let (mut a, mut b, mut c, mut d) = (1i128, 0i128, 0i128, 1i128);
        while y + c != 0 && y + d != 0 {
            let quotient = (x + a) / (y + c);
            if quotient != (x + b) / (y + d) {
                break;
            }
            (a, c) = (c, a - quotient * c);
            (b, d) = (d, b - quotient * d);
            (x, y) = (y, x - quotient * y);
        }
        if b == 0 {
            let rest = &large % &low;
            large = std::mem::replace(&mut low, rest);
        } else {
            let first = &large * BigInt::from(a) + &low * BigInt::from(b);
            let second = &large * BigInt::from(c) + &low * BigInt::from(d);
            (large, low) = (first, second);
        }
    }
}

/// It never breaks off, because limits that are kept for good rest on it.
pub fn power(base: &BigInt, exponent: u64) -> BigInt {
    let mut result = int(1);
    let mut square = base.clone();
    let mut rest = exponent;
    while rest > 0 {
        if rest & 1 == 1 {
            result *= &square;
        }
        rest >>= 1;
        if rest > 0 {
            square = &square * &square;
        }
    }
    result
}

/// The whole n-th root of a number that is not negative, and whether it is exact.
pub fn whole_root(value: &BigInt, n: u32) -> (BigInt, bool) {
    let root = if n == 2 {
        value.sqrt()
    } else {
        value.nth_root(n)
    };
    let exact = power(&root, u64::from(n)) == *value;
    (root, exact)
}

pub fn floor_div(one: &BigInt, two: &BigInt) -> BigInt {
    let quotient = one / two;
    let rest = one - &quotient * two;
    if !is_zero(&rest) && negative(&rest) != negative(two) {
        quotient - 1
    } else {
        quotient
    }
}

pub fn to_i64(value: &BigInt) -> Option<i64> {
    i64::try_from(value).ok()
}

/// A fraction of whole numbers in its lowest terms. The denominator is always positive.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Fraction {
    top: BigInt,
    bottom: BigInt,
}

impl Fraction {
    pub fn new(top: BigInt, bottom: BigInt) -> Self {
        assert!(!is_zero(&bottom), "a fraction needs a denominator");
        let (top, bottom) = if negative(&bottom) {
            (-top, -bottom)
        } else {
            (top, bottom)
        };
        if is_one(&bottom) {
            return Self { top, bottom };
        }
        let common = gcd(&top, &bottom);
        if is_one(&common) {
            Self { top, bottom }
        } else {
            Self {
                top: top / &common,
                bottom: bottom / common,
            }
        }
    }

    pub fn whole(value: impl Into<BigInt>) -> Self {
        Self {
            top: value.into(),
            bottom: int(1),
        }
    }

    pub fn of(top: i64, bottom: i64) -> Self {
        Self::new(int(top), int(bottom))
    }

    pub fn zero() -> Self {
        Self::whole(0)
    }

    pub fn one() -> Self {
        Self::whole(1)
    }

    pub fn top(&self) -> &BigInt {
        &self.top
    }

    pub fn bottom(&self) -> &BigInt {
        &self.bottom
    }

    pub fn is_zero(&self) -> bool {
        is_zero(&self.top)
    }

    pub fn is_one(&self) -> bool {
        is_one(&self.top) && is_one(&self.bottom)
    }

    pub fn is_whole(&self) -> bool {
        is_one(&self.bottom)
    }

    pub fn is_negative(&self) -> bool {
        negative(&self.top)
    }

    pub fn is_positive(&self) -> bool {
        self.top.sign() == Sign::Plus
    }

    pub fn abs(&self) -> Self {
        Self {
            top: abs(&self.top),
            bottom: self.bottom.clone(),
        }
    }

    pub fn inverse(&self) -> Option<Self> {
        if self.is_zero() {
            return None;
        }
        Some(if negative(&self.top) {
            Self {
                top: -&self.bottom,
                bottom: -&self.top,
            }
        } else {
            Self {
                top: self.bottom.clone(),
                bottom: self.top.clone(),
            }
        })
    }

    pub fn power(&self, exponent: i64) -> Option<Self> {
        let base = if exponent < 0 {
            self.inverse()?
        } else {
            self.clone()
        };
        let exponent = exponent.unsigned_abs();
        let result = Self {
            top: power(&base.top, exponent),
            bottom: power(&base.bottom, exponent),
        };
        (!over_soon()).then_some(result)
    }

    pub fn floor(&self) -> BigInt {
        floor_div(&self.top, &self.bottom)
    }

    pub fn to_i64(&self) -> Option<i64> {
        if self.is_whole() {
            to_i64(&self.top)
        } else {
            None
        }
    }

    pub fn bits(&self) -> u64 {
        self.top.bits() + self.bottom.bits()
    }

    /// The n-th root, if it is a fraction as well.
    pub fn root(&self, n: u32) -> Option<Self> {
        if self.is_negative() {
            return if n % 2 == 1 {
                self.abs().root(n).map(|root| -&root)
            } else {
                None
            };
        }
        let (top, exact) = whole_root(&self.top, n);
        if !exact {
            return None;
        }
        let (bottom, exact) = whole_root(&self.bottom, n);
        exact.then_some(Self { top, bottom })
    }

    /// The simplest fraction from one number to another, both included.
    pub fn simplest(low: &Self, high: &Self) -> Self {
        if low > high {
            return Self::simplest(high, low);
        }
        if low.is_positive() {
            Self::simplest_positive(low, high)
        } else if high.is_negative() {
            -&Self::simplest_positive(&high.abs(), &low.abs())
        } else {
            Self::zero()
        }
    }

    fn simplest_positive(low: &Self, high: &Self) -> Self {
        let whole = Self::whole(low.floor());
        if whole == *low {
            return whole;
        }
        if whole.floor() < high.floor() {
            return &whole + &Self::one();
        }
        let (low, high) = (low - &whole, high - &whole);
        let inner = Self::simplest_positive(
            &high.inverse().unwrap_or_else(Self::one),
            &low.inverse().unwrap_or_else(Self::one),
        );
        &whole + &inner.inverse().unwrap_or_else(Self::zero)
    }
}

impl PartialOrd for Fraction {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Fraction {
    fn cmp(&self, other: &Self) -> Ordering {
        if self.bottom == other.bottom {
            return self.top.cmp(&other.top);
        }
        (&self.top * &other.bottom).cmp(&(&other.top * &self.bottom))
    }
}

impl Add for &Fraction {
    type Output = Fraction;
    fn add(self, other: Self) -> Fraction {
        if self.is_whole() && other.is_whole() {
            return Fraction::whole(&self.top + &other.top);
        }
        Fraction::new(
            &self.top * &other.bottom + &other.top * &self.bottom,
            &self.bottom * &other.bottom,
        )
    }
}

impl Sub for &Fraction {
    type Output = Fraction;
    fn sub(self, other: Self) -> Fraction {
        self + &-other
    }
}

impl Mul for &Fraction {
    type Output = Fraction;
    fn mul(self, other: Self) -> Fraction {
        if self.is_whole() && other.is_whole() {
            return Fraction::whole(&self.top * &other.top);
        }
        Fraction::new(&self.top * &other.top, &self.bottom * &other.bottom)
    }
}

impl Div for &Fraction {
    type Output = Fraction;
    fn div(self, other: Self) -> Fraction {
        Fraction::new(&self.top * &other.bottom, &self.bottom * &other.top)
    }
}

impl Neg for &Fraction {
    type Output = Fraction;
    fn neg(self) -> Fraction {
        Fraction {
            top: -&self.top,
            bottom: self.bottom.clone(),
        }
    }
}

impl std::fmt::Display for Fraction {
    fn fmt(&self, out: &mut std::fmt::Formatter) -> std::fmt::Result {
        if self.is_whole() {
            write!(out, "{}", self.top)
        } else {
            write!(out, "{}/{}", self.top, self.bottom)
        }
    }
}
