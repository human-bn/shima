use crate::float::{Result, Trouble};
use crate::number::Fraction;
use crate::read::Relation;
use crate::solve::{Solver, Zeros, in_order};
use crate::tree::{E, Op, X, minus, neg, number, product, put, sum, to_the, whole};
use crate::value::{near, sign};

/// A stretch of numbers. Each end tells whether it belongs to the stretch.
#[derive(Clone, Debug)]
pub struct Span {
    pub low: Option<(X, bool)>,
    pub high: Option<(X, bool)>,
}

pub enum Ranges {
    Every,
    Some(Vec<Span>),
    Endless,
    Open,
}

/// Numbers of every size on both sides of zero.
const TRIED: [(i64, i64); 24] = [
    (0, 1),
    (1, 7),
    (-2, 9),
    (3, 7),
    (-4, 5),
    (1, 1),
    (-1, 1),
    (13, 9),
    (-17, 11),
    (9, 4),
    (-20, 9),
    (29, 9),
    (-31, 9),
    (44, 9),
    (-50, 9),
    (71, 9),
    (-80, 9),
    (101, 9),
    (-143, 9),
    (250, 9),
    (-333, 9),
    (1000, 9),
    (-2000, 9),
    (12_345, 9),
];

/// Numbers that are very large or very close to zero: a sign and a power of two.
const FAR: [(i64, i64); 8] = [
    (1, 700),
    (-1, 700),
    (1, 30_000),
    (-1, 30_000),
    (1, 200_000),
    (-1, 200_000),
    (1, -900),
    (-1, -900),
];

/// Whether the formula has a sine, a cosine or a tangent. At a very large number, they need as many
/// digits of π as the number has itself.
fn has_turns(x: &X) -> bool {
    if matches!(&**x, E::Call(Op::Sin | Op::Cos | Op::Tan, _)) {
        return true;
    }
    let mut found = false;
    x.each(&mut |part| found = found || has_turns(part));
    found
}

fn holds(relation: Relation, sign: i32) -> bool {
    match relation {
        Relation::Less => sign < 0,
        Relation::Greater => sign > 0,
        Relation::AtMost => sign <= 0,
        Relation::AtLeast => sign >= 0,
        Relation::Equal => sign == 0,
        Relation::Different => sign != 0,
    }
}

impl Solver<'_> {
    fn holds_at(&self, conditions: &[(X, Relation)], x: &X) -> Result<bool> {
        for (formula, relation) in conditions {
            match sign(&put(formula, self.name, x), self.stop) {
                Ok(sign) if holds(*relation, sign) => {}
                Ok(_) | Err(Trouble::Undefined) => return Ok(false),
                Err(trouble) => return Err(trouble),
            }
        }
        Ok(true)
    }

    /// A number on one side of a place, at a distance that can be told apart from it.
    fn beside(&self, place: &X, way: i64) -> Result<X> {
        const PLAIN: i64 = 60;
        let near = near(place, 40, self.stop)?;
        let mut parts = vec![place.clone(), whole(way)];
        if near.top() > PLAIN {
            let own = if near.low.floor() < crate::number::int(0) {
                -way
            } else {
                way
            };
            parts.push(product(vec![whole(own), place.clone()]));
        }
        Ok(sum(parts))
    }

    fn between_both(&self, low: &X, high: &X) -> Result<X> {
        for bits in [40, 200, 800, 3000] {
            let (a, b) = (near(low, bits, self.stop)?, near(high, bits, self.stop)?);
            if a.high < b.low {
                if a.high.is_far() || b.low.is_far() {
                    let both = sum(vec![low.clone(), high.clone()]);
                    return Ok(product(vec![number(Fraction::of(1, 2)), both]));
                }
                let (a, b) = (a.high.to_fraction(), b.low.to_fraction());
                let third = &(&b - &a) * &Fraction::of(1, 3);
                return Ok(number(Fraction::simplest(&(&a + &third), &(&b - &third))));
            }
        }
        Err(Trouble::TooLong)
    }

    /// The numbers that fulfil all conditions. Each condition compares a formula with zero. A result
    /// that a single number contradicts is never shown.
    pub fn ranges(&self, conditions: &[(X, Relation)]) -> Result<Ranges> {
        let found = self.found_ranges(conditions)?;
        let spans = match &found {
            Ranges::Every => &[Span {
                low: None,
                high: None,
            }][..],
            Ranges::Some(spans) => &spans[..],
            Ranges::Endless | Ranges::Open => return Ok(found),
        };
        let tried = TRIED.map(|(top, bottom)| number(Fraction::of(top, bottom)));
        let turns = conditions.iter().any(|(formula, _)| has_turns(formula));
        let far = FAR
            .iter()
            .filter(|(_, power)| !turns || *power < 1000)
            .map(|(sign, power)| product(vec![whole(*sign), to_the(&whole(2), *power)]));
        for x in tried.into_iter().chain(far) {
            let fine = match self.holds_at(conditions, &x) {
                Ok(fine) => fine,
                Err(trouble @ Trouble::Canceled) => return Err(trouble),
                Err(_) => continue,
            };
            let mut inside = false;
            for span in spans {
                inside = inside || self.is_in(span, &x)?;
            }
            if fine != inside {
                return Ok(Ranges::Open);
            }
        }
        Ok(found)
    }

    fn is_in(&self, span: &Span, x: &X) -> Result<bool> {
        let beyond = |end: &Option<(X, bool)>, way: i32| -> Result<bool> {
            Ok(match end {
                None => true,
                Some((end, own)) => match way * sign(&minus(x, end), self.stop)? {
                    0 => *own,
                    side => side > 0,
                },
            })
        };
        Ok(beyond(&span.low, 1)? && beyond(&span.high, -1)?)
    }

    fn found_ranges(&self, conditions: &[(X, Relation)]) -> Result<Ranges> {
        let mut places: Vec<X> = Vec::new();
        let mut endless: Option<(Vec<X>, X)> = None;
        for (formula, _) in conditions {
            let edges = self.edges(formula)?;
            match self.equation(formula, &whole(0))? {
                Zeros::Some(zeros) => places.extend(zeros),
                Zeros::Every => {}
                Zeros::Endless {
                    first,
                    period,
                    all: true,
                } if conditions.len() == 1 && self.repeats(formula) => {
                    endless = Some((first, period));
                }
                _ => return Ok(Ranges::Open),
            }
            match edges {
                Some(edges) => places.extend(edges),
                None if endless.is_some() => return Ok(Ranges::Endless),
                None => return Ok(Ranges::Open),
            }
        }
        if let Some((first, period)) = endless {
            return self.repeated(conditions, first, &period);
        }
        let places = in_order(places, self.stop)?;
        let mut spans: Vec<Span> = Vec::new();
        let mut open: Option<Option<(X, bool)>> = None;
        for n in 0..=places.len() {
            let inside = match (n.checked_sub(1).map(|n| &places[n]), places.get(n)) {
                (None, None) => number(Fraction::of(3, 7)),
                (Some(low), None) => self.beside(low, 1)?,
                (None, Some(high)) => self.beside(high, -1)?,
                (Some(low), Some(high)) => self.between_both(low, high)?,
            };
            let fine = self.holds_at(conditions, &inside)?;
            if fine && open.is_none() {
                let start = n.checked_sub(1).map(|n| (places[n].clone(), false));
                open = Some(start);
            }
            if !fine && let Some(low) = open.take() {
                spans.push(Span {
                    low,
                    high: n.checked_sub(1).map(|n| (places[n].clone(), true)),
                });
            }
            let Some(place) = places.get(n) else {
                break;
            };
            if self.holds_at(conditions, place)? {
                if open.is_none() {
                    open = Some(Some((place.clone(), true)));
                }
            } else if let Some(low) = open.take() {
                spans.push(Span {
                    low,
                    high: Some((place.clone(), false)),
                });
            }
        }
        if let Some(low) = open {
            spans.push(Span { low, high: None });
        }
        if let [
            Span {
                low: None,
                high: None,
            },
        ] = &spans[..]
        {
            return Ok(Ranges::Every);
        }
        Ok(if spans.len() > crate::solve::MOST_ROOTS {
            Ranges::Open
        } else {
            Ranges::Some(spans)
        })
    }

    fn repeated(&self, conditions: &[(X, Relation)], first: Vec<X>, period: &X) -> Result<Ranges> {
        let size = if sign(period, self.stop)? < 0 {
            neg(period)
        } else {
            period.clone()
        };
        let mut one_turn = Vec::new();
        for x in first {
            let turns = near(
                &product(vec![x.clone(), crate::tree::to_the(&size, -1)]),
                60,
                self.stop,
            )?
            .low
            .floor();
            one_turn.push(minus(
                &x,
                &product(vec![number(Fraction::whole(turns)), size.clone()]),
            ));
        }
        let mut places = in_order(one_turn, self.stop)?;
        places.push(sum(vec![places[0].clone(), size]));
        let mut found = Vec::new();
        for pair in places.windows(2) {
            found.push(self.holds_at(conditions, &pair[0])?);
            let middle = product(vec![
                number(Fraction::of(1, 2)),
                sum(vec![pair[0].clone(), pair[1].clone()]),
            ]);
            found.push(self.holds_at(conditions, &middle)?);
        }
        Ok(if found.iter().all(|fine| *fine) {
            Ranges::Every
        } else if found.iter().any(|fine| *fine) {
            Ranges::Endless
        } else {
            Ranges::Some(Vec::new())
        })
    }
}
