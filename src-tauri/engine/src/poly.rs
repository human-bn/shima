use crate::float::{Point, Result};
use crate::number::{Fraction, gcd, int, is_zero, negative};
use crate::stop::{Stop, over, over_soon};
use num_bigint::BigInt;

/// Whole factors, beginning with the constant one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Poly(pub Vec<BigInt>);

#[derive(Clone, Debug)]
pub enum Place {
    At(Fraction),
    /// The only root between two numbers that are no roots.
    Between(Point, Point),
}

impl Poly {
    pub fn of(factors: &[Fraction]) -> Self {
        let mut bottom = int(1);
        for factor in factors {
            bottom = &bottom / gcd(&bottom, factor.bottom()) * factor.bottom();
        }
        Self(
            factors
                .iter()
                .map(|factor| factor.top() * (&bottom / factor.bottom()))
                .collect(),
        )
        .primitive()
    }

    fn trimmed(mut self) -> Self {
        while self.0.last().is_some_and(is_zero) {
            self.0.pop();
        }
        self
    }

    fn primitive(self) -> Self {
        let mut poly = self.trimmed();
        let mut common = int(0);
        for factor in &poly.0 {
            common = gcd(&common, factor);
            if crate::number::is_one(&common) || over_soon() {
                return poly;
            }
        }
        if !is_zero(&common) {
            poly.0
                .iter_mut()
                .for_each(|factor| *factor = &*factor / &common);
        }
        poly
    }

    pub fn degree(&self) -> usize {
        self.0.len().saturating_sub(1)
    }

    fn slope(&self) -> Self {
        let factors = self
            .0
            .iter()
            .enumerate()
            .skip(1)
            .map(|(n, factor)| factor * n as i64);
        Self(factors.collect()).primitive()
    }

    /// The rest of a division, times a power of the leading factor.
    fn rest(&self, by: &Self, stop: &Stop) -> Result<Self> {
        let mut rest = self.clone();
        let Some(lead) = by.0.last() else {
            return Ok(rest);
        };
        while rest.0.len() >= by.0.len() {
            stop.check()?;
            let top = rest.0.last().cloned().unwrap_or_default();
            let common = gcd(&top, lead);
            let (up, down) = (lead / &common, &top / &common);
            let shift = rest.0.len() - by.0.len();
            for (n, factor) in rest.0.iter_mut().enumerate() {
                *factor *= &up;
                if n >= shift {
                    *factor -= &down * &by.0[n - shift];
                }
            }
            rest = rest.trimmed();
        }
        Ok(rest.primitive())
    }

    /// Whether the greatest common divisor is a number, checked with a large prime.
    fn separate(&self, other: &Self) -> bool {
        const PRIME: u64 = (1 << 61) - 1;
        let small = |poly: &Self| -> Vec<u64> {
            let prime = BigInt::from(PRIME);
            let digits = poly.0.iter().map(|factor| {
                let rest = i64::try_from(factor % &prime).unwrap_or(0);
                rest.rem_euclid(PRIME as i64) as u64
            });
            digits.collect()
        };
        // For this prime, the upper bits are added to the lower ones, and nothing is divided.
        let times = |one: u64, two: u64| {
            let whole = u128::from(one) * u128::from(two);
            let sum = (whole as u64 & PRIME) + (whole >> 61) as u64;
            if sum >= PRIME { sum - PRIME } else { sum }
        };
        let inverse = |value: u64| {
            let (mut result, mut square, mut rest) = (1, value, PRIME - 2);
            while rest > 0 {
                if rest & 1 == 1 {
                    result = times(result, square);
                }
                square = times(square, square);
                rest >>= 1;
            }
            result
        };
        let trim = |poly: &mut Vec<u64>| {
            while poly.last() == Some(&0) {
                poly.pop();
            }
        };
        let (mut one, mut two) = (small(self), small(other));
        if one.last() == Some(&0) || two.last() == Some(&0) {
            return false;
        }
        while !two.is_empty() {
            let lead = inverse(two[two.len() - 1]);
            if over_soon() {
                return true;
            }
            while one.len() >= two.len() {
                let factor = times(one[one.len() - 1], lead);
                let shift = one.len() - two.len();
                for (n, value) in two.iter().enumerate() {
                    let less = PRIME - times(factor, *value);
                    let sum = one[n + shift] + less;
                    one[n + shift] = if sum >= PRIME { sum - PRIME } else { sum };
                }
                trim(&mut one);
            }
            std::mem::swap(&mut one, &mut two);
        }
        one.len() == 1
    }

    fn common(&self, other: &Self, stop: &Stop) -> Result<Self> {
        let (mut one, mut two) = (self.clone(), other.clone());
        while !two.0.is_empty() {
            let rest = one.rest(&two, stop)?;
            one = std::mem::replace(&mut two, rest);
        }
        Ok(one.primitive())
    }

    fn divided(&self, by: &Self) -> Self {
        let mut rest: Vec<Fraction> = self.0.iter().cloned().map(Fraction::whole).collect();
        let lead = Fraction::whole(by.0.last().cloned().unwrap_or_else(|| int(1)));
        let count = self.0.len() + 1 - by.0.len();
        let mut result = vec![Fraction::zero(); count];
        for n in (0..count).rev() {
            if over_soon() {
                break;
            }
            let factor = &rest[n + by.0.len() - 1] / &lead;
            for (m, value) in by.0.iter().enumerate() {
                rest[n + m] = &rest[n + m] - &(&factor * &Fraction::whole(value.clone()));
            }
            result[n] = factor;
        }
        Self::of(&result)
    }

    /// The same roots, each of them once.
    pub fn simple(&self, stop: &Stop) -> Result<Self> {
        let slope = self.slope();
        if self.degree() < 2 || self.separate(&slope) {
            return Ok(self.clone());
        }
        let common = self.common(&slope, stop)?;
        Ok(if common.degree() == 0 {
            self.clone()
        } else {
            self.divided(&common)
        })
    }

    /// The value at a fraction, without its positive denominator.
    fn top_at(&self, x: &Fraction) -> BigInt {
        let mut result = int(0);
        let mut bottom = int(1);
        for factor in self.0.iter().rev() {
            if over_soon() {
                break;
            }
            result = result * x.top() + factor * &bottom;
            bottom *= x.bottom();
        }
        result
    }

    fn sign_at(&self, x: &Fraction) -> i32 {
        let value = self.top_at(x);
        if is_zero(&value) {
            0
        } else if negative(&value) {
            -1
        } else {
            1
        }
    }

    fn turned(&self) -> Self {
        Self(
            self.0
                .iter()
                .enumerate()
                .map(|(n, factor)| if n % 2 == 1 { -factor } else { factor.clone() })
                .collect(),
        )
    }

    /// All roots lie below 2^n in size.
    fn bound(&self) -> i64 {
        let lead = self.0.last().map_or(1, BigInt::bits) as i64;
        let degree = self.degree() as i64;
        let each = self
            .0
            .iter()
            .enumerate()
            .take(self.degree())
            .filter(|(_, factor)| !is_zero(factor));
        let most = each.map(|(n, factor)| {
            let gap = factor.bits() as i64 - lead + 1;
            let step = degree - n as i64;
            gap.div_euclid(step) + i64::from(gap.rem_euclid(step) != 0)
        });
        most.max().unwrap_or(0) + 1
    }

    /// Every real root, from small to large. The method after Descartes, Vincent and Collins misses none.
    pub fn roots(&self, stop: &Stop) -> Result<Vec<Place>> {
        let mut poly = self.clone().trimmed();
        let mut roots = Vec::new();
        if poly.0.first().is_some_and(is_zero) {
            roots.push(Place::At(Fraction::zero()));
            let zeros = poly.0.iter().take_while(|factor| is_zero(factor)).count();
            poly.0.drain(..zeros);
        }
        let poly = poly.simple(stop)?;
        if poly.degree() == 0 {
            return Ok(roots);
        }
        if poly.degree() == 1 {
            let root = Fraction::new(-&poly.0[0], poly.0[1].clone());
            roots.push(Place::At(root));
        } else {
            let mut found = positive_roots(&poly, stop)?;
            for place in positive_roots(&poly.turned(), stop)? {
                found.push(match place {
                    Place::At(root) => Place::At(-&root),
                    Place::Between(low, high) => Place::Between(high.neg(), low.neg()),
                });
            }
            for place in found {
                roots.push(poly.as_fraction(place, stop)?);
            }
        }
        let low = |place: &Place| match place {
            Place::At(root) => root.clone(),
            Place::Between(low, _) => low.to_fraction(),
        };
        roots.sort_by_key(low);
        Ok(roots)
    }

    /// A root that is a fraction has a denominator that divides the leading factor.
    fn as_fraction(&self, place: Place, stop: &Stop) -> Result<Place> {
        let Place::Between(mut low, mut high) = place else {
            return Ok(place);
        };
        let lead = self.0.last().map_or(1, BigInt::bits) as i64;
        if lead > 64 || lead * self.degree() as i64 > 1000 {
            return Ok(Place::Between(low, high));
        }
        let sign = self.sign_at(&low.to_fraction());
        while high.sub(&low, 64, true).top() > -2 * lead - 2 {
            stop.check()?;
            let middle = low.add(&high, 100_000, false).shift(-1);
            match self.sign_at(&middle.to_fraction()) {
                0 => return Ok(Place::At(middle.to_fraction())),
                found if found == sign => low = middle,
                _ => high = middle,
            }
        }
        let guess = Fraction::simplest(&low.to_fraction(), &high.to_fraction());
        Ok(if self.sign_at(&guess) == 0 {
            Place::At(guess)
        } else {
            Place::Between(low, high)
        })
    }
}

fn changes(factors: &[BigInt]) -> usize {
    let mut last = 0;
    let mut count = 0;
    for factor in factors {
        let sign = if is_zero(factor) {
            0
        } else if negative(factor) {
            -1
        } else {
            1
        };
        if sign != 0 {
            count += usize::from(last != 0 && sign != last);
            last = sign;
        }
    }
    count
}

fn shifted_by_one(factors: &mut [BigInt]) {
    for start in 0..factors.len() {
        if start % 8 == 0 && over() {
            return;
        }
        for n in (start..factors.len() - 1).rev() {
            let next = factors[n + 1].clone();
            factors[n] += next;
        }
    }
}

/// An upper limit for the number of roots between 0 and 1. It is exact if it is 0 or 1.
fn between(factors: &[BigInt]) -> usize {
    let mut turned: Vec<BigInt> = factors.iter().rev().cloned().collect();
    shifted_by_one(&mut turned);
    changes(&turned)
}

fn positive_roots(poly: &Poly, stop: &Stop) -> Result<Vec<Place>> {
    if changes(&poly.0) == 0 {
        return Ok(Vec::new());
    }
    let bound = poly.bound().max(0);
    let whole: Vec<BigInt> = poly
        .0
        .iter()
        .enumerate()
        .map(|(n, factor)| factor << (bound * n as i64))
        .collect();
    let mut found = Vec::new();
    let mut open = vec![(whole, int(0), 0i64)];
    while let Some((factors, start, depth)) = open.pop() {
        stop.check_now()?;
        let place = |n: &BigInt| Point::new(n.clone(), bound - depth);
        let count = between(&factors);
        stop.check_now()?;
        match count {
            0 => continue,
            1 => {
                let (low, high) = (place(&start), place(&(&start + 1)));
                let edge = |point: &Point| poly.sign_at(&point.to_fraction()) == 0;
                let is_inside = !edge(&low) && !edge(&high);
                stop.check_now()?;
                if is_inside {
                    found.push(Place::Between(low, high));
                    continue;
                }
            }
            _ => {}
        }
        let degree = factors.len() as i64 - 1;
        let half: Vec<BigInt> = factors
            .iter()
            .enumerate()
            .map(|(n, factor)| factor << (degree - n as i64))
            .collect();
        let mut upper = half.clone();
        shifted_by_one(&mut upper);
        let start: BigInt = start * 2;
        let middle: BigInt = &start + 1;
        if is_zero(&upper[0]) {
            found.push(Place::At(
                Point::new(middle.clone(), bound - depth - 1).to_fraction(),
            ));
        }
        open.push((upper, middle, depth + 1));
        open.push((half, start, depth + 1));
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn poly(factors: &[i64]) -> Poly {
        Poly(factors.iter().map(|factor| int(*factor)).collect())
    }

    fn look(factors: &[i64]) -> Vec<String> {
        let stop = Stop::after(Duration::from_secs(5));
        let roots = poly(factors).roots(&stop).unwrap();
        let show = |place: &Place| match place {
            Place::At(root) => root.to_string(),
            Place::Between(low, high) => {
                format!("{:.3}", f64::midpoint(low.estimate(), high.estimate()))
            }
        };
        roots.iter().map(show).collect()
    }

    #[test]
    fn every_root_is_found_once_mr24() {
        assert_eq!(look(&[-9, 0, 1]), ["-3", "3"]);
        assert_eq!(look(&[4, 0, 1]), Vec::<String>::new());
        assert_eq!(look(&[9, -6, 1]), ["3"]);
        assert_eq!(look(&[24, -50, 35, -10, 1]), ["1", "2", "3", "4"]);
        assert_eq!(look(&[0, 0, 0, -1, 2]), ["0", "1/2"]);
        assert_eq!(look(&[-2, 0, 1]).len(), 2);
        assert_eq!(look(&[1, -1, -1, 1]), ["-1", "1"]);
    }

    #[test]
    fn a_hundred_roots_are_found_mr25() {
        let stop = Stop::after(Duration::from_secs(10));
        let mut factors = vec![int(1)];
        for root in 1..=100 {
            let mut next = vec![int(0); factors.len() + 1];
            for (n, factor) in factors.iter().enumerate() {
                next[n + 1] += factor;
                next[n] -= factor * root;
            }
            factors = next;
        }
        let roots = Poly(factors).roots(&stop).unwrap();
        assert_eq!(roots.len(), 100);
        assert!(roots.iter().enumerate().all(
            |(n, place)| matches!(place, Place::At(root) if *root == Fraction::whole(n as i64 + 1))
        ));
    }
}
