use crate::float::{Result, Trouble};
use crate::number::{Fraction, to_i64};
use crate::read::{Function as F, Name, Node, Times};
use crate::stop::{Stop, over_soon};
use crate::tree::{
    Bound, E, Op, Parts, Two, X, apply, exp, minus, neg, number, over, pi, product, put, root,
    slope, sum, to_the, whole,
};
use crate::value::{Value, certain, sign};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

const LONGEST_LIST: i64 = 10_000;
const LARGEST_FORMULA: usize = 60_000;
const DEEPEST: usize = 2_000;

/// What a letter stands for.
#[derive(Clone, Debug)]
pub enum Meaning {
    Value(X),
    List(Parts),
    /// The results of an equation. Letters with the same group belong together, one result each.
    Roots {
        group: u64,
        values: Vec<X>,
    },
    Function(Arc<Definition>),
}

#[derive(Debug)]
pub struct Definition {
    pub inputs: Vec<Name>,
    pub body: Node,
    pub scope: Scope,
}

pub type Scope = Arc<BTreeMap<Name, Meaning>>;

#[derive(Clone, Debug)]
pub enum Out {
    One(X),
    Many(Parts),
}

pub struct Lower<'a> {
    pub scope: Scope,
    pub degrees: bool,
    pub stop: &'a Stop,
    depth: usize,
}

/// All letters that a formula needs from outside.
pub fn names(node: &Node, found: &mut BTreeSet<Name>) {
    let inner = |name: &Name, body: &Node| {
        let mut own = BTreeSet::new();
        names(body, &mut own);
        own.remove(name);
        own
    };
    match node {
        Node::Letter(name) => {
            found.insert(name.clone());
        }
        Node::Sum(parts) => parts.iter().for_each(|(_, part)| names(part, found)),
        Node::Product(parts) => parts.iter().for_each(|(_, part)| names(part, found)),
        Node::Negative(x) | Node::Group(x) | Node::Factorial(x) => names(x, found),
        Node::Fraction(one, two) | Node::Power(one, two) => {
            names(one, found);
            names(two, found);
        }
        Node::Root(degree, x) => {
            if let Some(degree) = degree {
                names(degree, found);
            }
            names(x, found);
        }
        Node::Points(nodes) | Node::List(nodes) => nodes.iter().for_each(|node| names(node, found)),
        Node::Call {
            base,
            power,
            inputs,
            ..
        } => {
            for node in base.iter().chain(power) {
                names(node, found);
            }
            inputs.iter().for_each(|node| names(node, found));
        }
        Node::Apply(name, inputs) => {
            found.insert(name.clone());
            inputs.iter().for_each(|node| names(node, found));
        }
        Node::Fold {
            name,
            from,
            to,
            body,
            ..
        }
        | Node::Integral {
            name,
            from,
            to,
            body,
        } => {
            let own = inner(name, body);
            found.extend(own);
            names(from, found);
            names(to, found);
        }
        Node::Derivative { name, body } => {
            names(body, found);
            found.insert(name.clone());
        }
        Node::Number(..)
        | Node::Pi
        | Node::Tau
        | Node::Euler
        | Node::Imaginary
        | Node::Infinity
        | Node::Dots => {}
    }
}

impl<'a> Lower<'a> {
    pub fn new(scope: Scope, degrees: bool, stop: &'a Stop) -> Self {
        Self {
            scope,
            degrees,
            stop,
            depth: 0,
        }
    }

    pub fn one(&mut self, node: &Node) -> Result<X> {
        match self.node(node)? {
            Out::One(x) if x.size(LARGEST_FORMULA) >= LARGEST_FORMULA || x.deeper_than(DEEPEST) => {
                Err(Trouble::TooLong)
            }
            Out::One(x) => Ok(x),
            Out::Many(_) => Err(Trouble::Undefined),
        }
    }

    /// Works on every value of a list. Two lists end with the shorter one.
    fn each(&self, parts: Vec<Out>, work: impl Fn(Vec<X>) -> X) -> Out {
        let shortest = parts
            .iter()
            .filter_map(|part| {
                if let Out::Many(list) = part {
                    Some(list.len())
                } else {
                    None
                }
            })
            .min();
        let Some(length) = shortest else {
            let only = parts.into_iter().filter_map(|part| {
                if let Out::One(x) = part {
                    Some(x)
                } else {
                    None
                }
            });
            return Out::One(work(only.collect()));
        };
        let row = |n: usize| {
            parts.iter().map(move |part| match part {
                Out::One(x) => x.clone(),
                Out::Many(list) => list[n].clone(),
            })
        };
        // A list that is cut off here never becomes an answer.
        Out::Many(
            (0..length)
                .take_while(|_| !over_soon())
                .map(|n| work(row(n).collect()))
                .collect(),
        )
    }

    fn all(&mut self, nodes: &[&Node]) -> Result<Vec<Out>> {
        nodes.iter().map(|node| self.node(node)).collect()
    }

    pub fn node(&mut self, node: &Node) -> Result<Out> {
        self.stop.check()?;
        self.depth += 1;
        if self.depth > 400 {
            return Err(Trouble::TooLong);
        }
        let result = self.inner(node);
        self.depth -= 1;
        result
    }

    fn inner(&mut self, node: &Node) -> Result<Out> {
        Ok(match node {
            Node::Number(value, _) => Out::One(number(value.clone())),
            Node::Pi => Out::One(pi()),
            Node::Tau => Out::One(product(vec![whole(2), pi()])),
            Node::Euler => Out::One(exp(&whole(1))),
            Node::Imaginary | Node::Infinity | Node::Dots | Node::Points(_) => {
                return Err(Trouble::Undefined);
            }
            Node::Letter(name) => match self.scope.get(name) {
                Some(Meaning::Value(x)) => Out::One(x.clone()),
                Some(Meaning::List(list)) => Out::Many(list.clone()),
                Some(Meaning::Roots { .. } | Meaning::Function(_)) => {
                    return Err(Trouble::Undefined);
                }
                None => Out::One(Arc::new(E::Letter(name.clone()))),
            },
            Node::Group(inner) => self.node(inner)?,
            Node::Sum(parts) => {
                let mut found = Vec::new();
                for (minus, part) in parts {
                    let part = self.node(part)?;
                    found.push(if *minus {
                        self.each(vec![part], |x| neg(&x[0]))
                    } else {
                        part
                    });
                }
                self.each(found, sum)
            }
            Node::Negative(inner) => {
                let inner = self.node(inner)?;
                match &inner {
                    Out::One(x) => match &**x {
                        E::Number(value) => Out::One(number(-value)),
                        _ => Out::One(neg(x)),
                    },
                    Out::Many(_) => self.each(vec![inner], |x| neg(&x[0])),
                }
            }
            Node::Product(parts) => {
                let mut found = Vec::new();
                for (times, part) in parts {
                    let part = self.node(part)?;
                    found.push(if *times == Times::Over {
                        self.each(vec![part], |x| to_the(&x[0], -1))
                    } else {
                        part
                    });
                }
                self.each(found, product)
            }
            Node::Fraction(top, bottom) => {
                let parts = self.all(&[top, bottom])?;
                self.each(parts, |x| match (&*x[0], &*x[1]) {
                    (E::Number(top), E::Number(bottom)) if !bottom.is_zero() => {
                        number(top / bottom)
                    }
                    _ => over(&x[0], &x[1]),
                })
            }
            Node::Power(base, exponent) => {
                let parts = self.all(&[base, exponent])?;
                self.each(parts, |x| raise(&x[0], &x[1]))
            }
            Node::Root(None, inner) => {
                let inner = self.node(inner)?;
                self.each(vec![inner], |x| root(&x[0], 2))
            }
            Node::Root(Some(degree), inner) => {
                let parts = self.all(&[degree, inner])?;
                self.each(parts, |x| match &*x[0] {
                    E::Number(value) if !value.is_zero() => {
                        let exponent = value.inverse().unwrap_or_else(Fraction::one);
                        Arc::new(E::Power(x[1].clone(), number(exponent)))
                    }
                    _ => raise(&x[1], &to_the(&x[0], -1)),
                })
            }
            Node::Factorial(inner) => {
                let inner = self.node(inner)?;
                self.each(vec![inner], |x| apply(Op::Factorial, &x[0]))
            }
            Node::List(nodes) => Out::Many(self.list(nodes)?),
            Node::Call {
                function,
                base,
                power,
                inputs,
                ..
            } => self.call(*function, base, power, inputs)?,
            Node::Apply(name, inputs) => {
                let Some(Meaning::Function(definition)) = self.scope.get(name).cloned() else {
                    return Err(Trouble::Undefined);
                };
                if definition.inputs.len() != inputs.len() {
                    return Err(Trouble::Undefined);
                }
                let inputs: Vec<&Node> = inputs.iter().collect();
                let inputs = self.all(&inputs)?;
                let mut scope = (*definition.scope).clone();
                for (name, input) in definition.inputs.iter().zip(inputs) {
                    let meaning = match input {
                        Out::One(x) => Meaning::Value(x),
                        Out::Many(list) => Meaning::List(list),
                    };
                    scope.insert(name.clone(), meaning);
                }
                let outside = std::mem::replace(&mut self.scope, Arc::new(scope));
                let result = self.node(&definition.body);
                self.scope = outside;
                let result = result?;
                if let Out::One(x) = &result
                    && x.deeper_than(DEEPEST)
                {
                    return Err(Trouble::TooLong);
                }
                result
            }
            Node::Fold {
                kind,
                name,
                from,
                to,
                body,
            } => {
                let (from, to) = (self.one(from)?, self.one(to)?);
                let body = self.under(name, body)?;
                self.each(vec![body], |x| {
                    Arc::new(E::Fold {
                        kind: *kind,
                        name: name.clone(),
                        from: from.clone(),
                        to: to.clone(),
                        body: x[0].clone(),
                    })
                })
            }
            Node::Integral {
                name,
                from,
                to,
                body,
            } => {
                let (from, to) = (self.bound(from)?, self.bound(to)?);
                let body = self.under(name, body)?;
                self.each(vec![body], |x| {
                    Arc::new(E::Integral {
                        name: name.clone(),
                        from: from.clone(),
                        to: to.clone(),
                        body: x[0].clone(),
                    })
                })
            }
            Node::Derivative { name, body } => {
                let at = match self.scope.get(name) {
                    Some(Meaning::Value(x)) => Some(x.clone()),
                    Some(_) => return Err(Trouble::Undefined),
                    None => None,
                };
                let body = self.under(name, body)?;
                let slopes = match &body {
                    Out::One(x) if x.size(LARGEST_FORMULA / 8) >= LARGEST_FORMULA / 8 => {
                        return Err(Trouble::TooLong);
                    }
                    Out::One(x) => Out::One(slope(x, name)?),
                    Out::Many(list) => {
                        Out::Many(list.iter().map(|x| slope(x, name)).collect::<Result<_>>()?)
                    }
                };
                self.each(vec![slopes, body], |x| {
                    let both: X = Arc::new(E::Where(x[0].clone(), x[1].clone()));
                    at.as_ref().map_or(both.clone(), |at| put(&both, name, at))
                })
            }
        })
    }

    /// A formula in which one letter keeps its own meaning, such as the n of a sum.
    fn under(&mut self, name: &Name, body: &Node) -> Result<Out> {
        let mut scope = (*self.scope).clone();
        scope.remove(name);
        let outside = std::mem::replace(&mut self.scope, Arc::new(scope));
        let result = self.node(body);
        self.scope = outside;
        result
    }

    fn bound(&mut self, node: &Node) -> Result<Bound> {
        Ok(match node {
            Node::Infinity => Bound::Greatest,
            Node::Negative(inner) if **inner == Node::Infinity => Bound::Least,
            _ => Bound::At(self.one(node)?),
        })
    }

    fn whole(&self, x: &X) -> Result<Fraction> {
        match certain(self.stop, |attempt| attempt.value(x))? {
            Value::Exact(value) => Ok(value),
            Value::Near(_) => Err(Trouble::Undefined),
        }
    }

    fn list(&mut self, nodes: &[Node]) -> Result<Parts> {
        let mut found = Parts::default();
        for (place, node) in nodes.iter().enumerate() {
            if *node != Node::Dots {
                match self.node(node)? {
                    Out::One(x) => found.push(x),
                    Out::Many(_) => return Err(Trouble::Undefined),
                }
                continue;
            }
            let (Some(last), Some(next)) = (found.last().cloned(), nodes.get(place + 1)) else {
                return Err(Trouble::Undefined);
            };
            let last = self.whole(&last)?;
            let end = self.one(next)?;
            let end = self.whole(&end)?;
            let step = if found.len() > 1 {
                &last - &self.whole(&found[found.len() - 2])?
            } else {
                Fraction::whole(if end < last { -1 } else { 1 })
            };
            if step.is_zero() {
                return Err(Trouble::Undefined);
            }
            let count = to_i64(&(&(&end - &last) / &step).floor()).ok_or(Trouble::TooLarge)?;
            if count > LONGEST_LIST {
                return Err(Trouble::TooLarge);
            }
            let mut value = last;
            for _ in 0..count {
                self.stop.check()?;
                value = &value + &step;
                if value != end {
                    found.push(number(value.clone()));
                }
            }
        }
        Ok(found)
    }

    fn call(
        &mut self,
        function: F,
        base: &Option<Box<Node>>,
        power: &Option<Box<Node>>,
        inputs: &[Node],
    ) -> Result<Out> {
        let nodes: Vec<&Node> = inputs.iter().collect();
        let mut function = function;
        let mut power = power.as_deref();
        let minus_one = |node: &Node| matches!(node, Node::Negative(inner) if matches!(&**inner, Node::Number(value, _) if value.is_one()));
        if power.is_some_and(minus_one)
            && let Some(inverse) = inverse(function)
        {
            function = inverse;
            power = None;
        }
        let result = match function {
            F::Gcd | F::Lcm | F::Min | F::Max | F::Mean | F::Median | F::Stdev | F::Total => {
                let mut items = Parts::default();
                for input in self.all(&nodes)? {
                    match input {
                        Out::One(x) => items.push(x),
                        Out::Many(list) => items.extend(list),
                    }
                }
                Out::One(self.of_list(function, items)?)
            }
            F::Mod | F::Choose | F::Permute => {
                if inputs.len() != 2 {
                    return Err(Trouble::Undefined);
                }
                let parts = self.all(&nodes)?;
                self.each(parts, |x| match function {
                    F::Mod => minus(
                        &x[0],
                        &product(vec![x[1].clone(), apply(Op::Floor, &over(&x[0], &x[1]))]),
                    ),
                    F::Choose => Arc::new(E::Pair(Two::Choose, x[0].clone(), x[1].clone())),
                    _ => Arc::new(E::Pair(Two::Permute, x[0].clone(), x[1].clone())),
                })
            }
            _ => {
                let base = match (function, base) {
                    (F::Log, Some(base)) => Some(self.one(base)?),
                    (F::Log, None) if inputs.len() == 2 => Some(self.one(&inputs[1])?),
                    (F::Log, None) => Some(whole(10)),
                    _ => None,
                };
                if inputs.len() != 1 && !(function == F::Log && inputs.len() == 2) {
                    return Err(Trouble::Undefined);
                }
                let input = self.node(nodes[0])?;
                let degrees = self.degrees;
                self.each(vec![input], |x| {
                    simple(function, &x[0], base.as_ref(), degrees)
                })
            }
        };
        match power {
            Some(power) => {
                let power = self.node(power)?;
                Ok(self.each(vec![result, power], |x| raise(&x[0], &x[1])))
            }
            None => Ok(result),
        }
    }

    fn of_list(&self, function: F, items: Parts) -> Result<X> {
        let count = items.len() as i64;
        if items.is_empty() {
            return if function == F::Total {
                Ok(whole(0))
            } else {
                Err(Trouble::Undefined)
            };
        }
        let mean = |items: &[X]| over(&sum(items.to_vec()), &whole(count));
        let free = items.iter().take_while(|_| !over_soon()).any(|x| {
            let mut letters = BTreeSet::new();
            x.letters(&mut letters);
            !letters.is_empty()
        });
        Ok(match function {
            F::Total => sum(items),
            F::Mean => mean(&items),
            F::Stdev => {
                if count < 2 {
                    return Err(Trouble::Undefined);
                }
                let middle = crate::tree::known(&mean(&items));
                let middle = if free { mean(&items) } else { middle };
                let squares: Parts = items
                    .iter()
                    .take_while(|_| !over_soon())
                    .map(|x| to_the(&minus(x, &middle), 2))
                    .collect();
                root(&over(&sum(squares), &whole(count - 1)), 2)
            }
            F::Gcd | F::Lcm => {
                let two = if function == F::Gcd {
                    Two::Gcd
                } else {
                    Two::Lcm
                };
                let start = Arc::new(E::Pair(two, items[0].clone(), items[0].clone()));
                items
                    .iter()
                    .skip(1)
                    .fold(start, |known, x| Arc::new(E::Pair(two, known, x.clone())))
            }
            F::Min | F::Max if free => {
                let sign = if function == F::Max { 1 } else { -1 };
                let half = number(Fraction::of(1, 2));
                let pair = |one: X, two: &X| {
                    let far = product(vec![whole(sign), apply(Op::Abs, &minus(&one, two))]);
                    product(vec![half.clone(), sum(vec![one, two.clone(), far])])
                };
                items.iter().skip(1).fold(items[0].clone(), pair)
            }
            F::Min | F::Max => {
                let mut best = items[0].clone();
                sign(&best, self.stop)?;
                for x in items.iter().skip(1) {
                    let higher = sign(&minus(x, &best), self.stop)?;
                    if higher == if function == F::Max { 1 } else { -1 } {
                        best = x.clone();
                    }
                }
                best
            }
            F::Median => {
                if free {
                    return Err(Trouble::Undefined);
                }
                let sorted: Parts =
                    crate::solve::sorted(items.into_iter().collect(), self.stop)?.into();
                let middle = sorted.len() / 2;
                if sorted.len() % 2 == 1 {
                    sorted[middle].clone()
                } else {
                    over(
                        &sum(vec![sorted[middle - 1].clone(), sorted[middle].clone()]),
                        &whole(2),
                    )
                }
            }
            _ => return Err(Trouble::Undefined),
        })
    }
}

fn raise(base: &X, exponent: &X) -> X {
    let e = matches!(&**base, E::Power(inner, one) if matches!(**inner, E::Euler) && matches!(&**one, E::Number(value) if value.is_one()));
    if e {
        exp(exponent)
    } else {
        crate::tree::power(base, exponent)
    }
}

fn inverse(function: F) -> Option<F> {
    Some(match function {
        F::Sin => F::Asin,
        F::Cos => F::Acos,
        F::Tan => F::Atan,
        F::Sec => F::Asec,
        F::Csc => F::Acsc,
        F::Cot => F::Acot,
        _ => return None,
    })
}

fn simple(function: F, x: &X, base: Option<&X>, degrees: bool) -> X {
    let circle = number(Fraction::of(1, 180));
    let to_radians = |x: &X| {
        if degrees {
            product(vec![x.clone(), circle.clone(), pi()])
        } else {
            x.clone()
        }
    };
    let from_radians = |x: X| {
        if degrees {
            product(vec![x, whole(180), to_the(&pi(), -1)])
        } else {
            x
        }
    };
    let turned = |op: Op| apply(op, &to_radians(x));
    let once = |x: &X| to_the(x, -1);
    match function {
        F::Sin => turned(Op::Sin),
        F::Cos => turned(Op::Cos),
        F::Tan => turned(Op::Tan),
        F::Sec => once(&turned(Op::Cos)),
        F::Csc => once(&turned(Op::Sin)),
        F::Cot => over(&turned(Op::Cos), &turned(Op::Sin)),
        F::Asin => from_radians(apply(Op::Asin, x)),
        F::Acos => from_radians(apply(Op::Acos, x)),
        F::Atan => from_radians(apply(Op::Atan, x)),
        F::Asec => from_radians(apply(Op::Acos, &once(x))),
        F::Acsc => from_radians(apply(Op::Asin, &once(x))),
        F::Acot => from_radians(minus(
            &product(vec![number(Fraction::of(1, 2)), pi()]),
            &apply(Op::Atan, x),
        )),
        F::Sinh => apply(Op::Sinh, x),
        F::Cosh => apply(Op::Cosh, x),
        F::Tanh => apply(Op::Tanh, x),
        F::Exp => exp(x),
        F::Ln => apply(Op::Ln, x),
        F::Log => over(
            &apply(Op::Ln, x),
            &apply(Op::Ln, base.unwrap_or(&whole(10))),
        ),
        F::Abs => apply(Op::Abs, x),
        F::Sign => apply(Op::Sign, x),
        F::Floor => apply(Op::Floor, x),
        F::Ceil => neg(&apply(Op::Floor, &neg(x))),
        F::Round => {
            let half = sum(vec![apply(Op::Abs, x), number(Fraction::of(1, 2))]);
            product(vec![apply(Op::Sign, x), apply(Op::Floor, &half)])
        }
        _ => x.clone(),
    }
}
