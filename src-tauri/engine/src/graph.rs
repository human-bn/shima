use crate::float::Result;
use crate::number::Fraction;
use crate::quick::{Quick, Range};
use crate::read::{Name, Relation};
use crate::sheet::{Shown, show};
use crate::solve::Solver;
use crate::stop::{Stop, guarded, over_soon};
use crate::system::{self, Solved};
use crate::tree::{X, letter, minus, neg, number, over, product, put, slope, whole};
use std::collections::HashMap;

/// The part of the plane that is seen, and the size of its picture in points of the display.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    pub left: f64,
    pub right: f64,
    pub bottom: f64,
    pub top: f64,
    pub width: f64,
    pub height: f64,
    /// How many points of the display lie between two calculated places of a curve.
    pub step: f64,
}

/// A line of points in the picture. A dashed line does not belong to the answer.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub dashed: bool,
    pub points: Vec<[f32; 2]>,
}

/// Everything that a row draws in one view.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plot {
    pub lines: Vec<Line>,
    /// Single points, as in x² + y² = 0.
    pub dots: Vec<[f32; 2]>,
    /// Shaded areas, each with straight sides.
    pub areas: Vec<Vec<[f32; 2]>>,
    /// Whether everything was drawn in time.
    pub whole: bool,
}

/// A place that the user can read and copy. An upright line at a root has only one of both numbers.
#[derive(Clone, Debug, PartialEq)]
pub struct Spot {
    pub x: f64,
    pub y: f64,
    pub text: String,
    pub copy: String,
}

/// A line of the plane: a function of one letter, zeros of one letter, or an equation with both.
#[derive(Clone, Debug)]
pub(crate) enum Curve {
    /// y = f(x), or x = f(y) if it is `turned`.
    Function {
        formula: X,
        turned: bool,
    },
    /// The zeros of a formula with only x are upright lines. With only y, they are `turned`. A plain
    /// line such as x = 3 has no points of its own.
    Zeros {
        formula: X,
        turned: bool,
        plain: bool,
    },
    Equation(X),
}

#[derive(Clone, Debug)]
pub(crate) enum Shape {
    Curve(Curve),
    /// All places at which each formula has the wanted sign.
    Area(Vec<(X, Relation)>),
}

/// A row as it can be drawn, before a view is known.
#[derive(Clone, Debug, Default)]
pub struct Drawing {
    pub(crate) shapes: Vec<Shape>,
}

fn axis(name: &str) -> Name {
    name.into()
}

impl Curve {
    /// The simplest kind of line for a formula that must be zero.
    pub(crate) fn of(formula: &X, stop: &Stop) -> Option<Self> {
        let formula = formula.clone();
        match (formula.has("x"), formula.has("y")) {
            (true, true) => {}
            (true, false) => {
                return Some(Self::Zeros {
                    formula,
                    turned: false,
                    plain: false,
                });
            }
            (false, true) => {
                return Some(Self::Zeros {
                    formula,
                    turned: true,
                    plain: false,
                });
            }
            (false, false) => return None,
        }
        for (name, turned) in [("y", false), ("x", true)] {
            if let Some(formula) = solved_for(&formula, name, stop) {
                return Some(Self::Function { formula, turned });
            }
        }
        Some(Self::Equation(formula))
    }

    /// The formula that is zero on the line.
    fn zero(&self) -> X {
        match self {
            Self::Function { formula, turned } => {
                minus(&letter(&axis(if *turned { "x" } else { "y" })), formula)
            }
            Self::Zeros { formula, .. } | Self::Equation(formula) => formula.clone(),
        }
    }
}

/// Solves a formula for a letter that stands in it only with a fixed factor.
fn solved_for(formula: &X, name: &str, stop: &Stop) -> Option<X> {
    let rate = slope(formula, name).ok()?;
    if rate.has("x") || rate.has("y") || crate::value::sign(&rate, stop).ok()? == 0 {
        return None;
    }
    Some(over(&neg(&put(formula, name, &whole(0))), &rate))
}

impl View {
    fn x(&self, column: f64) -> f64 {
        self.left + column / self.width * (self.right - self.left)
    }

    fn y(&self, line: f64) -> f64 {
        self.top - line / self.height * (self.top - self.bottom)
    }

    fn column(&self, x: f64) -> f64 {
        (x - self.left) / (self.right - self.left) * self.width
    }

    fn line(&self, y: f64) -> f64 {
        (self.top - y) / (self.top - self.bottom) * self.height
    }

    /// Whether numbers this close to each other can still be told apart.
    fn is_fine(&self) -> bool {
        let fits = |low: f64, high: f64, size: f64| {
            low.is_finite()
                && high.is_finite()
                && (high - low) / size > (low.abs() + high.abs()) * 1e-13
        };
        self.width >= 1.0
            && self.height >= 1.0
            && self.step > 0.0
            && fits(self.left, self.right, self.width)
            && fits(self.bottom, self.top, self.height)
    }
}

/// The way along a function: the letter grows in one direction and the value in the other.
struct Track<'a> {
    quick: &'a Quick,
    view: &'a View,
    turned: bool,
    values: Vec<f64>,
    left: usize,
    line: Vec<[f32; 2]>,
    lines: Vec<Vec<[f32; 2]>>,
}

#[derive(Clone, Copy)]
struct Place {
    /// The point of the display along the way.
    at: f64,
    letter: f64,
    value: f64,
}

/// Lines go on for a few points beyond the picture, so that their ends are never seen.
const MARGIN: f64 = 8.0;
/// A line may leave its exact way by this part of a point.
const BEND: f64 = 0.2;
const BENDS: usize = 12;
const JUMPS: usize = 48;
/// The most calculations between two places of the first round.
const BUDGET: usize = 400;

impl Track<'_> {
    fn letter(&self, at: f64) -> f64 {
        if self.turned {
            self.view.y(at)
        } else {
            self.view.x(at)
        }
    }

    fn point(&self, value: f64) -> f64 {
        if self.turned {
            self.view.column(value)
        } else {
            self.view.line(value)
        }
    }

    fn place(&mut self, at: f64) -> Place {
        let letter = self.letter(at);
        let value = self.quick.at(letter, 0.0, &mut self.values);
        Place { at, letter, value }
    }

    fn lift(&mut self) {
        let line = std::mem::take(&mut self.line);
        if line.len() > 1 {
            self.lines.push(line);
        }
    }

    fn draw(&mut self, at: f64, point: f64) {
        let size = if self.turned {
            self.view.width
        } else {
            self.view.height
        };
        // Far outside of the picture, only the direction of a line counts.
        let point = point.clamp(-20.0 * size, 21.0 * size);
        self.line.push(if self.turned {
            [point as f32, at as f32]
        } else {
            [at as f32, point as f32]
        });
    }

    fn go(&mut self, from: Place, to: Place) {
        if self.line.is_empty() && from.value.is_finite() {
            self.draw(from.at, self.point(from.value));
        }
        self.draw(to.at, self.point(to.value));
    }

    fn link(&mut self, a: Place, b: Place, depth: usize) {
        if self.left == 0 {
            return;
        }
        self.left -= 1;
        let ends = Range::new(a.letter.min(b.letter), a.letter.max(b.letter));
        let Some(jet) = self.quick.on(ends) else {
            return self.lift();
        };
        let size = if self.turned {
            self.view.width
        } else {
            self.view.height
        };
        let (one, two) = (self.point(jet.value.low), self.point(jet.value.high));
        let (low, high) = (one.min(two), one.max(two));
        if high < -MARGIN || low > size + MARGIN {
            return self.lift();
        }
        let known = a.value.is_finite() && b.value.is_finite();
        let middle = self.place((a.at + b.at) / 2.0);
        if jet.sure && known && middle.value.is_finite() {
            let (start, end) = (self.point(a.value), self.point(b.value));
            let bend = (self.point(middle.value) - (start + end) / 2.0).abs();
            let hidden = (high - low) - (end - start).abs();
            if depth < BENDS && (bend > BEND || (hidden > 1.0 && depth < 5)) {
                self.link(a, middle, depth + 1);
                self.link(middle, b, depth + 1);
            } else {
                self.go(a, b);
            }
            return;
        }
        let nothing = !a.value.is_finite() && !b.value.is_finite() && !middle.value.is_finite();
        if nothing && depth > 3 {
            return self.lift();
        }
        let same = middle.letter == a.letter || middle.letter == b.letter;
        if depth < JUMPS && !same {
            self.link(a, middle, depth + 1);
            self.link(middle, b, depth + 1);
            return;
        }
        // Here is a jump, an end, or a single place without a value.
        if known && (self.point(a.value) - self.point(b.value)).abs() < 0.5 {
            self.go(a, b);
        } else {
            self.lift();
        }
    }

    fn run(&mut self) {
        let length = if self.turned {
            self.view.height
        } else {
            self.view.width
        };
        let count = (length / self.view.step).ceil() as i64;
        let mut from = self.place(-self.view.step);
        for n in 0..=count + 1 {
            if over_soon() {
                break;
            }
            let to = self.place(n as f64 * self.view.step);
            self.left = BUDGET;
            let (length, lines) = (self.line.len(), self.lines.len());
            self.link(from, to, 0);
            if self.left == 0 {
                self.fill(from, to, length, lines);
            }
            from = to;
        }
        self.lift();
    }

    /// Between two places, the function moves up and down more often than anybody can see. Then the
    /// whole height that it reaches is drawn.
    fn fill(&mut self, from: Place, to: Place, length: usize, lines: usize) {
        if self.lines.len() == lines {
            self.line.truncate(length);
        } else {
            self.lines.truncate(lines);
            self.line.clear();
        }
        let ends = Range::new(from.letter.min(to.letter), from.letter.max(to.letter));
        let Some(jet) = self.quick.on(ends) else {
            return self.lift();
        };
        let size = if self.turned {
            self.view.width
        } else {
            self.view.height
        };
        let inside = |point: f64| point.clamp(-MARGIN, size + MARGIN);
        let low = inside(self.point(jet.value.low));
        let high = inside(self.point(jet.value.high));
        self.draw(from.at, low);
        self.draw(from.at, high);
        self.draw(to.at, low);
        self.draw(to.at, high);
        if to.value.is_finite() {
            self.draw(to.at, self.point(to.value));
        }
    }
}

/// The side of a small square on which an equation is searched, in steps.
const CELL: f64 = 2.0;
/// How often a square is divided to find out whether a line touches it without crossing.
const TOUCHES: usize = 14;

/// Searches the plane in squares. Squares without a zero are ruled out at once.
struct Field<'a> {
    quick: &'a Quick,
    view: &'a View,
    cell: f64,
    values: Vec<f64>,
    corners: HashMap<(i32, i32), f64>,
    /// The pieces of the line, each between two sides of a square.
    pieces: Vec<[u64; 2]>,
    crossings: HashMap<u64, [f32; 2]>,
    lines: Vec<Vec<[f32; 2]>>,
    dots: Vec<[f32; 2]>,
}

type Square = (f64, f64, f64);

impl Field<'_> {
    fn over(&self, (column, line, size): Square) -> Option<(Range, bool)> {
        let x = Range::new(self.view.x(column), self.view.x(column + size));
        let y = Range::new(self.view.y(line + size), self.view.y(line));
        let jet = self.quick.over(x, y)?;
        Some((jet.value, jet.sure))
    }

    fn at(&mut self, column: f64, line: f64) -> f64 {
        let (x, y) = (self.view.x(column), self.view.y(line));
        self.quick.at(x, y, &mut self.values)
    }

    fn corner(&mut self, i: i32, j: i32) -> f64 {
        if let Some(value) = self.corners.get(&(i, j)) {
            return *value;
        }
        let value = self.at(f64::from(i) * self.cell, f64::from(j) * self.cell);
        self.corners.insert((i, j), value);
        value
    }

    fn search(&mut self, i: i32, j: i32, size: i32) {
        if over_soon() {
            return;
        }
        let edge = f64::from(size) * self.cell;
        let (column, line) = (f64::from(i) * self.cell, f64::from(j) * self.cell);
        if column > self.view.width || line > self.view.height {
            return;
        }
        let Some((value, sure)) = self.over((column, line, edge)) else {
            return;
        };
        if !value.has_zero() {
            return;
        }
        if size > 1 {
            let half = size / 2;
            for (di, dj) in [(0, 0), (half, 0), (0, half), (half, half)] {
                self.search(i + di, j + dj, half);
            }
            return;
        }
        let corners = [
            self.corner(i, j),
            self.corner(i + 1, j),
            self.corner(i + 1, j + 1),
            self.corner(i, j + 1),
        ];
        if !sure || corners.iter().any(|value| value.is_nan()) {
            return self.closer((column, line, edge), 0);
        }
        let above = corners.map(|value| value >= 0.0);
        if above.iter().all(|one| *one) || !above.iter().any(|one| *one) {
            return self.touch((column, line, edge));
        }
        let side = |i: i32, j: i32, down: bool| {
            (((i as u32 as u64) << 33) | ((j as u32 as u64) << 1) | u64::from(down)) + 1
        };
        // The four sides: above, right, below, left.
        let sides = [
            (side(i, j, false), 0, 1),
            (side(i + 1, j, true), 1, 2),
            (side(i, j + 1, false), 3, 2),
            (side(i, j, true), 0, 3),
        ];
        let places = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
        let mut found = Vec::new();
        for (key, a, b) in sides {
            if above[a] == above[b] {
                continue;
            }
            let share = corners[a] / (corners[a] - corners[b]);
            let along = |from: f64, to: f64| from + (to - from) * share;
            let place = [
                (column + edge * along(places[a].0, places[b].0)) as f32,
                (line + edge * along(places[a].1, places[b].1)) as f32,
            ];
            self.crossings.insert(key, place);
            found.push(key);
        }
        if let [a, b, c, d] = found[..] {
            let center = self.at(column + edge / 2.0, line + edge / 2.0) >= 0.0;
            // Two lines cross the same square. The middle tells which corners belong together.
            let pairs = if center == above[0] {
                [[a, b], [c, d]]
            } else {
                [[a, d], [b, c]]
            };
            self.pieces.extend(pairs);
        } else if let [a, b] = found[..] {
            self.pieces.push([a, b]);
        }
    }

    /// Looks closer at a square in which the formula may jump or have no value.
    fn closer(&mut self, (column, line, size): Square, depth: usize) {
        const PARTS: usize = 4;
        const DEEPEST: usize = 1;
        let part = size / PARTS as f64;
        for n in 0..PARTS * PARTS {
            let square = (
                column + (n % PARTS) as f64 * part,
                line + (n / PARTS) as f64 * part,
                part,
            );
            let Some((value, sure)) = self.over(square) else {
                continue;
            };
            if !value.has_zero() {
                continue;
            }
            let places = [
                (square.0, square.1),
                (square.0 + part, square.1),
                (square.0 + part, square.1 + part),
                (square.0, square.1 + part),
            ];
            let corners = places.map(|(column, line)| self.at(column, line));
            if !sure || corners.iter().any(|value| value.is_nan()) {
                if depth < DEEPEST {
                    self.closer(square, depth + 1);
                }
                continue;
            }
            let mut ends = Vec::new();
            for a in 0..4 {
                let b = (a + 1) % 4;
                if (corners[a] >= 0.0) != (corners[b] >= 0.0) {
                    let share = corners[a] / (corners[a] - corners[b]);
                    ends.push([
                        (places[a].0 + (places[b].0 - places[a].0) * share) as f32,
                        (places[a].1 + (places[b].1 - places[a].1) * share) as f32,
                    ]);
                }
            }
            for pair in ends.as_chunks::<2>().0 {
                self.lines.push(pair.to_vec());
            }
        }
    }

    /// A line can touch a square without a change of the sign, as in (x − y)² = 0.
    fn touch(&mut self, square: Square) {
        let mut open = vec![(square, 0)];
        let mut left = BUDGET;
        while let Some(((column, line, size), depth)) = open.pop() {
            if left == 0 {
                return;
            }
            left -= 1;
            let near = self
                .over((column, line, size))
                .is_some_and(|(value, _)| value.has_zero());
            if !near {
                continue;
            }
            if depth == TOUCHES {
                self.dots
                    .push([(column + size / 2.0) as f32, (line + size / 2.0) as f32]);
                return;
            }
            let half = size / 2.0;
            for (right, down) in [(0.0, 0.0), (half, 0.0), (0.0, half), (half, half)] {
                open.push(((column + right, line + down, half), depth + 1));
            }
        }
    }

    /// Joins the pieces, so that a line is drawn in one go. Open lines begin at one of their ends.
    fn join(&mut self) {
        let mut ends: HashMap<u64, Vec<usize>> = HashMap::new();
        for (n, piece) in self.pieces.iter().enumerate() {
            for key in piece {
                ends.entry(*key).or_default().push(n);
            }
        }
        let mut used = vec![false; self.pieces.len()];
        let open = |n: &usize| self.pieces[*n].iter().any(|key| ends[key].len() == 1);
        let (mut order, rest): (Vec<usize>, Vec<usize>) = (0..self.pieces.len()).partition(open);
        order.extend(rest);
        for start in order {
            if used[start] {
                continue;
            }
            let [a, b] = self.pieces[start];
            let (mut n, mut key) = (start, if ends[&b].len() == 1 { b } else { a });
            let mut line = vec![self.crossings[&key]];
            loop {
                used[n] = true;
                let [a, b] = self.pieces[n];
                key = if a == key { b } else { a };
                line.push(self.crossings[&key]);
                match ends[&key].iter().find(|next| !used[**next]) {
                    Some(next) => n = *next,
                    None => break,
                }
            }
            self.lines.push(line);
        }
    }
}

/// The places at which a formula with one letter is zero, in points of the display.
struct Zeros<'a> {
    quick: &'a Quick,
    view: &'a View,
    turned: bool,
    values: Vec<f64>,
    found: Vec<f64>,
    left: usize,
}

impl Zeros<'_> {
    fn letter(&self, at: f64) -> f64 {
        if self.turned {
            self.view.y(at)
        } else {
            self.view.x(at)
        }
    }

    fn run(&mut self) {
        let length = if self.turned {
            self.view.height
        } else {
            self.view.width
        };
        let count = length.ceil() as i64;
        for n in -1..=count {
            if over_soon() {
                return;
            }
            self.left = BUDGET;
            self.search(n as f64, n as f64 + 1.0, 0);
        }
    }

    fn search(&mut self, from: f64, to: f64, depth: usize) {
        const DEEPEST: usize = 26;
        if self.left == 0 || self.found.last().is_some_and(|last| from - last < 0.05) {
            return;
        }
        self.left -= 1;
        let (one, two) = (self.letter(from), self.letter(to));
        let Some(jet) = self.quick.on(Range::new(one.min(two), one.max(two))) else {
            return;
        };
        if !jet.value.has_zero() {
            return;
        }
        let middle = (from + to) / 2.0;
        if jet.sure && depth > 4 {
            let mut at = |place: f64| {
                let letter = self.letter(place);
                self.quick.at(letter, 0.0, &mut self.values)
            };
            if at(from) * at(to) < 0.0 {
                self.found.push(middle);
                return;
            }
        }
        if depth == DEEPEST {
            // A jump also changes the sign, but its values never come close to zero.
            if jet.sure {
                self.found.push(middle);
            }
            return;
        }
        self.search(from, middle, depth + 1);
        self.search(middle, to, depth + 1);
    }
}

fn holds(relation: Relation, value: f64) -> bool {
    match relation {
        Relation::Less => value < 0.0,
        Relation::Greater => value > 0.0,
        Relation::AtMost => value <= 0.0,
        Relation::AtLeast => value >= 0.0,
        Relation::Different => value != 0.0,
        Relation::Equal => value == 0.0,
    }
}

/// The areas in which all conditions hold.
struct Shade<'a> {
    conditions: &'a [(Quick, Relation)],
    view: &'a View,
    cell: f64,
    values: Vec<f64>,
    areas: Vec<Vec<[f32; 2]>>,
}

impl Shade<'_> {
    fn search(&mut self, column: f64, line: f64, size: i32) {
        if over_soon() || column > self.view.width || line > self.view.height {
            return;
        }
        let edge = f64::from(size) * self.cell;
        let x = Range::new(self.view.x(column), self.view.x(column + edge));
        let y = Range::new(self.view.y(line + edge), self.view.y(line));
        let mut open = Vec::new();
        for (n, (quick, relation)) in self.conditions.iter().enumerate() {
            let Some(jet) = quick.over(x, y) else {
                return;
            };
            let (low, high) = (jet.value.low, jet.value.high);
            if !holds(*relation, low) && !holds(*relation, high) && !(low < 0.0 && high > 0.0) {
                return;
            }
            let all = jet.sure && holds(*relation, low) && holds(*relation, high);
            if !all || (*relation == Relation::Different && low < 0.0 && high > 0.0) {
                open.push((n, jet.sure));
            }
        }
        let whole = |column: f64, line: f64, edge: f64| {
            let (left, top) = (column as f32, line as f32);
            let (right, below) = ((column + edge) as f32, (line + edge) as f32);
            vec![[left, top], [right, top], [right, below], [left, below]]
        };
        if open.is_empty() {
            self.areas.push(whole(column, line, edge));
            return;
        }
        if size > 1 {
            let half = size / 2;
            let step = f64::from(half) * self.cell;
            for (right, down) in [(0.0, 0.0), (step, 0.0), (0.0, step), (step, step)] {
                self.search(column + right, line + down, half);
            }
            return;
        }
        if let [(n, true)] = open[..] {
            return self.part(n, column, line, edge);
        }
        // Several borders, or a jump: small squares are fine enough here.
        const PARTS: usize = 4;
        let part = edge / PARTS as f64;
        for n in 0..PARTS * PARTS {
            let (right, down) = ((n % PARTS) as f64 * part, (n / PARTS) as f64 * part);
            let (x, y) = (
                self.view.x(column + right + part / 2.0),
                self.view.y(line + down + part / 2.0),
            );
            let inside = self.conditions.iter().all(|(quick, relation)| {
                let value = quick.at(x, y, &mut self.values);
                !value.is_nan() && holds(*relation, value)
            });
            if inside {
                self.areas.push(whole(column + right, line + down, part));
            }
        }
    }

    /// The part of a small square on the right side of one border.
    fn part(&mut self, n: usize, column: f64, line: f64, edge: f64) {
        let (quick, relation) = &self.conditions[n];
        let places = [
            (column, line),
            (column + edge, line),
            (column + edge, line + edge),
            (column, line + edge),
        ];
        let corners = places.map(|(column, line)| {
            let (x, y) = (self.view.x(column), self.view.y(line));
            quick.at(x, y, &mut self.values)
        });
        let inside = |value: f64| match relation {
            Relation::Less | Relation::AtMost => value <= 0.0,
            Relation::Greater | Relation::AtLeast => value >= 0.0,
            Relation::Different => true,
            Relation::Equal => false,
        };
        let mut area = Vec::new();
        for a in 0..4 {
            let b = (a + 1) % 4;
            if inside(corners[a]) {
                area.push([places[a].0 as f32, places[a].1 as f32]);
            }
            if inside(corners[a]) != inside(corners[b]) {
                let share = corners[a] / (corners[a] - corners[b]);
                area.push([
                    (places[a].0 + (places[b].0 - places[a].0) * share) as f32,
                    (places[a].1 + (places[b].1 - places[a].1) * share) as f32,
                ]);
            }
        }
        if area.len() > 2 {
            self.areas.push(area);
        }
    }
}

/// The largest square of the search. Its side is a power of two.
fn blocks(view: &View, cell: f64) -> i32 {
    let count = (view.width.max(view.height) / cell).ceil().max(1.0);
    (count as u32).next_power_of_two().min(1 << 14) as i32
}

impl Curve {
    fn plot(&self, view: &View, stop: &Stop, plot: &mut Plot) -> Option<Vec<Vec<[f32; 2]>>> {
        let (x, y) = (axis("x"), axis("y"));
        match self {
            Self::Function { formula, turned } => {
                let quick = Quick::new(formula, if *turned { &y } else { &x }, stop)?;
                let mut track = Track {
                    quick: &quick,
                    view,
                    turned: *turned,
                    values: Vec::new(),
                    left: 0,
                    line: Vec::new(),
                    lines: Vec::new(),
                };
                track.run();
                Some(track.lines)
            }
            Self::Zeros {
                formula, turned, ..
            } => {
                let quick = Quick::new(formula, if *turned { &y } else { &x }, stop)?;
                let mut zeros = Zeros {
                    quick: &quick,
                    view,
                    turned: *turned,
                    values: Vec::new(),
                    found: Vec::new(),
                    left: 0,
                };
                zeros.run();
                let line = |at: f64| {
                    let end = |other: f64| {
                        if *turned {
                            [other as f32, at as f32]
                        } else {
                            [at as f32, other as f32]
                        }
                    };
                    let length = if *turned { view.width } else { view.height };
                    vec![end(-MARGIN), end(length + MARGIN)]
                };
                Some(zeros.found.iter().copied().map(line).collect())
            }
            Self::Equation(formula) => {
                let quick = Quick::of_two(formula, &x, Some(&y), stop)?;
                let mut field = Field {
                    quick: &quick,
                    view,
                    cell: CELL * view.step,
                    values: Vec::new(),
                    corners: HashMap::new(),
                    pieces: Vec::new(),
                    crossings: HashMap::new(),
                    lines: Vec::new(),
                    dots: Vec::new(),
                };
                field.search(0, 0, blocks(view, field.cell));
                field.join();
                plot.dots.append(&mut field.dots);
                Some(field.lines)
            }
        }
    }
}

impl Drawing {
    pub fn is_empty(&self) -> bool {
        self.shapes.is_empty()
    }

    /// Calculates everything that is seen. What was not ready in time is missing.
    pub fn plot(&self, view: &View, stop: &Stop) -> Plot {
        let mut plot = Plot {
            whole: true,
            ..Plot::default()
        };
        if !view.is_fine() {
            return plot;
        }
        for shape in &self.shapes {
            let done = guarded(stop, || {
                match shape {
                    Shape::Curve(curve) => {
                        let lines = curve.plot(view, stop, &mut plot).unwrap_or_default();
                        let line = |points| Line {
                            dashed: false,
                            points,
                        };
                        plot.lines.extend(lines.into_iter().map(line));
                    }
                    Shape::Area(conditions) => Self::shade(conditions, view, stop, &mut plot),
                }
                Ok(())
            });
            plot.whole &= done.is_ok();
        }
        plot
    }

    fn shade(conditions: &[(X, Relation)], view: &View, stop: &Stop, plot: &mut Plot) {
        let (x, y) = (axis("x"), axis("y"));
        let quicks: Option<Vec<(Quick, Relation)>> = conditions
            .iter()
            .map(|(formula, relation)| {
                Some((Quick::of_two(formula, &x, Some(&y), stop)?, *relation))
            })
            .collect();
        let Some(quicks) = quicks else { return };
        if quicks
            .iter()
            .all(|(_, relation)| *relation != Relation::Different)
        {
            let mut shade = Shade {
                conditions: &quicks,
                view,
                cell: CELL * view.step,
                values: Vec::new(),
                areas: Vec::new(),
            };
            shade.search(0.0, 0.0, blocks(view, shade.cell));
            plot.areas.append(&mut shade.areas);
        }
        for (n, (formula, relation)) in conditions.iter().enumerate() {
            let Some(curve) = Curve::of(formula, stop) else {
                continue;
            };
            let lines = curve.plot(view, stop, plot).unwrap_or_default();
            let dashed = !matches!(relation, Relation::AtMost | Relation::AtLeast);
            for points in lines {
                Self::border(&quicks, n, points, view, dashed, plot);
            }
        }
    }

    /// The border of one condition is drawn only where all the others hold.
    fn border(
        conditions: &[(Quick, Relation)],
        own: usize,
        points: Vec<[f32; 2]>,
        view: &View,
        dashed: bool,
        plot: &mut Plot,
    ) {
        if conditions.len() == 1 {
            plot.lines.push(Line { dashed, points });
            return;
        }
        let mut values = Vec::new();
        let mut seen = |at: [f32; 2]| {
            let (x, y) = (view.x(at[0].into()), view.y(at[1].into()));
            conditions.iter().enumerate().all(|(n, (quick, relation))| {
                n == own || holds(*relation, quick.at(x, y, &mut values))
            })
        };
        // A straight line has only two points, so it gets more of them here.
        let mut fine: Vec<[f32; 2]> = Vec::new();
        for pair in points.windows(2) {
            let way = [pair[1][0] - pair[0][0], pair[1][1] - pair[0][1]];
            let parts = (way[0].abs().max(way[1].abs()) / view.step as f32).ceil();
            for part in 0..(parts as usize).max(1) {
                let share = part as f32 / parts.max(1.0);
                fine.push([pair[0][0] + way[0] * share, pair[0][1] + way[1] * share]);
            }
        }
        fine.extend(points.last());
        let mut line = Vec::new();
        for point in fine {
            if seen(point) {
                line.push(point);
            } else if line.len() > 1 {
                plot.lines.push(Line {
                    dashed,
                    points: std::mem::take(&mut line),
                });
            } else {
                line.clear();
            }
        }
        if line.len() > 1 {
            plot.lines.push(Line {
                dashed,
                points: line,
            });
        }
    }
}

/// A pair of numbers as the graph shows it, and as it is copied.
fn spot(x: Option<&X>, y: Option<&X>, stop: &Stop) -> Option<Spot> {
    let value = |x: Option<&X>| -> Option<Option<(Shown, f64)>> {
        let Some(x) = x else { return Some(None) };
        let shown = show(x, false, stop).ok()?;
        let near = crate::value::near(x, 60, stop).ok()?;
        Some(Some((shown, Range::of(&near.low, &near.high).middle())))
    };
    let (x, y) = (value(x)?, value(y)?);
    let place = |part: &Option<(Shown, f64)>| part.as_ref().map_or(0.0, |(_, value)| *value);
    let (at_x, at_y) = (place(&x), place(&y));
    let (text, copy) = match (x, y) {
        (Some((x, _)), Some((y, _))) => (
            format!("({}, {})", x.text, y.text),
            format!("({}, {})", x.copy, y.copy),
        ),
        (Some((one, _)), None) | (None, Some((one, _))) => (one.text, one.copy),
        (None, None) => return None,
    };
    Some(Spot {
        x: at_x,
        y: at_y,
        text,
        copy,
    })
}

impl Drawing {
    fn curves(&self) -> impl Iterator<Item = &Curve> {
        self.shapes.iter().filter_map(|shape| match shape {
            Shape::Curve(curve) => Some(curve),
            Shape::Area(_) => None,
        })
    }

    /// The zeros, the turning points and the crossings with other curves that are seen. The solver
    /// finds them, so they are the same numbers as in the rows.
    pub fn points(&self, others: &[&Self], view: &View, stop: &Stop) -> Vec<Spot> {
        let mut found: Vec<Spot> = Vec::new();
        let mut add = |spots: Vec<Spot>| {
            for spot in spots {
                let (column, line) = (view.column(spot.x), view.line(spot.y));
                let seen =
                    (0.0..=view.width).contains(&column) && (0.0..=view.height).contains(&line);
                let same = |other: &Spot| {
                    (view.column(other.x) - column).abs() < 0.5
                        && (view.line(other.y) - line).abs() < 0.5
                };
                if seen && !found.iter().any(same) {
                    found.push(spot);
                }
            }
        };
        for curve in self.curves() {
            add(curve.own_points(view, stop));
            for other in others.iter().flat_map(|other| other.curves()) {
                add(curve.crossings(other, view, stop));
            }
        }
        found
    }

    /// The value of the row at a place of its letter, as the engine calculates it. An equation is read
    /// at the place itself.
    pub fn value(&self, view: &View, column: f64, line: f64, stop: &Stop) -> Option<Spot> {
        let mut best: Option<(f64, Spot)> = None;
        for curve in self.curves() {
            let Curve::Function { formula, turned } = curve else {
                // Between the calculated places, the picture itself is as exact as the eye can read it.
                let x = rounded(view.x(column), (view.right - view.left) / view.width)?;
                let y = rounded(view.y(line), (view.top - view.bottom) / view.height)?;
                let read = spot(Some(&x), Some(&y), stop)?;
                best.get_or_insert((1.0, read));
                continue;
            };
            let name = if *turned { "y" } else { "x" };
            let letter = if *turned {
                rounded(view.y(line), (view.top - view.bottom) / view.height)
            } else {
                rounded(view.x(column), (view.right - view.left) / view.width)
            }?;
            let value = put(formula, name, &letter);
            let spot = if *turned {
                spot(Some(&value), Some(&letter), stop)
            } else {
                spot(Some(&letter), Some(&value), stop)
            };
            let Some(spot) = spot else { continue };
            let away = (view.column(spot.x) - column)
                .abs()
                .max((view.line(spot.y) - line).abs());
            if best.as_ref().is_none_or(|(least, _)| away < *least) {
                best = Some((away, spot));
            }
        }
        best.map(|(_, spot)| spot)
    }
}

/// A number with only as many digits as a point of the display can tell apart.
fn rounded(value: f64, point: f64) -> Option<X> {
    let digits = (-point.log10()).ceil().clamp(-15.0, 15.0) as i32;
    let whole = (value * 10f64.powi(digits)).round();
    if whole.abs() > 9e15 {
        return None;
    }
    let unit = Fraction::whole(10).power(-i64::from(digits))?;
    let steps = Fraction::whole(whole as i64);
    Some(product(vec![number(steps), number(unit)]))
}

/// The most points that one search looks for.
const MOST_POINTS: usize = 100;

impl Curve {
    fn search(
        name: &str,
        view: &View,
        stop: &Stop,
        find: impl Fn(&Solver, f64, f64) -> Result<Option<Vec<X>>>,
    ) -> Vec<X> {
        let (low, high) = if name == "x" {
            (view.left, view.right)
        } else {
            (view.bottom, view.top)
        };
        let solver = Solver {
            name: &axis(name),
            stop,
        };
        let found = guarded(stop, || find(&solver, low, high));
        let mut places = found.ok().flatten().unwrap_or_default();
        places.truncate(MOST_POINTS);
        places
    }

    fn roots(formula: &X, name: &str, view: &View, stop: &Stop) -> Vec<X> {
        Self::search(name, view, stop, |solver, low, high| {
            solver.zeros_between(formula, low, high)
        })
    }

    /// The places where a formula can turn without a slope of zero, such as |x| at 0.
    fn bends(formula: &X, name: &str, view: &View, stop: &Stop) -> Vec<X> {
        Self::search(name, view, stop, |solver, low, high| {
            solver.bends_between(formula, low, high)
        })
    }

    fn own_points(&self, view: &View, stop: &Stop) -> Vec<Spot> {
        let mut found = Vec::new();
        match self {
            Self::Function { formula, turned } => {
                let name = if *turned { "y" } else { "x" };
                let mut letters = Self::roots(formula, name, view, stop);
                if let Ok(rate) = guarded(stop, || slope(formula, name))
                    && rate.has(name)
                {
                    let turns = |root: &X| turns_at(&rate, name, root, stop);
                    letters.extend(
                        Self::roots(&rate, name, view, stop)
                            .into_iter()
                            .filter(turns),
                    );
                    letters.extend(
                        Self::bends(formula, name, view, stop)
                            .into_iter()
                            .filter(|bend| changes_way(&rate, name, bend, stop)),
                    );
                }
                for letter in &letters {
                    let value = put(formula, name, letter);
                    found.extend(if *turned {
                        spot(Some(&value), Some(letter), stop)
                    } else {
                        spot(Some(letter), Some(&value), stop)
                    });
                }
            }
            Self::Zeros { plain: true, .. } => {}
            Self::Zeros {
                formula, turned, ..
            } => {
                let name = if *turned { "y" } else { "x" };
                for root in Self::roots(formula, name, view, stop) {
                    found.extend(if *turned {
                        spot(None, Some(&root), stop)
                    } else {
                        spot(Some(&root), None, stop)
                    });
                }
            }
            Self::Equation(formula) => {
                let at_zero = put(formula, "y", &whole(0));
                for root in Self::roots(&at_zero, "x", view, stop) {
                    found.extend(spot(Some(&root), Some(&whole(0)), stop));
                }
            }
        }
        found
    }

    fn crossings(&self, other: &Self, view: &View, stop: &Stop) -> Vec<Spot> {
        // A function with x can be put into any other formula.
        for (one, two) in [(self, other), (other, self)] {
            match one {
                Self::Function { formula, turned } => {
                    let (name, value) = if *turned { ("y", "x") } else { ("x", "y") };
                    let joined = put(&two.zero(), value, formula);
                    if !joined.has(name) {
                        continue;
                    }
                    let spots = Self::roots(&joined, name, view, stop);
                    return spots
                        .iter()
                        .filter_map(|root| {
                            let value = put(formula, name, root);
                            if *turned {
                                spot(Some(&value), Some(root), stop)
                            } else {
                                spot(Some(root), Some(&value), stop)
                            }
                        })
                        .collect();
                }
                Self::Zeros {
                    formula, turned, ..
                } => {
                    let (name, value) = if *turned { ("y", "x") } else { ("x", "y") };
                    let mut spots = Vec::new();
                    for root in Self::roots(formula, name, view, stop) {
                        let joined = put(&two.zero(), name, &root);
                        if !joined.has(value) {
                            continue;
                        }
                        for place in Self::roots(&joined, value, view, stop) {
                            spots.extend(if *turned {
                                spot(Some(&place), Some(&root), stop)
                            } else {
                                spot(Some(&root), Some(&place), stop)
                            });
                        }
                    }
                    return spots;
                }
                Self::Equation(_) => {}
            }
        }
        let names = [axis("x"), axis("y")];
        let solved = guarded(stop, || {
            system::solve(&[self.zero(), other.zero()], &names, stop)
        });
        let Ok(Solved::Some(solutions)) = solved else {
            return Vec::new();
        };
        solutions
            .iter()
            .filter_map(|pair| spot(Some(&pair[0]), Some(&pair[1]), stop))
            .collect()
    }
}

/// Whether a curve goes up on one side of a place and down on the other.
fn turns_at(rate: &X, name: &str, root: &X, stop: &Stop) -> bool {
    let Ok(second) = guarded(stop, || slope(rate, name)) else {
        return false;
    };
    match crate::value::sign(&put(&second, name, root), stop) {
        Ok(0) => {}
        Ok(_) => return true,
        Err(_) => return false,
    }
    // x⁴ also turns where its second slope is zero.
    changes_way(rate, name, root, stop)
}

/// Whether the slope has another sign on each side of a place.
fn changes_way(rate: &X, name: &str, place: &X, stop: &Stop) -> bool {
    let Some(quick) = Quick::new(rate, &axis(name), stop) else {
        return false;
    };
    let Ok(near) = crate::value::near(place, 60, stop) else {
        return false;
    };
    let place = Range::of(&near.low, &near.high).middle();
    let away = place.abs().max(1.0) * 1e-4;
    let mut values = Vec::new();
    quick.at(place - away, 0.0, &mut values) * quick.at(place + away, 0.0, &mut values) < 0.0
}

/// The line of an equation. Without x and y, there is nothing to draw.
pub(crate) fn curve(formula: &X, plain: bool, stop: &Stop) -> Result<Option<Shape>> {
    stop.check()?;
    let curve = match Curve::of(formula, stop) {
        Some(Curve::Zeros {
            formula, turned, ..
        }) => Some(Curve::Zeros {
            formula,
            turned,
            plain,
        }),
        other => other,
    };
    Ok(curve.map(Shape::Curve))
}
