use crate::float::{Result, Trouble};
use crate::number::{Fraction, divided, int, is_one, is_zero, multiplied, to_i64, whole_root};
use crate::read::Name;
use crate::stop::{Stop, over, over_soon};
use crate::tree::{E, Kind, Op, X, apply, exp, letter, number, pi, power, product, sum, whole};
use crate::value::{Value, certain};
use num_bigint::BigInt;
use std::cmp::Ordering;
use std::collections::BTreeMap;

const MOST_TERMS: usize = 1200;
/// The most parts of a form, with everything inside. A part takes about a kilobyte.
const MOST_PARTS: usize = 8000;
const MOST_TURNS: i64 = 48;

/// A formula as a sum of products in one fixed order. Two formulas with the same form are equal
/// wherever both have a value.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Form(pub BTreeMap<Term, Fraction>);

/// Factors with their exponents, each factor once.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Term(pub BTreeMap<Atom, Fraction>);

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Atom {
    Prime(BigInt),
    Pi,
    Euler,
    Letter(Name),
    /// e to the power of a term.
    Exp(Term),
    /// A prime to the power of a term.
    Base(BigInt, Term),
    Sum(Form),
    Call(Op, Form),
    Power(Form, Form),
    Other(Opaque),
}

/// A part that is not taken apart.
#[derive(Clone, Debug)]
pub struct Opaque {
    key: String,
    pub x: X,
}

impl PartialEq for Opaque {
    fn eq(&self, other: &Self) -> bool {
        self.key == other.key
    }
}

impl Eq for Opaque {}

impl PartialOrd for Opaque {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Opaque {
    fn cmp(&self, other: &Self) -> Ordering {
        self.key.cmp(&other.key)
    }
}

/// The formula is too long to be written out.
#[derive(Debug, PartialEq, Eq)]
pub enum Long {
    Long,
    Trouble(Trouble),
}

impl From<Trouble> for Long {
    fn from(trouble: Trouble) -> Self {
        Self::Trouble(trouble)
    }
}

type Made<T> = std::result::Result<T, Long>;

fn key(x: &X) -> String {
    if over_soon() {
        return String::new();
    }
    match &**x {
        E::Known(known) => format!("#{}", known.id),
        E::Number(value) => value.to_string(),
        E::Letter(name) => format!("'{name}"),
        E::Pi => "pi".into(),
        E::Euler => "e".into(),
        other => {
            let kind = match other {
                E::Sum(_) => "+".into(),
                E::Product(_) => "*".into(),
                E::Power(..) => "^".into(),
                E::Call(op, _) => format!("{op:?}"),
                E::Pair(two, ..) => format!("{two:?}"),
                E::Fold { kind, name, .. } => format!("{kind:?}{name}"),
                E::Integral { name, from, to, .. } => {
                    let side = |bound: &crate::tree::Bound| match bound {
                        crate::tree::Bound::Least => '-',
                        crate::tree::Bound::At(_) => '.',
                        crate::tree::Bound::Greatest => '+',
                    };
                    format!("int{name}{}{}", side(from), side(to))
                }
                _ => "where".into(),
            };
            let mut text = format!("({kind}");
            other.each(&mut |x| {
                text.push(' ');
                text.push_str(&key(x));
            });
            text.push(')');
            text
        }
    }
}

impl Term {
    pub fn one() -> Self {
        Self::default()
    }

    pub fn of(atom: Atom, exponent: Fraction) -> Self {
        let mut term = Self::one();
        if !exponent.is_zero() {
            term.0.insert(atom, exponent);
        }
        term
    }

    pub fn is_one(&self) -> bool {
        self.0.is_empty()
    }

    pub fn has(&self, name: &str) -> bool {
        self.0.keys().any(|atom| atom.has(name))
    }

    pub fn exponent(&self, atom: &Atom) -> Fraction {
        self.0.get(atom).cloned().unwrap_or_else(Fraction::zero)
    }

    pub fn raised(&self, by: &Fraction) -> Self {
        Self(
            self.0
                .iter()
                .map(|(atom, exponent)| (atom.clone(), exponent * by))
                .collect(),
        )
    }

    fn joined(&self, other: &Self) -> Self {
        let mut result = self.0.clone();
        for (atom, exponent) in &other.0 {
            let sum = result
                .get(atom)
                .map_or_else(|| exponent.clone(), |known| known + exponent);
            if sum.is_zero() {
                result.remove(atom);
            } else {
                result.insert(atom.clone(), sum);
            }
        }
        Self(result)
    }

    pub fn to_x(&self) -> X {
        let mut parts: Vec<X> = self
            .0
            .iter()
            .map(|(atom, exponent)| {
                let x = atom.to_x(exponent);
                x.unwrap_or_else(|x| {
                    if exponent.is_one() {
                        x
                    } else {
                        power(&x, &number(exponent.clone()))
                    }
                })
            })
            .collect();
        match parts.len() {
            0 => whole(1),
            1 => parts.remove(0),
            _ => product(parts),
        }
    }
}

impl Atom {
    pub fn has(&self, name: &str) -> bool {
        match self {
            Self::Prime(_) | Self::Pi | Self::Euler => false,
            Self::Letter(known) => &**known == name,
            Self::Exp(term) | Self::Base(_, term) => term.has(name),
            Self::Sum(form) | Self::Call(_, form) => form.has(name),
            Self::Power(one, two) => one.has(name) || two.has(name),
            Self::Other(opaque) => opaque.x.has(name),
        }
    }

    /// Whether the value is positive wherever it exists.
    pub fn positive(&self) -> bool {
        match self {
            Self::Prime(_)
            | Self::Pi
            | Self::Euler
            | Self::Exp(_)
            | Self::Base(..)
            | Self::Power(..) => true,
            // The engine itself names a letter like this if it stands for positive numbers only.
            Self::Letter(name) => name.starts_with('+'),
            _ => false,
        }
    }

    fn never_negative(&self) -> bool {
        self.positive() || matches!(self, Self::Call(Op::Abs, _))
    }

    /// The whole factor with its exponent, or the base alone.
    fn to_x(&self, exponent: &Fraction) -> std::result::Result<X, X> {
        let times = |term: &Term| match term.to_x() {
            x if exponent.is_one() => x,
            x => product(vec![number(exponent.clone()), x]),
        };
        match self {
            Self::Exp(term) => Ok(exp(&times(term))),
            Self::Base(prime, term) => {
                Ok(power(&number(Fraction::whole(prime.clone())), &times(term)))
            }
            Self::Euler => Ok(exp(&number(exponent.clone()))),
            Self::Prime(prime) => Err(number(Fraction::whole(prime.clone()))),
            Self::Pi => Err(pi()),
            Self::Letter(name) => Err(letter(name)),
            Self::Sum(form) => Err(form.to_x()),
            Self::Call(op, form) => Err(apply(*op, &form.to_x())),
            Self::Power(one, two) => Err(power(&one.to_x(), &two.to_x())),
            Self::Other(opaque) => Err(opaque.x.clone()),
        }
    }
}

/// Divides by a prime as often as possible, and tells how often. It takes out 1, 2, 4 and more at
/// once, because a large power would need a hundred thousand long divisions.
fn take_out(rest: &mut BigInt, prime: i64) -> i64 {
    if !is_zero(&(&*rest % prime)) {
        return 0;
    }
    let mut powers = vec![int(prime)];
    let mut times = 0;
    let mut take = |rest: &mut BigInt, power: &BigInt, count: i64| {
        let (quotient, over) = divided(rest, power);
        let divides = !over_soon() && is_zero(&over);
        if divides {
            *rest = quotient;
            times += count;
        }
        divides
    };
    while let Some(power) = powers.last()
        && take(rest, power, 1 << (powers.len() - 1))
    {
        powers.push(multiplied(power, power));
    }
    for (index, power) in powers.iter().enumerate().rev().skip(1) {
        take(rest, power, 1 << index);
    }
    times
}

/// Of longer numbers, in bits, no root is searched.
const LONGEST_ROOT: u64 = 20_000;

/// The primes of a number, up to a limit. The rest stays as one factor.
fn primes(value: &BigInt) -> Vec<(BigInt, i64)> {
    let mut rest = crate::number::abs(value);
    let mut found = Vec::new();
    let mut divisor = 2i64;
    while divisor < 2000 && int(divisor * divisor) <= rest {
        if over_soon() {
            return found;
        }
        let times = take_out(&mut rest, divisor);
        if times > 0 {
            found.push((int(divisor), times));
        }
        divisor += if divisor == 2 { 1 } else { 2 };
    }
    if !is_one(&rest) && !is_zero(&rest) {
        let mut times = 1;
        for n in [2u32, 3, 5] {
            while rest.bits() <= LONGEST_ROOT {
                let (root, exact) = whole_root(&rest, n);
                if !exact || rest.bits() < 2 {
                    break;
                }
                rest = root;
                times *= i64::from(n);
            }
        }
        found.push((rest, times));
    }
    found
}

impl Form {
    pub fn constant(value: Fraction) -> Self {
        Self::of(Term::one(), value)
    }

    pub fn of(term: Term, factor: Fraction) -> Self {
        let mut form = Self::default();
        if !factor.is_zero() {
            form.0.insert(term, factor);
        }
        form
    }

    fn atom(atom: Atom) -> Self {
        Self::of(Term::of(atom, Fraction::one()), Fraction::one())
    }

    pub fn is_zero(&self) -> bool {
        self.0.is_empty()
    }

    pub fn has(&self, name: &str) -> bool {
        self.0.keys().any(|term| term.has(name))
    }

    pub fn as_constant(&self) -> Option<Fraction> {
        match self.0.len() {
            0 => Some(Fraction::zero()),
            1 => self.0.get(&Term::one()).cloned(),
            _ => None,
        }
    }

    fn single(&self) -> Option<(&Term, &Fraction)> {
        if self.0.len() == 1 {
            self.0.iter().next()
        } else {
            None
        }
    }

    fn put(&mut self, term: Term, factor: &Fraction) {
        let sum = self
            .0
            .get(&term)
            .map_or_else(|| factor.clone(), |known| known + factor);
        if sum.is_zero() {
            self.0.remove(&term);
        } else {
            self.0.insert(term, sum);
        }
    }

    pub fn add(&self, other: &Self) -> Self {
        let mut result = self.clone();
        for (term, factor) in &other.0 {
            result.put(term.clone(), factor);
        }
        result
    }

    pub fn scaled(&self, by: &Fraction) -> Self {
        if by.is_zero() {
            return Self::default();
        }
        Self(
            self.0
                .iter()
                .map(|(term, factor)| (term.clone(), factor * by))
                .collect(),
        )
    }

    pub fn neg(&self) -> Self {
        self.scaled(&Fraction::whole(-1))
    }

    /// The number of parts with everything inside, up to a limit.
    fn parts(&self, limit: usize) -> usize {
        let mut count = 0;
        for term in self.0.keys() {
            if count >= limit {
                break;
            }
            count += term.parts(limit - count);
        }
        count
    }

    pub fn mul(&self, other: &Self) -> Made<Self> {
        if self.0.len() * other.0.len() > 4 * MOST_TERMS {
            return Err(Long::Long);
        }
        // The result holds each side as often as the other one has terms.
        let parts = self.parts(MOST_PARTS) * other.0.len() + other.parts(MOST_PARTS) * self.0.len();
        if parts >= MOST_PARTS {
            return Err(Long::Long);
        }
        let mut result = Self::default();
        for (one, a) in &self.0 {
            for (place, (two, b)) in other.0.iter().enumerate() {
                if place % 32 == 0 && over() {
                    return Err(Long::Trouble(Trouble::Canceled));
                }
                let joined = settle(&one.joined(two))?;
                let factor = a * b;
                for (term, inner) in joined.0 {
                    result.put(term, &(&inner * &factor));
                }
            }
        }
        if result.0.len() > MOST_TERMS {
            Err(Long::Long)
        } else {
            Ok(result)
        }
    }

    /// The largest fraction that divides every factor, always positive.
    fn content(&self) -> Fraction {
        let mut top = int(0);
        let mut bottom = int(1);
        for factor in self.0.values() {
            top = crate::number::gcd(&top, factor.top());
            let common = crate::number::gcd(&bottom, factor.bottom());
            bottom = &bottom / common * factor.bottom();
        }
        if is_zero(&top) {
            Fraction::one()
        } else {
            Fraction::new(top, bottom)
        }
    }

    fn starts_negative(&self) -> bool {
        self.0
            .values()
            .next_back()
            .is_some_and(Fraction::is_negative)
    }

    pub fn power(&self, exponent: &Fraction) -> Made<Self> {
        if exponent.is_zero() {
            return Ok(Self::constant(Fraction::one()));
        }
        if self.is_zero() {
            return if exponent.is_negative() {
                Err(Trouble::Undefined.into())
            } else {
                Ok(Self::default())
            };
        }
        if let Some((term, factor)) = self.single() {
            return term_power(term, factor, exponent);
        }
        if let Some(n) = exponent.to_i64()
            && n > 0
        {
            if n > 128 {
                return Err(Long::Long);
            }
            let mut result = self.clone();
            for _ in 1..n {
                result = result.mul(self)?;
            }
            return Ok(result);
        }
        if exponent.is_positive() && exponent.is_whole() {
            return Err(Long::Long);
        }
        let content = self.content();
        let turn = exponent.is_whole() && self.starts_negative();
        let content = if turn { -&content } else { content };
        let mut inner = self.scaled(&content.inverse().ok_or(Long::Long)?);
        let mut outside = number_power(&content, exponent).ok_or(Long::Long)?;
        let common = inner.common();
        let common = Term(
            common
                .0
                .into_iter()
                .filter(|(atom, _)| exponent.is_whole() || atom.positive())
                .collect(),
        );
        if !common.is_one() {
            let away = common.raised(&Fraction::whole(-1));
            inner = Self(
                inner
                    .0
                    .iter()
                    .map(|(term, factor)| (term.joined(&away), factor.clone()))
                    .collect(),
            );
            outside = outside.mul(&Self::of(common.raised(exponent), Fraction::one()))?;
        }
        let atom = Self::of(
            Term::of(Atom::Sum(inner), exponent.clone()),
            Fraction::one(),
        );
        outside.mul(&atom)
    }

    /// The factors that every term has, each with its smallest exponent.
    pub fn common(&self) -> Term {
        let mut terms = self.0.keys();
        let Some(first) = terms.next() else {
            return Term::one();
        };
        let mut common = first.clone();
        for term in terms {
            let atoms: Vec<Atom> = common.0.keys().chain(term.0.keys()).cloned().collect();
            for atom in atoms {
                let least = common.exponent(&atom).min(term.exponent(&atom));
                if least.is_zero() {
                    common.0.remove(&atom);
                } else {
                    common.0.insert(atom, least);
                }
            }
        }
        common
    }

    pub fn without(&self, common: &Term) -> Made<Self> {
        let away = Self::of(common.raised(&Fraction::whole(-1)), Fraction::one());
        self.mul(&away)
    }

    pub fn to_x(&self) -> X {
        let mut parts: Vec<X> = self
            .0
            .iter()
            .rev()
            .map(|(term, factor)| {
                if term.is_one() {
                    number(factor.clone())
                } else if factor.is_one() {
                    term.to_x()
                } else {
                    product(vec![number(factor.clone()), term.to_x()])
                }
            })
            .collect();
        match parts.len() {
            0 => whole(0),
            1 => parts.remove(0),
            _ => sum(parts),
        }
    }

    /// The formula without negative exponents: all terms times the same denominator.
    pub fn cleared(&self) -> Made<Self> {
        let mut form = self.clone();
        for _ in 0..24 {
            let mut lowest = Term::one();
            for term in form.0.keys() {
                for (atom, exponent) in &term.0 {
                    if exponent.is_negative() && *exponent < lowest.exponent(atom) {
                        lowest.0.insert(atom.clone(), exponent.clone());
                    }
                }
            }
            if lowest.is_one() {
                return Ok(form);
            }
            form = form.mul(&Self::of(
                lowest.raised(&Fraction::whole(-1)),
                Fraction::one(),
            ))?;
        }
        Err(Long::Long)
    }
}

/// A term in which every factor has its final shape.
fn settle(term: &Term) -> Made<Form> {
    let mut factor = Fraction::one();
    let mut rest = Term::one();
    let mut more: Vec<Form> = Vec::new();
    for (atom, exponent) in &term.0 {
        match atom {
            Atom::Prime(prime) if exponent.is_negative() || *exponent >= Fraction::one() => {
                let whole = exponent.floor();
                let times = to_i64(&whole)
                    .filter(|times| times.abs() < 100_000)
                    .ok_or(Long::Long)?;
                factor = &factor
                    * &Fraction::whole(prime.clone())
                        .power(times)
                        .ok_or(Long::Long)?;
                let part = exponent - &Fraction::whole(whole);
                if !part.is_zero() {
                    rest.0.insert(atom.clone(), part);
                }
            }
            Atom::Sum(inner) if *exponent >= Fraction::one() => {
                let whole = exponent.floor();
                more.push(inner.power(&Fraction::whole(whole.clone()))?);
                let part = exponent - &Fraction::whole(whole);
                if !part.is_zero() {
                    rest.0.insert(atom.clone(), part);
                }
            }
            Atom::Call(Op::Abs, inner)
                if exponent.is_whole() && !crate::number::is_odd(exponent.top()) =>
            {
                more.push(inner.power(exponent)?);
            }
            _ => {
                rest.0.insert(atom.clone(), exponent.clone());
            }
        }
    }
    let mut result = Form::of(rest, factor);
    for form in more {
        result = result.mul(&form)?;
    }
    Ok(result)
}

/// A positive or negative fraction to a rational power, with roots of primes.
fn number_power(value: &Fraction, exponent: &Fraction) -> Option<Form> {
    if let Some(n) = exponent.to_i64() {
        if value.bits().saturating_mul(n.unsigned_abs()) > 200_000 {
            return None;
        }
        return value.power(n).map(Form::constant);
    }
    let odd = |value: &BigInt| crate::number::is_odd(value);
    if value.is_negative() && !odd(exponent.bottom()) {
        return None;
    }
    let minus = value.is_negative() && odd(exponent.top());
    let mut term = Term::one();
    for (value, sign) in [(value.top(), 1), (value.bottom(), -1)] {
        for (prime, times) in primes(value) {
            term = term.joined(&Term::of(
                Atom::Prime(prime),
                exponent * &Fraction::whole(times * sign),
            ));
        }
    }
    let form = settle(&term).ok()?;
    Some(if minus { form.neg() } else { form })
}

fn term_power(term: &Term, factor: &Fraction, exponent: &Fraction) -> Made<Form> {
    if exponent.is_whole() {
        let outside = number_power(factor, exponent).ok_or(Long::Long)?;
        return outside.mul(&settle(&term.raised(exponent))?);
    }
    let odd = |value: &BigInt| crate::number::is_odd(value);
    let (sure, open): (BTreeMap<_, _>, BTreeMap<_, _>) = term
        .0
        .iter()
        .map(|(atom, by)| (atom.clone(), by.clone()))
        .partition(|(atom, _)| atom.never_negative());
    let sure = settle(&Term(sure).raised(exponent))?;
    if open.is_empty() {
        let outside = number_power(factor, exponent).ok_or(Trouble::Undefined)?;
        return outside.mul(&sure);
    }
    let free = !factor.is_negative() || odd(exponent.bottom());
    if open.len() == 1 && free {
        let outside = number_power(factor, exponent).ok_or(Long::Long)?;
        let (atom, by) = open.iter().next().ok_or(Long::Long)?;
        let by_all = by * exponent;
        let inner = if odd(by.bottom()) && !odd(by.top()) {
            absolute(&Form::atom(atom.clone()))?.power(&by_all)?
        } else {
            settle(&Term::of(atom.clone(), by_all))?
        };
        return outside.mul(&sure)?.mul(&inner);
    }
    let outside = number_power(&factor.abs(), exponent).ok_or(Long::Long)?;
    let sign = if factor.is_negative() {
        Fraction::whole(-1)
    } else {
        Fraction::one()
    };
    let atom = Atom::Sum(Form::of(Term(open), sign));
    outside
        .mul(&sure)?
        .mul(&Form::of(Term::of(atom, exponent.clone()), Fraction::one()))
}

fn absolute(form: &Form) -> Made<Form> {
    if let Some((term, factor)) = form.single() {
        let mut result = Form::constant(factor.abs());
        for (atom, exponent) in &term.0 {
            let even = exponent.is_whole() && !crate::number::is_odd(exponent.top());
            let sure = atom.never_negative() || even || !crate::number::is_odd(exponent.bottom());
            let part = if sure {
                Term::of(atom.clone(), exponent.clone())
            } else {
                Term::of(
                    Atom::Call(Op::Abs, Form::atom(atom.clone())),
                    exponent.clone(),
                )
            };
            result = result.mul(&settle(&part)?)?;
        }
        return Ok(result);
    }
    let content = form.content();
    let content = if form.starts_negative() {
        -&content
    } else {
        content
    };
    let inner = form.scaled(&content.inverse().ok_or(Long::Long)?);
    Ok(Form::atom(Atom::Call(Op::Abs, inner)).scaled(&content.abs()))
}

pub struct Maker<'a> {
    pub stop: &'a Stop,
}

impl Maker<'_> {
    pub fn form(&self, x: &X) -> Made<Form> {
        self.stop.check().map_err(Long::Trouble)?;
        Ok(match &**x {
            E::Number(value) => Form::constant(value.clone()),
            E::Pi => Form::atom(Atom::Pi),
            E::Euler => Form::atom(Atom::Euler),
            E::Letter(name) => Form::atom(Atom::Letter(name.clone())),
            E::Sum(parts) => {
                let mut result = Form::default();
                for part in parts {
                    result = result.add(&self.form(part)?);
                    if result.0.len() > MOST_TERMS {
                        return Err(Long::Long);
                    }
                }
                result
            }
            E::Product(parts) => {
                let mut result = Form::constant(Fraction::one());
                for part in parts {
                    result = result.mul(&self.form(part)?)?;
                }
                result
            }
            E::Power(base, exponent) => self.power(base, exponent)?,
            E::Call(op, inner) => {
                let inner = self.form(inner)?;
                self.call(*op, &inner, x)?
            }
            E::Where(one, _) => self.form(one)?,
            E::Known(known) => match &known.kind {
                Kind::Value(value) => self.form(value)?,
                Kind::Root { .. } => self.opaque(x)?,
            },
            E::Pair(..) | E::Fold { .. } | E::Integral { .. } => self.opaque(x)?,
        })
    }

    fn opaque(&self, x: &X) -> Made<Form> {
        let mut letters = std::collections::BTreeSet::new();
        x.letters(&mut letters);
        if letters.is_empty() && !matches!(**x, E::Known(_)) {
            let value = certain(self.stop, |attempt| attempt.value(x));
            return match value {
                Ok(Value::Exact(value)) => Ok(Form::constant(value)),
                Ok(Value::Near(_)) => Ok(Form::atom(Atom::Other(Opaque {
                    key: key(x),
                    x: x.clone(),
                }))),
                Err(trouble) => Err(trouble.into()),
            };
        }
        Ok(Form::atom(Atom::Other(Opaque {
            key: key(x),
            x: x.clone(),
        })))
    }

    fn power(&self, base: &X, exponent: &X) -> Made<Form> {
        let exponent = self.form(exponent)?;
        if matches!(**base, E::Euler) {
            return self.exponential(&Atom::Euler, &exponent);
        }
        let base = self.form(base)?;
        if let Some(value) = exponent.as_constant() {
            return base.power(&value);
        }
        if let Some((term, factor)) = base.single()
            && factor.is_positive()
            && term
                .0
                .keys()
                .all(|atom| matches!(atom, Atom::Prime(_) | Atom::Euler))
        {
            let mut result = Form::constant(Fraction::one());
            for (value, sign) in [(factor.top(), 1), (factor.bottom(), -1)] {
                for (prime, times) in primes(value) {
                    let by = exponent.scaled(&Fraction::whole(times * sign));
                    result = result.mul(&self.exponential(&Atom::Prime(prime), &by)?)?;
                }
            }
            for (atom, by) in &term.0 {
                result = result.mul(&self.exponential(atom, &exponent.scaled(by))?)?;
            }
            return Ok(result);
        }
        Ok(Form::atom(Atom::Power(base, exponent)))
    }

    /// A constant base to the power of a sum becomes a product.
    fn exponential(&self, base: &Atom, exponent: &Form) -> Made<Form> {
        let mut result = Form::constant(Fraction::one());
        for (term, factor) in &exponent.0 {
            let part = if term.is_one() {
                settle(&Term::of(base.clone(), factor.clone()))?
            } else if let (Atom::Euler, Some(Atom::Call(Op::Ln, inner))) = (base, term.only()) {
                inner.power(factor)?
            } else {
                let atom = match base {
                    Atom::Prime(prime) => Atom::Base(prime.clone(), term.clone()),
                    _ => Atom::Exp(term.clone()),
                };
                Form::of(Term::of(atom, factor.clone()), Fraction::one())
            };
            result = result.mul(&part)?;
        }
        Ok(result)
    }

    fn call(&self, op: Op, inner: &Form, x: &X) -> Made<Form> {
        Ok(match op {
            Op::Sin => turned(inner, false),
            Op::Cos => turned(inner, true),
            Op::Tan => {
                turned(inner, false).mul(&turned(inner, true).power(&Fraction::whole(-1))?)?
            }
            Op::Acos => {
                let half = Form::atom(Atom::Pi).scaled(&Fraction::of(1, 2));
                half.add(&odd_call(Op::Asin, inner).neg())
            }
            Op::Asin | Op::Atan => odd_call(op, inner),
            Op::Sinh | Op::Cosh | Op::Tanh => {
                let up = self.exponential(&Atom::Euler, inner)?;
                let down = self.exponential(&Atom::Euler, &inner.neg())?;
                let half = Fraction::of(1, 2);
                match op {
                    Op::Sinh => up.add(&down.neg()).scaled(&half),
                    Op::Cosh => up.add(&down).scaled(&half),
                    _ => up
                        .add(&down.neg())
                        .mul(&up.add(&down).power(&Fraction::whole(-1))?)?,
                }
            }
            Op::Ln => self.logarithm(inner)?,
            Op::Abs => {
                let mut letters = std::collections::BTreeSet::new();
                x.letters(&mut letters);
                if letters.is_empty() {
                    let sign = crate::value::sign(&inner.to_x(), self.stop)?;
                    inner.scaled(&Fraction::whole(if sign < 0 { -1 } else { 1 }))
                } else {
                    absolute(inner)?
                }
            }
            Op::Sign | Op::Floor | Op::Factorial => self.opaque(x)?,
        })
    }

    fn logarithm(&self, inner: &Form) -> Made<Form> {
        let ln = |value: Form| Form::atom(Atom::Call(Op::Ln, value));
        let of_number = |value: &Fraction| {
            let mut result = Form::default();
            for (value, sign) in [(value.top(), 1), (value.bottom(), -1)] {
                for (prime, times) in primes(value) {
                    let part = ln(Form::constant(Fraction::whole(prime)));
                    result = result.add(&part.scaled(&Fraction::whole(times * sign)));
                }
            }
            result
        };
        if inner.is_zero() {
            return Err(Trouble::Undefined.into());
        }
        let Some((term, factor)) = inner.single() else {
            let content = inner.content();
            let rest = inner.scaled(&content.inverse().ok_or(Long::Long)?);
            return Ok(of_number(&content).add(&ln(rest)));
        };
        if term.is_one() && factor.is_negative() {
            return Err(Trouble::Undefined.into());
        }
        let mut result = of_number(&factor.abs());
        let mut open = Term::one();
        for (atom, exponent) in &term.0 {
            match atom {
                Atom::Euler => result = result.add(&Form::constant(exponent.clone())),
                Atom::Exp(inner) => result = result.add(&Form::of(inner.clone(), exponent.clone())),
                Atom::Base(prime, inner) => {
                    let part = ln(Form::constant(Fraction::whole(prime.clone()))).scaled(exponent);
                    result = result.add(&part.mul(&Form::of(inner.clone(), Fraction::one()))?);
                }
                _ if atom.positive() => {
                    let part = Form::atom(atom.clone());
                    let part = if let Atom::Prime(_) = atom {
                        ln(part_of_prime(atom))
                    } else {
                        ln(part)
                    };
                    result = result.add(&part.scaled(exponent));
                }
                _ => {
                    open.0.insert(atom.clone(), exponent.clone());
                }
            }
        }
        if open.is_one() {
            return if factor.is_negative() {
                Err(Trouble::Undefined.into())
            } else {
                Ok(result)
            };
        }
        if open.0.len() == 1
            && factor.is_positive()
            && let Some((atom, exponent)) = open.0.iter().next()
        {
            let even =
                crate::number::is_odd(exponent.bottom()) && !crate::number::is_odd(exponent.top());
            let base = Form::atom(atom.clone());
            let base = if even { absolute(&base)? } else { base };
            return Ok(result.add(&ln(base).scaled(exponent)));
        }
        let sign = if factor.is_negative() {
            Fraction::whole(-1)
        } else {
            Fraction::one()
        };
        Ok(result.add(&ln(Form::of(open, sign))))
    }

    /// Writes all angles with as few angles as possible, and sin² as 1 − cos².
    pub fn turned_out(&self, form: &Form) -> Made<Form> {
        let mut found = Vec::new();
        for atom in form.0.keys().flat_map(|term| term.0.keys()) {
            angles(atom, &mut found);
        }
        let Some(first) = found.first() else {
            return Ok(form.clone());
        };
        let steps = match common_angle(first, &found) {
            Some(angle) => Steps::One(angle),
            None => Steps::Many(common_steps(&found)?),
        };
        self.with_steps(form, &steps)
    }

    fn with_steps(&self, form: &Form, steps: &Steps) -> Made<Form> {
        let mut result = Form::default();
        for (term, factor) in &form.0 {
            self.stop.check().map_err(Long::Trouble)?;
            let mut part = Form::constant(factor.clone());
            for (atom, exponent) in &term.0 {
                let inner = match atom {
                    Atom::Call(op @ (Op::Sin | Op::Cos), angle) => {
                        let (sin, cos) = spread(angle, steps)?;
                        if *op == Op::Sin { sin } else { cos }
                    }
                    Atom::Sum(inner) => self.with_steps(inner, steps)?,
                    _ => Form::atom(atom.clone()),
                };
                part = squares(&part.mul(&inner.power(exponent)?)?)?;
            }
            result = result.add(&part);
        }
        Ok(result)
    }

    /// The numerator of the formula in its simplest form. It is zero wherever the formula is zero.
    pub fn numerator(&self, x: &X) -> Made<Form> {
        let form = self.form(x)?;
        squares(&self.turned_out(&form)?.cleared()?)
    }
}

fn part_of_prime(atom: &Atom) -> Form {
    match atom {
        Atom::Prime(prime) => Form::constant(Fraction::whole(prime.clone())),
        other => Form::atom(other.clone()),
    }
}

impl Term {
    fn parts(&self, limit: usize) -> usize {
        let mut count = 1;
        for atom in self.0.keys() {
            if count >= limit {
                break;
            }
            let rest = limit - count;
            count += 1 + match atom {
                Atom::Sum(inner) | Atom::Call(_, inner) => inner.parts(rest),
                Atom::Exp(inner) | Atom::Base(_, inner) => inner.parts(rest),
                Atom::Power(base, exponent) => base.parts(rest) + exponent.parts(rest),
                _ => 0,
            };
        }
        count
    }

    /// The only factor, if it has the exponent one.
    pub fn only(&self) -> Option<&Atom> {
        let (atom, exponent) = self.0.iter().next()?;
        (self.0.len() == 1 && exponent.is_one()).then_some(atom)
    }
}

fn odd_call(op: Op, inner: &Form) -> Form {
    if inner.is_zero() {
        return Form::default();
    }
    if inner.starts_negative() {
        return Form::atom(Atom::Call(op, inner.neg())).neg();
    }
    Form::atom(Atom::Call(op, inner.clone()))
}

fn exact_angle(turn: &Fraction, cos: bool) -> Option<Form> {
    let part = if cos {
        &(turn * &Fraction::one()) + &Fraction::of(1, 2)
    } else {
        turn.clone()
    };
    let twelfth = (&part * &Fraction::whole(12)).to_i64()?.rem_euclid(24);
    let (place, sign) = if twelfth >= 12 {
        (twelfth - 12, -1)
    } else {
        (twelfth, 1)
    };
    let place = if place > 6 { 12 - place } else { place };
    let half = Fraction::of(sign, 2);
    let root = |n: i64| {
        Form::of(
            Term::of(Atom::Prime(int(n)), Fraction::of(1, 2)),
            half.clone(),
        )
    };
    match place {
        0 => Some(Form::default()),
        2 => Some(Form::constant(half)),
        3 => Some(root(2)),
        4 => Some(root(3)),
        6 => Some(Form::constant(Fraction::whole(sign))),
        _ => None,
    }
}

/// The sine or cosine of an angle, without its quarter turns and with a positive first factor.
fn turned(angle: &Form, cos: bool) -> Form {
    let straight = Term::of(Atom::Pi, Fraction::one());
    let turn = angle
        .0
        .get(&straight)
        .cloned()
        .unwrap_or_else(Fraction::zero);
    if angle.0.len() == usize::from(!turn.is_zero())
        && let Some(value) = exact_angle(&turn, cos)
    {
        return value;
    }
    let quarters = (&(&turn * &Fraction::whole(2)) + &Fraction::of(1, 2)).floor();
    let mut rest = angle.clone();
    rest.put(
        straight,
        &-&(&Fraction::whole(quarters.clone()) * &Fraction::of(1, 2)),
    );
    let quarter = to_i64(&(quarters % 4)).unwrap_or(0).rem_euclid(4);
    let quarter = if cos { quarter + 1 } else { quarter };
    let (cos, minus) = (quarter % 2 == 1, quarter % 4 >= 2);
    let back = rest.starts_negative();
    let rest = if back { rest.neg() } else { rest };
    let result = Form::atom(Atom::Call(if cos { Op::Cos } else { Op::Sin }, rest));
    if minus != (back && !cos) {
        result.neg()
    } else {
        result
    }
}

fn common_step(one: &Fraction, two: &Fraction) -> Fraction {
    let top = crate::number::gcd(&(one.top() * two.bottom()), &(two.top() * one.bottom()));
    Fraction::new(top, one.bottom() * two.bottom())
}

/// How the angles of a formula are written: as multiples of one angle, or part by part.
enum Steps {
    One(Form),
    Many(BTreeMap<Term, Fraction>),
}

fn angles(atom: &Atom, found: &mut Vec<Form>) {
    match atom {
        Atom::Call(Op::Sin | Op::Cos, angle) if !found.contains(angle) => found.push(angle.clone()),
        Atom::Sum(inner) => inner
            .0
            .keys()
            .flat_map(|term| term.0.keys())
            .for_each(|atom| angles(atom, found)),
        _ => {}
    }
}

/// How often an angle holds another one, if it is a multiple of it.
fn multiple(angle: &Form, of: &Form) -> Option<Fraction> {
    let (term, factor) = of.0.iter().next()?;
    let ratio = angle.0.get(term)? / factor;
    (of.scaled(&ratio) == *angle).then_some(ratio)
}

fn common_angle(first: &Form, found: &[Form]) -> Option<Form> {
    let mut step: Option<Fraction> = None;
    for angle in found {
        let ratio = multiple(angle, first)?.abs();
        step = Some(step.map_or_else(|| ratio.clone(), |known| common_step(&known, &ratio)));
    }
    let angle = first.scaled(&step?);
    found
        .iter()
        .all(|other| {
            multiple(other, &angle)
                .and_then(|times| times.to_i64())
                .is_some_and(|times| times.abs() <= MOST_TURNS)
        })
        .then_some(angle)
}

fn common_steps(found: &[Form]) -> Made<BTreeMap<Term, Fraction>> {
    let mut steps: BTreeMap<Term, Fraction> = BTreeMap::new();
    for angle in found {
        if angle.0.len() > 4 {
            return Err(Long::Long);
        }
        for (term, factor) in &angle.0 {
            let step = steps
                .get(term)
                .map_or_else(|| factor.abs(), |known| common_step(known, factor));
            steps.insert(term.clone(), step);
        }
    }
    Ok(steps)
}

/// The sine and cosine of an angle, written with the common steps of all angles.
fn spread(angle: &Form, steps: &Steps) -> Made<(Form, Form)> {
    let mut parts: Vec<(Form, i64)> = Vec::new();
    match steps {
        Steps::One(step) => {
            let times = multiple(angle, step)
                .and_then(|times| times.to_i64())
                .ok_or(Long::Long)?;
            parts.push((step.clone(), times));
        }
        Steps::Many(steps) => {
            for (term, factor) in &angle.0 {
                let step = steps.get(term).ok_or(Long::Long)?;
                let times = (factor / step).to_i64().ok_or(Long::Long)?;
                parts.push((Form::of(term.clone(), step.clone()), times));
            }
        }
    }
    let (mut sin, mut cos) = (Form::default(), Form::constant(Fraction::one()));
    for (one, times) in parts {
        if times.abs() > MOST_TURNS {
            return Err(Long::Long);
        }
        let (one_sin, one_cos) = (turned(&one, false), turned(&one, true));
        let one_sin = if times < 0 { one_sin.neg() } else { one_sin };
        for _ in 0..times.abs() {
            let next = squares(&sin.mul(&one_cos)?.add(&cos.mul(&one_sin)?))?;
            cos = squares(&cos.mul(&one_cos)?.add(&sin.mul(&one_sin)?.neg()))?;
            sin = next;
        }
    }
    Ok((sin, cos))
}

/// Every even power of a sine as a power of its cosine.
pub fn squares(form: &Form) -> Made<Form> {
    let mut form = form.clone();
    loop {
        if over() {
            return Err(Long::Trouble(Trouble::Canceled));
        }
        let found = form.0.keys().find_map(|term| {
            let two = Fraction::whole(2);
            let sine = term.0.iter().find(|(atom, by)| {
                matches!(atom, Atom::Call(Op::Sin, _)) && by.is_whole() && **by >= two
            });
            sine.map(|(atom, by)| (term.clone(), atom.clone(), by.clone()))
        });
        let Some((term, sine, exponent)) = found else {
            return Ok(form);
        };
        let Atom::Call(_, angle) = &sine else {
            return Ok(form);
        };
        let factor = form.0.remove(&term).ok_or(Long::Long)?;
        let mut rest = term;
        rest.0.remove(&sine);
        let half = exponent.floor() / 2;
        if crate::number::is_odd(exponent.top()) {
            rest.0.insert(sine.clone(), Fraction::one());
        }
        let cos = Term::of(Atom::Call(Op::Cos, angle.clone()), Fraction::whole(2));
        let inner = Form::constant(Fraction::one()).add(&Form::of(cos, Fraction::whole(-1)));
        let inner = inner.power(&Fraction::whole(half))?;
        form = form.add(&Form::of(rest, factor).mul(&inner)?);
    }
}

/// The exact fraction behind a formula without letters, if its form shows one.
pub fn exact(x: &X, stop: &Stop) -> Result<Option<Fraction>> {
    let maker = Maker { stop };
    match maker.form(x).and_then(|form| maker.turned_out(&form)) {
        Ok(form) => Ok(form.as_constant()),
        Err(Long::Trouble(trouble @ (Trouble::Canceled | Trouble::TooLong))) => Err(trouble),
        Err(_) => Ok(None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn primes_are_taken_out_completely() {
        for (two, three, seven, rest) in [
            (0, 0, 0, 1),
            (1, 0, 0, 1),
            (7, 8, 9, 1),
            (0, 1000, 1, 2_147_483_647),
            (1023, 1024, 1025, 1),
            (0, 99_991, 0, 1),
        ] {
            let powers = [(2, two), (3, three), (7, seven)];
            let value = powers.iter().fold(int(rest), |all, (prime, times)| {
                all * crate::number::power(&int(*prime), *times)
            });
            let mut wanted: Vec<_> = powers
                .iter()
                .filter(|(_, times)| *times > 0)
                .map(|(prime, times)| (int(*prime), *times as i64))
                .collect();
            if rest > 1 {
                wanted.push((int(rest), 1));
            }
            assert_eq!(primes(&value), wanted, "{two} {three} {seven} {rest}");
        }
    }
}
