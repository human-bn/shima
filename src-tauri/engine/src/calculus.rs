use crate::float::{Interval, Point, Result, Trouble};
use crate::form::{Atom, Maker};
use crate::number::{Fraction, int};
use crate::quick::{Quick, Range};
use crate::read::Name;
use crate::solve::{Solver, compare, in_order};
use crate::tree::{
    Bound, E, Op, X, apply, letter, minus, neg, number, over, power, product, put, sum, to_the,
    whole,
};
use crate::value::{Attempt, Value, near, sign};

/// Two methods must agree to this many bits, which is a little more than eight digits.
const AGREE: i64 = 27;
const TERMS: usize = 24;
const MOST_PIECES: usize = 2_500;

/// The factors of a power series around a stretch. The last one holds for the whole stretch,
/// so that the sum of all terms is a proof and no estimate.
type Series = Vec<Interval>;

struct Expansion<'a, 'b> {
    attempt: &'a mut Attempt<'b>,
    name: &'a Name,
    p: u32,
    terms: usize,
}

impl Expansion<'_, '_> {
    fn constant(&self, value: Interval) -> Series {
        let mut series = vec![Interval::whole(0); self.terms];
        series[0] = value;
        series
    }

    fn add(&self, one: &Series, two: &Series) -> Series {
        one.iter().zip(two).map(|(a, b)| a.add(b, self.p)).collect()
    }

    fn scaled(&self, one: &Series, by: &Interval) -> Series {
        one.iter().map(|a| a.mul(by, self.p)).collect()
    }

    fn mul(&self, one: &Series, two: &Series) -> Series {
        (0..self.terms)
            .map(|n| {
                (0..=n).fold(Interval::whole(0), |sum, k| {
                    sum.add(&one[k].mul(&two[n - k], self.p), self.p)
                })
            })
            .collect()
    }

    fn div(&self, one: &Series, two: &Series) -> Result<Series> {
        let mut result: Series = Vec::with_capacity(self.terms);
        for n in 0..self.terms {
            let known = (1..=n).fold(one[n].clone(), |rest, k| {
                rest.sub(&two[k].mul(&result[n - k], self.p), self.p)
            });
            result.push(known.div(&two[0], self.p)?);
        }
        Ok(result)
    }

    /// y with y' = u'·v, starting from a known value.
    fn with_slope(
        &self,
        start: Interval,
        inner: &Series,
        mut factor: impl FnMut(&Series, usize) -> Interval,
    ) -> Series {
        let mut result = vec![start];
        for n in 1..self.terms {
            let total = (1..=n).fold(Interval::whole(0), |total, k| {
                let part = inner[k].mul(&Interval::whole(k as i64), self.p);
                total.add(&part.mul(&factor(&result, n - k), self.p), self.p)
            });
            result.push(
                total
                    .div(&Interval::whole(n as i64), self.p)
                    .unwrap_or_else(|_| Interval::whole(0)),
            );
        }
        result
    }

    fn exp(&self, inner: &Series) -> Result<Series> {
        Ok(self.with_slope(inner[0].exp(self.p)?, inner, |known, n| known[n].clone()))
    }

    fn wave(&self, inner: &Series) -> Result<(Series, Series)> {
        let (sin, cos) = inner[0].sin_cos(self.p)?;
        let (mut sins, mut coss) = (vec![sin], vec![cos]);
        for n in 1..self.terms {
            let (mut a, mut b) = (Interval::whole(0), Interval::whole(0));
            for k in 1..=n {
                let part = inner[k].mul(&Interval::whole(k as i64), self.p);
                a = a.add(&part.mul(&coss[n - k], self.p), self.p);
                b = b.sub(&part.mul(&sins[n - k], self.p), self.p);
            }
            let by = Interval::whole(n as i64);
            sins.push(a.div(&by, self.p)?);
            coss.push(b.div(&by, self.p)?);
        }
        Ok((sins, coss))
    }

    fn ln(&self, inner: &Series) -> Result<Series> {
        let mut result = vec![inner[0].ln(self.p)?];
        for n in 1..self.terms {
            let mut rest = inner[n].mul(&Interval::whole(n as i64), self.p);
            for k in 1..n {
                let part = result[k].mul(&Interval::whole(k as i64), self.p);
                rest = rest.sub(&part.mul(&inner[n - k], self.p), self.p);
            }
            result.push(rest.div(&inner[0].mul(&Interval::whole(n as i64), self.p), self.p)?);
        }
        Ok(result)
    }

    /// The power of a series that has no zero, with any exponent.
    fn power(&self, inner: &Series, exponent: &Interval, start: Interval) -> Result<Series> {
        let mut result = vec![start];
        for n in 1..self.terms {
            let mut total = Interval::whole(0);
            for k in 1..=n {
                let factor = exponent
                    .mul(&Interval::whole(k as i64), self.p)
                    .sub(&Interval::whole((n - k) as i64), self.p);
                total = total.add(
                    &factor.mul(&inner[k], self.p).mul(&result[n - k], self.p),
                    self.p,
                );
            }
            result.push(total.div(&inner[0].mul(&Interval::whole(n as i64), self.p), self.p)?);
        }
        Ok(result)
    }

    fn of(&mut self, x: &X, at: &Interval) -> Result<Series> {
        if !x.has(self.name) {
            let value = self.attempt.value(x)?.interval(self.p);
            return Ok(self.constant(value));
        }
        self.attempt.stop.check()?;
        let p = self.p;
        match &**x {
            E::Letter(_) => {
                let mut series = self.constant(at.clone());
                if self.terms > 1 {
                    series[1] = Interval::whole(1);
                }
                Ok(series)
            }
            E::Sum(parts) => {
                let mut total = self.constant(Interval::whole(0));
                for part in parts {
                    let part = self.of(part, at)?;
                    total = self.add(&total, &part);
                }
                Ok(total)
            }
            E::Product(parts) => {
                let mut total = self.constant(Interval::whole(1));
                for part in parts {
                    let part = self.of(part, at)?;
                    total = self.mul(&total, &part);
                }
                Ok(total)
            }
            E::Power(base, exponent) => {
                if matches!(**base, E::Euler) {
                    let inner = self.of(exponent, at)?;
                    return self.exp(&inner);
                }
                let inner = self.of(base, at)?;
                if let E::Number(value) = &**exponent {
                    if let Some(n) = value.to_i64()
                        && (0..=12).contains(&n)
                    {
                        let mut result = self.constant(Interval::whole(1));
                        for _ in 0..n {
                            result = self.mul(&result, &inner);
                        }
                        return Ok(result);
                    }
                    let (sign, size) = match inner[0].sign() {
                        Some(1) => (1, inner[0].clone()),
                        Some(-1) if crate::number::is_odd(value.bottom()) => (
                            if crate::number::is_odd(value.top()) {
                                -1
                            } else {
                                1
                            },
                            inner[0].neg(),
                        ),
                        Some(-1) => return Err(Trouble::Undefined),
                        _ => return Err(Trouble::Unsure),
                    };
                    let exponent = Interval::of_fraction(value, p);
                    let start = size.ln(p)?.mul(&exponent, p).exp(p)?;
                    return self.power(
                        &inner,
                        &exponent,
                        if sign < 0 { start.neg() } else { start },
                    );
                }
                let by = self.of(exponent, at)?;
                let ln = self.ln(&inner)?;
                self.exp(&self.mul(&by, &ln))
            }
            E::Call(op, inner) => {
                let inner = self.of(inner, at)?;
                self.call(*op, &inner)
            }
            E::Where(one, _) => self.of(one, at),
            _ => Err(Trouble::Undefined),
        }
    }

    fn call(&self, op: Op, inner: &Series) -> Result<Series> {
        let one = self.constant(Interval::whole(1));
        Ok(match op {
            Op::Sin => self.wave(inner)?.0,
            Op::Cos => self.wave(inner)?.1,
            Op::Tan => {
                let (sin, cos) = self.wave(inner)?;
                self.div(&sin, &cos)?
            }
            Op::Ln => self.ln(inner)?,
            Op::Sinh | Op::Cosh | Op::Tanh => {
                let up = self.exp(inner)?;
                let down = self.exp(&self.scaled(inner, &Interval::whole(-1)))?;
                let plus = self.add(&up, &down);
                let minus = self.add(&up, &self.scaled(&down, &Interval::whole(-1)));
                match op {
                    Op::Sinh => minus.iter().map(|part| part.shift(-1)).collect(),
                    Op::Cosh => plus.iter().map(|part| part.shift(-1)).collect(),
                    _ => self.div(&minus, &plus)?,
                }
            }
            Op::Atan | Op::Asin | Op::Acos => {
                let square = self.mul(inner, inner);
                let slope = if op == Op::Atan {
                    self.div(&one, &self.add(&one, &square))?
                } else {
                    let height = self.add(&one, &self.scaled(&square, &Interval::whole(-1)));
                    if !height[0].is_positive() {
                        return Err(Trouble::Unsure);
                    }
                    let exponent = Interval::of_fraction(&Fraction::of(-1, 2), self.p);
                    let start = height[0].root(2, self.p).inverse(self.p)?;
                    self.power(&height, &exponent, start)?
                };
                let start = if op == Op::Atan {
                    inner[0].atan(self.p)
                } else {
                    let end = |point: &Point| -> Result<Interval> {
                        let x = Interval::point(point.clone());
                        let height = Interval::whole(1)
                            .sub(&x.mul(&x, 3 * self.p), 3 * self.p)
                            .root(2, self.p);
                        Ok(x.div(&height, self.p)?.atan(self.p))
                    };
                    end(&inner[0].low)?.join(&end(&inner[0].high)?)
                };
                let result = self.with_slope(start, inner, |_, n| slope[n].clone());
                if op == Op::Acos {
                    let half = self.constant(Interval::pi(self.p).shift(-1));
                    self.add(&half, &self.scaled(&result, &Interval::whole(-1)))
                } else {
                    result
                }
            }
            Op::Abs => match inner[0].sign() {
                Some(1) => inner.clone(),
                Some(-1) => self.scaled(inner, &Interval::whole(-1)),
                _ => return Err(Trouble::Unsure),
            },
            Op::Sign => match inner[0].sign() {
                Some(sign) if sign != 0 => self.constant(Interval::whole(i64::from(sign))),
                _ => return Err(Trouble::Unsure),
            },
            Op::Floor => {
                let (low, high) = (inner[0].low.floor(), inner[0].high.floor());
                if low != high {
                    return Err(Trouble::Unsure);
                }
                self.constant(Interval::point(Point::whole(low)))
            }
            Op::Factorial => return Err(Trouble::Undefined),
        })
    }
}

struct Integral<'a, 'b> {
    attempt: &'a mut Attempt<'b>,
    name: &'a Name,
    body: X,
    p: u32,
    pieces: usize,
}

impl Integral<'_, '_> {
    /// The integral over one piece with a proved error, or nothing if the piece is too long.
    fn piece(&mut self, low: &Point, high: &Point) -> Result<Option<Interval>> {
        self.pieces += 1;
        self.attempt.stop.check_now()?;
        if self.pieces > MOST_PIECES {
            return Err(Trouble::Undefined);
        }
        let p = self.p;
        let all = Interval {
            low: low.clone(),
            high: high.clone(),
        };
        let middle = Interval::point(all.middle(p + 8));
        let half = Interval::point(high.clone()).sub(&middle, p);
        let terms = TERMS + p as usize / 12;
        let mut expansion = Expansion {
            attempt: self.attempt,
            name: self.name,
            p,
            terms,
        };
        let around = match expansion.of(&self.body, &all) {
            Ok(series) => series,
            Err(Trouble::Unsure | Trouble::TooLarge) => return Ok(None),
            Err(trouble) => return Err(trouble),
        };
        let center = match expansion.of(&self.body, &middle) {
            Ok(series) => series,
            Err(Trouble::Unsure) => return Ok(None),
            Err(trouble) => return Err(trouble),
        };
        let mut total = Interval::whole(0);
        let mut power = half.clone();
        let square = half.mul(&half, p);
        let mut n = 0;
        while n < terms {
            let factor = if n + 2 >= terms {
                &around[n]
            } else {
                &center[n]
            };
            total = total.add(
                &factor
                    .mul(&power, p)
                    .div(&Interval::whole(n as i64 + 1), p)?,
                p,
            );
            power = power.mul(&square, p);
            n += 2;
        }
        Ok(Some(total.shift(1)))
    }

    fn stretch(&mut self, low: &Point, high: &Point, wanted: i64) -> Result<Interval> {
        let mut open = vec![(low.clone(), high.clone(), 0)];
        let mut total = Interval::whole(0);
        while let Some((low, high, depth)) = open.pop() {
            let found = self.piece(&low, &high)?;
            if let Some(value) = found
                && (value.width().top() < wanted - 6 - depth / 2
                    || value.width().top() < value.top() - i64::from(self.p) + 24)
            {
                total = total.add(&value, self.p);
                continue;
            }
            if depth > 60 {
                return Err(Trouble::Unsure);
            }
            let middle = Interval {
                low: low.clone(),
                high: high.clone(),
            }
            .middle(self.p + 8);
            open.push((middle.clone(), high, depth + 1));
            open.push((low, middle, depth + 1));
        }
        Ok(total)
    }

    /// The integral from a point towards an edge where the formula can be endless or have no slope.
    /// The pieces must shrink steadily. Otherwise the area is not proved to be finite.
    fn towards(
        &mut self,
        start: &Point,
        place: impl Fn(u32) -> Result<Point>,
        wanted: i64,
    ) -> Result<Interval> {
        let mut total = Interval::whole(0);
        let mut last = start.clone();
        let mut sizes: Vec<f64> = Vec::new();
        let limit = 12 * self.p;
        for n in 1..limit {
            let next = place(n)?;
            let (low, high, turn) = if last < next {
                (last.clone(), next.clone(), false)
            } else {
                (next.clone(), last.clone(), true)
            };
            let part = self.stretch(&low, &high, wanted - 8)?;
            total = total.add(&if turn { part.neg() } else { part.clone() }, self.p);
            last = next;
            let size = part.abs().high.top() as f64;
            let exact = part.abs().high.estimate();
            sizes.push(if exact > 1e-280 { exact.log2() } else { size });
            let count = sizes.len();
            if count < 8 {
                continue;
            }
            let recent = &sizes[count - 7..];
            let steps: Vec<f64> = recent.windows(2).map(|pair| pair[1] - pair[0]).collect();
            let slowest = steps.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            if slowest > -0.05 {
                if count > 60 {
                    return Err(Trouble::Undefined);
                }
                continue;
            }
            let ratio = slowest.exp2();
            let rest = sizes[count - 1] + (ratio / (1.0 - ratio)).log2() + 1.0;
            if rest < (wanted - 4) as f64 {
                let room = Point::new(int(1), rest.ceil() as i64);
                return Ok(total.add(
                    &Interval {
                        low: room.neg(),
                        high: room,
                    },
                    self.p,
                ));
            }
        }
        Err(Trouble::Undefined)
    }
}

/// The primitive of a sum of powers of x. Nothing, if the formula has another shape.
fn exact(
    attempt: &mut Attempt,
    name: &Name,
    from: &X,
    to: Option<&X>,
    body: &X,
) -> Result<Option<Value>> {
    let Ok(form) = Maker { stop: attempt.stop }.form(body) else {
        return Ok(None);
    };
    let own = Atom::Letter(name.clone());
    let start = sign(from, attempt.stop)?;
    let mut parts = Vec::new();
    let mut proper = true;
    for (term, factor) in &form.0 {
        let exponent = term.exponent(&own);
        let mut rest = term.clone();
        rest.0.remove(&own);
        if rest.has(name) {
            return Ok(None);
        }
        proper = proper && exponent.is_whole() && !exponent.is_negative();
        let next = &exponent + &Fraction::one();
        if start == 0 && !next.is_positive() || to.is_none() && !next.is_negative() {
            // Powers with different exponents never make up for each other, so the area has no end.
            return Err(Trouble::Undefined);
        }
        let factor = product(vec![number(factor.clone()), rest.to_x()]);
        parts.push(if next.is_zero() {
            product(vec![factor, apply(Op::Ln, &letter(name))])
        } else {
            product(vec![
                factor,
                number(next.inverse().unwrap_or_else(Fraction::one)),
                power(&letter(name), &number(next)),
            ])
        });
    }
    if !proper && start < 0 {
        return Ok(None);
    }
    let primitive = if parts.is_empty() {
        whole(0)
    } else {
        sum(parts)
    };
    let low = put(&primitive, name, from);
    let both = to.map_or_else(|| neg(&low), |to| minus(&put(&primitive, name, to), &low));
    attempt.value(&both).map(Some)
}

/// tanh(π/2·sinh(t)) sends all numbers to the stretch from −1 to 1. The sum converges very fast,
/// also if the formula is endless at an edge.
fn second_method(body: &X, name: &Name, low: &X, high: &X, attempt: &Attempt) -> Result<f64> {
    let (from, to) = (
        near(low, 80, attempt.stop)?.estimate(),
        near(high, 80, attempt.stop)?.estimate(),
    );
    let distance: Name = "+distance".into();
    let far = letter(&distance);
    // Both halves count from their own edge, so that no digits are lost close to it.
    let half_from = |place: X| {
        Quick::new(
            &shortest(attempt, &put(body, name, &place)),
            &distance,
            attempt.stop,
        )
    };
    let halves = [
        half_from(sum(vec![low.clone(), far.clone()])),
        half_from(minus(high, &far)),
    ];
    let [Some(left), Some(right)] = halves else {
        return Err(Trouble::Undefined);
    };
    let value = |quick: &Quick, x: f64| {
        quick
            .on(Range::at(x))
            .map(|jet| jet.value.middle())
            .filter(|y| y.is_finite())
    };
    let half = (to - from) / 2.0;
    let mut last = f64::NAN;
    for level in 3..11 {
        attempt.stop.check_now()?;
        let step = 2f64.powi(-level);
        let mut total = 0.0;
        let count = (4.0 / step) as i64;
        for n in -count..=count {
            let t = n as f64 * step;
            let inner = std::f64::consts::FRAC_PI_2 * t.sinh();
            let weight = std::f64::consts::FRAC_PI_2 * t.cosh() / inner.cosh().powi(2);
            // The distance to the nearer edge keeps its digits.
            let gap = half * (-inner.abs()).exp() / inner.abs().cosh();
            if weight == 0.0 || gap == 0.0 {
                continue;
            }
            total += value(if t < 0.0 { &left } else { &right }, gap).unwrap_or(0.0) * weight;
        }
        total *= step * half;
        if (total - last).abs() <= total.abs() * 1e-11 + 1e-300 {
            return Ok(total);
        }
        last = total;
    }
    Ok(last)
}

/// The same formula in its shortest form. Both are equal wherever both have a value.
fn shortest(attempt: &Attempt, body: &X) -> X {
    let form = Maker { stop: attempt.stop }
        .form(body)
        .map(|form| form.to_x());
    form.ok()
        .filter(|form| form.size(4000) <= body.size(4000))
        .unwrap_or_else(|| body.clone())
}

pub fn integral(
    attempt: &mut Attempt,
    name: &Name,
    from: &Bound,
    to: &Bound,
    body: &X,
) -> Result<Value> {
    match (from, to) {
        (Bound::At(low), Bound::At(high)) => {
            let order = compare(low, high, attempt.stop)?;
            if order.is_eq() {
                return Ok(Value::Exact(Fraction::zero()));
            }
            let (one, two) = if order.is_lt() {
                (low, high)
            } else {
                (high, low)
            };
            let value = match exact(attempt, name, one, Some(two), body)? {
                Some(value) => value,
                None => Value::Near(finite(attempt, name, one, two, body)?),
            };
            Ok(match value {
                Value::Exact(value) if order.is_gt() => Value::Exact(-&value),
                Value::Near(value) if order.is_gt() => Value::Near(value.neg()),
                value => value,
            })
        }
        (Bound::Least, Bound::Greatest) => {
            let zero = Bound::At(whole(0));
            let one = integral(attempt, name, &Bound::Least, &zero, body)?.interval(attempt.p);
            let two = integral(attempt, name, &zero, &Bound::Greatest, body)?.interval(attempt.p);
            Ok(Value::Near(one.add(&two, attempt.p)))
        }
        (Bound::Least, Bound::At(high)) => {
            let turned = put(body, name, &neg(&letter(name)));
            integral(
                attempt,
                name,
                &Bound::At(neg(high)),
                &Bound::Greatest,
                &turned,
            )
        }
        (Bound::At(low), Bound::Greatest) => {
            if sign(low, attempt.stop)? > 0
                && let Some(value) = exact(attempt, name, low, None, body)?
            {
                return Ok(value);
            }
            endless(attempt, name, low, body).map(Value::Near)
        }
        (Bound::Greatest | Bound::At(_), Bound::Least) | (Bound::Greatest, _)
            if !matches!((from, to), (Bound::Greatest, Bound::Greatest)) =>
        {
            Ok(Value::Near(
                integral(attempt, name, to, from, body)?
                    .interval(attempt.p)
                    .neg(),
            ))
        }
        _ => Err(Trouble::Undefined),
    }
}

fn agree(first: &Interval, second: f64) -> bool {
    let middle = first.estimate();
    let far = (middle - second).abs();
    far <= middle.abs() * 2f64.powi(-AGREE as i32) || far < 1e-13
}

/// From a point to infinity: the part up to a limit, then x = 1/t.
fn endless(attempt: &mut Attempt, name: &Name, low: &X, body: &X) -> Result<Interval> {
    let start = near(low, 60, attempt.stop)?.high.floor();
    let split = std::cmp::max(start + 1, int(1));
    let middle = number(Fraction::whole(split.clone()));
    let first = finite(attempt, name, low, &middle, body)?;
    let once = to_the(&letter(name), -1);
    let turned = over(&put(body, name, &once), &to_the(&letter(name), 2));
    let end = number(Fraction::new(int(1), split));
    let turned = shortest(attempt, &turned);
    let second = match exact(attempt, name, &whole(0), Some(&end), &turned)? {
        Some(value) => value.interval(attempt.p),
        None => finite(attempt, name, &whole(0), &end, &turned)?,
    };
    Ok(first.add(&second, attempt.p))
}

fn finite(attempt: &mut Attempt, name: &Name, low: &X, high: &X, body: &X) -> Result<Interval> {
    let stop = attempt.stop;
    let solver = Solver { name, stop };
    let edges = solver
        .edges_between(body, low, high)?
        .ok_or(Trouble::Undefined)?;
    let mut inside = Vec::new();
    for edge in edges {
        let after = compare(&edge, low, stop)?;
        let before = compare(&edge, high, stop)?;
        if after.is_gt() && before.is_lt() {
            inside.push(edge);
        }
    }
    let inside = in_order(inside, stop)?;
    let mut places = vec![low.clone()];
    places.extend(inside);
    places.push(high.clone());
    let p = attempt.p + 40;
    let mut total = Interval::whole(0);
    for pair in places.windows(2) {
        let part = between(attempt, name, &pair[0], &pair[1], body, p)?;
        let check = second_method(body, name, &pair[0], &pair[1], attempt)?;
        if !agree(&part, check) {
            return Err(Trouble::Undefined);
        }
        total = total.add(&part, p);
    }
    Ok(total)
}

/// How fast a formula grows towards an edge: like a power of the distance with this exponent.
fn growth(attempt: &mut Attempt, name: &Name, body: &X, edge: &X, sign: i64) -> Option<f64> {
    let size_at = |depth: i64| {
        let mut most = f64::NEG_INFINITY;
        for part in 0..7 {
            let far = product(vec![
                number(Fraction::new(int(sign * (14 + part)), int(14) << depth)),
                whole(1),
            ]);
            let at = put(body, name, &sum(vec![edge.clone(), far]));
            let value = near(&at, 20, attempt.stop).ok()?.abs();
            most = most.max(
                value.high.top() as f64 + (value.high.shift(-value.high.top()).estimate()).log2(),
            );
        }
        most.is_finite().then_some(most)
    };
    let (far, close) = (size_at(30)?, size_at(60)?);
    Some(if close < -1000.0 {
        -1.0
    } else {
        (close - far) / 30.0
    })
}

/// Between two edges the formula is smooth, but at the edges themselves it can be anything.
fn between(
    attempt: &mut Attempt,
    name: &Name,
    low: &X,
    high: &X,
    body: &X,
    p: u32,
) -> Result<Interval> {
    let stop = attempt.stop;
    let (a, b) = (near(low, p + 40, stop)?, near(high, p + 40, stop)?);
    let size = b.sub(&a, p).top();
    let wanted = size - i64::from(attempt.p) + 8;
    let middle = Interval {
        low: a.low.clone(),
        high: b.high.clone(),
    }
    .middle(24);
    let middle = if a.high < middle && middle < b.low {
        middle
    } else {
        Interval {
            low: a.high.clone(),
            high: b.low.clone(),
        }
        .middle(p)
    };
    let middle = number(middle.to_fraction());
    let left = side(attempt, name, body, low, &middle, p, wanted)?;
    let right = side(attempt, name, body, high, &middle, p, wanted)?;
    Ok(left.add(&right, p))
}

/// The integral between an edge and a point where everything is smooth, always counted upwards.
fn side(
    attempt: &mut Attempt,
    name: &Name,
    body: &X,
    edge: &X,
    end: &X,
    p: u32,
    wanted: i64,
) -> Result<Interval> {
    let stop = attempt.stop;
    let up = compare(edge, end, stop)?.is_lt();
    // The distance from the edge is the new variable, so the edge itself is exactly zero.
    let distance: Name = "+distance".into();
    let place = |by: &X| sum(vec![edge.clone(), if up { by.clone() } else { neg(by) }]);
    let length = if up {
        minus(end, edge)
    } else {
        minus(edge, end)
    };
    let growth = growth(attempt, name, body, edge, if up { 1 } else { -1 });
    if growth.is_some_and(|growth| growth > 0.985) {
        return Err(Trouble::Undefined);
    }
    for n in [1i64, 2, 3, 4, 5, 6] {
        let u = letter(&distance);
        let inner = put(body, name, &place(&to_the(&u, n)));
        let turned = shortest(attempt, &product(vec![inner, whole(n), to_the(&u, n - 1)]));
        let far = near(
            &if n == 1 {
                length.clone()
            } else {
                crate::tree::root(&length, n)
            },
            p + 40,
            stop,
        )?;
        let mut work = Integral {
            attempt,
            name: &distance,
            body: turned,
            p,
            pieces: 0,
        };
        let zero = Point::zero();
        let first = far.high.shift(-6);
        if !matches!(work.piece(&zero, &first), Ok(Some(_))) {
            continue;
        }
        let value = work.stretch(&zero, &far.high, wanted)?;
        let slack = far.width();
        if slack.is_zero() {
            return Ok(value);
        }
        let step = far.high.shift(-6);
        let last = work.piece(&far.high.sub(&step, 64, false), &far.high)?;
        let height = last.map_or(0, |part| part.abs().high.top() - step.top() + 4);
        let room = slack.shift(height.max(0));
        return Ok(value.add(
            &Interval {
                low: room.neg(),
                high: room,
            },
            p,
        ));
    }
    let turned = shortest(attempt, &put(body, name, &place(&letter(&distance))));
    let far = near(&length, p + 40, stop)?;
    let start = far.low.clone();
    let slack = far.width();
    let mut work = Integral {
        attempt,
        name: &distance,
        body: turned,
        p,
        pieces: 0,
    };
    let value = work
        .towards(&start, |n| Ok(start.shift(-i64::from(n))), wanted)?
        .neg();
    let room = slack.shift(value.top().max(0) + 40);
    Ok(value.add(
        &Interval {
            low: room.neg(),
            high: room,
        },
        p,
    ))
}
