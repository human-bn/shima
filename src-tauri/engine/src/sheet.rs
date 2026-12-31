use crate::float::{Digits, Interval, Result, Trouble, digits};
use crate::form::exact;
use crate::graph::{Curve, Drawing, Shape};
use crate::lower::{Definition, Lower, Meaning, Out, Scope, names};
use crate::number::{Fraction, int};
use crate::range::{Ranges, Span};
use crate::read::{Name, Node, Relation, Statement, read};
use crate::show::{plain, shown, wanted};
use crate::solve::{Solver, Zeros, in_order};
use crate::stop::{Stop, guarded};
use crate::system::{self, Solved};
use crate::tree::{Many, Parts, X, known, minus};
use crate::value::{Value, certain};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

const MOST_CASES: usize = 100;
const LARGEST_DENOMINATOR: i64 = 9_999;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Word {
    Incomplete,
    Undefined,
    TooLarge,
    TooLong,
    NoSolution,
    EveryNumber,
    NeverTrue,
    Endless,
    Graph,
}

/// One value: as it is shown, as it is copied, and as a fraction if it has a short one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shown {
    pub text: String,
    pub copy: String,
    pub fraction: Option<(String, String)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Part {
    Value(Shown),
    Undefined,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    /// The letter before the values, or nothing if they are the value of the row.
    pub name: Option<String>,
    pub values: Vec<Part>,
}

/// A stretch such as −2 < x ≤ 5. A missing end has no limit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stretch {
    pub low: Option<(Shown, bool)>,
    pub high: Option<(Shown, bool)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answer {
    Nothing,
    Word(Word),
    Values(Vec<Group>),
    List(Many<Shown>),
    Ranges {
        name: String,
        stretches: Vec<Stretch>,
    },
}

/// Everything that one row says to the interface.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome {
    pub answer: Answer,
    /// The undefined letters for which the row offers a slider.
    pub offers: Vec<String>,
    /// Whether the row can be drawn.
    pub drawn: bool,
    /// The letter and its number, if the row is a definition that a slider can move.
    pub slider: Option<(String, String)>,
}

impl Outcome {
    pub fn of_answer(answer: Answer) -> Self {
        Self {
            answer,
            offers: Vec::new(),
            drawn: false,
            slider: None,
        }
    }

    pub fn of_word(word: Word) -> Self {
        Self::of_answer(Answer::Word(word))
    }

    fn drawn(mut self, drawn: bool) -> Self {
        self.drawn = drawn;
        self
    }
}

pub fn word_of(trouble: Trouble) -> Word {
    match trouble {
        Trouble::Undefined => Word::Undefined,
        Trouble::TooLarge => Word::TooLarge,
        Trouble::TooLong | Trouble::Canceled | Trouble::Unsure => Word::TooLong,
    }
}

/// An equation that waits for others.
#[derive(Clone, Debug)]
pub struct Waiting {
    pub row: u64,
    pub formula: X,
    pub names: BTreeSet<Name>,
}

/// What a row changes for the rows below it.
#[derive(Clone, Debug, Default)]
pub struct Effect {
    pub defines: Vec<(Name, Meaning)>,
    pub waits: Option<Waiting>,
    /// The rows of the system that this row completes.
    pub completes: Vec<u64>,
}

/// What a row needs to know about the rows above it.
#[derive(Clone, Debug, Default)]
pub struct Above {
    pub scope: Scope,
    pub waiting: Vec<Waiting>,
}

impl Above {
    pub fn apply(&mut self, effect: &Effect) {
        if !effect.defines.is_empty() {
            let mut scope = (*self.scope).clone();
            for (name, meaning) in &effect.defines {
                scope.insert(name.clone(), meaning.clone());
            }
            self.scope = Arc::new(scope);
        }
        self.waiting
            .retain(|waiting| !effect.completes.contains(&waiting.row));
        self.waiting.extend(effect.waits.clone());
    }

    pub fn is_function(&self, name: &str) -> bool {
        matches!(self.scope.get(name), Some(Meaning::Function(_)))
    }
}

static GROUP: AtomicU64 = AtomicU64::new(1);

fn axis(name: &Name) -> bool {
    matches!(&**name, "x" | "y")
}

fn plain_number(node: &Node) -> Option<String> {
    match node {
        Node::Number(_, text) => Some(text.clone()),
        Node::Negative(inner) => match &**inner {
            Node::Number(_, text) => Some(format!("-{text}")),
            _ => None,
        },
        _ => None,
    }
}

fn plain_value(node: &Node) -> bool {
    match node {
        Node::List(nodes) => nodes
            .iter()
            .all(|node| plain_value(node) || *node == Node::Dots),
        _ => plain_number(node).is_some(),
    }
}

pub struct Row<'a> {
    /// The lasting number of the row.
    pub id: u64,
    pub above: &'a Above,
    pub degrees: bool,
    pub stop: &'a Stop,
}

impl Row<'_> {
    pub fn read(&self, text: &str) -> std::result::Result<Option<Statement>, Word> {
        read(text, &|name| self.above.is_function(name)).map_err(|_| Word::Incomplete)
    }

    pub fn outcome(&self, statement: &Statement) -> Result<(Outcome, Effect)> {
        match guarded(self.stop, || self.inner(statement)) {
            Err(Trouble::Canceled) => Err(Trouble::Canceled),
            Err(trouble) => Ok((Outcome::of_word(word_of(trouble)), Effect::default())),
            Ok(both) => Ok(both),
        }
    }

    fn lower(&self, scope: &Scope) -> Lower<'_> {
        Lower::new(scope.clone(), self.degrees, self.stop)
    }

    fn undefined(&self, letters: &BTreeSet<Name>) -> BTreeSet<Name> {
        letters
            .iter()
            .filter(|name| !self.above.scope.contains_key(*name))
            .cloned()
            .collect()
    }

    fn inner(&self, statement: &Statement) -> Result<(Outcome, Effect)> {
        let mut letters = BTreeSet::new();
        for node in statement.sides.iter().flatten() {
            names(node, &mut letters);
        }
        if let Some((name, inputs)) = &statement.defines {
            for input in inputs {
                letters.remove(input);
            }
            return self.function(statement, name, inputs, &letters);
        }
        if statement.relations.is_empty() {
            return self.expression(statement, &letters);
        }
        if statement.sides.iter().any(|side| side.len() != 1) {
            return Err(Trouble::Undefined);
        }
        if statement.relations == [Relation::Equal] {
            self.equation(statement, &letters)
        } else if statement.relations.contains(&Relation::Equal) {
            Err(Trouble::Undefined)
        } else {
            self.inequality(statement, &letters)
        }
    }

    fn missing(letters: &BTreeSet<Name>) -> Outcome {
        let offers = letters
            .iter()
            .filter(|name| !axis(name))
            .map(ToString::to_string)
            .collect();
        Outcome {
            offers,
            ..Outcome::of_word(Word::Undefined)
        }
    }

    fn function(
        &self,
        statement: &Statement,
        name: &Name,
        inputs: &[Name],
        letters: &BTreeSet<Name>,
    ) -> Result<(Outcome, Effect)> {
        let [body] = &statement.sides[..] else {
            return Err(Trouble::Undefined);
        };
        let [body] = &body[..] else {
            return Err(Trouble::Undefined);
        };
        let undefined = self.undefined(letters);
        if !undefined.is_empty() {
            return Ok((Self::missing(&undefined), Effect::default()));
        }
        let definition = Definition {
            inputs: inputs.to_vec(),
            body: body.clone(),
            scope: self.above.scope.clone(),
        };
        let defines = vec![(name.clone(), Meaning::Function(Arc::new(definition)))];
        Ok((
            Outcome::of_answer(Answer::Nothing),
            Effect {
                defines,
                ..Effect::default()
            },
        ))
    }

    /// Every combination of the results that the letters of a row can have.
    fn cases(&self, letters: &BTreeSet<Name>) -> Result<Vec<Scope>> {
        let mut groups: BTreeMap<u64, usize> = BTreeMap::new();
        for name in letters {
            if let Some(Meaning::Roots { group, values }) = self.above.scope.get(name) {
                groups.insert(*group, values.len());
            }
        }
        let mut cases = vec![BTreeMap::new()];
        for (group, count) in &groups {
            let longer = cases.iter().flat_map(|known: &BTreeMap<u64, usize>| {
                (0..*count).map(move |n| {
                    let mut next = known.clone();
                    next.insert(*group, n);
                    next
                })
            });
            cases = longer.collect();
            if cases.len() > MOST_CASES * MOST_CASES {
                return Err(Trouble::TooLong);
            }
        }
        if groups.is_empty() {
            return Ok(vec![self.above.scope.clone()]);
        }
        let scope = |case: &BTreeMap<u64, usize>| {
            let mut scope = (*self.above.scope).clone();
            for meaning in scope.values_mut() {
                if let Meaning::Roots { group, values } = meaning
                    && let Some(n) = case.get(group)
                {
                    *meaning = Meaning::Value(values[*n].clone());
                }
            }
            Arc::new(scope)
        };
        Ok(cases.iter().map(scope).collect())
    }

    fn part(&self, x: Result<X>, fraction: bool) -> Result<(Part, Option<X>)> {
        let shown = x.and_then(|x| Ok((show(&x, fraction, self.stop)?, x)));
        match shown {
            Ok((shown, x)) => Ok((Part::Value(shown), Some(x))),
            Err(Trouble::Undefined) => Ok((Part::Undefined, None)),
            Err(trouble) => Err(trouble),
        }
    }

    /// The values of a formula, one for each combination, equal ones once.
    fn values(
        &self,
        node: &Node,
        letters: &BTreeSet<Name>,
        fraction: bool,
    ) -> Result<(Answer, Option<Meaning>)> {
        let cases = self.cases(letters)?;
        let mut parts: Vec<Part> = Vec::new();
        let mut found: Vec<X> = Vec::new();
        let single = cases.len() == 1;
        for scope in cases {
            let out = self.lower(&scope).node(node);
            let x = match out {
                Ok(Out::Many(list)) if single => {
                    let mut shown = Many::default();
                    let mut values = Parts::default();
                    for x in &list {
                        shown.push(show(x, false, self.stop)?);
                        values.push(known(x));
                    }
                    return Ok((Answer::List(shown), Some(Meaning::List(values))));
                }
                Ok(Out::Many(_)) => return Err(Trouble::Undefined),
                Ok(Out::One(x)) => Ok(known(&x)),
                Err(trouble) => Err(trouble),
            };
            let (part, x) = self.part(x, fraction)?;
            let new = match &x {
                None => !parts.contains(&Part::Undefined),
                Some(x) => {
                    let mut new = true;
                    for known in &found {
                        new = new && !crate::solve::compare(known, x, self.stop)?.is_eq();
                    }
                    new
                }
            };
            if new {
                parts.push(part);
                found.extend(x);
            }
        }
        if found.is_empty() {
            return Err(Trouble::Undefined);
        }
        let meaning = if found.len() == 1 {
            Meaning::Value(found[0].clone())
        } else {
            Meaning::Roots {
                group: GROUP.fetch_add(1, Ordering::Relaxed),
                values: found,
            }
        };
        Ok((
            Answer::Values(vec![Group {
                name: None,
                values: parts,
            }]),
            Some(meaning),
        ))
    }

    fn expression(
        &self,
        statement: &Statement,
        letters: &BTreeSet<Name>,
    ) -> Result<(Outcome, Effect)> {
        let undefined = self.undefined(letters);
        if undefined.iter().any(|name| !axis(name)) {
            return Ok((Self::missing(&undefined), Effect::default()));
        }
        let items = &statement.sides[0];
        if !undefined.is_empty() {
            for node in items {
                self.lower(&self.above.scope)
                    .node(node)
                    .or_else(|trouble| match trouble {
                        Trouble::Undefined if self.cases(letters)?.len() > 1 => {
                            Ok(Out::Many(crate::tree::Parts::default()))
                        }
                        trouble => Err(trouble),
                    })?;
            }
            return Ok((
                // A formula with x and y at the same time would need a third axis.
                Outcome::of_answer(Answer::Nothing).drawn(items.len() == 1 && undefined.len() == 1),
                Effect::default(),
            ));
        }
        if let [node] = &items[..] {
            let (answer, _) = self.values(node, letters, statement.fraction)?;
            return Ok((Outcome::of_answer(answer), Effect::default()));
        }
        let mut parts = Vec::new();
        for node in items {
            match self.values(node, letters, statement.fraction)?.0 {
                Answer::Values(groups) => {
                    parts.extend(groups.into_iter().flat_map(|group| group.values))
                }
                _ => return Err(Trouble::Undefined),
            }
        }
        Ok((
            Outcome::of_answer(Answer::Values(vec![Group {
                name: None,
                values: parts,
            }])),
            Effect::default(),
        ))
    }

    fn equation(
        &self,
        statement: &Statement,
        letters: &BTreeSet<Name>,
    ) -> Result<(Outcome, Effect)> {
        let (left, right) = (&statement.sides[0][0], &statement.sides[1][0]);
        let undefined = self.undefined(letters);
        if let Node::Letter(name) = left {
            let mut inside = BTreeSet::new();
            names(right, &mut inside);
            if !inside.contains(name)
                && let Some(done) = self.definition(statement, name, right, &inside)?
            {
                return Ok(done);
            }
        }
        if letters.is_empty() {
            let x = self.formula(left, right, &self.above.scope)?;
            let same = crate::value::sign(&x, self.stop)? == 0;
            return Ok((
                Outcome::of_word(if same {
                    Word::EveryNumber
                } else {
                    Word::NeverTrue
                }),
                Effect::default(),
            ));
        }
        let open = self.open_letters(letters, &undefined);
        match open.len() {
            0 => self.solve(statement, letters, &preferred(letters)),
            1 if letters.len() == 1 || open.is_subset(letters) => {
                let name = open.iter().next().cloned().ok_or(Trouble::Undefined)?;
                self.solve(statement, letters, &name)
            }
            _ => self.wait(statement, letters, &open),
        }
    }

    /// The unknowns of an equation. In an equation with x and y, only a definition gives them a value,
    /// not the result of an equation above.
    fn open_letters(&self, letters: &BTreeSet<Name>, undefined: &BTreeSet<Name>) -> BTreeSet<Name> {
        if letters.len() == 1 {
            return letters.clone();
        }
        let mut open = undefined.clone();
        if letters.contains("x") && letters.contains("y") {
            let solved = |name: &&Name| {
                axis(name) && matches!(self.above.scope.get(*name), Some(Meaning::Roots { .. }))
            };
            open.extend(letters.iter().filter(solved).cloned());
        }
        open
    }

    fn definition(
        &self,
        statement: &Statement,
        name: &Name,
        right: &Node,
        inside: &BTreeSet<Name>,
    ) -> Result<Option<(Outcome, Effect)>> {
        let undefined = self.undefined(inside);
        if &**name == "y" && inside.contains("x") {
            let missing: BTreeSet<Name> = undefined
                .iter()
                .filter(|name| !axis(name))
                .cloned()
                .collect();
            if !missing.is_empty() {
                return Ok(Some((Self::missing(&missing), Effect::default())));
            }
            return Ok(Some((
                Outcome::of_answer(Answer::Nothing).drawn(true),
                Effect::default(),
            )));
        }
        if &**name == "x"
            && inside.contains("y")
            && self
                .open_letters(&[name.clone(), "y".into()].into(), &undefined)
                .contains("y")
        {
            return Ok(None);
        }
        if !undefined.is_empty() {
            if undefined.iter().all(axis) || axis(name) {
                return Ok(None);
            }
            let mut outcome = Self::missing(&undefined);
            outcome.drawn = false;
            let waits = self.waiting_for(statement, inside, name)?;
            if let Some(waits) = &waits
                && let Some(done) = self.complete(waits)?
            {
                return Ok(Some(done));
            }
            return Ok(Some((
                outcome,
                Effect {
                    waits,
                    ..Effect::default()
                },
            )));
        }
        let (answer, meaning) = self.values(right, inside, statement.fraction)?;
        let meaning = meaning.ok_or(Trouble::Undefined)?;
        let quiet = plain_value(right);
        let mut outcome =
            Outcome::of_answer(if quiet { Answer::Nothing } else { answer }).drawn(axis(name));
        if !axis(name) {
            outcome.slider = plain_number(right).map(|number| (name.to_string(), number));
        }
        let answer = &mut outcome.answer;
        if axis(name)
            && let Answer::Values(groups) = answer
        {
            groups
                .iter_mut()
                .for_each(|group| group.name = Some(name.to_string()));
        }
        Ok(Some((
            outcome,
            Effect {
                defines: vec![(name.clone(), meaning)],
                ..Effect::default()
            },
        )))
    }

    /// What the graph draws for this row. In its lines, x and y are free unless the row calculates with
    /// a value that they have.
    pub fn drawing(&self, statement: &Statement) -> Result<Drawing> {
        guarded(self.stop, || self.shapes(statement)).map(|shapes| Drawing { shapes })
    }

    fn shapes(&self, statement: &Statement) -> Result<Vec<Shape>> {
        let mut letters = BTreeSet::new();
        for node in statement.sides.iter().flatten() {
            names(node, &mut letters);
        }
        let undefined = self.undefined(&letters);
        if statement.defines.is_some() || undefined.iter().any(|name| !axis(name)) {
            return Ok(Vec::new());
        }
        let mut free = self.open_letters(&letters, &undefined);
        if free.is_empty() {
            free.insert(preferred(&letters));
        }
        // y = 2x + 1 is always a line, also below a row that gives x a value.
        if let [left, right] = &statement.sides[..]
            && let ([Node::Letter(name)], [right]) = (&left[..], &right[..])
            && **name == *"y"
        {
            let mut inside = BTreeSet::new();
            names(right, &mut inside);
            if inside.contains("x") && !inside.contains("y") {
                free = ["x".into(), "y".into()].into();
            }
        }
        free.retain(axis);
        let mut known = letters.clone();
        known.retain(|name| !free.contains(name));
        let mut shapes = Vec::new();
        for scope in self.cases(&known)? {
            let mut scope = (*scope).clone();
            scope.retain(|name, _| !free.contains(name));
            let scope = Arc::new(scope);
            if statement.relations.is_empty() {
                let [node] = &statement.sides[0][..] else {
                    return Ok(Vec::new());
                };
                let formula = self.lower(&scope).one(node)?;
                let turned = match (formula.has("x"), formula.has("y")) {
                    (true, false) => false,
                    (false, true) => true,
                    _ => continue,
                };
                shapes.push(Shape::Curve(Curve::Function { formula, turned }));
                continue;
            }
            let mut formulas = Vec::new();
            for (n, relation) in statement.relations.iter().enumerate() {
                let (left, right) = (&statement.sides[n][0], &statement.sides[n + 1][0]);
                if let (Node::Letter(name), [Relation::Equal]) = (left, &statement.relations[..])
                    && axis(name)
                    && free.contains(name)
                {
                    let formula = self.lower(&scope).one(right)?;
                    let other = if **name == *"y" { "x" } else { "y" };
                    if !formula.has(name) && formula.has(other) {
                        let turned = other == "y";
                        shapes.push(Shape::Curve(Curve::Function { formula, turned }));
                        continue;
                    }
                }
                formulas.push((self.formula(left, right, &scope)?, *relation));
            }
            if statement.relations == [Relation::Equal] {
                // x = 3 is only a line, but the lines of x² = 9 are answers that can be copied.
                let plain = matches!(&statement.sides[0][0], Node::Letter(name) if axis(name));
                for (formula, _) in &formulas {
                    shapes.extend(crate::graph::curve(formula, plain, self.stop)?);
                }
            } else if !formulas.is_empty() {
                shapes.push(Shape::Area(formulas));
            }
        }
        Ok(shapes)
    }

    fn formula(&self, left: &Node, right: &Node, scope: &Scope) -> Result<X> {
        let mut lower = self.lower(scope);
        let (left, right) = (lower.one(left)?, lower.one(right)?);
        Ok(minus(&left, &right))
    }

    fn solve(
        &self,
        statement: &Statement,
        letters: &BTreeSet<Name>,
        name: &Name,
    ) -> Result<(Outcome, Effect)> {
        let (left, right) = (&statement.sides[0][0], &statement.sides[1][0]);
        let mut others = letters.clone();
        others.remove(name);
        let mut found: Vec<X> = Vec::new();
        let mut word = None;
        for scope in self.cases(&others)? {
            let mut scope = (*scope).clone();
            scope.remove(name);
            let mut lower = self.lower(&Arc::new(scope));
            let (left, right) = (lower.one(left)?, lower.one(right)?);
            let solver = Solver {
                name,
                stop: self.stop,
            };
            match solver.equation(&left, &right)? {
                Zeros::Some(zeros) => found.extend(zeros),
                Zeros::Every => word = Some(Word::EveryNumber),
                Zeros::Endless { .. } => word = Some(word.unwrap_or(Word::Endless)),
                Zeros::Open => word = Some(Word::Graph),
            }
        }
        let drawn = axis(name);
        if let Some(word) = word {
            return Ok((
                Outcome::of_word(word).drawn(drawn && word != Word::EveryNumber),
                Effect::default(),
            ));
        }
        let found = in_order(found, self.stop)?;
        if found.is_empty() {
            return Ok((Outcome::of_word(Word::NoSolution), Effect::default()));
        }
        if found.len() > crate::solve::MOST_ROOTS {
            return Ok((
                Outcome::of_word(Word::Graph).drawn(drawn),
                Effect::default(),
            ));
        }
        let mut values = Vec::new();
        for x in &found {
            values.push(Part::Value(show(x, statement.fraction, self.stop)?));
        }
        let meaning = Meaning::Roots {
            group: GROUP.fetch_add(1, Ordering::Relaxed),
            values: found,
        };
        let answer = Answer::Values(vec![Group {
            name: Some(name.to_string()),
            values,
        }]);
        Ok((
            Outcome::of_answer(answer).drawn(drawn),
            Effect {
                defines: vec![(name.clone(), meaning)],
                ..Effect::default()
            },
        ))
    }

    fn waiting_for(
        &self,
        statement: &Statement,
        letters: &BTreeSet<Name>,
        extra: &Name,
    ) -> Result<Option<Waiting>> {
        let mut all = letters.clone();
        all.insert(extra.clone());
        let open: BTreeSet<Name> = self
            .undefined(&all)
            .into_iter()
            .chain([extra.clone()])
            .collect();
        self.waiting(statement, &all, &open)
    }

    fn waiting(
        &self,
        statement: &Statement,
        letters: &BTreeSet<Name>,
        open: &BTreeSet<Name>,
    ) -> Result<Option<Waiting>> {
        let known: BTreeSet<Name> = letters.difference(open).cloned().collect();
        let cases = self.cases(&known)?;
        let [scope] = &cases[..] else {
            return Ok(None);
        };
        let mut scope = (**scope).clone();
        for name in open {
            scope.remove(name);
        }
        let formula = self.formula(
            &statement.sides[0][0],
            &statement.sides[1][0],
            &Arc::new(scope),
        )?;
        Ok(Some(Waiting {
            row: self.id,
            formula,
            names: open.clone(),
        }))
    }

    fn wait(
        &self,
        statement: &Statement,
        letters: &BTreeSet<Name>,
        open: &BTreeSet<Name>,
    ) -> Result<(Outcome, Effect)> {
        let waits = self.waiting(statement, letters, open)?;
        if let Some(waits) = &waits
            && let Some(done) = self.complete(waits)?
        {
            return Ok(done);
        }
        let offers = open
            .iter()
            .filter(|name| !axis(name))
            .map(ToString::to_string)
            .collect::<Vec<_>>();
        let drawn = offers.is_empty();
        let outcome = Outcome {
            offers,
            ..Outcome::of_answer(Answer::Nothing).drawn(drawn)
        };
        Ok((
            outcome,
            Effect {
                waits,
                ..Effect::default()
            },
        ))
    }

    /// The smallest group of waiting equations that has as many equations as letters.
    fn partners(&self, own: &Waiting) -> Option<Vec<Waiting>> {
        let waiting = &self.above.waiting;
        let count = |chosen: &[&Waiting]| {
            let mut names = own.names.clone();
            chosen
                .iter()
                .for_each(|waiting| names.extend(waiting.names.iter().cloned()));
            names.len()
        };
        for (n, one) in waiting.iter().enumerate().rev() {
            if count(&[one]) == 2 {
                return Some(vec![one.clone()]);
            }
            for two in waiting[..n]
                .iter()
                .rev()
                .filter(|two| count(&[one, two]) == 3)
            {
                let joined = own
                    .names
                    .iter()
                    .any(|name| one.names.contains(name) || two.names.contains(name));
                if joined {
                    return Some(vec![two.clone(), one.clone()]);
                }
            }
        }
        let mut names = own.names.clone();
        let mut chosen: Vec<&Waiting> = Vec::new();
        loop {
            let next = waiting.iter().rev().find(|waiting| {
                !chosen.iter().any(|known| known.row == waiting.row)
                    && waiting.names.iter().any(|name| names.contains(name))
            })?;
            names.extend(next.names.iter().cloned());
            chosen.push(next);
            if names.len() == chosen.len() + 1 {
                return (names.len() <= 10).then(|| chosen.into_iter().cloned().collect());
            }
        }
    }

    fn complete(&self, own: &Waiting) -> Result<Option<(Outcome, Effect)>> {
        let Some(partners) = self.partners(own) else {
            return Ok(None);
        };
        let mut names: Vec<Name> = own.names.iter().cloned().collect();
        for partner in &partners {
            names.extend(
                partner
                    .names
                    .iter()
                    .filter(|name| !own.names.contains(*name))
                    .cloned(),
            );
        }
        names.sort();
        names.dedup();
        system::order(&mut names);
        let formulas: Vec<X> = partners
            .iter()
            .map(|partner| partner.formula.clone())
            .chain([own.formula.clone()])
            .collect();
        let drawn = names.iter().all(axis);
        let completes: Vec<u64> = partners.iter().map(|partner| partner.row).collect();
        let word = |word: Word| {
            let effect = Effect {
                completes: completes.clone(),
                ..Effect::default()
            };
            Ok(Some((
                Outcome::of_word(word).drawn(drawn && word != Word::NoSolution),
                effect,
            )))
        };
        let solutions = match system::solve(&formulas, &names, self.stop)? {
            Solved::Some(solutions) if solutions.is_empty() => return word(Word::NoSolution),
            Solved::Some(solutions) => solutions,
            Solved::Endless => return word(Word::Endless),
            Solved::Open => return word(Word::Graph),
        };
        let group = GROUP.fetch_add(1, Ordering::Relaxed);
        let mut groups = Vec::new();
        let mut defines = Vec::new();
        for (n, name) in names.iter().enumerate() {
            let column: Vec<X> = solutions
                .iter()
                .map(|solution| solution[n].clone())
                .collect();
            let mut values = Vec::new();
            for x in &column {
                values.push(Part::Value(show(x, false, self.stop)?));
            }
            groups.push(Group {
                name: Some(name.to_string()),
                values,
            });
            defines.push((
                name.clone(),
                Meaning::Roots {
                    group,
                    values: column,
                },
            ));
        }
        let outcome = Outcome::of_answer(Answer::Values(groups)).drawn(drawn);
        Ok(Some((
            outcome,
            Effect {
                defines,
                waits: None,
                completes,
            },
        )))
    }

    fn inequality(
        &self,
        statement: &Statement,
        letters: &BTreeSet<Name>,
    ) -> Result<(Outcome, Effect)> {
        let undefined = self.undefined(letters);
        let open = self.open_letters(letters, &undefined);
        if open.len() > 1 {
            if open.iter().all(axis) {
                return Ok((
                    Outcome::of_answer(Answer::Nothing).drawn(true),
                    Effect::default(),
                ));
            }
            return Ok((Self::missing(&undefined), Effect::default()));
        }
        let name = open
            .iter()
            .next()
            .cloned()
            .unwrap_or_else(|| preferred(letters));
        let mut others = letters.clone();
        others.remove(&name);
        let cases = self.cases(&others)?;
        let [scope] = &cases[..] else {
            return Err(Trouble::Undefined);
        };
        let mut scope = (**scope).clone();
        if !letters.is_empty() {
            scope.remove(&name);
        }
        let scope = Arc::new(scope);
        let mut conditions = Vec::new();
        for (n, relation) in statement.relations.iter().enumerate() {
            conditions.push((
                self.formula(&statement.sides[n][0], &statement.sides[n + 1][0], &scope)?,
                *relation,
            ));
        }
        let word =
            |word: Word, drawn: bool| Ok((Outcome::of_word(word).drawn(drawn), Effect::default()));
        if letters.is_empty() {
            let solver = Solver {
                name: &name,
                stop: self.stop,
            };
            let fine = matches!(solver.ranges(&conditions)?, Ranges::Every);
            for (formula, _) in &conditions {
                crate::value::sign(formula, self.stop)?;
            }
            return word(
                if fine {
                    Word::EveryNumber
                } else {
                    Word::NeverTrue
                },
                false,
            );
        }
        let solver = Solver {
            name: &name,
            stop: self.stop,
        };
        let spans = match solver.ranges(&conditions)? {
            Ranges::Every => return word(Word::EveryNumber, false),
            Ranges::Endless => return word(Word::Endless, axis(&name)),
            Ranges::Open => return word(Word::Graph, axis(&name)),
            Ranges::Some(spans) if spans.is_empty() => return word(Word::NoSolution, false),
            Ranges::Some(spans) => spans,
        };
        let mut stretches = Vec::new();
        for Span { low, high } in &spans {
            let end = |end: &Option<(X, bool)>| -> Result<Option<(Shown, bool)>> {
                end.as_ref()
                    .map(|(x, own)| Ok((show(x, false, self.stop)?, *own)))
                    .transpose()
            };
            stretches.push(Stretch {
                low: end(low)?,
                high: end(high)?,
            });
        }
        let answer = Answer::Ranges {
            name: name.to_string(),
            stretches,
        };
        Ok((
            Outcome::of_answer(answer).drawn(axis(&name)),
            Effect::default(),
        ))
    }
}

/// The unknown of an equation whose letters all have a value.
fn preferred(letters: &BTreeSet<Name>) -> Name {
    for name in ["x", "y", "z"] {
        if letters.contains(name) {
            return name.into();
        }
    }
    letters
        .iter()
        .next_back()
        .cloned()
        .unwrap_or_else(|| "x".into())
}

fn too_large(value: &Interval) -> bool {
    static LIMIT: std::sync::OnceLock<Interval> = std::sync::OnceLock::new();
    let limit = LIMIT.get_or_init(|| {
        Interval::of_fraction(
            &Fraction::whole(crate::number::power(&int(10), 10_000)),
            40_000,
        )
    });
    value.abs().low > limit.high
}

/// A value has a short fraction if one was typed in its row, or if its shown digits are rounded.
pub fn show(x: &X, fraction: bool, stop: &Stop) -> Result<Shown> {
    let (short, long, value): (Digits, Digits, Value) = certain(stop, |attempt| {
        let value = attempt.value(x)?;
        if too_large(&value.interval(64)) {
            return Err(Trouble::TooLarge);
        }
        let long = attempt.digits(&value, 15)?;
        Ok((attempt.digits(&value, wanted(&long))?, long, value))
    })?;
    let whole = match &value {
        Value::Exact(value) if value.is_whole() => Some(value.clone()),
        _ => None,
    };
    let known = match value {
        Value::Exact(value) => Some(value),
        Value::Near(_) => exact(x, stop)?,
    };
    let fraction = known
        .filter(|value| !value.is_whole() && *value.bottom() <= int(LARGEST_DENOMINATOR))
        .filter(|value| fraction || short.to_fraction() != *value)
        .map(|value| (value.top().to_string(), value.bottom().to_string()));
    Ok(Shown {
        text: shown(&short, whole.as_ref()),
        copy: plain(&long, whole.as_ref()),
        fraction,
    })
}

/// Whether a shown value has exactly the digits of a known number.
pub fn same_number(shown_value: &Shown, wanted_value: &Fraction) -> bool {
    let long = digits(wanted_value, 15);
    let whole = wanted_value.is_whole().then_some(wanted_value);
    let short = digits(wanted_value, wanted(&long));
    shown_value.text == shown(&short, whole) && shown_value.copy == plain(&long, whole)
}
