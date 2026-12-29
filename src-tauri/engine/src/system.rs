use crate::float::{Result, Trouble};
use crate::form::{Atom, Form, Long, Maker, Term};
use crate::number::Fraction;
use crate::read::Name;
use crate::solve::{Solver, Zeros, compare};
use crate::stop::Stop;
use crate::tree::{X, known, minus, number, over, put};
use crate::value::sign;
use std::cmp::Ordering;

pub enum Solved {
    /// Every solution, with one value for each letter.
    Some(Vec<Vec<X>>),
    Endless,
    Open,
}

struct System<'a> {
    names: &'a [Name],
    stop: &'a Stop,
}

/// Solves as many equations as letters. Each equation is a formula that must be zero.
pub fn solve(equations: &[X], names: &[Name], stop: &Stop) -> Result<Solved> {
    let system = System { names, stop };
    let forms: std::result::Result<Vec<Form>, Long> = equations
        .iter()
        .map(|x| Maker { stop }.numerator(x))
        .collect();
    let forms = match forms {
        Ok(forms) => forms,
        Err(Long::Trouble(trouble)) if trouble != Trouble::Undefined => return Err(trouble),
        Err(_) => return Ok(Solved::Open),
    };
    let found = match system.lines(&forms)? {
        Some(solved) => solved,
        None => system.curves(&forms, names)?,
    };
    let Solved::Some(found) = found else {
        return Ok(found);
    };
    let mut fitting: Vec<Vec<X>> = Vec::new();
    for solution in found {
        if system.fits(equations, &solution)? {
            system.insert(&mut fitting, solution)?;
        }
    }
    Ok(if fitting.len() > crate::solve::MOST_ROOTS {
        Solved::Open
    } else {
        Solved::Some(fitting)
    })
}

fn own(name: &Name) -> Atom {
    Atom::Letter(name.clone())
}

impl System<'_> {
    fn fits(&self, equations: &[X], solution: &[X]) -> Result<bool> {
        let Some((first, rest)) = self.names.split_first() else {
            return Ok(false);
        };
        for equation in equations {
            let at = rest
                .iter()
                .zip(&solution[1..])
                .fold(equation.clone(), |x, (name, value)| put(&x, name, value));
            let solver = Solver {
                name: first,
                stop: self.stop,
            };
            if !solver.fits(&at, &solution[0])? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn insert(&self, all: &mut Vec<Vec<X>>, solution: Vec<X>) -> Result<()> {
        for place in 0..all.len() {
            let mut order = Ordering::Equal;
            for (one, two) in solution.iter().zip(&all[place]) {
                order = compare(one, two, self.stop)?;
                if order != Ordering::Equal {
                    break;
                }
            }
            match order {
                Ordering::Equal => return Ok(()),
                Ordering::Less => {
                    all.insert(place, solution);
                    return Ok(());
                }
                Ordering::Greater => {}
            }
        }
        all.push(solution);
        Ok(())
    }

    /// Straight lines: elimination, with exact fractions if all factors are fractions.
    fn lines(&self, forms: &[Form]) -> Result<Option<Solved>> {
        let mut table: Vec<Vec<Form>> = Vec::new();
        for form in forms {
            let mut row = vec![Form::default(); self.names.len() + 1];
            for (term, factor) in &form.0 {
                let holds = self
                    .names
                    .iter()
                    .position(|name| term.exponent(&own(name)).is_one());
                let mut rest = term.clone();
                if let Some(place) = holds {
                    rest.0.remove(&own(&self.names[place]));
                }
                if self.names.iter().any(|name| rest.has(name)) {
                    return Ok(None);
                }
                let place = holds.unwrap_or(self.names.len());
                let part = Form::of(rest, factor.clone());
                row[place] = row[place].add(&if holds.is_some() { part } else { part.neg() });
            }
            table.push(row);
        }
        let exact: Option<Vec<Vec<Fraction>>> = table
            .iter()
            .map(|row| row.iter().map(Form::as_constant).collect())
            .collect();
        if let Some(exact) = exact {
            return Ok(Some(eliminated(
                exact,
                |value| Ok(value.is_zero()),
                |a, b| a / b,
                |a, b, c| a - &(b * c),
                number,
            )?));
        }
        let table = table
            .iter()
            .map(|row| row.iter().map(|form| known(&form.to_x())).collect())
            .collect();
        let zero = |x: &X| Ok(sign(x, self.stop)? == 0);
        let less = |a: &X, b: &X, c: &X| {
            known(&minus(a, &crate::tree::product(vec![b.clone(), c.clone()])))
        };
        Ok(Some(eliminated(
            table,
            zero,
            |a, b| known(&over(a, b)),
            less,
            |x| x,
        )?))
    }

    fn curves(&self, forms: &[Form], names: &[Name]) -> Result<Solved> {
        if names.len() > 3 {
            return Ok(Solved::Open);
        }
        for (place, form) in forms.iter().enumerate() {
            for (n, name) in names.iter().enumerate() {
                if let Some(solved) = self.replace(forms, names, (place, form), (n, name))? {
                    return Ok(solved);
                }
            }
        }
        if names.len() == 2
            && let Some(solved) = self.eliminate(forms, names)?
        {
            return Ok(solved);
        }
        Ok(Solved::Open)
    }

    /// One equation is a·v + b, so v = −b/a goes into the others.
    fn replace(
        &self,
        forms: &[Form],
        names: &[Name],
        from: (usize, &Form),
        (n, name): (usize, &Name),
    ) -> Result<Option<Solved>> {
        let (mut a, mut b) = (Form::default(), Form::default());
        for (term, factor) in &from.1.0 {
            let mut rest = term.clone();
            let exponent = rest.0.remove(&own(name));
            if rest.has(name) {
                return Ok(None);
            }
            match exponent {
                None => b = b.add(&Form::of(rest, factor.clone())),
                Some(one) if one.is_one() => a = a.add(&Form::of(rest, factor.clone())),
                Some(_) => return Ok(None),
            }
        }
        if a.is_zero() {
            return Ok(None);
        }
        let others: Vec<Name> = names
            .iter()
            .filter(|other| *other != name)
            .cloned()
            .collect();
        let steady = !others.iter().any(|other| a.has(other));
        if !steady && others.len() > 1 || steady && sign(&a.to_x(), self.stop)? == 0 {
            return Ok(None);
        }
        let value = over(&b.neg().to_x(), &a.to_x());
        let rest: Vec<X> = forms
            .iter()
            .enumerate()
            .filter(|(place, _)| *place != from.0)
            .map(|(_, form)| form.to_x())
            .collect();
        let placed: Vec<X> = rest.iter().map(|x| put(x, name, &value)).collect();
        let mut found = Vec::new();
        let solutions = if let [other] = &others[..] {
            let solver = Solver {
                name: other,
                stop: self.stop,
            };
            match solver.zeros(&placed[0])? {
                Zeros::Some(values) => values.into_iter().map(|value| vec![value]).collect(),
                Zeros::Every | Zeros::Endless { .. } => return Ok(Some(Solved::Endless)),
                Zeros::Open => return Ok(None),
            }
        } else {
            match solve(&placed, &others, self.stop)? {
                Solved::Some(solutions) => solutions,
                Solved::Endless => return Ok(Some(Solved::Endless)),
                Solved::Open => return Ok(None),
            }
        };
        for solution in solutions {
            let at = |x: &X| {
                others
                    .iter()
                    .zip(&solution)
                    .fold(x.clone(), |x, (other, value)| put(&x, other, value))
            };
            if !steady && sign(&at(&a.to_x()), self.stop)? == 0 {
                continue;
            }
            let own = known(&at(&value));
            let mut whole = solution.clone();
            whole.insert(n, own);
            found.push(whole);
        }
        if let (false, [other]) = (steady, &others[..]) {
            // Where a is zero, b must be zero too, and then the other equation alone gives v.
            let solver = Solver {
                name: other,
                stop: self.stop,
            };
            let Zeros::Some(edges) = solver.zeros(&a.to_x())? else {
                return Ok(None);
            };
            for edge in edges {
                if sign(&put(&b.to_x(), other, &edge), self.stop)? != 0 {
                    continue;
                }
                let inner = Solver {
                    name,
                    stop: self.stop,
                };
                match inner.zeros(&put(&rest[0], other, &edge))? {
                    Zeros::Some(values) => {
                        for value in values {
                            let mut whole = vec![edge.clone()];
                            whole.insert(n, value);
                            found.push(whole);
                        }
                    }
                    Zeros::Every | Zeros::Endless { .. } => return Ok(Some(Solved::Endless)),
                    Zeros::Open => return Ok(None),
                }
            }
        }
        Ok(Some(Solved::Some(found)))
    }

    /// Two polynomials: the determinant after Sylvester is zero wherever both have a common zero.
    fn eliminate(&self, forms: &[Form], names: &[Name]) -> Result<Option<Solved>> {
        let (x, y) = (&names[0], &names[1]);
        let mut tables = Vec::new();
        for form in forms {
            let mut table: Vec<(usize, usize, Fraction)> = Vec::new();
            for (term, factor) in &form.0 {
                let degree = |name: &Name| {
                    term.exponent(&own(name))
                        .to_i64()
                        .filter(|n| (0..=8).contains(n))
                        .map(|n| n as usize)
                };
                let mut rest = term.clone();
                rest.0.remove(&own(x));
                rest.0.remove(&own(y));
                let (Some(a), Some(b)) = (degree(x), degree(y)) else {
                    return Ok(None);
                };
                if rest != Term::one() {
                    return Ok(None);
                }
                table.push((a, b, factor.clone()));
            }
            tables.push(table);
        }
        let most = |table: &[(usize, usize, Fraction)], second: bool| {
            table
                .iter()
                .map(|row| if second { row.1 } else { row.0 })
                .max()
                .unwrap_or(0)
        };
        let (m, n) = (most(&tables[0], true), most(&tables[1], true));
        if m == 0 || n == 0 {
            return Ok(None);
        }
        let degree = most(&tables[0], false) * n + most(&tables[1], false) * m;
        let mut points = Vec::new();
        for at in 0..=degree as i64 {
            self.stop.check_now()?;
            let at = Fraction::whole(at - degree as i64 / 2);
            let factors = |table: &[(usize, usize, Fraction)], size: usize| {
                let mut factors = vec![Fraction::zero(); size + 1];
                for (a, b, factor) in table {
                    let part = factor * &at.power(*a as i64).unwrap_or_else(Fraction::zero);
                    factors[*b] = &factors[*b] + &part;
                }
                factors.reverse();
                factors
            };
            let (one, two) = (factors(&tables[0], m), factors(&tables[1], n));
            let size = m + n;
            let mut rows = vec![vec![Fraction::zero(); size]; size];
            for (shift, row) in rows.iter_mut().enumerate() {
                let (source, shift) = if shift < n {
                    (&one, shift)
                } else {
                    (&two, shift - n)
                };
                for (place, factor) in source.iter().enumerate() {
                    row[place + shift] = factor.clone();
                }
            }
            points.push((at, determinant(rows)));
        }
        let resultant = through(&points);
        if resultant.iter().all(Fraction::is_zero) {
            return Ok(Some(Solved::Open));
        }
        let mut form = Form::default();
        for (n, factor) in resultant.iter().enumerate() {
            form = form.add(&Form::of(
                Term::of(own(x), Fraction::whole(n as i64)),
                factor.clone(),
            ));
        }
        let solver = Solver {
            name: x,
            stop: self.stop,
        };
        let Zeros::Some(values) = solver.zeros(&form.to_x())? else {
            return Ok(None);
        };
        let mut found = Vec::new();
        for value in values {
            let inner = Solver {
                name: y,
                stop: self.stop,
            };
            let mut done = false;
            for form in forms {
                match inner.zeros(&put(&form.to_x(), x, &value))? {
                    Zeros::Some(others) => {
                        found.extend(others.into_iter().map(|other| vec![value.clone(), other]));
                        done = true;
                        break;
                    }
                    Zeros::Every => {}
                    _ => return Ok(None),
                }
            }
            if !done {
                return Ok(Some(Solved::Endless));
            }
        }
        Ok(Some(Solved::Some(found)))
    }
}

fn determinant(mut rows: Vec<Vec<Fraction>>) -> Fraction {
    let mut result = Fraction::one();
    for place in 0..rows.len() {
        let Some(pivot) = (place..rows.len()).find(|row| !rows[*row][place].is_zero()) else {
            return Fraction::zero();
        };
        if pivot != place {
            rows.swap(pivot, place);
            result = -&result;
        }
        result = &result * &rows[place][place];
        let own = rows[place].clone();
        for row in rows.iter_mut().skip(place + 1) {
            let factor = &row[place] / &own[place];
            for (value, known) in row.iter_mut().zip(&own).skip(place) {
                *value = &*value - &(&factor * known);
            }
        }
    }
    result
}

/// The polynomial through all points, beginning with the constant factor.
fn through(points: &[(Fraction, Fraction)]) -> Vec<Fraction> {
    let count = points.len();
    let mut steps: Vec<Fraction> = points.iter().map(|point| point.1.clone()).collect();
    for level in 1..count {
        for place in (level..count).rev() {
            steps[place] = &(&steps[place] - &steps[place - 1])
                / &(&points[place].0 - &points[place - level].0);
        }
    }
    let mut result = vec![Fraction::zero(); count];
    for place in (0..count).rev() {
        for n in (1..count).rev() {
            result[n] = &result[n - 1] - &(&result[n] * &points[place].0);
        }
        result[0] = &steps[place] - &(&result[0] * &points[place].0);
    }
    result
}

fn eliminated<T: Clone>(
    mut table: Vec<Vec<T>>,
    zero: impl Fn(&T) -> Result<bool>,
    over: impl Fn(&T, &T) -> T,
    less: impl Fn(&T, &T, &T) -> T,
    show: impl Fn(T) -> X,
) -> Result<Solved> {
    let count = table.first().map_or(0, |row| row.len() - 1);
    let mut place = 0;
    for column in 0..count {
        let mut pivot = None;
        for (row, values) in table.iter().enumerate().skip(place) {
            if !zero(&values[column])? {
                pivot = Some(row);
                break;
            }
        }
        let Some(pivot) = pivot else {
            continue;
        };
        table.swap(pivot, place);
        let lead = table[place][column].clone();
        for value in &mut table[place] {
            *value = over(value, &lead);
        }
        let own = table[place].clone();
        for (row, values) in table.iter_mut().enumerate() {
            if row != place && !zero(&values[column])? {
                let factor = values[column].clone();
                for (value, known) in values.iter_mut().zip(&own) {
                    *value = less(value, &factor, known);
                }
            }
        }
        place += 1;
    }
    for row in &table[place..] {
        if !zero(&row[count])? {
            return Ok(Solved::Some(Vec::new()));
        }
    }
    if place < count {
        return Ok(Solved::Endless);
    }
    Ok(Solved::Some(vec![
        table
            .into_iter()
            .take(count)
            .map(|row| show(row[count].clone()))
            .collect(),
    ]))
}

/// The letters of a system in the order of its answer: x and y first, then the others.
pub fn order(names: &mut [Name]) {
    names.sort_by_key(|name| match &**name {
        "x" => (0, String::new()),
        "y" => (1, String::new()),
        "z" => (2, String::new()),
        other => (3, other.to_string()),
    });
}
