use crate::stop::{over_soon, was_cut};
use num_bigint::{BigInt, BigUint, Sign};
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

/// So much work, in bits times bits, is done without a question. It takes a fraction of a millisecond.
const PART: u64 = 1 << 30;

fn split(value: &BigUint, bits: u64) -> (BigUint, BigUint) {
    let high = value >> bits;
    let low = value - (&high << bits);
    (high, low)
}

fn parts(one: &BigUint, two: &BigUint) -> BigUint {
    let (long, short) = if one.bits() < two.bits() {
        (two, one)
    } else {
        (one, two)
    };
    if long.bits() * short.bits() <= PART {
        return long * short;
    }
    if over_soon() {
        return BigUint::ZERO;
    }
    let half = (long.bits() / 2).next_multiple_of(64);
    let (high, low) = split(long, half);
    if short.bits() <= half {
        return (parts(&high, short) << half) + parts(&low, short);
    }
    // Three products of half the length are enough, after Karatsuba.
    let (top, bottom) = split(short, half);
    let first = parts(&high, &top);
    let last = parts(&low, &bottom);
    let both = parts(&(high + low), &(top + bottom));
    if was_cut() {
        return BigUint::ZERO;
    }
    let middle = both - &first - &last;
    (first << (2 * half)) + (middle << half) + last
}

/// A product that asks between its parts whether the calculation is over. Then it has no meaning.
pub fn multiplied(one: &BigInt, two: &BigInt) -> BigInt {
    if one.bits() * two.bits() <= PART {
        return one * two;
    }
    let size = parts(one.magnitude(), two.magnitude());
    BigInt::from_biguint(one.sign() * two.sign(), size)
}

/// The quotient, cut off towards zero, and the rest. It asks between its parts as a product does.
pub fn divided(one: &BigInt, two: &BigInt) -> (BigInt, BigInt) {
    let gap = one.bits().saturating_sub(two.bits());
    if gap * two.bits() <= PART {
        let quotient = one / two;
        let rest = one - &quotient * two;
        return (quotient, rest);
    }
    let step = (PART / two.bits()).next_multiple_of(64);
    let (top, bottom) = (one.magnitude(), two.magnitude());
    let mut quotient = BigUint::ZERO;
    let mut rest = BigUint::ZERO;
    let mut open = top.clone();
    for place in (0..=gap / step).rev() {
        if over_soon() {
            break;
        }
        let (next, lower) = split(&open, place * step);
        open = lower;
        rest = (rest << step) + next;
        let part = &rest / bottom;
        rest -= &part * bottom;
        quotient = (quotient << step) + part;
    }
    (
        BigInt::from_biguint(one.sign() * two.sign(), quotient),
        BigInt::from_biguint(one.sign(), rest),
    )
}

fn raised(base: &BigInt, exponent: u64, times: fn(&BigInt, &BigInt) -> BigInt) -> BigInt {
    let mut result = int(1);
    let mut square = base.clone();
    let mut rest = exponent;
    while rest > 0 {
        if rest & 1 == 1 {
            result = times(&result, &square);
        }
        rest >>= 1;
        if rest > 0 {
            square = times(&square, &square);
        }
    }
    result
}

/// It never breaks off, because limits that are kept for good rest on it.
pub fn power(base: &BigInt, exponent: u64) -> BigInt {
    raised(base, exponent, |one, two| one * two)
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
    let (quotient, rest) = divided(one, two);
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
    /// A number over a power of two. It needs no search for a common divisor.
    pub fn halved(top: BigInt, times: u64) -> Self {
        let shift = top.trailing_zeros().unwrap_or(times).min(times);
        Self {
            top: top >> shift,
            bottom: int(1) << (times - shift),
        }
    }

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
            top: raised(&base.top, exponent, multiplied),
            bottom: raised(&base.bottom, exponent, multiplied),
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
            return Fraction::whole(multiplied(&self.top, &other.top));
        }
        Fraction::new(
            multiplied(&self.top, &other.top),
            multiplied(&self.bottom, &other.bottom),
        )
    }
}

impl Div for &Fraction {
    type Output = Fraction;
    fn div(self, other: Self) -> Fraction {
        Fraction::new(
            multiplied(&self.top, &other.bottom),
            multiplied(&self.bottom, &other.top),
        )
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Numbers whose bits look random, always the same ones.
    fn long(bits: u64, seed: u64) -> BigInt {
        let mut state = seed;
        let digits = (0..bits.div_ceil(32)).map(|_| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            (state >> 32) as u32
        });
        let value = BigInt::from(BigUint::new(digits.collect()));
        if seed % 2 == 1 { -value } else { value }
    }

    #[test]
    fn a_number_over_a_power_of_two_is_in_its_lowest_terms_mr25() {
        for (top, times) in [
            (0, 0),
            (0, 9),
            (1, 0),
            (-12, 1),
            (12, 2),
            (-12, 7),
            (5, 3),
            (1 << 40, 41),
        ] {
            let wanted = Fraction::new(int(top), int(1) << times);
            assert_eq!(Fraction::halved(int(top), times), wanted, "{top} {times}");
        }
    }

    #[test]
    fn long_products_and_quotients_are_exact_in_parts_mr28() {
        let sizes = [1, 64, 5_000, 33_000, 70_000, 131_072, 260_000];
        for (seed, one) in sizes.iter().enumerate() {
            for (other, two) in sizes.iter().enumerate() {
                let one = long(*one, seed as u64 + 2);
                let two = long(*two, other as u64 + 11);
                let whole = &one * &two;
                assert_eq!(multiplied(&one, &two), whole);
                for top in [&one, &whole, &(&whole - 1), &(&whole + 1)] {
                    assert_eq!(divided(top, &two), (top / &two, top % &two));
                }
            }
        }
        assert_eq!(divided(&int(0), &long(90_000, 4)), (int(0), int(0)));
    }
}
