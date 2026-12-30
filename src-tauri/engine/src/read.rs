use crate::number::{Fraction, int, power};
use std::fmt::Write;
use std::sync::Arc;

pub type Name = Arc<str>;

/// Something is missing, such as a bracket or a number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Incomplete;

type Read<T> = Result<T, Incomplete>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Relation {
    Equal,
    Less,
    Greater,
    AtMost,
    AtLeast,
    Different,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Function {
    Sin,
    Cos,
    Tan,
    Sec,
    Csc,
    Cot,
    Asin,
    Acos,
    Atan,
    Asec,
    Acsc,
    Acot,
    Sinh,
    Cosh,
    Tanh,
    Exp,
    Ln,
    Log,
    Abs,
    Sign,
    Floor,
    Ceil,
    Round,
    Mod,
    Gcd,
    Lcm,
    Min,
    Max,
    Choose,
    Permute,
    Mean,
    Median,
    Stdev,
    Total,
}

use Function as F;

const WORDS: &[(&str, F)] = &[
    ("arcsin", F::Asin),
    ("arccos", F::Acos),
    ("arctan", F::Atan),
    ("arcsec", F::Asec),
    ("arccsc", F::Acsc),
    ("arccot", F::Acot),
    ("asin", F::Asin),
    ("acos", F::Acos),
    ("atan", F::Atan),
    ("sinh", F::Sinh),
    ("cosh", F::Cosh),
    ("tanh", F::Tanh),
    ("sin", F::Sin),
    ("cos", F::Cos),
    ("tan", F::Tan),
    ("sec", F::Sec),
    ("csc", F::Csc),
    ("cot", F::Cot),
    ("exp", F::Exp),
    ("ln", F::Ln),
    ("log", F::Log),
    ("abs", F::Abs),
    ("signum", F::Sign),
    ("sign", F::Sign),
    ("sgn", F::Sign),
    ("floor", F::Floor),
    ("ceiling", F::Ceil),
    ("ceil", F::Ceil),
    ("round", F::Round),
    ("mod", F::Mod),
    ("gcd", F::Gcd),
    ("lcm", F::Lcm),
    ("min", F::Min),
    ("max", F::Max),
    ("nCr", F::Choose),
    ("nPr", F::Permute),
    ("mean", F::Mean),
    ("median", F::Median),
    ("stdev", F::Stdev),
    ("total", F::Total),
];

const LETTERS: &[(&str, char)] = &[
    ("alpha", 'α'),
    ("beta", 'β'),
    ("gamma", 'γ'),
    ("Gamma", 'Γ'),
    ("delta", 'δ'),
    ("Delta", 'Δ'),
    ("varepsilon", 'ε'),
    ("epsilon", 'ϵ'),
    ("zeta", 'ζ'),
    ("eta", 'η'),
    ("vartheta", 'ϑ'),
    ("theta", 'θ'),
    ("Theta", 'Θ'),
    ("iota", 'ι'),
    ("kappa", 'κ'),
    ("lambda", 'λ'),
    ("Lambda", 'Λ'),
    ("mu", 'μ'),
    ("nu", 'ν'),
    ("xi", 'ξ'),
    ("Xi", 'Ξ'),
    ("varpi", 'ϖ'),
    ("pi", 'π'),
    ("Pi", 'Π'),
    ("varrho", 'ϱ'),
    ("rho", 'ρ'),
    ("varsigma", 'ς'),
    ("sigma", 'σ'),
    ("Sigma", 'Σ'),
    ("tau", 'τ'),
    ("upsilon", 'υ'),
    ("Upsilon", 'Υ'),
    ("varphi", 'φ'),
    ("phi", 'ϕ'),
    ("Phi", 'Φ'),
    ("chi", 'χ'),
    ("psi", 'ψ'),
    ("Psi", 'Ψ'),
    ("omega", 'ω'),
    ("Omega", 'Ω'),
    ("infinity", '∞'),
    ("infty", '∞'),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fold {
    Sum,
    Product,
}

#[derive(Clone, Debug, PartialEq)]
enum Token {
    Number(String),
    Letter(char),
    Word(F),
    Sign(char),
    Open(char),
    Close(char),
    Bar,
    Frac,
    Sqrt,
    Root(i64),
    NthRoot,
    Fold(Fold),
    Integral,
    Dots,
    Relation(Relation),
    Missing,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Node {
    Number(Fraction, String),
    Letter(Name),
    Pi,
    Tau,
    Euler,
    Imaginary,
    Infinity,
    Sum(Vec<(bool, Node)>),
    Negative(Box<Node>),
    /// The factors, each with true if it divides.
    Product(Vec<(Times, Node)>),
    Fraction(Box<Node>, Box<Node>),
    Power(Box<Node>, Box<Node>),
    Root(Option<Box<Node>>, Box<Node>),
    Group(Box<Node>),
    Points(Vec<Node>),
    Call {
        function: F,
        base: Option<Box<Node>>,
        power: Option<Box<Node>>,
        inputs: Vec<Node>,
        bare: bool,
    },
    Apply(Name, Vec<Node>),
    Factorial(Box<Node>),
    List(Vec<Node>),
    Dots,
    Fold {
        kind: Fold,
        name: Name,
        from: Box<Node>,
        to: Box<Node>,
        body: Box<Node>,
    },
    Integral {
        name: Name,
        from: Box<Node>,
        to: Box<Node>,
        body: Box<Node>,
    },
    Derivative {
        name: Name,
        body: Box<Node>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Times {
    Beside,
    Dot,
    Over,
}

/// One row as it was typed: its sides, and the relations between them.
#[derive(Clone, Debug, PartialEq)]
pub struct Statement {
    pub sides: Vec<Vec<Node>>,
    pub relations: Vec<Relation>,
    pub fraction: bool,
    /// The function that this row defines, with the names of its inputs.
    pub defines: Option<(Name, Vec<Name>)>,
}

/// How deeply brackets, roots, functions and signs can stand inside each other.
const DEEPEST: usize = 150;

fn raised(sign: char) -> Option<char> {
    let place = "⁰¹²³⁴⁵⁶⁷⁸⁹⁺⁻⁽⁾ⁿˣⁱ"
        .chars()
        .position(|known| known == sign)?;
    "0123456789+-()nxi".chars().nth(place)
}

fn lowered(sign: char) -> Option<char> {
    let place = "₀₁₂₃₄₅₆₇₈₉₊₋".chars().position(|known| known == sign)?;
    "0123456789+-".chars().nth(place)
}

fn ready_fraction(sign: char) -> Option<(i64, i64)> {
    Some(match sign {
        '½' => (1, 2),
        '⅓' => (1, 3),
        '⅔' => (2, 3),
        '¼' => (1, 4),
        '¾' => (3, 4),
        '⅕' => (1, 5),
        '⅖' => (2, 5),
        '⅗' => (3, 5),
        '⅘' => (4, 5),
        '⅙' => (1, 6),
        '⅚' => (5, 6),
        '⅐' => (1, 7),
        '⅛' => (1, 8),
        '⅜' => (3, 8),
        '⅝' => (5, 8),
        '⅞' => (7, 8),
        '⅑' => (1, 9),
        '⅒' => (1, 10),
        _ => return None,
    })
}

struct Scanner<'a> {
    text: &'a str,
    at: usize,
    /// Whether words without a backslash can name a function, as in pasted text.
    words: bool,
    tokens: Vec<Token>,
}

impl Scanner<'_> {
    fn rest(&self) -> &str {
        &self.text[self.at..]
    }

    fn next(&mut self) -> Option<char> {
        let sign = self.rest().chars().next()?;
        self.at += sign.len_utf8();
        Some(sign)
    }

    fn word(&mut self) -> String {
        let end = self
            .rest()
            .find(|sign: char| !sign.is_ascii_alphabetic())
            .unwrap_or(self.rest().len());
        let word = self.rest()[..end].to_string();
        self.at += end;
        word
    }

    fn skip_spaces(&mut self) {
        while self.rest().starts_with(|sign: char| sign.is_whitespace()) {
            self.next();
        }
    }

    fn group(&mut self) -> Read<String> {
        self.skip_spaces();
        if self.next() != Some('{') {
            return Err(Incomplete);
        }
        let mut depth = 1;
        let start = self.at;
        while let Some(sign) = self.next() {
            match sign {
                '{' => depth += 1,
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        return Ok(self.text[start..self.at - 1].to_string());
                    }
                }
                _ => {}
            }
        }
        Err(Incomplete)
    }

    fn put(&mut self, token: Token) {
        self.tokens.push(token);
    }

    fn wrapped(&mut self, parts: impl IntoIterator<Item = Token>) {
        self.put(Token::Open('{'));
        self.tokens.extend(parts);
        self.put(Token::Close('}'));
    }

    fn known_word(&mut self, word: &str) -> bool {
        if let Some((_, function)) = WORDS.iter().find(|(name, _)| *name == word) {
            self.put(Token::Word(*function));
        } else if let Some((_, letter)) = LETTERS.iter().find(|(name, _)| *name == word) {
            self.put(Token::Letter(*letter));
        } else {
            self.put(match word {
                "sqrt" => Token::Sqrt,
                "cbrt" => Token::Root(3),
                "nthroot" => Token::NthRoot,
                "sum" => Token::Fold(Fold::Sum),
                "prod" => Token::Fold(Fold::Product),
                "int" => Token::Integral,
                _ => return false,
            });
        }
        true
    }

    fn delimiter(&mut self, open: bool) -> Read<()> {
        self.skip_spaces();
        let mut sign = self.next().ok_or(Incomplete)?;
        if sign == '\\' {
            sign = match self.rest().chars().next() {
                Some(brace @ ('{' | '}')) => {
                    self.next();
                    if brace == '{' { '(' } else { ')' }
                }
                _ => match self.word().as_str() {
                    "vert" | "lvert" | "rvert" => '|',
                    "lbrack" => '[',
                    "rbrack" => ']',
                    "langle" | "lbrace" => '(',
                    "rangle" | "rbrace" => ')',
                    _ => return Err(Incomplete),
                },
            };
        }
        self.put(match (sign, open) {
            ('|', true) => Token::Open('|'),
            ('|', false) => Token::Close('|'),
            ('(' | '[', true) => Token::Open(sign),
            (')' | ']', false) => Token::Close(sign),
            _ => Token::Missing,
        });
        Ok(())
    }

    fn command(&mut self) -> Read<()> {
        if !self
            .rest()
            .starts_with(|sign: char| sign.is_ascii_alphabetic())
        {
            return match self.next() {
                Some('{') => {
                    self.put(Token::Open('('));
                    Ok(())
                }
                Some('}') => {
                    self.put(Token::Close(')'));
                    Ok(())
                }
                Some(',' | ';' | ':' | '!' | ' ') => Ok(()),
                _ => Err(Incomplete),
            };
        }
        let word = self.word();
        match word.as_str() {
            "left" => return self.delimiter(true),
            "right" => return self.delimiter(false),
            "frac" | "dfrac" | "tfrac" | "cfrac" => self.put(Token::Frac),
            "cdot" | "times" | "ast" | "cdotp" | "bullet" => self.put(Token::Sign('*')),
            "div" => self.put(Token::Sign('÷')),
            "le" | "leq" | "leqslant" => self.put(Token::Relation(Relation::AtMost)),
            "ge" | "geq" | "geqslant" => self.put(Token::Relation(Relation::AtLeast)),
            "ne" | "neq" => self.put(Token::Relation(Relation::Different)),
            "lt" => self.put(Token::Relation(Relation::Less)),
            "gt" => self.put(Token::Relation(Relation::Greater)),
            "ldots" | "dots" | "cdots" | "dotsc" => self.put(Token::Dots),
            "vert" | "mid" => self.put(Token::Bar),
            "lvert" => self.put(Token::Open('|')),
            "rvert" => self.put(Token::Close('|')),
            "lfloor" => self
                .tokens
                .extend([Token::Word(F::Floor), Token::Open('(')]),
            "lceil" => self.tokens.extend([Token::Word(F::Ceil), Token::Open('(')]),
            "rfloor" | "rceil" => self.put(Token::Close(')')),
            "quad" | "qquad" | "displaystyle" | "textstyle" | "limits" | "nolimits" => {}
            "big" | "Big" | "bigg" | "Bigg" | "bigl" | "bigr" | "Bigl" | "Bigr" | "biggl"
            | "biggr" => {}
            "operatorname" => {
                let name: String = self
                    .group()?
                    .chars()
                    .filter(|sign| sign.is_ascii_alphabetic())
                    .collect();
                if !self.known_word(&name) {
                    return Err(Incomplete);
                }
            }
            "text" | "mathrm" | "mathit" | "mathbf" | "mathsf" | "textit" | "textrm" => {
                let inner = self.group()?;
                if inner.contains('{') {
                    return Err(Incomplete);
                }
                self.tokens.extend(scan(&inner, true)?);
            }
            _ if self.known_word(&word) => {}
            _ => return Err(Incomplete),
        }
        Ok(())
    }

    fn letters(&mut self) {
        let run: String = self
            .rest()
            .chars()
            .take_while(char::is_ascii_alphabetic)
            .collect();
        if self.words {
            let known = WORDS.iter().map(|(name, _)| *name);
            let known = known.chain(LETTERS.iter().map(|(name, _)| *name));
            let known = known.chain(["sqrt", "cbrt", "nthroot", "sum", "prod", "int"]);
            let longest = known
                .filter(|name| run.starts_with(name))
                .max_by_key(|name| name.len());
            if let Some(name) = longest {
                self.at += name.len();
                self.known_word(name);
                return;
            }
        }
        if let Some(letter) = self.next() {
            self.put(Token::Letter(letter));
        }
    }

    fn scan(mut self) -> Read<Vec<Token>> {
        while let Some(sign) = self.rest().chars().next() {
            if sign.is_ascii_digit() || sign == '.' {
                if self.rest().starts_with("...") {
                    self.at += 3;
                    self.put(Token::Dots);
                    continue;
                }
                let end = self
                    .rest()
                    .find(|sign: char| !sign.is_ascii_digit() && sign != '.');
                let mut number = self.rest()[..end.unwrap_or(self.rest().len())].to_string();
                if let Some(dots) = number.find("...") {
                    number.truncate(dots);
                }
                self.at += number.len();
                if number.matches('.').count() > 1 || number == "." {
                    return Err(Incomplete);
                }
                self.put(Token::Number(number));
                continue;
            }
            if sign.is_ascii_alphabetic() {
                self.letters();
                continue;
            }
            self.next();
            if sign.is_whitespace()
                || matches!(
                    sign,
                    '\u{200b}' | '\u{2060}' | '\u{feff}' | '\u{2061}' | '\u{2062}' | '$'
                )
            {
                continue;
            }
            if raised(sign).is_some() || lowered(sign).is_some() {
                let up = raised(sign).is_some();
                let read = if up { raised } else { lowered };
                let mut inner = String::new();
                inner.extend(read(sign));
                while let Some(more) = self.rest().chars().next().and_then(read) {
                    inner.push(more);
                    self.next();
                }
                let inner = scan(&inner, false)?;
                self.put(Token::Sign(if up { '^' } else { '_' }));
                self.wrapped(inner);
                continue;
            }
            if let Some((top, bottom)) = ready_fraction(sign) {
                self.put(Token::Frac);
                self.wrapped([Token::Number(top.to_string())]);
                self.wrapped([Token::Number(bottom.to_string())]);
                continue;
            }
            let token = match sign {
                '\\' => {
                    self.command()?;
                    continue;
                }
                '+' | '/' | '!' | '^' | '_' | ',' | '÷' => Token::Sign(sign),
                '⁄' | '∕' => Token::Sign('/'),
                '*' if self.rest().starts_with('*') => {
                    self.next();
                    Token::Sign('^')
                }
                '-' | '−' | '–' | '—' | '‐' | '‑' => Token::Sign('-'),
                '*' | '·' | '⋅' | '∙' | '•' | '×' | '✕' | '∗' => Token::Sign('*'),
                '(' | '[' | '{' => Token::Open(sign),
                ')' | ']' | '}' => Token::Close(sign),
                '|' | '∣' => Token::Bar,
                '=' => Token::Relation(Relation::Equal),
                '<' | '>' => {
                    let or_equal = self.rest().starts_with('=');
                    if or_equal {
                        self.next();
                    }
                    Token::Relation(match (sign, or_equal) {
                        ('<', false) => Relation::Less,
                        ('<', true) => Relation::AtMost,
                        (_, false) => Relation::Greater,
                        _ => Relation::AtLeast,
                    })
                }
                '≤' | '⩽' | '≦' => Token::Relation(Relation::AtMost),
                '≥' | '⩾' | '≧' => Token::Relation(Relation::AtLeast),
                '≠' => Token::Relation(Relation::Different),
                '√' => Token::Root(2),
                '∛' => Token::Root(3),
                '∜' => Token::Root(4),
                '∫' => Token::Integral,
                '∑' => Token::Fold(Fold::Sum),
                '∏' => Token::Fold(Fold::Product),
                '…' | '⋯' => Token::Dots,
                '∞' => Token::Letter('∞'),
                'µ' => Token::Letter('μ'),
                _ if LETTERS.iter().any(|(_, letter)| *letter == sign) => Token::Letter(sign),
                _ => return Err(Incomplete),
            };
            self.put(token);
        }
        Ok(self.tokens)
    }
}

fn scan(text: &str, words: bool) -> Read<Vec<Token>> {
    Scanner {
        text,
        at: 0,
        words,
        tokens: Vec::new(),
    }
    .scan()
}

pub fn number(text: &str) -> Fraction {
    let (whole, part) = text.split_once('.').unwrap_or((text, ""));
    let digits = format!("{whole}{part}");
    let top = digits.parse().unwrap_or_else(|_| int(0));
    Fraction::new(top, power(&int(10), part.len() as u64))
}

/// What stands below and above a large sign: a number, a letter with its first number, and the last one.
type Limits = (Option<Node>, Option<(Name, Node)>, Option<Node>);

struct Reader<'a> {
    tokens: &'a [Token],
    at: usize,
    bars: usize,
    /// For each open integral, the letter after its d, once it was read.
    integrals: Vec<Option<Name>>,
    fraction: bool,
    depth: usize,
    functions: &'a dyn Fn(&str) -> bool,
}

impl Reader<'_> {
    fn look(&self) -> Option<&Token> {
        self.tokens.get(self.at)
    }

    fn take(&mut self, token: &Token) -> bool {
        let found = self.look() == Some(token);
        self.at += usize::from(found);
        found
    }

    fn need(&mut self, token: &Token) -> Read<()> {
        if self.take(token) {
            Ok(())
        } else {
            Err(Incomplete)
        }
    }

    fn finished_integral(&self) -> bool {
        matches!(self.integrals.last(), Some(Some(_)))
    }

    fn sum(&mut self) -> Read<Node> {
        let mut parts = Vec::new();
        let mut minus = false;
        loop {
            let mut signs = false;
            while let Some(Token::Sign(sign @ ('+' | '-'))) = self.look() {
                minus ^= *sign == '-';
                signs = true;
                self.at += 1;
            }
            if !parts.is_empty() && !signs {
                break;
            }
            parts.push((minus, self.product()?));
            minus = false;
            if self.finished_integral() || !matches!(self.look(), Some(Token::Sign('+' | '-'))) {
                break;
            }
        }
        Ok(match parts.len() {
            1 => {
                let (minus, node) = parts.remove(0);
                if minus {
                    Node::Negative(Box::new(node))
                } else {
                    node
                }
            }
            _ => Node::Sum(parts),
        })
    }

    fn starts_factor(&self) -> bool {
        match self.look() {
            Some(Token::Bar) => self.bars == 0,
            Some(
                Token::Number(_)
                | Token::Letter(_)
                | Token::Word(_)
                | Token::Open(_)
                | Token::Frac
                | Token::Sqrt
                | Token::Root(_)
                | Token::NthRoot
                | Token::Fold(_)
                | Token::Integral,
            ) => true,
            _ => false,
        }
    }

    fn product(&mut self) -> Read<Node> {
        let mut parts = vec![(Times::Dot, self.signed_factor()?)];
        while !self.finished_integral() {
            let times = match self.look() {
                Some(Token::Sign('*')) => Times::Dot,
                Some(Token::Sign('/' | '÷')) => Times::Over,
                _ if self.starts_factor() => {
                    let factor = self.factor()?;
                    parts.push((Times::Beside, factor));
                    continue;
                }
                _ => break,
            };
            let slash = self.look() == Some(&Token::Sign('/'));
            self.fraction |= slash;
            self.at += 1;
            let above = matches!(parts.last(), Some((_, Node::Number(..))));
            let factor = self.signed_factor()?;
            let factor = if slash {
                self.below(above, factor)?
            } else {
                factor
            };
            parts.push((times, factor));
        }
        Ok(if parts.len() == 1 {
            parts.remove(0).1
        } else {
            Node::Product(parts)
        })
    }

    /// In a written b/2a, both 2 and a stand below. In 1/2x, x stands beside the fraction.
    fn below(&mut self, number_above: bool, first: Node) -> Read<Node> {
        let numbers = number_above && matches!(first, Node::Number(..));
        let mut parts = vec![(Times::Dot, first)];
        while !self.finished_integral()
            && match self.look() {
                Some(Token::Letter('d')) => false,
                Some(Token::Letter(letter)) => !numbers || *letter == 'π' || parts.len() > 1,
                _ => false,
            }
        {
            let factor = self.factor()?;
            parts.push((Times::Beside, factor));
        }
        Ok(if parts.len() == 1 {
            parts.remove(0).1
        } else {
            Node::Product(parts)
        })
    }

    fn signed_factor(&mut self) -> Read<Node> {
        self.nested(Self::signed_factor_inside)
    }

    fn signed_factor_inside(&mut self) -> Read<Node> {
        if self.take(&Token::Sign('-')) {
            return Ok(Node::Negative(Box::new(self.signed_factor()?)));
        }
        if self.take(&Token::Sign('+')) {
            return self.signed_factor();
        }
        self.factor()
    }

    fn factor(&mut self) -> Read<Node> {
        let first = self.first()?;
        self.after(first)
    }

    fn after(&mut self, mut node: Node) -> Read<Node> {
        loop {
            if self.take(&Token::Sign('!')) {
                node = Node::Factorial(Box::new(node));
            } else if self.take(&Token::Sign('^')) {
                let exponent = self.script()?;
                node = Node::Power(Box::new(node), Box::new(exponent));
            } else {
                return Ok(node);
            }
        }
    }

    /// What stands above or below: a group, or one sign as in LaTeX.
    fn script(&mut self) -> Read<Node> {
        self.nested(Self::script_inside)
    }

    /// Every way into itself leads through here, so no input can nest without an end.
    fn nested(&mut self, read: impl FnOnce(&mut Self) -> Read<Node>) -> Read<Node> {
        if self.depth >= DEEPEST {
            return Err(Incomplete);
        }
        self.depth += 1;
        let result = read(self);
        self.depth -= 1;
        result
    }

    fn script_inside(&mut self) -> Read<Node> {
        if self.take(&Token::Open('{')) {
            let node = self.sum()?;
            self.need(&Token::Close('}'))?;
            return Ok(node);
        }
        if self.take(&Token::Sign('-')) {
            return Ok(Node::Negative(Box::new(self.script()?)));
        }
        let first = self.first()?;
        if self.take(&Token::Sign('^')) {
            let exponent = self.script()?;
            return Ok(Node::Power(Box::new(first), Box::new(exponent)));
        }
        Ok(first)
    }

    fn group(&mut self) -> Read<Node> {
        self.need(&Token::Open('{'))?;
        let node = self.sum()?;
        self.need(&Token::Close('}'))?;
        Ok(node)
    }

    fn name(&mut self, letter: char) -> Read<Name> {
        let mut name = letter.to_string();
        if self.take(&Token::Sign('_')) {
            let mut index = String::new();
            let grouped = self.take(&Token::Open('{'));
            loop {
                match self.look() {
                    Some(Token::Number(number)) => index.push_str(number),
                    Some(Token::Letter(letter)) => index.push(*letter),
                    Some(Token::Word(function)) => {
                        let word = WORDS.iter().find(|(_, known)| known == function);
                        index.push_str(word.map_or("", |(word, _)| *word));
                    }
                    Some(Token::Sign(',')) if grouped => index.push(','),
                    _ => break,
                }
                self.at += 1;
                if !grouped {
                    break;
                }
            }
            if grouped {
                self.need(&Token::Close('}'))?;
            }
            if index.is_empty() {
                return Err(Incomplete);
            }
            let _ = write!(name, "_{index}");
        }
        Ok(name.into())
    }

    fn inputs(&mut self, close: char) -> Read<Vec<Node>> {
        let bars = std::mem::take(&mut self.bars);
        let mut inputs = vec![self.item()?];
        while self.take(&Token::Sign(',')) {
            inputs.push(self.item()?);
        }
        self.bars = bars;
        self.need(&Token::Close(close))?;
        Ok(inputs)
    }

    fn item(&mut self) -> Read<Node> {
        if self.take(&Token::Dots) {
            Ok(Node::Dots)
        } else {
            self.sum()
        }
    }

    fn first(&mut self) -> Read<Node> {
        self.nested(Self::first_inside)
    }

    fn first_inside(&mut self) -> Read<Node> {
        let token = self.look().cloned().ok_or(Incomplete)?;
        self.at += 1;
        match token {
            Token::Number(text) => Ok(Node::Number(number(&text), text)),
            Token::Letter('π') => Ok(Node::Pi),
            Token::Letter('τ') => Ok(Node::Tau),
            Token::Letter('∞') => Ok(Node::Infinity),
            Token::Letter('d') if self.differential() => {
                Ok(Node::Number(Fraction::one(), String::new()))
            }
            Token::Letter(letter @ ('e' | 'i')) if self.look() != Some(&Token::Sign('_')) => {
                Ok(if letter == 'e' {
                    Node::Euler
                } else {
                    Node::Imaginary
                })
            }
            Token::Letter(letter) => {
                let name = self.name(letter)?;
                if (self.functions)(&name) && self.take(&Token::Open('(')) {
                    return Ok(Node::Apply(name, self.inputs(')')?));
                }
                Ok(Node::Letter(name))
            }
            Token::Open('{') => {
                let node = self.sum()?;
                self.need(&Token::Close('}'))?;
                Ok(Node::Group(Box::new(node)))
            }
            Token::Open('(') => {
                let mut inputs = self.inputs(')')?;
                Ok(if inputs.len() == 1 {
                    Node::Group(Box::new(inputs.remove(0)))
                } else {
                    Node::Points(inputs)
                })
            }
            Token::Open('[') => {
                if self.take(&Token::Close(']')) {
                    return Ok(Node::List(Vec::new()));
                }
                Ok(Node::List(self.inputs(']')?))
            }
            Token::Open(_) => {
                let mut inputs = self.inputs('|')?;
                if inputs.len() > 1 {
                    return Err(Incomplete);
                }
                Ok(call(F::Abs, vec![inputs.remove(0)]))
            }
            Token::Bar => {
                self.bars += 1;
                let node = self.sum()?;
                self.need(&Token::Bar)?;
                self.bars -= 1;
                Ok(call(F::Abs, vec![node]))
            }
            Token::Frac => self.fraction(),
            Token::Sqrt => self.root(),
            Token::Root(n) => {
                let degree =
                    (n != 2).then(|| Box::new(Node::Number(Fraction::whole(n), n.to_string())));
                let inner = self.root_body()?;
                Ok(Node::Root(degree, Box::new(inner)))
            }
            Token::NthRoot => {
                self.need(&Token::Open('('))?;
                let mut inputs = self.inputs(')')?;
                if inputs.len() != 2 {
                    return Err(Incomplete);
                }
                let degree = inputs.pop().map(Box::new);
                Ok(Node::Root(degree, Box::new(inputs.remove(0))))
            }
            Token::Word(function) => self.call(function),
            Token::Fold(kind) => self.fold(kind),
            Token::Integral => self.integral(),
            _ => Err(Incomplete),
        }
    }

    /// The d of an integral belongs to the letter after it.
    fn differential(&mut self) -> bool {
        if !matches!(self.integrals.last(), Some(None)) {
            return false;
        }
        let Some(Token::Letter(letter)) = self.look().cloned() else {
            return false;
        };
        self.at += 1;
        let Ok(name) = self.name(letter) else {
            return false;
        };
        if let Some(last) = self.integrals.last_mut() {
            *last = Some(name);
        }
        true
    }

    fn fraction(&mut self) -> Read<Node> {
        if self.tokens.get(self.at..self.at + 5).is_some_and(|next| {
            next[..5]
                == [
                    Token::Open('{'),
                    Token::Letter('d'),
                    Token::Close('}'),
                    Token::Open('{'),
                    Token::Letter('d'),
                ]
        }) && let Some(Token::Letter(letter)) = self.tokens.get(self.at + 5).cloned()
        {
            self.at += 6;
            let name = self.name(letter)?;
            self.need(&Token::Close('}'))?;
            let body = Box::new(self.product()?);
            return Ok(Node::Derivative { name, body });
        }
        self.fraction = true;
        let top = self.fraction_part()?;
        let bottom = if self.finished_integral() {
            let name = self.integrals.pop().flatten();
            self.integrals.push(None);
            let bottom = self.fraction_part();
            if let Some(last) = self.integrals.last_mut() {
                *last = name;
            }
            bottom?
        } else {
            self.fraction_part()?
        };
        Ok(Node::Fraction(Box::new(top), Box::new(bottom)))
    }

    fn fraction_part(&mut self) -> Read<Node> {
        if self.look() == Some(&Token::Open('{')) {
            self.group()
        } else {
            self.first()
        }
    }

    fn root(&mut self) -> Read<Node> {
        let mut degree = None;
        if self.take(&Token::Open('[')) {
            degree = Some(Box::new(self.sum()?));
            self.need(&Token::Close(']'))?;
        }
        let inner = self.root_body()?;
        Ok(Node::Root(degree, Box::new(inner)))
    }

    fn root_body(&mut self) -> Read<Node> {
        if self.look() == Some(&Token::Open('{')) {
            return self.group();
        }
        if self.take(&Token::Open('(')) {
            let mut inputs = self.inputs(')')?;
            return if inputs.len() == 1 {
                Ok(inputs.remove(0))
            } else {
                Err(Incomplete)
            };
        }
        self.first()
    }

    fn call(&mut self, function: F) -> Read<Node> {
        let (mut base, mut power) = (None, None);
        loop {
            if function == F::Log && base.is_none() && self.take(&Token::Sign('_')) {
                base = Some(Box::new(self.script()?));
            } else if power.is_none() && self.take(&Token::Sign('^')) {
                power = Some(Box::new(self.script()?));
            } else {
                break;
            }
        }
        if self.take(&Token::Open('(')) {
            let inputs = self.inputs(')')?;
            return Ok(Node::Call {
                function,
                base,
                power,
                inputs,
                bare: false,
            });
        }
        if self.look() == Some(&Token::Open('{')) {
            let inputs = vec![self.group()?];
            return Ok(Node::Call {
                function,
                base,
                power,
                inputs,
                bare: false,
            });
        }
        let mut parts = Vec::new();
        if self.take(&Token::Sign('-')) {
            let inner = self.bare_input()?;
            parts.push(Node::Negative(Box::new(inner)));
        } else {
            parts.push(self.bare_input()?);
        }
        let input = parts.remove(0);
        Ok(Node::Call {
            function,
            base,
            power,
            inputs: vec![input],
            bare: true,
        })
    }

    /// Without brackets, a function takes the factors that stand directly beside each other.
    fn bare_input(&mut self) -> Read<Node> {
        let mut parts = Vec::new();
        while self.starts_factor() && !self.finished_integral() {
            if matches!(
                self.look(),
                Some(Token::Word(_) | Token::Fold(_) | Token::Integral)
            ) {
                if parts.is_empty() {
                    return self.factor();
                }
                break;
            }
            if self.starts_differential() {
                break;
            }
            parts.push((Times::Beside, self.factor()?));
        }
        match parts.len() {
            0 => Err(Incomplete),
            1 => Ok(parts.remove(0).1),
            _ => Ok(Node::Product(parts)),
        }
    }

    fn starts_differential(&self) -> bool {
        matches!(self.integrals.last(), Some(None))
            && self.look() == Some(&Token::Letter('d'))
            && matches!(self.tokens.get(self.at + 1), Some(Token::Letter(_)))
    }

    fn limits(&mut self) -> Read<Limits> {
        let (mut from, mut named, mut to) = (None, None, None);
        loop {
            if from.is_none() && named.is_none() && self.take(&Token::Sign('_')) {
                if !self.take(&Token::Open('{')) {
                    from = Some(self.first()?);
                    continue;
                }
                if let (Some(Token::Letter(letter)), start) = (self.look().cloned(), self.at) {
                    self.at += 1;
                    let name = self.name(letter)?;
                    if self.take(&Token::Relation(Relation::Equal)) {
                        named = Some((name, self.sum()?));
                        self.need(&Token::Close('}'))?;
                        continue;
                    }
                    self.at = start;
                }
                from = Some(self.sum()?);
                self.need(&Token::Close('}'))?;
            } else if to.is_none() && self.take(&Token::Sign('^')) {
                to = Some(self.script()?);
            } else {
                return Ok((from, named, to));
            }
        }
    }

    fn fold(&mut self, kind: Fold) -> Read<Node> {
        let (_, named, to) = self.limits()?;
        let (name, from) = named.ok_or(Incomplete)?;
        let to = Box::new(to.ok_or(Incomplete)?);
        let body = Box::new(self.product()?);
        Ok(Node::Fold {
            kind,
            name,
            from: Box::new(from),
            to,
            body,
        })
    }

    fn integral(&mut self) -> Read<Node> {
        let (from, _, to) = self.limits()?;
        let (from, to) = (from.ok_or(Incomplete)?, to.ok_or(Incomplete)?);
        self.integrals.push(None);
        let body = self.sum();
        let name = self.integrals.pop().flatten();
        let (body, name) = (body?, name.ok_or(Incomplete)?);
        Ok(Node::Integral {
            name,
            from: Box::new(from),
            to: Box::new(to),
            body: Box::new(body),
        })
    }
}

pub fn call(function: F, inputs: Vec<Node>) -> Node {
    Node::Call {
        function,
        base: None,
        power: None,
        inputs,
        bare: false,
    }
}

/// A row such as f(x, y) = … defines a function.
fn definition(tokens: &[Token]) -> Option<((Name, Vec<Name>), usize)> {
    let none = |_: &str| false;
    let mut reader = Reader {
        tokens,
        at: 0,
        bars: 0,
        integrals: Vec::new(),
        fraction: false,
        depth: 0,
        functions: &none,
    };
    let letter = |reader: &mut Reader| match reader.look().cloned() {
        Some(Token::Letter(letter)) if !matches!(letter, 'π' | 'τ' | '∞' | 'e' | 'i') => {
            reader.at += 1;
            reader.name(letter).ok()
        }
        _ => None,
    };
    let name = letter(&mut reader)?;
    if matches!(&*name, "x" | "y") || !reader.take(&Token::Open('(')) {
        return None;
    }
    let mut inputs = vec![letter(&mut reader)?];
    while reader.take(&Token::Sign(',')) {
        inputs.push(letter(&mut reader)?);
    }
    let different = inputs
        .iter()
        .enumerate()
        .all(|(place, name)| !inputs[..place].contains(name));
    let found = different
        && reader.take(&Token::Close(')'))
        && reader.take(&Token::Relation(Relation::Equal));
    found.then_some(((name, inputs), reader.at))
}

/// Reads one row. The names of the functions that rows above define decide what f(x) means.
pub fn read(text: &str, functions: &dyn Fn(&str) -> bool) -> Read<Option<Statement>> {
    statement(&scan(text, false)?, functions)
}

fn statement(tokens: &[Token], functions: &dyn Fn(&str) -> bool) -> Read<Option<Statement>> {
    if tokens.is_empty() {
        return Ok(None);
    }
    let (defines, start) =
        definition(tokens).map_or((None, 0), |(defines, start)| (Some(defines), start));
    let mut reader = Reader {
        tokens,
        at: start,
        bars: 0,
        integrals: Vec::new(),
        fraction: false,
        depth: 0,
        functions,
    };
    let (mut sides, mut relations) = (Vec::new(), Vec::new());
    loop {
        let mut side = vec![reader.sum()?];
        while reader.take(&Token::Sign(',')) {
            side.push(reader.sum()?);
        }
        sides.push(side);
        match reader.look() {
            Some(Token::Relation(relation)) => {
                relations.push(*relation);
                reader.at += 1;
            }
            None => break,
            _ => return Err(Incomplete),
        }
    }
    Ok(Some(Statement {
        sides,
        relations,
        fraction: reader.fraction,
        defines,
    }))
}

const PLUS: u8 = 1;
const TIMES: u8 = 2;
const BESIDE: u8 = 3;
const ABOVE: u8 = 4;

impl Node {
    fn rank(&self) -> u8 {
        match self {
            Self::Sum(_) | Self::Negative(_) => PLUS,
            Self::Product(_)
            | Self::Fold { .. }
            | Self::Integral { .. }
            | Self::Derivative { .. } => TIMES,
            Self::Call { .. } | Self::Fraction(..) | Self::Power(..) | Self::Factorial(_) => BESIDE,
            _ => ABOVE,
        }
    }

    fn put_as(&self, rank: u8, out: &mut String) {
        if self.rank() < rank {
            out.push_str("\\left(");
            self.put(out);
            out.push_str("\\right)");
        } else {
            self.put(out);
        }
    }

    fn put_list(nodes: &[Self], out: &mut String) {
        for (place, node) in nodes.iter().enumerate() {
            if place > 0 {
                out.push(',');
            }
            node.put(out);
        }
    }

    fn put_name(name: &str, out: &mut String) {
        let (letter, index) = name
            .split_once('_')
            .map_or((name, None), |(letter, index)| (letter, Some(index)));
        match LETTERS
            .iter()
            .find(|(_, known)| known.to_string() == letter)
        {
            Some((word, _)) => {
                let _ = write!(out, "\\{word} ");
            }
            None => out.push_str(letter),
        }
        if let Some(index) = index {
            let _ = write!(out, "_{{{index}}}");
        }
    }

    /// Writes the node as LaTeX that MathQuill understands.
    fn put(&self, out: &mut String) {
        match self {
            Self::Number(_, text) => out.push_str(text),
            Self::Letter(name) => Self::put_name(name, out),
            Self::Pi => out.push_str("\\pi "),
            Self::Tau => out.push_str("\\tau "),
            Self::Euler => out.push('e'),
            Self::Imaginary => out.push('i'),
            Self::Infinity => out.push_str("\\infty "),
            Self::Sum(parts) => {
                for (place, (minus, node)) in parts.iter().enumerate() {
                    if *minus {
                        out.push('-');
                    } else if place > 0 {
                        out.push('+');
                    }
                    node.put_as(TIMES, out);
                }
            }
            Self::Negative(node) => {
                out.push('-');
                node.put_as(TIMES, out);
            }
            Self::Product(parts) => put_product(parts, out),
            Self::Fraction(top, bottom) => {
                out.push_str("\\frac{");
                top.put(out);
                out.push_str("}{");
                bottom.put(out);
                out.push('}');
            }
            Self::Power(base, exponent) => {
                base.put_as(ABOVE, out);
                out.push_str("^{");
                exponent.put(out);
                out.push('}');
            }
            Self::Root(degree, inner) => {
                out.push_str("\\sqrt");
                if let Some(degree) = degree {
                    out.push('[');
                    degree.put(out);
                    out.push(']');
                }
                out.push('{');
                inner.put(out);
                out.push('}');
            }
            Self::Group(inner) => {
                out.push_str("\\left(");
                inner.put(out);
                out.push_str("\\right)");
            }
            Self::Points(nodes) => {
                out.push_str("\\left(");
                Self::put_list(nodes, out);
                out.push_str("\\right)");
            }
            Self::Call {
                function: F::Abs,
                inputs,
                ..
            } => {
                out.push_str("\\left|");
                Self::put_list(inputs, out);
                out.push_str("\\right|");
            }
            Self::Call {
                function,
                base,
                power,
                inputs,
                bare,
            } => {
                let word = WORDS
                    .iter()
                    .find(|(_, known)| known == function)
                    .map_or("", |(word, _)| *word);
                let own = matches!(
                    function,
                    F::Sin
                        | F::Cos
                        | F::Tan
                        | F::Sec
                        | F::Csc
                        | F::Cot
                        | F::Asin
                        | F::Acos
                        | F::Atan
                        | F::Sinh
                        | F::Cosh
                        | F::Tanh
                        | F::Exp
                        | F::Ln
                        | F::Log
                );
                let _ = if own {
                    write!(out, "\\{word}")
                } else {
                    write!(out, "\\operatorname{{{word}}}")
                };
                if let Some(base) = base {
                    out.push_str("_{");
                    base.put(out);
                    out.push('}');
                }
                if let Some(power) = power {
                    out.push_str("^{");
                    power.put(out);
                    out.push('}');
                }
                if *bare {
                    out.push(' ');
                    Self::put_list(inputs, out);
                } else {
                    out.push_str("\\left(");
                    Self::put_list(inputs, out);
                    out.push_str("\\right)");
                }
            }
            Self::Apply(name, inputs) => {
                Self::put_name(name, out);
                out.push_str("\\left(");
                Self::put_list(inputs, out);
                out.push_str("\\right)");
            }
            Self::Factorial(node) => {
                node.put_as(ABOVE, out);
                out.push('!');
            }
            Self::List(nodes) => {
                out.push_str("\\left[");
                Self::put_list(nodes, out);
                out.push_str("\\right]");
            }
            Self::Dots => out.push_str("..."),
            Self::Fold {
                kind,
                name,
                from,
                to,
                body,
            } => {
                out.push_str(if *kind == Fold::Sum {
                    "\\sum_{"
                } else {
                    "\\prod_{"
                });
                Self::put_name(name, out);
                out.push('=');
                from.put(out);
                out.push_str("}^{");
                to.put(out);
                out.push('}');
                body.put_as(TIMES, out);
            }
            Self::Integral {
                name,
                from,
                to,
                body,
            } => {
                out.push_str("\\int_{");
                from.put(out);
                out.push_str("}^{");
                to.put(out);
                out.push('}');
                body.put_as(PLUS, out);
                out.push('d');
                Self::put_name(name, out);
            }
            Self::Derivative { name, body } => {
                out.push_str("\\frac{d}{d");
                Self::put_name(name, out);
                out.push('}');
                body.put_as(TIMES, out);
            }
        }
    }
}

fn put_product(parts: &[(Times, Node)], out: &mut String) {
    let mut done = String::new();
    for (times, node) in parts {
        match times {
            Times::Over => {
                let inner = match node {
                    Node::Group(inner) => inner,
                    other => other,
                };
                let mut bottom = String::new();
                inner.put(&mut bottom);
                let top = done
                    .strip_prefix("\\left(")
                    .and_then(|rest| rest.strip_suffix("\\right)"));
                let top = top
                    .filter(|rest| !rest.contains("\\left("))
                    .unwrap_or(&done)
                    .to_string();
                done = format!("\\frac{{{top}}}{{{bottom}}}");
            }
            Times::Dot if !done.is_empty() => {
                done.push_str("\\cdot ");
                node.put_as(BESIDE, &mut done);
            }
            _ => node.put_as(BESIDE, &mut done),
        }
    }
    out.push_str(&done);
}

/// Pasted lines as LaTeX, one for each row. A line that cannot be read stays as it is, sign by sign.
pub fn paste(text: &str) -> Vec<String> {
    let lines = text.lines().map(str::trim).filter(|line| !line.is_empty());
    lines
        .map(|line| pasted_line(line).unwrap_or_else(|| signs(line)))
        .collect()
}

fn pasted_line(line: &str) -> Option<String> {
    let line = line
        .trim_matches('$')
        .trim_start_matches("\\[")
        .trim_end_matches("\\]");
    let line = line.trim_start_matches("\\(").trim_end_matches("\\)");
    let line = without_end(line);
    let tokens = scan(line, true).ok()?;
    let found = definition(&tokens).map(|((name, _), _)| name);
    let statement = statement(&tokens, &|name| Some(name) == found.as_deref()).ok()??;
    let mut out = String::new();
    if let Some((name, inputs)) = &statement.defines {
        let inputs = inputs.iter().cloned().map(Node::Letter).collect();
        Node::Apply(name.clone(), inputs).put(&mut out);
        out.push('=');
    }
    for (place, side) in statement.sides.iter().enumerate() {
        if place > 0 {
            out.push_str(match statement.relations[place - 1] {
                Relation::Equal => "=",
                Relation::Less => "<",
                Relation::Greater => ">",
                Relation::AtMost => "\\le ",
                Relation::AtLeast => "\\ge ",
                Relation::Different => "\\ne ",
            });
        }
        Node::put_list(side, &mut out);
    }
    Some(out)
}

/// Signs of other scripts and pages, as LaTeX writes them.
const SIGNS: &[(char, &str)] = &[
    ('−', "-"),
    ('–', "-"),
    ('—', "-"),
    ('±', "\\pm "),
    ('∓', "\\mp "),
    ('·', "\\cdot "),
    ('⋅', "\\cdot "),
    ('∙', "\\cdot "),
    ('*', "\\cdot "),
    ('×', "\\times "),
    ('÷', "\\div "),
    ('≤', "\\le "),
    ('≥', "\\ge "),
    ('≠', "\\ne "),
    ('≈', "\\approx "),
    ('∈', "\\in "),
    ('⇒', "\\Rightarrow "),
    ('→', "\\to "),
    ('∞', "\\infty "),
    ('∑', "\\sum "),
    ('∏', "\\prod "),
    ('∫', "\\int "),
    ('′', "'"),
    ('″', "''"),
    ('⁄', "/"),
];

/// Commands that change nothing in what a line shows.
const SILENT: &[&str] = &[
    "left",
    "right",
    "displaystyle",
    "textstyle",
    "operatorname",
    "text",
    "mathrm",
    "mathit",
    "mathbf",
    "mathsf",
    "mathbb",
    "mathcal",
    "textit",
    "textrm",
    "limits",
    "nolimits",
    "quad",
    "qquad",
    "big",
    "Big",
    "bigg",
    "Bigg",
];

/// Commands that have no meaning for the engine, but a sign of their own.
const SHOWN: &[&str] = &[
    "ldots",
    "cdots",
    "dots",
    "partial",
    "nabla",
    "forall",
    "exists",
    "cup",
    "cap",
    "subset",
    "equiv",
    "sim",
    "cong",
    "rightarrow",
    "leftarrow",
    "Leftrightarrow",
    "circ",
    "angle",
    "lim",
    "infin",
];

fn has_sign(word: &str) -> bool {
    SHOWN.contains(&word)
        || WORDS.iter().any(|(name, _)| *name == word)
        || LETTERS.iter().any(|(name, _)| *name == word)
        || SIGNS
            .iter()
            .any(|(_, latex)| latex.trim_start_matches('\\').trim_end() == word)
}

/// A line that cannot be calculated, shown with every sign that it has.
fn signs(line: &str) -> String {
    let mut out = String::new();
    let mut rest = line.trim_matches('$').chars().peekable();
    while let Some(sign) = rest.next() {
        match sign {
            '\\' => {
                let mut word = String::new();
                while let Some(letter) = rest.next_if(char::is_ascii_alphabetic) {
                    word.push(letter);
                }
                match word.as_str() {
                    "" => {
                        if let Some(brace) = rest.next_if(|sign| matches!(sign, '{' | '}')) {
                            out.push(if brace == '{' { '(' } else { ')' });
                        } else {
                            rest.next();
                        }
                    }
                    "dfrac" | "tfrac" | "cfrac" => out.push_str("\\frac"),
                    "neq" | "leq" | "geq" => {
                        let _ = write!(out, "\\{} ", &word[..2]);
                    }
                    "frac" | "sqrt" => {
                        let _ = write!(out, "\\{word}");
                    }
                    word if SILENT.contains(&word) || word.starts_with("math") => {}
                    word if has_sign(word) => {
                        let _ = write!(out, "\\{word} ");
                    }
                    word => out.push_str(word),
                }
            }
            '√' => out.push_str(&root_of(&mut rest)),
            '%' | '$' | '&' | '\u{2061}' | '\u{2062}' | '\u{2063}' => {}
            _ => {
                if let Some((_, latex)) = SIGNS.iter().find(|(known, _)| *known == sign) {
                    out.push_str(latex);
                } else if let Some(digit) = raised(sign) {
                    let _ = write!(out, "^{{{digit}}}");
                } else if let Some((name, _)) = LETTERS.iter().find(|(_, letter)| *letter == sign) {
                    let _ = write!(out, "\\{name} ");
                } else {
                    out.push(sign);
                }
            }
        }
    }
    let mut depth = 0i32;
    let closed = out.chars().all(|sign| {
        depth += i32::from(sign == '{') - i32::from(sign == '}');
        depth >= 0
    });
    if closed && depth == 0 {
        out
    } else {
        out.replace(['{', '}'], "")
            .replace("\\frac", "")
            .replace("\\sqrt", "")
    }
}

/// The bracket or the number behind a root sign.
fn root_of(rest: &mut std::iter::Peekable<std::str::Chars>) -> String {
    let mut inside = String::new();
    if rest.next_if(|sign| matches!(sign, '(' | '[')).is_some() {
        let mut depth = 1;
        for sign in rest.by_ref() {
            depth += i32::from(matches!(sign, '(' | '[')) - i32::from(matches!(sign, ')' | ']'));
            if depth == 0 {
                break;
            }
            inside.push(sign);
        }
    } else {
        while let Some(sign) = rest.next_if(|sign| sign.is_alphanumeric() || *sign == '.') {
            inside.push(sign);
        }
    }
    format!("\\sqrt{{{}}}", signs(&inside))
}

/// Without the comma or the point that ends a formula in a text.
fn without_end(mut line: &str) -> &str {
    while let Some(shorter) = line.strip_suffix([',', ';', '.', ' ']) {
        if line.ends_with("..") {
            break;
        }
        line = shorter.strip_suffix('\\').unwrap_or(shorter);
    }
    line
}

#[cfg(test)]
mod tests {
    use super::*;

    fn latex(text: &str) -> String {
        paste(text).join(" ; ")
    }

    #[test]
    fn pasted_text_becomes_mathematics_mr12() {
        for (text, wanted) in [
            ("5/6 + √2", "\\frac{5}{6}+\\sqrt{2}"),
            ("x² − 9 = 0", "x^{2}-9=0"),
            ("12 · 9.81", "12\\cdot 9.81"),
            ("2^10", "2^{10}"),
            ("sqrt(x+1) <= 3", "\\sqrt{x+1}\\le 3"),
            ("\\frac{1}{2}x^2", "\\frac{1}{2}x^{2}"),
            ("$x=\\frac{-b\\pm 1}{2}$", "x=\\frac{-b\\pm  1}{2}"),
            ("x² + x − 6 = 0 ,", "x^{2}+x-6=0"),
            (
                "x = (−b ± √(b² − 4ac))/2a.",
                "x = (-b \\pm  \\sqrt{b^{2} - 4ac})/2a.",
            ),
            ("b/2a", "\\frac{b}{2a}"),
            ("β⁴/α²β²", "\\frac{\\beta ^{4}}{\\alpha ^{2}\\beta ^{2}}"),
            ("1/2x + 3/4y", "\\frac{1}{2}x+\\frac{3}{4}y"),
            ("1/2π", "\\frac{1}{2\\pi }"),
            (
                "bx/a + (x+1)/2(y+1)",
                "\\frac{bx}{a}+\\frac{x+1}{2}\\left(y+1\\right)",
            ),
            ("(x+1)/(x-1)", "\\frac{x+1}{x-1}"),
            ("sin(2x)=½", "\\sin\\left(2x\\right)=\\frac{1}{2}"),
            ("f(x) = x^2 - 4", "f\\left(x\\right)=x^{2}-4"),
            ("a\nb", "a ; b"),
            ("3 × 4 ÷ 2", "\\frac{3\\cdot 4}{2}"),
            ("v_0 = 5", "v_{0}=5"),
            ("|x-1| ≤ 2", "\\left|x-1\\right|\\le 2"),
            ("10⁻³", "10^{-3}"),
            ("2**3", "2^{3}"),
            ("[1, 2, ..., 9]", "\\left[1,2,...,9\\right]"),
        ] {
            assert_eq!(latex(text), wanted, "{text}");
        }
    }

    #[test]
    fn unfinished_input_is_incomplete_mr37() {
        for text in [
            "4+\\left(7-2\\right.",
            "3\\cdot -",
            "\\sin",
            "2+",
            "x=",
            "\\frac{1}{}",
            "\\sqrt{}",
            "x^{}",
            "1..2",
            "\\int_{0}^{1}x",
            "\\sum_{n=1}^{}n",
            "5)",
            "\\left|x",
        ] {
            assert_eq!(read(text, &|_| false), Err(Incomplete), "{text}");
        }
    }

    #[test]
    fn deeply_nested_input_is_refused_without_a_crash() {
        for open in [
            "\\left(",
            "\\sqrt{",
            "x^{",
            "x^",
            "-",
            "+",
            "\\sin ",
            "\\left|",
            "|",
            "[",
            "\\frac{1}{",
            "\\log_{",
            "\\text{",
            "\\int_{",
            "\\sum_{n=",
            "\\frac{d}{dx}",
            "!",
            "1-",
            "√",
            "2/",
        ] {
            let text = open.repeat(5000);
            assert_eq!(read(&text, &|_| false), Err(Incomplete), "{open}");
            assert_eq!(
                read(&format!("{text}x"), &|_| true).is_ok(),
                matches!(open, "-" | "+" | "1-" | "2/"),
                "{open}"
            );
            assert_eq!(paste(&text).len(), 1);
        }
        let deep = format!("{}x{}", "\\left(".repeat(40), "\\right)".repeat(40));
        assert!(read(&deep, &|_| false).is_ok());
    }

    #[test]
    fn names_products_and_functions_mr13() {
        let show = |text: &str| {
            let statement = read(text, &|name| name == "f").unwrap().unwrap();
            let mut out = String::new();
            Node::put_list(&statement.sides[0], &mut out);
            out
        };
        assert_eq!(show("v_{0}x"), "v_{0}x");
        assert_eq!(show("\\sin 2x\\cos x"), "\\sin 2x\\cos x");
        assert_eq!(show("f\\left(x\\right)^{2}"), "f\\left(x\\right)^{2}");
        assert_eq!(
            show("x\\tan a-\\frac{gx^{2}}{2v^{2}\\cos^{2}a}"),
            "x\\tan a-\\frac{gx^{2}}{2v^{2}\\cos^{2} a}"
        );
        assert_eq!(show("\\int_{0}^{1}x^{2}dx+1"), "\\int_{0}^{1}x^{2}dx+1");
    }
}
