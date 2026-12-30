use crate::float::{Interval, Result, Trouble};
use crate::number::Fraction;
use crate::read::{Fold, Name};
use crate::stop::over_soon;
use crate::value::Value;
use std::collections::BTreeSet;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

pub type X = Arc<E>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Op {
    Sin,
    Cos,
    Tan,
    Asin,
    Acos,
    Atan,
    Sinh,
    Cosh,
    Tanh,
    Ln,
    Abs,
    Sign,
    Floor,
    Factorial,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Two {
    Gcd,
    Lcm,
    Choose,
    Permute,
}

/// A formula. Nothing in it is simplified, so its value exists exactly where the typed formula has one.
#[derive(Clone, Debug)]
pub enum E {
    Number(Fraction),
    Pi,
    Euler,
    Letter(Name),
    Sum(Parts),
    Product(Parts),
    Power(X, X),
    Call(Op, X),
    Pair(Two, X, X),
    Fold {
        kind: Fold,
        name: Name,
        from: X,
        to: X,
        body: X,
    },
    Integral {
        name: Name,
        from: Bound,
        to: Bound,
        body: X,
    },
    /// The first formula, but only where the second one has a value.
    Where(X, X),
    Known(Arc<Known>),
}

#[derive(Clone, Debug)]
pub enum Bound {
    Least,
    At(X),
    Greatest,
}

/// A number that other rows can use. It remembers the digits that were already calculated.
#[derive(Debug)]
pub struct Known {
    pub id: u64,
    pub kind: Kind,
    pub cache: Mutex<Option<(u32, Value)>>,
}

#[derive(Debug)]
pub enum Kind {
    Value(X),
    /// The only root of the formula in the interval. The formula changes its sign there.
    Root {
        formula: X,
        slope: X,
        name: Name,
        near: Interval,
    },
}

static NEXT: AtomicU64 = AtomicU64::new(1);

impl Known {
    pub fn new(kind: Kind) -> Arc<Self> {
        Arc::new(Self {
            id: NEXT.fetch_add(1, Ordering::Relaxed),
            kind,
            cache: Mutex::new(None),
        })
    }
}

pub fn number(value: Fraction) -> X {
    Arc::new(E::Number(value))
}

pub fn whole(value: i64) -> X {
    number(Fraction::whole(value))
}

/// The exact value of a binary number. One that is far from 1 stays a power of two.
pub fn point(value: &crate::float::Point) -> X {
    if value.is_far() {
        let (whole_part, exponent) = value.parts();
        product(vec![
            number(Fraction::whole(whole_part.clone())),
            to_the(&whole(2), exponent),
        ])
    } else {
        number(value.to_fraction())
    }
}

pub fn letter(name: &Name) -> X {
    Arc::new(E::Letter(name.clone()))
}

/// A list whose memory is given back in the background if it is long.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Many<T: Send + 'static>(Vec<T>);

/// The parts of a sum, a product or a list.
pub type Parts = Many<X>;

const MANY: usize = 256;

impl<T: Send + 'static> Drop for Many<T> {
    fn drop(&mut self) {
        if self.0.len() > MANY {
            crate::stop::give_back(std::mem::take(&mut self.0));
        }
    }
}

impl<T: Send + 'static> Default for Many<T> {
    fn default() -> Self {
        Self(Vec::new())
    }
}

impl<T: Send + 'static> std::ops::Deref for Many<T> {
    type Target = Vec<T>;
    fn deref(&self) -> &Vec<T> {
        &self.0
    }
}

impl<T: Send + 'static> std::ops::DerefMut for Many<T> {
    fn deref_mut(&mut self) -> &mut Vec<T> {
        &mut self.0
    }
}

impl<T: Send + 'static> From<Vec<T>> for Many<T> {
    fn from(parts: Vec<T>) -> Self {
        Self(parts)
    }
}

impl<T: Send + 'static> FromIterator<T> for Many<T> {
    fn from_iter<Source: IntoIterator<Item = T>>(source: Source) -> Self {
        let mut parts = Self::default();
        parts.0.extend(source);
        parts
    }
}

impl<T: Send + 'static> IntoIterator for Many<T> {
    type Item = T;
    type IntoIter = std::vec::IntoIter<T>;
    fn into_iter(mut self) -> Self::IntoIter {
        std::mem::take(&mut self.0).into_iter()
    }
}

impl<'a, T: Send + 'static> IntoIterator for &'a Many<T> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;
    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}

pub fn sum(parts: impl Into<Parts>) -> X {
    Arc::new(E::Sum(parts.into()))
}

pub fn product(parts: impl Into<Parts>) -> X {
    Arc::new(E::Product(parts.into()))
}

pub fn neg(x: &X) -> X {
    product(vec![whole(-1), x.clone()])
}

pub fn minus(one: &X, two: &X) -> X {
    sum(vec![one.clone(), neg(two)])
}

pub fn power(base: &X, exponent: &X) -> X {
    Arc::new(E::Power(base.clone(), exponent.clone()))
}

pub fn to_the(base: &X, exponent: i64) -> X {
    power(base, &whole(exponent))
}

pub fn over(one: &X, two: &X) -> X {
    product(vec![one.clone(), to_the(two, -1)])
}

pub fn root(x: &X, n: i64) -> X {
    power(x, &number(Fraction::of(1, n)))
}

pub fn apply(op: Op, x: &X) -> X {
    Arc::new(E::Call(op, x.clone()))
}

pub fn exp(x: &X) -> X {
    power(&Arc::new(E::Euler), x)
}

pub fn pi() -> X {
    Arc::new(E::Pi)
}

pub fn known(value: &X) -> X {
    Arc::new(E::Known(Known::new(Kind::Value(value.clone()))))
}

impl E {
    pub fn each(&self, work: &mut dyn FnMut(&X)) {
        match self {
            Self::Number(_) | Self::Pi | Self::Euler | Self::Letter(_) | Self::Known(_) => {}
            Self::Sum(parts) | Self::Product(parts) => parts.iter().for_each(work),
            Self::Power(one, two) | Self::Pair(_, one, two) | Self::Where(one, two) => {
                work(one);
                work(two);
            }
            Self::Call(_, x) => work(x),
            Self::Fold { from, to, body, .. } => {
                work(from);
                work(to);
                work(body);
            }
            Self::Integral { from, to, body, .. } => {
                for bound in [from, to] {
                    if let Bound::At(x) = bound {
                        work(x);
                    }
                }
                work(body);
            }
        }
    }

    pub fn has(&self, name: &str) -> bool {
        if over_soon() {
            return false;
        }
        match self {
            Self::Letter(known) => &**known == name,
            Self::Fold {
                name: own,
                from,
                to,
                body,
                ..
            } => from.has(name) || to.has(name) || (&**own != name && body.has(name)),
            Self::Integral {
                name: own,
                from,
                to,
                body,
            } => {
                let bound = |bound: &Bound| matches!(bound, Bound::At(x) if x.has(name));
                bound(from) || bound(to) || (&**own != name && body.has(name))
            }
            _ => {
                let mut found = false;
                self.each(&mut |x| found = found || x.has(name));
                found
            }
        }
    }

    pub fn letters(&self, found: &mut BTreeSet<Name>) {
        if over_soon() {
            return;
        }
        match self {
            Self::Letter(name) => {
                found.insert(name.clone());
            }
            Self::Fold { name, body, .. } | Self::Integral { name, body, .. } => {
                let mut inner = BTreeSet::new();
                body.letters(&mut inner);
                inner.remove(name);
                found.extend(inner);
                let body = Arc::as_ptr(body);
                self.each(&mut |x| {
                    if Arc::as_ptr(x) != body {
                        x.letters(found);
                    }
                });
            }
            _ => self.each(&mut |x| x.letters(found)),
        }
    }

    /// Whether formulas stand inside each other more often than the limit.
    pub fn deeper_than(&self, limit: usize) -> bool {
        if limit == 0 {
            return true;
        }
        let mut deeper = false;
        self.each(&mut |x| deeper = deeper || x.deeper_than(limit - 1));
        deeper
    }

    /// The number of parts, up to a limit.
    pub fn size(&self, limit: usize) -> usize {
        let mut count = 1;
        self.each(&mut |x| {
            if count < limit {
                count += x.size(limit - count);
            }
        });
        count
    }
}

pub fn put(x: &X, name: &str, by: &X) -> X {
    if over_soon() || !x.has(name) {
        return x.clone();
    }
    let all = |parts: &[X]| parts.iter().map(|part| put(part, name, by)).collect();
    Arc::new(match &**x {
        E::Letter(_) => return by.clone(),
        E::Sum(parts) => E::Sum(all(parts)),
        E::Product(parts) => E::Product(all(parts)),
        E::Power(one, two) => E::Power(put(one, name, by), put(two, name, by)),
        E::Pair(two, a, b) => E::Pair(*two, put(a, name, by), put(b, name, by)),
        E::Where(one, two) => E::Where(put(one, name, by), put(two, name, by)),
        E::Call(op, inner) => E::Call(*op, put(inner, name, by)),
        E::Fold {
            kind,
            name: own,
            from,
            to,
            body,
        } => E::Fold {
            kind: *kind,
            name: own.clone(),
            from: put(from, name, by),
            to: put(to, name, by),
            body: if &**own == name {
                body.clone()
            } else {
                put(body, name, by)
            },
        },
        E::Integral {
            name: own,
            from,
            to,
            body,
        } => {
            let bound = |bound: &Bound| match bound {
                Bound::At(x) => Bound::At(put(x, name, by)),
                other => other.clone(),
            };
            E::Integral {
                name: own.clone(),
                from: bound(from),
                to: bound(to),
                body: if &**own == name {
                    body.clone()
                } else {
                    put(body, name, by)
                },
            }
        }
        E::Number(_) | E::Pi | E::Euler | E::Known(_) => return x.clone(),
    })
}

fn is_number(x: &X, value: i64) -> bool {
    matches!(&**x, E::Number(number) if *number == Fraction::whole(value))
}

fn tidy_sum(parts: Vec<X>) -> X {
    let mut parts: Vec<X> = parts
        .into_iter()
        .filter(|part| !is_number(part, 0))
        .collect();
    match parts.len() {
        0 => whole(0),
        1 => parts.remove(0),
        _ => sum(parts),
    }
}

fn tidy_product(parts: Vec<X>) -> X {
    if parts.iter().any(|part| is_number(part, 0)) {
        return whole(0);
    }
    let mut parts: Vec<X> = parts
        .into_iter()
        .filter(|part| !is_number(part, 1))
        .collect();
    match parts.len() {
        0 => whole(1),
        1 => parts.remove(0),
        _ => product(parts),
    }
}

/// The slope by the rules of calculus. It is right wherever the formula itself has a value and a slope.
pub fn slope(x: &X, name: &str) -> Result<X> {
    if over_soon() {
        return Err(Trouble::TooLong);
    }
    if !x.has(name) {
        return Ok(whole(0));
    }
    Ok(match &**x {
        E::Letter(_) => whole(1),
        E::Sum(parts) => {
            let slopes: Result<Vec<X>> = parts.iter().map(|part| slope(part, name)).collect();
            tidy_sum(slopes?)
        }
        E::Product(parts) => {
            let mut terms = Vec::new();
            for (place, part) in parts.iter().enumerate() {
                if part.has(name) {
                    let mut term = parts.clone();
                    term[place] = slope(part, name)?;
                    terms.push(tidy_product(term.into_iter().collect()));
                }
            }
            tidy_sum(terms)
        }
        E::Power(base, exponent) if !exponent.has(name) => {
            let less = match &**exponent {
                E::Number(value) => number(value - &Fraction::one()),
                _ => minus(exponent, &whole(1)),
            };
            let lower = if is_number(&less, 1) {
                base.clone()
            } else {
                power(base, &less)
            };
            let lower = if is_number(&less, 0) { whole(1) } else { lower };
            tidy_product(vec![exponent.clone(), lower, slope(base, name)?])
        }
        E::Power(base, exponent) if !base.has(name) => {
            let factor = if matches!(**base, E::Euler) {
                whole(1)
            } else {
                apply(Op::Ln, base)
            };
            tidy_product(vec![x.clone(), factor, slope(exponent, name)?])
        }
        E::Power(base, exponent) => {
            let first = tidy_product(vec![slope(exponent, name)?, apply(Op::Ln, base)]);
            let second = tidy_product(vec![exponent.clone(), slope(base, name)?, to_the(base, -1)]);
            tidy_product(vec![x.clone(), tidy_sum(vec![first, second])])
        }
        E::Call(op, inner) => {
            let one = whole(1);
            let square = |x: &X| to_the(x, 2);
            let outer = match op {
                Op::Sin => apply(Op::Cos, inner),
                Op::Cos => neg(&apply(Op::Sin, inner)),
                Op::Tan => to_the(&apply(Op::Cos, inner), -2),
                Op::Asin => to_the(&root(&minus(&one, &square(inner)), 2), -1),
                Op::Acos => neg(&to_the(&root(&minus(&one, &square(inner)), 2), -1)),
                Op::Atan => to_the(&sum(vec![one, square(inner)]), -1),
                Op::Sinh => apply(Op::Cosh, inner),
                Op::Cosh => apply(Op::Sinh, inner),
                Op::Tanh => to_the(&apply(Op::Cosh, inner), -2),
                Op::Ln => to_the(inner, -1),
                Op::Abs => over(inner, x),
                Op::Sign | Op::Floor | Op::Factorial => return Err(Trouble::Undefined),
            };
            tidy_product(vec![outer, slope(inner, name)?])
        }
        E::Fold {
            kind: Fold::Sum,
            name: own,
            from,
            to,
            body,
        } if !from.has(name) && !to.has(name) => {
            let body = slope(body, name)?;
            Arc::new(E::Fold {
                kind: Fold::Sum,
                name: own.clone(),
                from: from.clone(),
                to: to.clone(),
                body,
            })
        }
        E::Where(one, _) => slope(one, name)?,
        E::Integral {
            name: own,
            from,
            to,
            body,
        } => {
            let mut parts = Vec::new();
            for (bound, sign) in [(to, 1), (from, -1)] {
                if let Bound::At(edge) = bound
                    && edge.has(name)
                {
                    parts.push(product(vec![
                        whole(sign),
                        put(body, own, edge),
                        slope(edge, name)?,
                    ]));
                }
            }
            if &**own != name && body.has(name) {
                let body = slope(body, name)?;
                parts.push(Arc::new(E::Integral {
                    name: own.clone(),
                    from: from.clone(),
                    to: to.clone(),
                    body,
                }));
            }
            tidy_sum(parts)
        }
        _ => return Err(Trouble::Undefined),
    })
}

/// a + b·π, if the formula has exactly this form.
pub fn with_pi(x: &X) -> Option<(Fraction, Fraction)> {
    Some(match &**x {
        E::Number(value) => (value.clone(), Fraction::zero()),
        E::Pi => (Fraction::zero(), Fraction::one()),
        E::Sum(parts) => {
            let mut both = (Fraction::zero(), Fraction::zero());
            for part in parts {
                let (a, b) = with_pi(part)?;
                both = (&both.0 + &a, &both.1 + &b);
            }
            both
        }
        E::Product(parts) => {
            let mut both = (Fraction::one(), Fraction::zero());
            for part in parts {
                let (a, b) = with_pi(part)?;
                if !both.1.is_zero() && !b.is_zero() {
                    return None;
                }
                both = (&both.0 * &a, &(&both.0 * &b) + &(&both.1 * &a));
            }
            both
        }
        E::Power(base, exponent) => {
            let (a, b) = with_pi(base)?;
            match &**exponent {
                E::Number(value) if b.is_zero() && value.top().bits() < 8 => {
                    (a.power(value.to_i64()?)?, b)
                }
                _ => return None,
            }
        }
        E::Where(one, _) => with_pi(one)?,
        E::Known(known) => match &known.kind {
            Kind::Value(value) => with_pi(value)?,
            Kind::Root { .. } => return None,
        },
        _ => return None,
    })
}
