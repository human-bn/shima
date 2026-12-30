use crate::float::{Interval, Point, Result, Trouble};
use crate::form::{Atom, Form, Long, Maker, Term, squares};
use crate::number::{Fraction, int, to_i64};
use crate::poly::{Place, Poly};
use crate::quick::{Jet, Quick, Range};
use crate::read::Name;
use crate::stop::{Later, Stop, over_soon};
use crate::tree::{
    E, Kind, Known, Op, X, apply, exp, known, letter, minus, neg, number, over, pi, product, put,
    root, slope, sum, to_the, whole,
};
use crate::value::{Attempt, Value, certain, near, sign};
use std::cell::Cell;
use std::cmp::Ordering;
use std::sync::Arc;

pub const MOST_ROOTS: usize = 100;
const MOST_BOXES: usize = 40_000;
const DEEPEST: usize = 14;

/// Where a formula is zero.
#[derive(Clone, Debug)]
pub enum Zeros {
    /// Both sides are the same formula.
    Every,
    Some(Vec<X>),
    /// The zeros of one period, which repeats without an end.
    Endless {
        first: Vec<X>,
        period: X,
        /// Whether these are all zeros. Families whose periods do not fit each other cannot be joined.
        all: bool,
    },
    /// The search has ended without a proof, or there are too many.
    Open,
}

use Zeros::{Endless, Every, Open};

impl Zeros {
    fn none() -> Self {
        Self::Some(Vec::new())
    }

    fn join(self, other: Self, stop: &Stop) -> Self {
        match (self, other) {
            (Every, _) | (_, Every) => Every,
            (Open, _) | (_, Open) => Open,
            (Self::Some(mut one), Self::Some(two)) => {
                one.extend(two);
                Self::Some(one)
            }
            (Self::Some(more), Endless { first, period, all })
            | (Endless { first, period, all }, Self::Some(more)) => Endless {
                first,
                period,
                all: all && more.is_empty(),
            },
            (one @ Endless { .. }, two @ Endless { .. }) => both(one, two, stop),
        }
    }
}

/// Two endless families as one, over the shortest stretch in which both repeat.
fn both(one: Zeros, two: Zeros, stop: &Stop) -> Zeros {
    let (
        Endless { first, period, all },
        Endless {
            first: others,
            period: other,
            all: whole_other,
        },
    ) = (one, two)
    else {
        return Open;
    };
    let turns = over_exact(&other, &period, stop).and_then(|ratio| {
        let turns = |value: &num_bigint::BigInt| crate::number::to_i64(&crate::number::abs(value));
        let (own, others) = (turns(ratio.top())?, turns(ratio.bottom())?);
        (own <= 60 && others <= 60).then_some((own, others))
    });
    let Some((own, more)) = turns else {
        return Endless {
            first,
            period,
            all: false,
        };
    };
    let spread = |first: &[X], period: &X, turns: i64| -> Vec<X> {
        let shift = |x: &X, turn| sum(vec![x.clone(), product(vec![whole(turn), period.clone()])]);
        first
            .iter()
            .flat_map(|x| (0..turns).map(move |turn| (x, turn)))
            .map(|(x, turn)| {
                if turn == 0 {
                    x.clone()
                } else {
                    known(&shift(x, turn))
                }
            })
            .collect()
    };
    let mut joined = spread(&first, &period, own);
    joined.extend(spread(&others, &other, more));
    Endless {
        first: joined,
        period: if own == 1 {
            period
        } else {
            known(&product(vec![whole(own), period]))
        },
        all: all && whole_other,
    }
}

type Found = std::result::Result<Zeros, Long>;

pub struct Solver<'a> {
    pub name: &'a Name,
    pub stop: &'a Stop,
}

/// The formula as one factor for each part of a product.
fn factors(x: &X, found: &mut Vec<X>) {
    match &**x {
        E::Product(parts) => parts.iter().for_each(|part| factors(part, found)),
        E::Power(base, exponent) if matches!(&**exponent, E::Number(value) if value.is_positive()) => {
            factors(base, found)
        }
        _ => found.push(x.clone()),
    }
}

fn zero(x: &X) -> bool {
    matches!(&**x, E::Number(value) if value.is_zero())
}

impl Solver<'_> {
    fn maker(&self) -> Maker<'_> {
        Maker { stop: self.stop }
    }

    /// Solves left = right. Every root is put back into the typed equation.
    pub fn equation(&self, left: &X, right: &X) -> Result<Zeros> {
        let all = minus(left, right);
        let mut parts = Vec::new();
        if zero(right) {
            factors(left, &mut parts);
        } else if zero(left) {
            factors(right, &mut parts);
        } else {
            parts.push(all.clone());
        }
        let mut zeros = Zeros::none();
        for part in parts.iter().filter(|part| part.has(self.name)) {
            zeros = zeros.join(self.zeros(part)?, self.stop);
        }
        if parts.iter().all(|part| !part.has(self.name)) {
            zeros = self.zeros(&all)?;
        } else {
            for part in parts.iter().filter(|part| !part.has(self.name)) {
                if sign(part, self.stop)? == 0 {
                    zeros = Every;
                }
            }
        }
        self.checked(&all, zeros)
    }

    pub fn zeros(&self, x: &X) -> Result<Zeros> {
        let found = self
            .maker()
            .numerator(x)
            .and_then(|form| self.of_form(&form, 0));
        match found {
            Ok(zeros) => Ok(zeros),
            Err(Long::Trouble(trouble @ (Trouble::Canceled | Trouble::TooLong))) => Err(trouble),
            Err(_) => self.search(x, 0),
        }
    }

    /// Only zeros where the typed formula has a value and fits remain, each once and in order.
    fn checked(&self, all: &X, zeros: Zeros) -> Result<Zeros> {
        match zeros {
            Zeros::Some(found) => {
                let mut fitting = Vec::new();
                for x in found {
                    if self.fits(all, &x)? {
                        fitting.push(x);
                    }
                }
                let fitting = in_order(fitting, self.stop)?;
                Ok(if fitting.len() > MOST_ROOTS {
                    Open
                } else {
                    Zeros::Some(fitting)
                })
            }
            Endless {
                first,
                period,
                all: complete,
            } => {
                let repeats = self.repeats(all);
                let steady = repeats || self.sure_far_out(all);
                let mut fitting = Vec::new();
                for x in first.iter().filter(|_| steady) {
                    let mut fine = true;
                    for turn in if repeats {
                        &[0][..]
                    } else {
                        &[1_000_003, 1_000_004, 1_000_010, 1_000_017]
                    } {
                        let far = sum(vec![x.clone(), product(vec![whole(*turn), period.clone()])]);
                        fine = fine && self.fits(all, if *turn == 0 { x } else { &far })?;
                    }
                    if fine {
                        fitting.push(x.clone());
                    }
                }
                Ok(match (steady, fitting.is_empty()) {
                    (true, false) => Endless {
                        first: fitting,
                        period,
                        all: complete,
                    },
                    (true, true) if repeats && complete => Zeros::none(),
                    _ => Open,
                })
            }
            Every => Ok(if self.sure_everywhere(all)? {
                Every
            } else {
                Open
            }),
            Open => Ok(Open),
        }
    }

    pub fn fits(&self, all: &X, root: &X) -> Result<bool> {
        let at = put(all, self.name, root);
        let result = certain(self.stop, |attempt| {
            let value = attempt.value(&at)?;
            match &value {
                Value::Exact(value) => Ok(value.is_zero()),
                Value::Near(near) if !near.has_zero() => Ok(false),
                Value::Near(near) if near.top() < -600 => Ok(true),
                Value::Near(_) => Err(Trouble::Unsure),
            }
        });
        match result {
            Err(Trouble::Undefined) => Ok(false),
            other => other,
        }
    }

    /// Whether the letter stands only inside sin, cos and tan of straight angles that fit each other.
    pub fn repeats(&self, x: &X) -> bool {
        self.steps(x).is_some_and(|steps| {
            steps
                .iter()
                .all(|step| over_exact(step, &steps[0], self.stop).is_some())
        })
    }

    /// The factors a of all sin(ax + b), or nothing if the letter also stands elsewhere.
    fn steps(&self, x: &X) -> Option<Vec<X>> {
        fn walk(solver: &Solver, x: &X, found: &mut Vec<X>) -> bool {
            if !x.has(solver.name) {
                return true;
            }
            match &**x {
                E::Call(Op::Sin | Op::Cos | Op::Tan, angle) => match solver.straight(angle) {
                    Some((factor, _)) => {
                        found.push(factor);
                        true
                    }
                    None => false,
                },
                E::Letter(_) | E::Known(_) | E::Fold { .. } | E::Integral { .. } => false,
                _ => {
                    let mut fine = true;
                    x.each(&mut |part| fine = fine && walk(solver, part, found));
                    fine
                }
            }
        }
        let mut found = Vec::new();
        (walk(self, x, &mut found) && !found.is_empty()).then_some(found)
    }

    /// The factors a and b, if the formula is a·x + b.
    fn straight(&self, x: &X) -> Option<(X, X)> {
        let form = self.maker().form(x).ok()?;
        let (a, b) = self.line(&form)?;
        Some((a.to_x(), b.to_x()))
    }

    fn line(&self, form: &Form) -> Option<(Form, Form)> {
        let own = Atom::Letter(self.name.clone());
        let (mut a, mut b) = (Form::default(), Form::default());
        for (term, factor) in &form.0 {
            if !term.has(self.name) {
                b = b.add(&Form::of(term.clone(), factor.clone()));
            } else if term.exponent(&own).is_one() {
                let mut rest = term.clone();
                rest.0.remove(&own);
                if rest.has(self.name) {
                    return None;
                }
                a = a.add(&Form::of(rest, factor.clone()));
            } else {
                return None;
            }
        }
        (!a.is_zero()).then_some((a, b))
    }

    /// Whether the formula has a value for all large numbers.
    fn sure_far_out(&self, x: &X) -> bool {
        let quick = Quick::new(x, self.name, self.stop);
        quick
            .and_then(|quick| quick.on(Range::new(1e6, f64::INFINITY)))
            .is_some_and(|jet| jet.sure)
    }

    /// Whether the formula has a value for every number.
    fn sure_everywhere(&self, x: &X) -> Result<bool> {
        let Some(edges) = self.edges(x)? else {
            return Ok(false);
        };
        if !edges.is_empty() {
            return Ok(false);
        }
        let middle = put(x, self.name, &number(Fraction::of(3, 7)));
        Ok(certain(self.stop, |attempt| attempt.value(&middle)).is_ok())
    }

    /// The numbers at which a formula can lose its value or jump. Nothing, if there is no end of them.
    pub fn edges(&self, x: &X) -> Result<Option<Vec<X>>> {
        let mut inner: Vec<X> = Vec::new();
        critical(x, self.name, &mut inner);
        let mut found = Vec::new();
        let mut done: Vec<X> = Vec::new();
        for part in inner {
            if done.iter().any(|known| Arc::ptr_eq(known, &part)) {
                continue;
            }
            if !matches!(self.sure_nonzero(&part), Some(true)) {
                match self.zeros(&part)? {
                    Zeros::Some(zeros) => found.extend(zeros),
                    _ => return Ok(None),
                }
            }
            done.push(part);
        }
        if steps_inside(x, self.name) {
            return Ok(None);
        }
        in_order(found, self.stop).map(Some)
    }

    /// The edges from one number to another, and the places where a formula has a bend.
    pub fn edges_between(&self, x: &X, low: &X, high: &X) -> Result<Option<Vec<X>>> {
        if steps_inside(x, self.name) {
            return Ok(None);
        }
        let mut inner: Vec<X> = Vec::new();
        critical(x, self.name, &mut inner);
        bends(x, self.name, &mut inner);
        let mut found = Vec::new();
        for part in inner {
            if matches!(self.sure_nonzero(&part), Some(true)) {
                continue;
            }
            match self.zeros(&part)? {
                Zeros::Some(zeros) => found.extend(zeros),
                Endless { all: false, .. } => return Ok(None),
                Endless { first, period, .. } => {
                    for x in first {
                        let turns = |edge: &X| {
                            near(&over(&minus(edge, &x), &period), 60, self.stop)
                                .map(|turns| turns.estimate())
                        };
                        let (a, b) = (turns(low)?, turns(high)?);
                        let (a, b) = (a.min(b).floor() as i64, a.max(b).ceil() as i64);
                        if b.saturating_sub(a) > 2000 {
                            return Err(Trouble::TooLong);
                        }
                        found.extend((a..=b).map(|turn| {
                            known(&sum(vec![
                                x.clone(),
                                product(vec![whole(turn), period.clone()]),
                            ]))
                        }));
                    }
                }
                Every => return Err(Trouble::Undefined),
                Open => {
                    let edge = |x: &X| near(x, 60, self.stop).map(|near| near.estimate());
                    let (a, b) = (edge(low)?, edge(high)?);
                    match self.between(&part, a.next_down().next_down(), b.next_up().next_up())? {
                        Some(zeros) => found.extend(zeros),
                        None => return Ok(None),
                    }
                }
            }
        }
        Ok(Some(found))
    }

    fn sure_nonzero(&self, x: &X) -> Option<bool> {
        let jet = Quick::new(x, self.name, self.stop)?
            .on(Range::new(f64::NEG_INFINITY, f64::INFINITY))?;
        Some(!jet.value.has_zero())
    }

    fn of_form(&self, form: &Form, depth: usize) -> Found {
        self.stop.check_now().map_err(Long::Trouble)?;
        if depth > DEEPEST {
            return Err(Long::Long);
        }
        if form.is_zero() {
            return Ok(Every);
        }
        if !form.has(self.name) {
            return Ok(if sign(&form.to_x(), self.stop)? == 0 {
                Every
            } else {
                Zeros::none()
            });
        }
        let common = Term(
            form.common()
                .0
                .into_iter()
                .filter(|(atom, _)| atom.has(self.name))
                .collect(),
        );
        if !common.is_one() {
            let mut zeros = Zeros::none();
            for atom in common.0.keys() {
                zeros = zeros.join(self.of_atom(atom, &whole(0), depth + 1)?, self.stop);
            }
            return Ok(zeros.join(self.of_form(&form.without(&common)?, depth + 1)?, self.stop));
        }
        let mut atoms: Vec<&Atom> = Vec::new();
        for atom in form.0.keys().flat_map(|term| term.0.keys()) {
            if atom.has(self.name) && !atoms.contains(&atom) {
                atoms.push(atom);
            }
        }
        let ways = [
            Self::by_waves,
            Self::by_one,
            Self::by_two,
            Self::by_logarithms,
            Self::by_sizes,
            Self::by_roots,
            Self::by_period,
        ];
        for way in ways {
            match way(self, form, &atoms, depth) {
                Ok(Some(zeros)) => return Ok(zeros),
                Err(Long::Trouble(trouble @ (Trouble::Canceled | Trouble::TooLong))) => {
                    return Err(trouble.into());
                }
                _ => {}
            }
        }
        Ok(self.search(&form.to_x(), depth)?)
    }

    /// The numbers x at which the factor has the given value.
    fn of_atom(&self, atom: &Atom, value: &X, depth: usize) -> Found {
        let maker = self.maker();
        let equal = |inner: &Form, value: &X| -> Found {
            let form = inner.add(&maker.form(value)?.neg());
            self.of_form(&squares(&form.cleared()?)?, depth + 1)
        };
        let how = |x: &X| sign(x, self.stop);
        match atom {
            Atom::Letter(_) => Ok(Zeros::Some(vec![value.clone()])),
            Atom::Exp(_) | Atom::Base(..) if how(value)? <= 0 => Ok(Zeros::none()),
            Atom::Exp(term) => equal(
                &Form::of(term.clone(), Fraction::one()),
                &apply(Op::Ln, value),
            ),
            Atom::Base(prime, term) => {
                let ln = |x: &X| apply(Op::Ln, x);
                let value = over(&ln(value), &ln(&number(Fraction::whole(prime.clone()))));
                equal(&Form::of(term.clone(), Fraction::one()), &value)
            }
            Atom::Sum(inner) => equal(inner, value),
            Atom::Call(Op::Ln, inner) => equal(inner, &exp(value)),
            Atom::Call(Op::Abs, inner) => match how(value)? {
                -1 => Ok(Zeros::none()),
                0 => equal(inner, value),
                _ => Ok(equal(inner, value)?.join(equal(inner, &neg(value))?, self.stop)),
            },
            Atom::Call(op @ (Op::Asin | Op::Atan), inner) => {
                let half = product(vec![number(Fraction::of(1, 2)), pi()]);
                let room = how(&minus(&half, &apply(Op::Abs, value)))?;
                if room < 0 || room == 0 && *op == Op::Atan {
                    return Ok(Zeros::none());
                }
                equal(
                    inner,
                    &apply(if *op == Op::Asin { Op::Sin } else { Op::Tan }, value),
                )
            }
            Atom::Call(Op::Sin | Op::Cos, _) => {
                let form = Form::of(Term::of(atom.clone(), Fraction::one()), Fraction::one());
                let form = form.add(&maker.form(value)?.neg());
                self.by_waves(&form, &[atom], depth)?.ok_or(Long::Long)
            }
            _ => {
                let form = Form::of(Term::of(atom.clone(), Fraction::one()), Fraction::one());
                Ok(self.search(&minus(&form.to_x(), value), depth)?)
            }
        }
    }

    /// Only one factor holds the letter, so the equation is a polynomial in this factor.
    fn by_one(
        &self,
        form: &Form,
        atoms: &[&Atom],
        depth: usize,
    ) -> std::result::Result<Option<Zeros>, Long> {
        let [atom] = atoms else {
            return Ok(None);
        };
        let mut bottom = int(1);
        for term in form.0.keys() {
            let exponent = term.exponent(atom);
            bottom = &bottom / crate::number::gcd(&bottom, exponent.bottom()) * exponent.bottom();
        }
        let Some(factors) = self.polynomial(form, atom, &Fraction::whole(bottom.clone())) else {
            return Ok(None);
        };
        let Some(values) = self.values(&factors)? else {
            return Ok(None);
        };
        let n = to_i64(&bottom).ok_or(Long::Long)?;
        let mut zeros = Zeros::none();
        for value in values {
            let value = if n == 1 {
                value
            } else if n % 2 == 0 && sign(&value, self.stop)? < 0 {
                continue;
            } else {
                to_the(&value, n)
            };
            zeros = zeros.join(self.of_atom(atom, &value, depth)?, self.stop);
        }
        Ok(Some(zeros))
    }

    /// The factors of a polynomial in atom^(1/n), beginning with the constant one.
    fn polynomial(&self, form: &Form, atom: &Atom, n: &Fraction) -> Option<Vec<Form>> {
        let mut factors: Vec<Form> = Vec::new();
        for (term, factor) in &form.0 {
            let degree = (&term.exponent(atom) * n)
                .to_i64()
                .filter(|degree| (0..=100).contains(degree))? as usize;
            let mut rest = term.clone();
            rest.0.remove(atom);
            if rest.has(self.name) {
                return None;
            }
            if factors.len() <= degree {
                factors.resize(degree + 1, Form::default());
            }
            factors[degree] = factors[degree].add(&Form::of(rest, factor.clone()));
        }
        Some(factors)
    }

    /// All real values at which a polynomial is zero, if they can be calculated exactly.
    fn values(&self, factors: &[Form]) -> std::result::Result<Option<Vec<X>>, Long> {
        let exact: Option<Vec<Fraction>> = factors.iter().map(Form::as_constant).collect();
        if let Some(exact) = exact {
            return Ok(Some(self.exact_roots(&Poly::of(&exact))?));
        }
        let factors: Vec<X> = factors.iter().map(Form::to_x).collect();
        let mut used = factors.len();
        while used > 0 && sign(&factors[used - 1], self.stop)? == 0 {
            used -= 1;
        }
        Ok(match used {
            0 => return Err(Long::Long),
            1 => Some(Vec::new()),
            2 => Some(vec![over(&neg(&factors[0]), &factors[1])]),
            3 => {
                let (a, b, c) = (&factors[2], &factors[1], &factors[0]);
                let inside = minus(
                    &to_the(b, 2),
                    &product(vec![whole(4), a.clone(), c.clone()]),
                );
                let double = product(vec![whole(2), a.clone()]);
                match sign(&inside, self.stop)? {
                    -1 => Some(Vec::new()),
                    0 => Some(vec![over(&neg(b), &double)]),
                    _ => {
                        let part = root(&inside, 2);
                        Some(vec![
                            over(&minus(&neg(b), &part), &double),
                            over(&sum(vec![neg(b), part]), &double),
                        ])
                    }
                }
            }
            n if (1..n - 1).all(|n| zero(&factors[n])) => {
                let value = over(&neg(&factors[0]), &factors[n - 1]);
                let degree = n as i64 - 1;
                match (degree % 2, sign(&value, self.stop)?) {
                    (0, -1) => Some(Vec::new()),
                    (0, 1) => Some(vec![neg(&root(&value, degree)), root(&value, degree)]),
                    _ => Some(vec![root(&value, degree)]),
                }
            }
            _ => None,
        })
    }

    fn exact_roots(&self, poly: &Poly) -> Result<Vec<X>> {
        let simple = poly.simple(self.stop)?;
        let name: Name = "u".into();
        let u = letter(&name);
        let terms = simple
            .0
            .iter()
            .enumerate()
            .filter(|(_, factor)| !crate::number::is_zero(factor));
        let terms = terms.map(|(n, factor)| {
            product(vec![
                number(Fraction::whole(factor.clone())),
                to_the(&u, n as i64),
            ])
        });
        let formula = sum(terms.collect::<Vec<X>>());
        let places = poly.roots(self.stop)?;
        let slope = slope(&formula, &name)?;
        let make = |place: Place| match place {
            Place::At(value) => number(value),
            Place::Between(low, high) => {
                let near = Interval { low, high };
                let kind = Kind::Root {
                    formula: formula.clone(),
                    slope: slope.clone(),
                    name: name.clone(),
                    near,
                };
                Arc::new(E::Known(Known::new(kind)))
            }
        };
        Ok(places.into_iter().map(make).collect())
    }

    /// Two terms: the logarithms of both are equal.
    fn by_two(
        &self,
        form: &Form,
        atoms: &[&Atom],
        depth: usize,
    ) -> std::result::Result<Option<Zeros>, Long> {
        if form.0.len() != 2
            || !atoms
                .iter()
                .all(|atom| matches!(atom, Atom::Exp(_) | Atom::Base(..)))
        {
            return Ok(None);
        }
        let split = |term: &Term| {
            let (own, rest): (std::collections::BTreeMap<_, _>, _) = term
                .0
                .clone()
                .into_iter()
                .partition(|(atom, _)| atom.has(self.name));
            (Term(own), Term(rest))
        };
        let mut sides = form.0.iter().map(|(term, factor)| {
            let (own, rest) = split(term);
            (own, Form::of(rest, factor.clone()).to_x())
        });
        let (Some((one, a)), Some((two, b))) = (sides.next(), sides.next()) else {
            return Ok(None);
        };
        let value = neg(&over(&b, &a));
        if sign(&value, self.stop)? <= 0 {
            return Ok(Some(Zeros::none()));
        }
        let ln = |term: &Term| apply(Op::Ln, &term.to_x());
        let maker = self.maker();
        let line = maker.form(&sum(vec![
            ln(&one),
            neg(&ln(&two)),
            neg(&apply(Op::Ln, &value)),
        ]))?;
        self.of_form(&line, depth + 1).map(Some)
    }

    /// A sum of logarithms is the logarithm of a product.
    fn by_logarithms(
        &self,
        form: &Form,
        atoms: &[&Atom],
        depth: usize,
    ) -> std::result::Result<Option<Zeros>, Long> {
        if atoms.len() < 2
            || !atoms
                .iter()
                .all(|atom| matches!(atom, Atom::Call(Op::Ln, _)))
        {
            return Ok(None);
        }
        let mut constant = Form::default();
        let mut parts: Vec<(Form, Fraction)> = Vec::new();
        for (term, factor) in &form.0 {
            if !term.has(self.name) {
                constant = constant.add(&Form::of(term.clone(), factor.clone()));
            } else if let Some(Atom::Call(_, inner)) = term.only() {
                parts.push((inner.clone(), factor.clone()));
            } else {
                return Ok(None);
            }
        }
        let mut bottom = int(1);
        for (_, factor) in &parts {
            bottom = &bottom / crate::number::gcd(&bottom, factor.bottom()) * factor.bottom();
        }
        let bottom = Fraction::whole(bottom);
        let mut left = Form::constant(Fraction::one());
        for (inner, factor) in &parts {
            left = left.mul(&inner.power(&(factor * &bottom))?)?;
        }
        let right = self
            .maker()
            .form(&exp(&constant.scaled(&-&bottom).to_x()))?;
        self.of_form(&left.add(&right.neg()).cleared()?, depth + 1)
            .map(Some)
    }

    /// |g| is g or −g. Both cases are solved, and the check at the end keeps what fits.
    fn by_sizes(
        &self,
        form: &Form,
        atoms: &[&Atom],
        depth: usize,
    ) -> std::result::Result<Option<Zeros>, Long> {
        let size = atoms
            .iter()
            .find(|atom| matches!(atom, Atom::Call(Op::Abs, _)));
        let Some(atom @ Atom::Call(_, inner)) = size else {
            return Ok(None);
        };
        let mut zeros = Zeros::none();
        for sign in [1, -1] {
            let case = replaced(form, atom, &inner.scaled(&Fraction::whole(sign)))?;
            let more = match self.of_form(&case.cleared()?, depth + 1)? {
                Every => Open,
                other => other,
            };
            zeros = zeros.join(more, self.stop);
        }
        Ok(Some(zeros))
    }

    fn by_roots(
        &self,
        form: &Form,
        atoms: &[&Atom],
        depth: usize,
    ) -> std::result::Result<Option<Zeros>, Long> {
        let own = Atom::Letter(self.name.clone());
        let mut open: Vec<(&Atom, i64)> = Vec::new();
        for atom in atoms {
            let exponents = form.0.keys().map(|term| term.exponent(atom));
            let mut n = int(1);
            for exponent in exponents {
                n = &n / crate::number::gcd(&n, exponent.bottom()) * exponent.bottom();
            }
            match (atom, to_i64(&n)) {
                (Atom::Letter(_), Some(1)) => {}
                (Atom::Letter(_) | Atom::Sum(_), Some(n)) if n > 1 => open.push((atom, n)),
                _ => return Ok(None),
            }
        }
        let Some((atom, n)) = open.first().copied() else {
            return Ok(None);
        };
        let inner = match atom {
            Atom::Sum(inner) => inner.clone(),
            _ => Form::of(Term::of(own.clone(), Fraction::one()), Fraction::one()),
        };
        if open.len() == 1
            && let Some((a, b)) = self.line(&inner)
            && n <= 12
        {
            let u: Name = "root".into();
            let u_atom = Atom::Letter(u.clone());
            let u_power =
                |by: &Fraction| Form::of(Term::of(u_atom.clone(), by.clone()), Fraction::one());
            let whole_n = Fraction::whole(n);
            let x = u_power(&whole_n)
                .add(&b.neg())
                .mul(&a.power(&Fraction::whole(-1))?)?;
            let mut inside = Form::default();
            for (term, factor) in &form.0 {
                let mut rest = term.clone();
                let by = rest.0.remove(atom).unwrap_or_else(Fraction::zero);
                let times = if *atom == own {
                    Fraction::zero()
                } else {
                    rest.0.remove(&own).unwrap_or_else(Fraction::zero)
                };
                let part = Form::of(rest, factor.clone()).mul(&x.power(&times)?)?;
                inside = inside.add(&part.mul(&u_power(&(&by * &whole_n)))?);
            }
            let solver = Solver {
                name: &u,
                stop: self.stop,
            };
            let Zeros::Some(values) = solver.of_form(&inside.cleared()?, depth + 1)? else {
                return Ok(None);
            };
            let mut zeros = Vec::new();
            for value in values {
                if n % 2 == 1 || sign(&value, self.stop)? >= 0 {
                    zeros.push(known(&put(&x.to_x(), &u, &value)));
                }
            }
            return Ok(Some(Zeros::Some(zeros)));
        }
        if n > 3 || depth > 6 {
            return Ok(None);
        }
        let mut parts = vec![Form::default(); n as usize];
        for (term, factor) in &form.0 {
            let mut rest = term.clone();
            let by = &rest.0.remove(atom).unwrap_or_else(Fraction::zero) * &Fraction::whole(n);
            let by = by.to_i64().ok_or(Long::Long)?;
            let whole_part = inner.power(&Fraction::whole(by.div_euclid(n)))?;
            let part = Form::of(rest, factor.clone()).mul(&whole_part)?;
            let place = by.rem_euclid(n) as usize;
            parts[place] = parts[place].add(&part);
        }
        let free = if n == 2 {
            parts[0]
                .mul(&parts[0])?
                .add(&parts[1].mul(&parts[1])?.mul(&inner)?.neg())
        } else {
            let cube = |form: &Form| form.mul(form).and_then(|square| square.mul(form));
            let mixed = parts[0]
                .mul(&parts[1])?
                .mul(&parts[2])?
                .mul(&inner)?
                .scaled(&Fraction::whole(-3));
            let last = cube(&parts[2])?.mul(&inner)?.mul(&inner)?;
            cube(&parts[0])?
                .add(&cube(&parts[1])?.mul(&inner)?)
                .add(&last)
                .add(&mixed)
        };
        Ok(match self.of_form(&free.cleared()?, depth + 1)? {
            Every => None,
            zeros => Some(zeros),
        })
    }

    /// The letter stands only in sin and cos of one angle.
    fn by_waves(
        &self,
        form: &Form,
        atoms: &[&Atom],
        depth: usize,
    ) -> std::result::Result<Option<Zeros>, Long> {
        let mut angle: Option<&Form> = None;
        for atom in atoms {
            match atom {
                Atom::Call(Op::Sin | Op::Cos, inner)
                    if angle.is_none_or(|known| known == inner) =>
                {
                    angle = Some(inner)
                }
                _ => return Ok(None),
            }
        }
        let Some(angle) = angle else {
            return Ok(None);
        };
        let (sin, cos) = (
            Atom::Call(Op::Sin, angle.clone()),
            Atom::Call(Op::Cos, angle.clone()),
        );
        let Some(turns) = self.turns(form, &sin, &cos)? else {
            return Ok(None);
        };
        if turns.is_empty() {
            return Ok(Some(Zeros::none()));
        }
        let Some((a, b)) = self.line(angle) else {
            return Ok(Some(self.search(&form.to_x(), depth)?));
        };
        let (a, b) = (a.to_x(), b.to_x());
        let first = turns
            .iter()
            .map(|turn| known(&over(&minus(turn, &b), &a)))
            .collect();
        Ok(Some(Endless {
            first,
            period: known(&over(&product(vec![whole(2), pi()]), &a)),
            all: true,
        }))
    }

    /// The angles of one turn at which a polynomial in sin and cos is zero.
    fn turns(
        &self,
        form: &Form,
        sin: &Atom,
        cos: &Atom,
    ) -> std::result::Result<Option<Vec<X>>, Long> {
        let mut table: Vec<(usize, usize, Form)> = Vec::new();
        for (term, factor) in &form.0 {
            let mut rest = term.clone();
            let mut by = |atom: &Atom| {
                rest.0
                    .remove(atom)
                    .map_or(Some(0), |by| by.to_i64())
                    .and_then(|by| usize::try_from(by).ok())
            };
            let (Some(s), Some(c)) = (by(sin), by(cos)) else {
                return Ok(None);
            };
            table.push((s, c, Form::of(rest, factor.clone())));
        }
        let degree = table.iter().map(|(s, c, _)| s + c).max().unwrap_or(0);
        if degree > 60 {
            return Ok(None);
        }
        let exact: Option<Vec<(usize, usize, Fraction)>> = table
            .iter()
            .map(|(s, c, factor)| factor.as_constant().map(|factor| (*s, *c, factor)))
            .collect();
        if let Some(exact) = exact {
            return Ok(Some(self.exact_turns(&exact, degree)?));
        }
        let gather = |s: usize, c: usize| {
            let found = table.iter().filter(|row| row.0 == s && row.1 == c);
            found.fold(Form::default(), |sum, row| sum.add(&row.2))
        };
        if degree == 1 {
            let (a, b, c) = (
                gather(1, 0).to_x(),
                gather(0, 1).to_x(),
                gather(0, 0).to_x(),
            );
            let length = sum(vec![to_the(&a, 2), to_the(&b, 2)]);
            let room = self.maker().form(&minus(&length, &to_the(&c, 2)))?.to_x();
            if sign(&length, self.stop)? == 0 {
                return Ok(None);
            }
            let height = sign(&room, self.stop)?;
            if height < 0 {
                return Ok(Some(Vec::new()));
            }
            let start = match sign(&b, self.stop)? {
                1 => apply(Op::Atan, &over(&a, &b)),
                -1 => sum(vec![apply(Op::Atan, &over(&a, &b)), pi()]),
                _ => product(vec![
                    number(Fraction::of(i64::from(sign(&a, self.stop)?), 2)),
                    pi(),
                ]),
            };
            if height == 0 {
                let back = sign(&c, self.stop)? > 0;
                return Ok(Some(vec![if back {
                    sum(vec![start, pi()])
                } else {
                    start
                }]));
            }
            let far = apply(Op::Acos, &over(&neg(&c), &root(&length, 2)));
            return Ok(Some(vec![
                sum(vec![start.clone(), far.clone()]),
                minus(&start, &far),
            ]));
        }
        let only_cos = table.iter().all(|row| row.0 == 0);
        if only_cos || table.iter().all(|row| row.1 == 0) {
            let atom = if only_cos { cos } else { sin };
            let Some(factors) = self.polynomial(form, atom, &Fraction::one()) else {
                return Ok(None);
            };
            let Some(values) = self.values(&factors)? else {
                return Ok(None);
            };
            let mut turns = Vec::new();
            for value in values {
                if sign(&minus(&whole(1), &apply(Op::Abs, &value)), self.stop)? < 0 {
                    continue;
                }
                let turn = apply(if only_cos { Op::Acos } else { Op::Asin }, &value);
                turns.push(if only_cos {
                    neg(&turn)
                } else {
                    minus(&pi(), &turn)
                });
                turns.push(turn);
            }
            return Ok(Some(turns));
        }
        Ok(None)
    }

    /// With t = tan(angle/2), sin and cos become fractions of polynomials in t.
    fn exact_turns(&self, table: &[(usize, usize, Fraction)], degree: usize) -> Result<Vec<X>> {
        let times = |one: &[Fraction], two: &[Fraction]| {
            let mut result = vec![Fraction::zero(); one.len() + two.len() - 1];
            for (n, a) in one.iter().enumerate() {
                for (m, b) in two.iter().enumerate() {
                    result[n + m] = &result[n + m] + &(a * b);
                }
            }
            result
        };
        let powers = |base: &[Fraction]| {
            let mut all = vec![vec![Fraction::one()]];
            for n in 0..degree {
                all.push(times(&all[n], base));
            }
            all
        };
        let of = |values: [i64; 3]| values.map(Fraction::whole);
        let (sin, cos, one) = (
            powers(&of([0, 2, 0])),
            powers(&of([1, 0, -1])),
            powers(&of([1, 0, 1])),
        );
        let mut total = vec![Fraction::zero(); 2 * degree + 1];
        let mut back = Fraction::zero();
        for (s, c, factor) in table {
            let part = times(&times(&sin[*s], &cos[*c]), &one[degree - s - c]);
            for (n, value) in part.iter().enumerate() {
                total[n] = &total[n] + &(value * factor);
            }
            if *s == 0 {
                back = if c % 2 == 0 {
                    &back + factor
                } else {
                    &back - factor
                };
            }
        }
        let mut turns = Vec::new();
        for value in self.exact_roots(&Poly::of(&total))? {
            turns.push(product(vec![whole(2), apply(Op::Atan, &value)]));
        }
        if back.is_zero() {
            turns.push(pi());
        }
        Ok(turns)
    }

    /// All angles fit each other, so one repetition is searched completely.
    fn by_period(
        &self,
        form: &Form,
        _: &[&Atom],
        _: usize,
    ) -> std::result::Result<Option<Zeros>, Long> {
        let x = form.to_x();
        let Some(steps) = self.steps(&x) else {
            return Ok(None);
        };
        let mut step: Option<Fraction> = None;
        for other in &steps {
            let Some(ratio) = over_exact(other, &steps[0], self.stop) else {
                return Ok(None);
            };
            let ratio = ratio.abs();
            step = Some(step.map_or_else(
                || ratio.clone(),
                |known| {
                    let top = crate::number::gcd(
                        &(known.top() * ratio.bottom()),
                        &(ratio.top() * known.bottom()),
                    );
                    Fraction::new(top, known.bottom() * ratio.bottom())
                },
            ));
        }
        let Some(step) = step else {
            return Ok(None);
        };
        let base = apply(Op::Abs, &product(vec![number(step), steps[0].clone()]));
        let period = known(&over(&product(vec![whole(2), pi()]), &base));
        let length = near(&period, 64, self.stop)?;
        let high = length.high.estimate().next_up().next_up();
        let start = -0.123_456_789;
        let found = self.between(&x, start, start + high)?;
        Ok(Some(match found {
            Some(first) if first.is_empty() => Zeros::none(),
            Some(first) => Endless {
                first,
                period,
                all: true,
            },
            None => Open,
        }))
    }

    /// The places on a stretch where a formula has an edge or a bend.
    pub fn bends_between(&self, x: &X, low: f64, high: f64) -> Result<Option<Vec<X>>> {
        let end = |place: f64| crate::tree::point(&Point::from_f64(place));
        self.edges_between(x, &end(low), &end(high))
    }

    /// All zeros on a stretch, or nothing if the search cannot prove that these are all.
    pub fn zeros_between(&self, x: &X, low: f64, high: f64) -> Result<Option<Vec<X>>> {
        let Some(edges) = self.bends_between(x, low, high)? else {
            return Ok(None);
        };
        let Some(mut search) = Search::new(self, x) else {
            return Ok(None);
        };
        let mut places = Vec::new();
        let mut inside = Vec::new();
        for edge in in_order(edges, self.stop)? {
            let at = near(&edge, 60, self.stop)?;
            let place = Range::of(&at.low, &at.high);
            if place.high < low || place.low > high {
                continue;
            }
            if self.fits(x, &edge)? {
                search.roots.push((place, edge.clone()));
            }
            places.push(place);
            inside.push(edge);
        }
        let edges = inside;
        search.edges = places.clone();
        let mut from = low;
        for (place, edge) in places.iter().zip(&edges) {
            let before = search.close_to(x, edge, *place, false)?;
            let to = before.unwrap_or(place.low).min(high);
            if from < to && !search.stretch(Range::new(from, to))? {
                return Ok(None);
            }
            let after = search.close_to(x, edge, *place, true)?;
            from = after.unwrap_or(place.high);
        }
        if from < high && !search.stretch(Range::new(from, high))? {
            return Ok(None);
        }
        search.settled()
    }

    fn between(&self, x: &X, low: f64, high: f64) -> Result<Option<Vec<X>>> {
        let Some(mut search) = Search::new(self, x) else {
            return Ok(None);
        };
        if !search.stretch(Range::new(low, high))? {
            return Ok(None);
        }
        search.settled()
    }

    /// Searches all numbers with intervals that can rule out stretches without a zero.
    fn search(&self, x: &X, _depth: usize) -> Result<Zeros> {
        if !self.has_simple_edges(x) {
            return Ok(Open);
        }
        let Some(edges) = self.edges(x)? else {
            return Ok(Open);
        };
        let Some(mut search) = Search::new(self, x) else {
            return Ok(Open);
        };
        let mut places = Vec::new();
        for edge in &edges {
            let at = near(edge, 60, self.stop)?;
            places.push(Range::of(&at.low, &at.high));
            if self.fits(x, edge)? {
                search.roots.push((places[places.len() - 1], edge.clone()));
            }
        }
        search.edges = places.clone();
        let mut limit = 16.0f64;
        for place in &places {
            limit = limit.max(4.0 * place.low.abs().max(place.high.abs()));
        }
        let (left, right) = (
            search.far_out(x, limit, false)?,
            search.far_out(x, limit, true)?,
        );
        let (Some(left), Some(right)) = (left, right) else {
            return Ok(Open);
        };
        let mut low = -left;
        for (place, edge) in places.iter().zip(&edges) {
            let before = search.close_to(x, edge, *place, false)?;
            if !search.stretch(Range::new(low, before.unwrap_or(place.low)))? {
                return Ok(Open);
            }
            let after = search.close_to(x, edge, *place, true)?;
            if before.is_none() || after.is_none() {
                search.open.push(*place);
            }
            low = after.unwrap_or(place.high);
        }
        if !search.stretch(Range::new(low, right))? {
            return Ok(Open);
        }
        Ok(search.settled()?.map_or(Open, Zeros::Some))
    }

    fn has_simple_edges(&self, x: &X) -> bool {
        !steps_inside(x, self.name)
    }
}

/// Whether the formula has endless jumps, such as floor, or parts that no interval can follow.
fn steps_inside(x: &X, name: &str) -> bool {
    if !x.has(name) {
        return false;
    }
    match &**x {
        E::Call(Op::Floor | Op::Factorial, _)
        | E::Pair(..)
        | E::Fold { .. }
        | E::Integral { .. } => true,
        _ => {
            let mut found = false;
            x.each(&mut |part| found = found || steps_inside(part, name));
            found
        }
    }
}

/// The inner formulas whose zeros can be the edge of what is defined.
fn critical(x: &X, name: &str, found: &mut Vec<X>) {
    if !x.has(name) {
        return;
    }
    x.each(&mut |part| critical(part, name, found));
    match &**x {
        E::Power(base, exponent) if base.has(name) => {
            let sure = matches!(&**exponent, E::Number(value) if value.is_positive() && crate::number::is_odd(value.bottom()));
            if !sure {
                found.push(base.clone());
            }
        }
        E::Call(Op::Ln | Op::Sign, inner) => found.push(inner.clone()),
        E::Call(Op::Tan, inner) => found.push(apply(Op::Cos, inner)),
        E::Call(Op::Asin | Op::Acos, inner) => {
            found.push(minus(inner, &whole(1)));
            found.push(minus(inner, &whole(-1)));
        }
        _ => {}
    }
}

/// The inner formulas at whose zeros a formula bends.
fn bends(x: &X, name: &str, found: &mut Vec<X>) {
    if x.has(name) {
        x.each(&mut |part| bends(part, name, found));
        match &**x {
            E::Call(Op::Abs, inner) => found.push(inner.clone()),
            E::Power(base, exponent) if matches!(&**exponent, E::Number(value) if !value.is_whole()) => {
                found.push(base.clone())
            }
            _ => {}
        }
    }
}

fn replaced(form: &Form, atom: &Atom, by: &Form) -> std::result::Result<Form, Long> {
    let mut result = Form::default();
    for (term, factor) in &form.0 {
        let mut rest = term.clone();
        let exponent = rest.0.remove(atom).unwrap_or_else(Fraction::zero);
        let part = Form::of(rest, factor.clone()).mul(&by.power(&exponent)?)?;
        result = result.add(&part);
    }
    Ok(result)
}

/// The quotient of two formulas without letters, if it is a fraction.
fn over_exact(one: &X, two: &X, stop: &Stop) -> Option<Fraction> {
    let form = Maker { stop }.form(&over(one, two)).ok()?;
    form.as_constant().filter(|value| !value.is_zero())
}

pub fn compare(one: &X, two: &X, stop: &Stop) -> Result<Ordering> {
    if let (E::Number(one), E::Number(two)) = (&**one, &**two) {
        return Ok(one.cmp(two));
    }
    if Arc::ptr_eq(one, two) {
        return Ok(Ordering::Equal);
    }
    let same = Maker { stop }
        .form(&minus(one, two))
        .is_ok_and(|form| form.is_zero());
    if same {
        return Ok(Ordering::Equal);
    }
    Ok(sign(&minus(one, two), stop)?.cmp(&0))
}

/// All values from small to large. Equal ones stay as often as they are there.
pub fn sorted(mut values: Vec<X>, stop: &Stop) -> Result<Vec<X>> {
    stop.check()?;
    if values.len() < 2 {
        return Ok(values);
    }
    let upper = values.split_off(values.len() / 2);
    let (lower, upper) = (sorted(values, stop)?, sorted(upper, stop)?);
    let mut result = Vec::with_capacity(lower.len() + upper.len());
    let (mut one, mut two) = (lower.into_iter().peekable(), upper.into_iter().peekable());
    while let (Some(a), Some(b)) = (one.peek(), two.peek()) {
        stop.check()?;
        let first = compare(a, b, stop)?.is_le();
        result.extend(if first { one.next() } else { two.next() });
    }
    result.extend(one);
    result.extend(two);
    Ok(result)
}

pub fn in_order(values: Vec<X>, stop: &Stop) -> Result<Vec<X>> {
    let mut sorted: Vec<X> = Vec::with_capacity(values.len());
    for value in values {
        let (mut low, mut high) = (0, sorted.len());
        let mut found = false;
        while low < high {
            let middle = usize::midpoint(low, high);
            match compare(&value, &sorted[middle], stop)? {
                Ordering::Less => high = middle,
                Ordering::Greater => low = middle + 1,
                Ordering::Equal => {
                    found = true;
                    if matches!(&*value, E::Number(_)) {
                        sorted[middle] = value.clone();
                    }
                    break;
                }
            }
        }
        if !found {
            sorted.insert(low, value);
        }
    }
    Ok(sorted)
}

struct Search<'a> {
    solver: &'a Solver<'a>,
    formula: X,
    quick: Quick,
    slope: Option<X>,
    boxes: usize,
    roots: Vec<(Range, X)>,
    /// Small stretches that could hold a zero that only touches.
    open: Vec<Range>,
    edges: Vec<Range>,
}

impl<'a> Search<'a> {
    fn new(solver: &'a Solver<'a>, x: &X) -> Option<Self> {
        let quick = Quick::new(x, solver.name, solver.stop)?;
        let slope = slope(x, solver.name).ok();
        Some(Self {
            solver,
            formula: x.clone(),
            quick,
            slope,
            boxes: 0,
            roots: Vec::new(),
            open: Vec::new(),
            edges: Vec::new(),
        })
    }

    fn at(&self, x: f64) -> X {
        put(
            &self.formula,
            self.solver.name,
            &number(Point::from_f64(x).to_fraction()),
        )
    }

    fn sign_at(&self, x: f64) -> Result<Option<i32>> {
        match sign(&self.at(x), self.solver.stop) {
            Ok(sign) => Ok(Some(sign)),
            Err(Trouble::Undefined | Trouble::TooLarge) => Ok(None),
            Err(trouble) => Err(trouble),
        }
    }

    fn add_root(&mut self, place: Range, root: X) {
        let touching = |known: &Range| known.low <= place.high && place.low <= known.high;
        let exact = matches!(&*root, E::Number(_));
        if exact
            && self
                .roots
                .iter()
                .any(|(known, _)| touching(known) && known.width() == 0.0)
        {
            return;
        }
        self.roots.push((place, root));
    }

    /// Searches one stretch. False means that no proof was possible.
    fn stretch(&mut self, all: Range) -> Result<bool> {
        if all.low >= all.high {
            return Ok(true);
        }
        let mut open = vec![all];
        while let Some(part) = open.pop() {
            self.boxes += 1;
            self.solver.stop.check_now()?;
            if self.boxes > MOST_BOXES || self.roots.len() > MOST_ROOTS + 1 || self.open.len() > 400
            {
                return Ok(false);
            }
            let Some(jet) = self.quick.on(part) else {
                continue;
            };
            if !jet.value.has_zero() {
                continue;
            }
            // Where √x begins, one number of the stretch has a value, and it is zero.
            if jet.value.width() == 0.0 && jet.sure {
                return Ok(false);
            }
            let middle = if part.low < 0.0 && part.high > 0.0 {
                0.0
            } else {
                part.middle()
            };
            if jet.sure {
                let center = self.quick.on(Range::at(middle));
                let straight = center
                    .map(|center| center.value.add(jet.first.mul(part.sub(Range::at(middle)))));
                if straight.is_some_and(|value| !value.has_zero()) {
                    continue;
                }
                if !jet.first.has_zero() {
                    let (Some(low), Some(high)) =
                        (self.sign_at(part.low)?, self.sign_at(part.high)?)
                    else {
                        return Ok(false);
                    };
                    for (sign, x) in [(low, part.low), (high, part.high)] {
                        if sign == 0 {
                            self.add_root(Range::at(x), number(Point::from_f64(x).to_fraction()));
                        }
                    }
                    if low * high < 0 {
                        self.crossing(part)?;
                    }
                    continue;
                }
            }
            let size = part.low.abs().max(part.high.abs()).max(1e-3);
            if part.width() < size * 1e-9 {
                self.open.push(part);
                continue;
            }
            open.push(Range::new(middle, part.high));
            open.push(Range::new(part.low, middle));
        }
        Ok(true)
    }

    fn crossing(&mut self, part: Range) -> Result<()> {
        let near = Interval {
            low: Point::from_f64(part.low),
            high: Point::from_f64(part.high),
        };
        let slope = self.slope.clone().ok_or(Trouble::Unsure)?;
        let kind = Kind::Root {
            formula: self.formula.clone(),
            slope,
            name: self.solver.name.clone(),
            near,
        };
        self.add_root(part, Arc::new(E::Known(Known::new(kind))));
        Ok(())
    }

    /// Close to an edge, x = edge ± 1/t. If the formula has no zero for all large t, the search can begin
    /// at a distance from the edge.
    fn close_to(&self, x: &X, edge: &X, place: Range, after: bool) -> Result<Option<f64>> {
        let name = self.solver.name;
        let far = to_the(&letter(name), -1);
        let at = put(
            x,
            name,
            &sum(vec![edge.clone(), if after { far } else { neg(&far) }]),
        );
        let Ok(form) = self.solver.maker().form(&at) else {
            return Ok(None);
        };
        let mut far = Far::new(self.solver, &form.to_x());
        for power in [6, 10, 16, 24, 36] {
            let limit = 2f64.powi(power);
            if far.empty_beyond(limit, 1)? {
                let distance = 1.0 / limit;
                return Ok(Some(if after {
                    (place.high + distance).next_down()
                } else {
                    (place.low - distance).next_up()
                }));
            }
        }
        Ok(None)
    }

    /// The smallest limit from which on a proof shows that no zero follows.
    fn far_out(&mut self, x: &X, start: f64, right: bool) -> Result<Option<f64>> {
        let name = self.solver.name;
        let x = if right {
            x.clone()
        } else {
            put(x, name, &neg(&letter(name)))
        };
        let mut far = Far::new(self.solver, &x);
        for deepest in [1, 11] {
            let mut limit = start;
            while limit < 1e60 {
                if far.empty_beyond(limit, deepest)? {
                    return Ok(Some(limit));
                }
                limit *= if limit < 1000.0 { 2.0 } else { 32.0 };
            }
        }
        Ok(None)
    }

    /// Decides the small stretches in which a zero could only touch, or lies at an edge.
    fn settled(mut self) -> Result<Option<Vec<X>>> {
        let mut open = std::mem::take(&mut self.open);
        open.sort_by(|one, two| one.low.total_cmp(&two.low));
        let mut groups: Vec<Range> = Vec::new();
        for part in open {
            match groups.last_mut() {
                Some(last) if part.low <= last.high => last.high = last.high.max(part.high),
                _ => groups.push(part),
            }
        }
        for group in groups {
            if !self.settle(group)? {
                return Ok(None);
            }
        }
        if self.roots.len() > MOST_ROOTS {
            return Ok(None);
        }
        Ok(Some(self.roots.into_iter().map(|(_, root)| root).collect()))
    }

    fn settle(&mut self, group: Range) -> Result<bool> {
        let Some(jet) = self.quick.on(group) else {
            return Ok(true);
        };
        if !jet.value.has_zero() {
            return Ok(true);
        }
        let edge = self.edges.iter().any(|edge| edge.meet(group).is_some());
        let met = self
            .roots
            .iter()
            .find(|(place, _)| place.meet(group).is_some());
        let place = met.map(|(place, _)| *place);
        let known = met.map(|(_, root)| root.clone());
        let candidate = if known.is_some() {
            known.clone()
        } else {
            self.guess(group)?
        };
        if let Some(root) = candidate {
            if edge {
                return Ok(!jet.first.has_zero() && known.is_some()
                    || place.is_some_and(|place| self.begins_at(place, group)));
            }
            if self.counts_once(group, &root)? {
                if known.is_none() {
                    self.add_root(group, root);
                }
                return Ok(true);
            }
            return Ok(false);
        }
        if edge || !jet.sure || jet.second.has_zero() {
            return Ok(false);
        }
        self.turning_point(group, jet.second.low > 0.0)
    }

    /// Whether the formula has a value on one side of its edge only, and never turns back there.
    fn begins_at(&self, place: Range, group: Range) -> bool {
        let empty = |low: f64, high: f64| {
            let value = |jet: Jet| !jet.value.has_zero();
            low > high || self.quick.on(Range::new(low, high)).is_none_or(value)
        };
        let straight = |low: f64, high: f64| {
            let slope = |jet: Jet| !jet.first.has_zero();
            low >= high || self.quick.on(Range::new(low, high)).is_none_or(slope)
        };
        empty(group.low, place.low.next_down()) && straight(place.low, group.high)
            || empty(place.high.next_up(), group.high) && straight(group.low, place.high)
    }

    /// The simplest number in a small stretch, if the formula is exactly zero there.
    fn guess(&self, group: Range) -> Result<Option<X>> {
        let stop = self.solver.stop;
        let maker = Maker { stop };
        let fraction = |low: f64, high: f64| {
            Fraction::simplest(
                &Point::from_f64(low).to_fraction(),
                &Point::from_f64(high).to_fraction(),
            )
        };
        let plain = fraction(group.low, group.high);
        let turn = Range::new(group.low, group.high).mul(Range::at(std::f64::consts::FRAC_1_PI));
        let turned = fraction(turn.low, turn.high);
        for (value, with_pi) in [(plain, false), (turned, true)] {
            if value.bits() > 40 {
                continue;
            }
            let x = if with_pi {
                product(vec![number(value), pi()])
            } else {
                number(value)
            };
            let at = put(&self.formula, self.solver.name, &x);
            let form = maker.form(&at).and_then(|form| maker.turned_out(&form));
            if form.is_ok_and(|form| form.is_zero()) && self.solver.fits(&self.formula, &x)? {
                return Ok(Some(x));
            }
        }
        Ok(None)
    }

    /// Whether the known zero is the only one in the stretch. If all slopes up to one are zero there
    /// and the next one never is, no other zero has room.
    fn counts_once(&self, group: Range, root: &X) -> Result<bool> {
        let stop = self.solver.stop;
        let maker = Maker { stop };
        let mut formula = self.formula.clone();
        for _ in 0..6 {
            let Ok(next) = slope(&formula, self.solver.name) else {
                return Ok(false);
            };
            let Some(quick) = Quick::new(&next, self.solver.name, stop) else {
                return Ok(false);
            };
            if quick
                .on(group)
                .is_some_and(|jet| jet.sure && !jet.value.has_zero())
            {
                return Ok(true);
            }
            let at = put(&next, self.solver.name, root);
            let form = maker.form(&at).and_then(|form| maker.turned_out(&form));
            if !form.is_ok_and(|form| form.is_zero()) {
                return Ok(false);
            }
            formula = next;
        }
        Ok(false)
    }

    /// The formula bends in one direction only, so its lowest or highest point decides.
    fn turning_point(&mut self, group: Range, up: bool) -> Result<bool> {
        let Some(first) = self.slope.clone() else {
            return Ok(false);
        };
        let solver = self.solver;
        let sign_of = |x: &X, at: f64| {
            sign(
                &put(x, solver.name, &number(Point::from_f64(at).to_fraction())),
                solver.stop,
            )
        };
        let (low, high) = (sign_of(&first, group.low)?, sign_of(&first, group.high)?);
        let mut stretches = Vec::new();
        if low * high < 0 {
            let near = Interval {
                low: Point::from_f64(group.low),
                high: Point::from_f64(group.high),
            };
            let kind = Kind::Root {
                formula: first.clone(),
                slope: slope(&first, solver.name)?,
                name: solver.name.clone(),
                near,
            };
            let turning: X = Arc::new(E::Known(Known::new(kind)));
            let at = put(&self.formula, solver.name, &turning);
            let value = match certain(solver.stop, |attempt| {
                let value = attempt.value(&at)?;
                match value.interval(attempt.p).sign() {
                    Some(sign) if sign != 0 => Ok(sign),
                    _ => Err(Trouble::Unsure),
                }
            }) {
                Ok(sign) => sign,
                Err(Trouble::TooLong) => {
                    solver.stop.check_now()?;
                    return Ok(false);
                }
                Err(trouble) => return Err(trouble),
            };
            if value == if up { 1 } else { -1 } {
                return Ok(true);
            }
            let middle = near_point(&turning, solver.stop)?;
            if sign(
                &put(&self.formula, solver.name, &crate::tree::point(&middle)),
                solver.stop,
            )? != value
            {
                return Ok(false);
            }
            stretches.push((Point::from_f64(group.low), middle.clone()));
            stretches.push((middle, Point::from_f64(group.high)));
        } else {
            stretches.push((Point::from_f64(group.low), Point::from_f64(group.high)));
        }
        for (low, high) in stretches {
            let sign_at = |point: &Point| {
                sign(
                    &put(&self.formula, solver.name, &crate::tree::point(point)),
                    solver.stop,
                )
            };
            let (a, b) = (sign_at(&low)?, sign_at(&high)?);
            for (sign, point) in [(a, &low), (b, &high)] {
                if sign == 0 {
                    let place = Range::of(point, point);
                    self.add_root(place, crate::tree::point(point));
                }
            }
            if a * b < 0 {
                let kind = Kind::Root {
                    formula: self.formula.clone(),
                    slope: first.clone(),
                    name: solver.name.clone(),
                    near: Interval {
                        low: low.clone(),
                        high: high.clone(),
                    },
                };
                self.add_root(Range::of(&low, &high), Arc::new(E::Known(Known::new(kind))));
            }
        }
        Ok(true)
    }
}

fn near_point(x: &X, stop: &Stop) -> Result<Point> {
    Ok(near(x, 200, stop)?.middle(260))
}

/// One term with the rate at which it grows, its slope divided by itself.
struct Growing {
    value: Quick,
    /// The rate, and the same rate times or divided by something that never changes the sign.
    rates: Vec<(Quick, Quick)>,
}

impl Growing {
    /// All values beyond a limit. If the rate keeps its sign, the term lies between its first value and
    /// zero or infinity.
    fn beyond(&self, limit: f64) -> Option<Range> {
        let all = Range::new(limit, f64::INFINITY);
        let value = self.value.on(all).filter(|jet| jet.sure)?.value;
        let rate = self.rates.iter().find_map(|(rate, factor)| {
            let factor = factor
                .on(all)
                .filter(|jet| jet.sure && jet.value.low >= 0.0);
            factor
                .and_then(|_| rate.on(all))
                .filter(|jet| jet.sure && !jet.value.has_zero())
        });
        let Some(rate) = rate else {
            return Some(value);
        };
        let first = self.value.on(Range::at(limit))?.value;
        if first.has_zero() {
            return Some(value);
        }
        let falls = rate.value.high < 0.0;
        let bound = match (first.low > 0.0, falls) {
            (true, true) => Range::new(0.0, first.high),
            (true, false) => Range::new(first.low, f64::INFINITY),
            (false, true) => Range::new(first.low, 0.0),
            (false, false) => Range::new(f64::NEG_INFINITY, first.high),
        };
        value.meet(bound)
    }
}

/// The formula divided by one of its terms, and the reciprocal of this term.
struct Divided {
    parts: Vec<Growing>,
    inverse: Quick,
}

struct Level {
    formula: X,
    quick: Quick,
    divided: Vec<Divided>,
}

/// Proves that a formula is not zero beyond a limit.
struct Far<'a> {
    solver: &'a Solver<'a>,
    /// The formula and its slopes. Each slope is made only when a proof needs it.
    levels: Later<Vec<Level>>,
    next: Option<X>,
    /// The steps of all parts together.
    steps: Cell<usize>,
}

/// A proof that needs more steps than this is given up, because each one takes memory.
const MOST_STEPS: usize = 250_000;

impl<'a> Far<'a> {
    fn new(solver: &'a Solver<'a>, x: &X) -> Self {
        Self {
            solver,
            levels: Later::default(),
            next: Some(x.clone()),
            steps: Cell::default(),
        }
    }

    fn growing(&self, term: &Term, factor: &Fraction) -> Option<Growing> {
        if over_soon() {
            return None;
        }
        let solver = self.solver;
        let maker = Maker { stop: solver.stop };
        let quick = |x: &X| {
            let quick = Quick::new(x, solver.name, solver.stop)?;
            let steps = self.steps.get() + quick.length();
            self.steps.set(steps);
            (steps <= MOST_STEPS).then_some(quick)
        };
        let formula = Form::of(term.clone(), factor.clone()).to_x();
        let rate = over(&slope(&formula, solver.name).ok()?, &formula);
        let mut rates = Later::<Vec<_>>::default();
        if let Ok(form) = maker.form(&rate) {
            rates.extend(quick(&form.to_x()).zip(quick(&whole(1))));
            if let Ok(top) = form.cleared()
                && top.0.len() < 8
            {
                // The rate is top / bottom, and each term of top serves once as a new measure.
                let bottom = over(&top.to_x(), &form.to_x());
                let bottom = maker.form(&bottom).map_or(bottom, |form| form.to_x());
                for term in top.0.keys() {
                    if over_soon() {
                        return None;
                    }
                    let reciprocal = term.raised(&Fraction::whole(-1));
                    let measure = product(vec![bottom.clone(), reciprocal.to_x()]);
                    if let Ok(divided) = top.without(term) {
                        rates.extend(quick(&divided.to_x()).zip(quick(&measure)));
                    }
                }
            }
        }
        Some(Growing {
            value: quick(&formula)?,
            rates: rates.take(),
        })
    }

    /// Makes the slope of this order, if it exists and is not too long.
    fn reach(&mut self, level: usize) -> Result<bool> {
        while self.levels.len() <= level {
            self.solver.stop.check_now()?;
            if self.steps.get() > MOST_STEPS {
                return Ok(false);
            }
            let Some(formula) = self.next.take() else {
                return Ok(false);
            };
            let Some(quick) = Quick::new(&formula, self.solver.name, self.solver.stop) else {
                return Ok(false);
            };
            let mut divided = Later::<Vec<_>>::default();
            let maker = Maker {
                stop: self.solver.stop,
            };
            if let Ok(form) = maker.form(&formula)
                && form.0.len() < 24
            {
                let (open, fixed): (Vec<&Term>, Vec<&Term>) =
                    form.0.keys().partition(|term| term.has(self.solver.name));
                for term in open.into_iter().chain(fixed.into_iter().take(1)) {
                    self.solver.stop.check()?;
                    let Ok(quotient) = form.without(term) else {
                        continue;
                    };
                    let mut parts = Later::<Vec<_>>::default();
                    for (term, factor) in &quotient.0 {
                        let Some(part) = self.growing(term, factor) else {
                            break;
                        };
                        parts.push(part);
                    }
                    let inverse = term.raised(&Fraction::whole(-1)).to_x();
                    let inverse = Quick::new(&inverse, self.solver.name, self.solver.stop);
                    if parts.len() == quotient.0.len()
                        && let Some(inverse) = inverse
                    {
                        divided.push(Divided {
                            parts: parts.take(),
                            inverse,
                        });
                    }
                }
            }
            self.next = slope(&formula, self.solver.name)
                .ok()
                .filter(|next| next.size(3000) < 3000);
            self.levels.push(Level {
                formula,
                quick,
                divided: divided.take(),
            });
        }
        Ok(true)
    }

    /// The sign beyond the limit, if an interval proves it at once.
    fn sure_sign(&self, level: usize, limit: f64) -> Option<i32> {
        let beyond = Range::new(limit, f64::INFINITY);
        let own = &self.levels[level];
        if let Some(jet) = own.quick.on(beyond)
            && !jet.value.has_zero()
        {
            return Some(if jet.value.low > 0.0 { 1 } else { -1 });
        }
        let nonzero = own.divided.iter().any(|divided| {
            let total = divided.parts.iter().try_fold(Range::at(0.0), |sum, part| {
                part.beyond(limit).map(|part| sum.add(part))
            });
            total.is_some_and(|total| !total.has_zero())
                && divided.inverse.on(beyond).is_some_and(|jet| jet.sure)
        });
        if nonzero {
            self.sign_at(level, limit)
        } else {
            None
        }
    }

    fn sign_at(&self, level: usize, limit: f64) -> Option<i32> {
        let at = number(Point::from_f64(limit).to_fraction());
        sign(
            &put(&self.levels[level].formula, self.solver.name, &at),
            self.solver.stop,
        )
        .ok()
    }

    /// If some slope keeps its sign and all lower ones begin with the same sign, none turns back.
    fn empty_beyond(&mut self, limit: f64, deepest: usize) -> Result<bool> {
        self.solver.stop.check_now()?;
        let beyond = Range::new(limit, f64::INFINITY);
        if !self.reach(0)? {
            return Ok(false);
        }
        let own = self.levels[0].quick.on(beyond);
        if own.is_none() || self.sure_sign(0, limit).is_some_and(|sign| sign != 0) {
            return Ok(true);
        }
        if !own.is_some_and(|jet| jet.sure) {
            return Ok(false);
        }
        for level in 1..=deepest {
            if !self.reach(level)?
                || !self.levels[level]
                    .quick
                    .on(beyond)
                    .is_some_and(|jet| jet.sure)
            {
                return Ok(false);
            }
            let Some(last) = self.sure_sign(level, limit).filter(|sign| *sign != 0) else {
                continue;
            };
            let fine = (0..level).rev().all(|lower| {
                let sign = self.sign_at(lower, limit);
                sign == Some(last) || lower > 0 && sign == Some(0)
            });
            if fine {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

/// A power of two between both ends, if one of them is much closer to zero than the other. In this
/// way, few steps find the size of a root that is almost zero.
fn between_sizes(near: &Interval) -> Result<Option<Point>> {
    const SMALLEST: i64 = -60_000;
    let (low, high) = (&near.low, &near.high);
    if low.is_negative() && high.is_positive() || low.is_zero() && high.is_zero() {
        return Ok(None);
    }
    let (small, large) = (low.top().min(high.top()), low.top().max(high.top()));
    let top = if low.is_zero() || high.is_zero() {
        (large * 2).min(-16)
    } else if large - small > 8 {
        i64::midpoint(small, large)
    } else {
        return Ok(None);
    };
    if top < SMALLEST {
        return Err(Trouble::TooLong);
    }
    let size = Point::new(int(1), top);
    let negative = low.is_negative() || high.is_negative();
    Ok(Some(if negative { size.neg() } else { size }))
}

/// Narrows a root down. The formula changes its sign in the interval exactly once.
pub fn refine(
    formula: &X,
    slope: &X,
    name: &Name,
    start: &Interval,
    p: u32,
    stop: &Stop,
) -> Result<Interval> {
    let at = |x: &Interval, formula: &X, p: u32| -> Result<Interval> {
        Ok(Attempt::new(p, stop)
            .with(name, Value::Near(x.clone()))
            .value(formula)?
            .interval(p))
    };
    let sign_at = |point: &Point| -> Result<i32> {
        sign(&put(formula, name, &crate::tree::point(point)), stop)
    };
    let mut near = start.clone();
    // A root that is almost zero needs as many digits as every other one.
    let goal = |near: &Interval| {
        let around_zero = near.low.is_negative() && near.high.is_positive();
        let least = if around_zero { -i64::from(p) } else { i64::MIN };
        near.width().top() <= near.top().max(least) - i64::from(p)
    };
    let low_sign = sign_at(&near.low)?;
    if low_sign == 0 {
        return Ok(Interval::point(near.low));
    }
    let mut steps = 0;
    while !goal(&near) {
        stop.check_now()?;
        steps += 1;
        if steps > 40_000 {
            return Err(Trouble::TooLong);
        }
        if let Some(size) = between_sizes(&near)? {
            match sign_at(&size)? {
                0 => return Ok(Interval::point(size)),
                sign if sign == low_sign => near.low = size,
                _ => near.high = size,
            }
            continue;
        }
        let known = (near.top() - near.width().top()).clamp(8, 1 << 20) as u32;
        let work = (2 * known + 64).min(2 * p + 128);
        let middle = near.middle(work);
        let step = at(&near, slope, work)
            .ok()
            .filter(|slope| !slope.has_zero())
            .and_then(|slope| {
                let value = at(&Interval::point(middle.clone()), formula, work + 32).ok()?;
                let step = value.div(&slope, work).ok()?;
                Interval::point(middle.clone()).sub(&step, work).meet(&near)
            });
        if let Some(next) = step
            && next.width().top() < near.width().top()
        {
            near = next;
            continue;
        }
        let half = near.middle(near_bits(&near) + 8);
        match sign_at(&half)? {
            0 => return Ok(Interval::point(half)),
            sign if sign == low_sign => near.low = half,
            _ => near.high = half,
        }
    }
    Ok(near)
}

fn near_bits(near: &Interval) -> u32 {
    (near.top() - near.width().top()).clamp(1, 1 << 20) as u32 + 4
}
