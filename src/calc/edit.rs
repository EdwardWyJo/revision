//! A line of maths being typed as it would be written: fractions, roots and
//! powers are boxes that the cursor moves in and out of.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Kind {
    Frac,
    /// whole part, top, bottom
    Mixed,
    Sqrt,
    /// index, then what is under the root
    Root,
    Pow,
    /// × 10 to a power
    Sci,
    Abs,
    /// lower limit, upper limit, function of x
    Int,
    /// function of x, then where
    Diff,
    /// the same, for the second derivative
    Diff2,
    /// first x, last x, expression in x
    Sum,
    /// base, then number
    Log,
    /// rows and columns of a matrix typed in place, up to 6 by 6
    Mat(u8, u8),
}
const CELLS: [usize; 36] = {
    let mut a = [0; 36];
    let mut i = 0;
    while i < 36 {
        a[i] = i;
        i += 1;
    }
    a
};

impl Kind {
    fn slots(self) -> usize {
        match self {
            Kind::Sqrt | Kind::Pow | Kind::Sci | Kind::Abs => 1,
            Kind::Frac | Kind::Root | Kind::Diff | Kind::Diff2 | Kind::Log => 2,
            Kind::Int | Kind::Sum | Kind::Mixed => 3,
            Kind::Mat(r, c) => (r.clamp(1, 6) * c.clamp(1, 6)) as usize,
        }
    }
    /// The order the cursor visits them in: an integral is typed before its limits.
    fn order(self) -> &'static [usize] {
        match self {
            Kind::Int | Kind::Sum => &[2, 0, 1],
            _ => &CELLS[..self.slots()],
        }
    }
    /// Where something already typed goes when this is put around it.
    fn main(self) -> usize {
        match self {
            Kind::Root | Kind::Log | Kind::Mixed => 1,
            Kind::Int | Kind::Sum => 2,
            _ => 0,
        }
    }
    fn beside(self, slot: usize, by: isize) -> Option<usize> {
        let o = self.order();
        let i = o.iter().position(|s| *s == slot)? as isize + by;
        usize::try_from(i).ok().and_then(|i| o.get(i).copied())
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Item {
    Tok(String),
    Box(Kind, Vec<Row>),
}
pub type Row = Vec<Item>;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Editor {
    pub row: Row,
    /// Boxes the cursor is inside: which item, and which of its slots.
    path: Vec<(usize, usize)>,
    at: usize,
    /// Where CLIP was pressed. What lies between there and the cursor is highlighted.
    #[serde(skip)]
    mark: Option<usize>,
}

/// Functions typed with their opening bracket, and how each is typeset.
pub const FUNCTIONS: &[(&str, &str)] = &[
    ("asinh(", r"\sinh^{-1}"), ("acosh(", r"\cosh^{-1}"), ("atanh(", r"\tanh^{-1}"),
    ("asin(", r"\sin^{-1}"), ("acos(", r"\cos^{-1}"), ("atan(", r"\tan^{-1}"),
    ("sinh(", r"\sinh"), ("cosh(", r"\cosh"), ("tanh(", r"\tanh"),
    ("sin(", r"\sin"), ("cos(", r"\cos"), ("tan(", r"\tan"),
    ("sec(", r"\sec"), ("cosec(", r"\cosec"), ("cot(", r"\cot"),
    ("ln(", r"\ln"), ("log(", r"\log"), ("arg(", r"\arg"), ("conj(", r"\text{Conj}"),
    ("re(", r"\Re"), ("im(", r"\Im"), ("det(", r"\det"), ("trn(", r"\text{Trn}"),
    ("dot(", r"\text{Dot}"), ("cross(", r"\text{Cross}"), ("angle(", r"\text{Angle}"), ("unit(", r"\text{Unit}"),
    ("gcd(", r"\text{GCD}"), ("lcm(", r"\text{LCM}"), ("rnd(", r"\text{Round}"), ("int(", r"\text{Int}"), ("ran(", r"\text{RanInt}"), ("solven(", r"\text{SolveN}"),
];

fn latex_of(t: &str) -> String {
    if let Some((_, l)) = FUNCTIONS.iter().find(|(n, _)| *n == t) {
        return format!("{l}(");
    }
    match t {
        "×" => r"\times ".into(),
        "÷" => r"\div ".into(),
        "−" => "-".into(),
        "π" => r"\pi ".into(),
        "θ" => r"\theta ".into(),
        "λ" => r"\lambda ".into(),
        "²" => "^{2}".into(),
        "³" => "^{3}".into(),
        "⁻¹" => "^{-1}".into(),
        "°" => r"\degree ".into(),
        "%" => r"\% ".into(),
        "nCr" => r"\text{C}".into(),
        "nPr" => r"\text{P}".into(),
        "∠" => r"\angle ".into(),
        "→" => r"\to ".into(),
        super::eval::TO_POLAR => r"\text{▶}r\angle \theta ".into(),
        super::eval::TO_RECT => r"\text{▶}a+bi ".into(),
        _ if t.len() == 2 && t.starts_with('y') => format!("y_{{{}}}", &t[1..]),
        _ if t.starts_with("k.") => super::constants::CONSTANTS.iter().find(|k| k.token == t).map_or(String::new(), |k| format!("{} ", k.latex)),
        _ if t.chars().count() > 1 => format!(r"\text{{{t}}}"),
        _ => t.into(),
    }
}

impl Editor {
    pub fn is_empty(&self) -> bool {
        self.row.is_empty()
    }
    pub fn clear(&mut self) {
        *self = Editor::default();
    }
    /// An entry holding a plain number or word, one character to a token.
    pub fn of(text: &str) -> Editor {
        let row: Row = text.chars().map(|c| Item::Tok(if c == '-' { "−".into() } else { c.into() })).collect();
        Editor { at: row.len(), path: vec![], row, mark: None }
    }

    /// The entry a saved answer was typed as, with its fractions, roots and powers put back.
    pub fn saved(text: &str) -> Editor {
        let row = row_of(&text.chars().collect::<Vec<_>>());
        if row_linear(&row) == text { Editor { at: row.len(), path: vec![], row, mark: None } } else { Editor::of(text) }
    }

    fn cur(&mut self) -> &mut Row {
        let mut r = &mut self.row;
        for (i, s) in &self.path {
            r = match &mut r[*i] {
                Item::Box(_, slots) => &mut slots[*s],
                Item::Tok(_) => unreachable!("the cursor is only ever inside a box"),
            };
        }
        r
    }

    pub fn token(&mut self, t: &str) {
        let at = self.at;
        self.cur().insert(at, Item::Tok(t.into()));
        self.at += 1;
    }

    pub fn open(&mut self, kind: Kind) {
        let mut slots = vec![vec![]; kind.slots()];
        let mut at = self.at;
        let mut slot = kind.order()[0];
        if kind == Kind::Frac {
            // a number or bracket just typed becomes the top
            let from = operand(&self.cur()[..at]);
            if from < at {
                slots[0] = self.cur().drain(from..at).collect();
                at = from;
                slot = 1;
            }
        }
        self.cur().insert(at, Item::Box(kind, slots));
        self.path.push((at, slot));
        self.at = 0;
    }

    /// INS: puts a box around the number, bracket or box after the cursor. False if nothing is there.
    pub fn wrap(&mut self, kind: Kind) -> bool {
        let at = self.at;
        let end = following(self.cur(), at);
        if end == at {
            return false;
        }
        let mut slots = vec![vec![]; kind.slots()];
        slots[kind.main()] = self.cur().drain(at..end).collect();
        // on to the first part that is still empty
        let next = kind.order().iter().copied().find(|s| slots[*s].is_empty());
        let slot = next.unwrap_or(kind.main());
        self.at = slots[slot].len();
        self.cur().insert(at, Item::Box(kind, slots));
        self.path.push((at, slot));
        true
    }
    /// Types something in front of the box the cursor is in.
    pub fn before(&mut self, t: &str) {
        if let Some((i, s)) = self.path.pop() {
            self.cur().insert(i, Item::Tok(t.into()));
            self.path.push((i + 1, s));
        }
    }
    /// The same with a function and its brackets.
    pub fn wrap_in(&mut self, function: &str) -> bool {
        let at = self.at;
        let end = following(self.cur(), at);
        if end == at {
            return false;
        }
        self.cur().insert(end, Item::Tok(")".into()));
        self.cur().insert(at, Item::Tok(function.into()));
        self.at = end + 2;
        true
    }

    /// CLIP: starts highlighting from the cursor.
    pub fn mark(&mut self) {
        self.mark = Some(self.at);
    }
    pub fn unmark(&mut self) {
        self.mark = None;
    }
    pub fn marking(&self) -> bool {
        self.mark.is_some()
    }
    /// Moves the end of the highlight past one whole item.
    pub fn stretch(&mut self, forward: bool) {
        let n = self.cur().len();
        self.at = if forward { (self.at + 1).min(n) } else { self.at.saturating_sub(1) };
    }
    /// What is highlighted, taken out of the line if it is being cut.
    pub fn picked(&mut self, cut: bool) -> Row {
        let Some(m) = self.mark.take() else { return vec![] };
        let (a, b) = (m.min(self.at), m.max(self.at));
        if !cut {
            return self.cur()[a..b].to_vec();
        }
        self.at = a;
        self.cur().drain(a..b).collect()
    }

    /// Leaves the innermost box of one kind, if the cursor is in one.
    fn leave(&mut self, kind: Kind) -> bool {
        let (mut r, mut found) = (&self.row, None);
        for (depth, (i, s)) in self.path.iter().enumerate() {
            let Item::Box(k, slots) = &r[*i] else { break };
            if *k == kind {
                found = Some(depth);
            }
            r = &slots[*s];
        }
        let Some(depth) = found else { return false };
        self.at = self.path[depth].0 + 1;
        self.path.truncate(depth);
        true
    }

    /// A closing bracket from a real keyboard. It belongs to the bracket it matches,
    /// so it first comes out of any fraction, power or root begun since.
    pub fn close(&mut self) {
        let (path, at) = (self.path.clone(), self.at);
        loop {
            let end = self.at;
            let depth: i32 = self.cur()[..end].iter().map(|t| match t {
                Item::Tok(t) => t.ends_with('(') as i32 - (t == ")") as i32,
                Item::Box(..) => 0,
            }).sum();
            if depth > 0 {
                break;
            }
            let Some((i, _)) = self.path.pop() else {
                // it matches nothing, so it goes where it was typed
                (self.path, self.at) = (path, at);
                break;
            };
            self.at = i + 1;
        }
        self.token(")");
    }

    /// The bracket that ends a typed "sqrt(".
    pub fn close_root(&mut self) {
        self.leave(Kind::Sqrt);
    }

    /// The | key both opens and closes a modulus.
    pub fn bar(&mut self) {
        if !self.leave(Kind::Abs) {
            self.open(Kind::Abs);
        }
    }

    pub fn right(&mut self) -> bool {
        let at = self.at;
        match self.cur().get(at) {
            Some(Item::Box(k, _)) => {
                let first = k.order()[0];
                self.path.push((at, first));
                self.at = 0;
            }
            Some(_) => self.at += 1,
            None => match self.path.pop() {
                Some((i, s)) => {
                    let next = match &self.cur()[i] {
                        Item::Box(k, _) => k.beside(s, 1),
                        _ => None,
                    };
                    if let Some(n) = next {
                        self.path.push((i, n));
                        self.at = 0;
                    } else {
                        self.at = i + 1;
                    }
                }
                None => return false,
            },
        }
        true
    }

    pub fn left(&mut self) -> bool {
        if self.at == 0 {
            let Some((i, s)) = self.path.pop() else { return false };
            let last = match &self.cur()[i] {
                Item::Box(k, _) => k.beside(s, -1),
                _ => None,
            };
            if let Some(n) = last {
                self.path.push((i, n));
                self.at = self.cur().len();
            } else {
                self.at = i;
            }
            return true;
        }
        let at = self.at - 1;
        if let Item::Box(k, _) = self.cur()[at] {
            self.path.push((at, k.order()[k.slots() - 1]));
            self.at = self.cur().len();
        } else {
            self.at = at;
        }
        true
    }

    /// Up or down between the parts of a fraction or limits. False if there is nowhere to go.
    pub fn vertical(&mut self, up: bool) -> bool {
        let path = self.path.clone();
        for depth in (0..path.len()).rev() {
            let (i, s) = path[depth];
            self.path.truncate(depth);
            let Item::Box(k, _) = self.cur()[i] else { continue };
            let to = match (k, s, up) {
                (Kind::Frac, 1, true) | (Kind::Root, 1, true) => Some(0),
                (Kind::Mixed, 2, true) => Some(1),
                (Kind::Mixed, 0 | 1, false) => Some(2),
                (Kind::Frac, 0, false) | (Kind::Root, 0, false) => Some(1),
                (Kind::Int | Kind::Sum, 0 | 2, true) => Some(1),
                (Kind::Int | Kind::Sum, 1 | 2, false) => Some(0),
                (Kind::Mat(_, c), s, true) if s >= c as usize => Some(s - c as usize),
                (Kind::Mat(r, c), s, false) if s + (c as usize) < (r * c) as usize => Some(s + c as usize),
                (Kind::Log, 1, false) => Some(0),
                (Kind::Log, 0, true) => Some(1),
                (Kind::Pow | Kind::Sci, 0, false) => {
                    self.at = i + 1;
                    return true;
                }
                _ => None,
            };
            if let Some(t) = to {
                self.path.push((i, t));
                self.at = self.cur().len();
                return true;
            }
        }
        self.path = path;
        false
    }

    pub fn start(&mut self) {
        self.path.clear();
        self.at = 0;
    }

    /// Types a whole line in at the cursor.
    pub fn paste(&mut self, line: Row) {
        let (at, n) = (self.at, line.len());
        self.cur().splice(at..at, line);
        self.at += n;
    }

    pub fn end(&mut self) {
        self.path.clear();
        self.at = self.row.len();
    }

    pub fn delete(&mut self) {
        if self.at == 0 {
            // remove the box, keeping what was in it
            if let Some((i, s)) = self.path.pop()
                && let Item::Box(_, slots) = self.cur().remove(i)
            {
                let before: usize = slots[..s].iter().map(Vec::len).sum();
                let inside: Row = slots.into_iter().flatten().collect();
                self.cur().splice(i..i, inside);
                self.at = i + before;
            }
            return;
        }
        let at = self.at - 1;
        match &self.cur()[at] {
            Item::Box(_, slots) if slots.iter().any(|s| !s.is_empty()) => {
                self.left();
            }
            _ => {
                self.cur().remove(at);
                self.at = at;
            }
        }
    }

    /// Typeset, with a cursor if this is where typing goes.
    pub fn latex(&self, caret: bool) -> String {
        row_latex(&self.row, caret.then_some((&self.path[..], self.at, self.mark)))
    }

    /// As the one-line text used for marking answers.
    pub fn linear(&self) -> String {
        row_linear(&self.row)
    }
}

/// Where the number, letter or bracket ending here begins.
fn operand(r: &[Item]) -> usize {
    let tok = |i: usize| match &r[i] {
        Item::Tok(t) => t.as_str(),
        Item::Box(..) => "",
    };
    let digit = |i: usize| matches!(tok(i).as_bytes(), [b'0'..=b'9' | b'.']);
    let mut i = r.len();
    while i > 0 {
        let t = tok(i - 1);
        if t == ")" {
            let mut depth = 0;
            let mut j = i;
            while j > 0 {
                j -= 1;
                depth += (tok(j) == ")") as i32 - tok(j).ends_with('(') as i32;
                if depth == 0 {
                    break;
                }
            }
            i = j;
        } else if t.ends_with('(') || ["+", "−", "×", "÷", "=", ",", "→", "nCr", "nPr", "∠", super::eval::TO_POLAR, super::eval::TO_RECT].contains(&t) {
            break;
        } else if digit(i - 1) {
            while i > 0 && digit(i - 1) {
                i -= 1;
            }
        } else {
            i -= 1;
        }
    }
    i
}

/// Where the number, bracket or box starting here ends.
fn following(r: &[Item], at: usize) -> usize {
    let tok = |i: usize| match r.get(i) {
        Some(Item::Tok(t)) => t.as_str(),
        _ => "",
    };
    let digit = |i: usize| matches!(tok(i).as_bytes(), [b'0'..=b'9' | b'.']);
    if digit(at) {
        return (at..r.len()).find(|i| !digit(*i)).unwrap_or(r.len());
    }
    if tok(at).ends_with('(') {
        let mut depth = 0;
        for i in at..r.len() {
            depth += tok(i).ends_with('(') as i32 - (tok(i) == ")") as i32;
            if depth == 0 {
                return i + 1;
            }
        }
        return r.len();
    }
    if at >= r.len() || ["+", "−", "×", "÷", "=", ",", "→", ")"].contains(&tok(at)) { at } else { at + 1 }
}

/// The path to the cursor, where it is, and where a highlight began.
type Cursor<'a> = (&'a [(usize, usize)], usize, Option<usize>);

fn is_power(it: &Item) -> bool {
    match it {
        Item::Box(k, _) => matches!(k, Kind::Pow),
        Item::Tok(t) => ["²", "³", "⁻¹"].contains(&t.as_str()),
    }
}

/// Whether this is a power of a power. They are worked out from the left, so they are drawn and marked with the brackets that shows: (2³)².
fn again(r: &[Item], i: usize) -> bool {
    i > 1 && is_power(&r[i]) && is_power(&r[i - 1])
}
/// How many brackets that puts before each item.
fn opens(r: &[Item]) -> Vec<usize> {
    let mut out = vec![0; r.len()];
    for i in (0..r.len()).filter(|i| again(r, *i)) {
        out[base(r, i)] += 1;
    }
    out
}

/// Where the number, bracket or box ending just before `end` starts.
fn base(r: &[Item], end: usize) -> usize {
    let tok = |i: usize| match &r[i] {
        Item::Tok(t) => t.as_str(),
        _ => "",
    };
    let digit = |i: usize| matches!(tok(i).as_bytes(), [b'0'..=b'9' | b'.']);
    let mut i = end;
    while i > 1 && (is_power(&r[i - 1]) || ["!", "%", "°"].contains(&tok(i - 1))) {
        i -= 1;
    }
    if i == 0 {
        return 0;
    }
    if digit(i - 1) {
        while i > 0 && digit(i - 1) {
            i -= 1;
        }
        return i;
    }
    if tok(i - 1) == ")" {
        let mut depth = 0;
        for j in (0..i).rev() {
            depth += (tok(j) == ")") as i32 - tok(j).ends_with('(') as i32;
            if depth == 0 {
                return j;
            }
        }
        return 0;
    }
    i - 1
}

fn row_latex(r: &[Item], cur: Option<Cursor>) -> String {
    let here = cur.and_then(|(p, at, _)| p.is_empty().then_some(at));
    let marked = cur.filter(|c| c.0.is_empty()).and_then(|(_, at, m)| m.map(|m| (m.min(at), m.max(at)))).filter(|m| m.0 < m.1);
    if r.is_empty() {
        return if here.is_some() { r"\caret \blank ".into() } else { r"\blank ".into() };
    }
    let opens = opens(r);
    let mut out = String::new();
    for (i, it) in r.iter().enumerate() {
        if marked.is_some_and(|m| m.1 == i) {
            out += "}";
        }
        if here == Some(i) {
            out += r"\caret ";
        }
        if marked.is_some_and(|m| m.0 == i) {
            out += r"\picked{";
        }
        out += &"(".repeat(opens[i]);
        if again(r, i) {
            out += ")";
        }
        match it {
            Item::Tok(t) => out += &latex_of(t),
            Item::Box(k, slots) => {
                let s = |n: usize| {
                    let inner = cur.and_then(|(p, at, m)| p.first().filter(|x| **x == (i, n)).map(|_| (&p[1..], at, m)));
                    row_latex(&slots[n], inner)
                };
                out += &match k {
                    Kind::Frac => format!(r"\frac{{{}}}{{{}}}", s(0), s(1)),
                    Kind::Mixed => format!(r"{}\frac{{{}}}{{{}}}", s(0), s(1), s(2)),
                    Kind::Sqrt => format!(r"\sqrt{{{}}}", s(0)),
                    Kind::Root => format!(r"{{}}^{{{}}}\sqrt{{{}}}", s(0), s(1)),
                    Kind::Pow => format!(r"^{{{}}}", s(0)),
                    Kind::Sci => format!(r"\times 10^{{{}}}", s(0)),
                    Kind::Abs => format!(r"\left|{}\right|", s(0)),
                    Kind::Int => format!(r"\int_{{{}}}^{{{}}}{{{}}}\,dx", s(0), s(1), s(2)),
                    Kind::Diff => format!(r"\frac{{d}}{{dx}}\left({}\right)_{{x={}}}", s(0), s(1)),
                    Kind::Diff2 => format!(r"\frac{{d^{{2}}}}{{dx^{{2}}}}\left({}\right)_{{x={}}}", s(0), s(1)),
                    Kind::Sum => format!(r"\sum_{{x={}}}^{{{}}}\left({}\right)", s(0), s(1), s(2)),
                    Kind::Log => format!(r"\log_{{{}}}\left({}\right)", s(0), s(1)),
                    Kind::Mat(_, c) => {
                        let cells: Vec<String> = (0..slots.len()).map(s).collect();
                        format!(r"\begin{{pmatrix}}{}\end{{pmatrix}}", cells.chunks((*c).max(1) as usize).map(|r| r.join(" & ")).collect::<Vec<_>>().join(r" \\ "))
                    }
                };
            }
        }
    }
    if marked.is_some_and(|m| m.1 == r.len()) {
        out += "}";
    }
    if here == Some(r.len()) {
        out += r"\caret ";
    }
    out
}

/// What is inside the bracket that opens at `i`, and where that bracket ends.
fn bracket(c: &[char], i: usize) -> Option<(&[char], usize)> {
    if c.get(i) != Some(&'(') {
        return None;
    }
    let mut depth = 0;
    for (j, x) in c.iter().enumerate().skip(i) {
        depth += (*x == '(') as i32 - (*x == ')') as i32;
        if depth == 0 {
            return Some((&c[i + 1..j], j + 1));
        }
    }
    None
}

/// The opposite of `row_linear`.
fn row_of(c: &[char]) -> Row {
    let starts = |i: usize, s: &str| s.chars().enumerate().all(|(k, x)| c.get(i + k) == Some(&x));
    let mut row = vec![];
    let mut i = 0;
    'next: while i < c.len() {
        // ((top)/(bottom)) and ((number)^(1/(index)))
        if let Some((all, end)) = bracket(c, i)
            && let Some((a, k)) = bracket(all, 0)
        {
            if all.get(k) == Some(&'/')
                && let Some((b, e)) = bracket(all, k + 1)
                && e == all.len()
            {
                row.push(Item::Box(Kind::Frac, vec![row_of(a), row_of(b)]));
                i = end;
                continue;
            }
            if all[k..].starts_with(&['^', '(', '1', '/'])
                && let Some((n, e)) = bracket(all, k + 4)
                && e + 1 == all.len()
            {
                row.push(Item::Box(Kind::Root, vec![row_of(n), row_of(a)]));
                i = end;
                continue;
            }
        }
        for (start, kind) in [("√", Kind::Sqrt), ("*10^", Kind::Sci), ("^", Kind::Pow), ("abs", Kind::Abs)] {
            if starts(i, start)
                && let Some((x, end)) = bracket(c, i + start.chars().count())
            {
                row.push(Item::Box(kind, vec![row_of(x)]));
                i = end;
                continue 'next;
            }
        }
        for (name, token) in [("arcsin(", "asin("), ("arccos(", "acos("), ("arctan(", "atan("), ("arsinh(", "asinh("), ("arcosh(", "acosh("), ("artanh(", "atanh(")]
            .into_iter()
            .chain(FUNCTIONS.iter().map(|f| (f.0, f.0)))
        {
            if starts(i, name) {
                row.push(Item::Tok(token.into()));
                i += name.chars().count();
                continue 'next;
            }
        }
        row.push(Item::Tok(match c[i] {
            '*' => "×".into(),
            '/' => "÷".into(),
            '-' => "−".into(),
            x => x.into(),
        }));
        i += 1;
    }
    row
}

fn row_linear(r: &[Item]) -> String {
    let opens = opens(r);
    r.iter()
        .enumerate()
        .map(|(i, it)| {
            let text = match it {
            Item::Tok(t) => match t.as_str() {
                "×" => "*".into(),
                "÷" => "/".into(),
                "−" => "-".into(),
                "⁻¹" => "^(-1)".into(),
                "asin(" => "arcsin(".into(),
                "acos(" => "arccos(".into(),
                "atan(" => "arctan(".into(),
                "asinh(" => "arsinh(".into(),
                "acosh(" => "arcosh(".into(),
                "atanh(" => "artanh(".into(),
                _ => t.clone(),
            },
            Item::Box(k, s) => {
                let s: Vec<String> = s.iter().map(|x| row_linear(x)).collect();
                match k {
                    Kind::Frac => format!("(({})/({}))", s[0], s[1]),
                    Kind::Mixed => format!("({}+({})/({}))", s[0], s[1], s[2]),
                    Kind::Sqrt => format!("√({})", s[0]),
                    Kind::Root => format!("(({})^(1/({})))", s[1], s[0]),
                    Kind::Pow => format!("^({})", s[0]),
                    Kind::Sci => format!("*10^({})", s[0]),
                    Kind::Abs => format!("abs({})", s[0]),
                    Kind::Log => format!("(ln({})/ln({}))", s[1], s[0]),
                    Kind::Int | Kind::Diff | Kind::Diff2 | Kind::Sum | Kind::Mat(..) => String::new(),
                }
            }
            };
            format!("{}{}{text}", "(".repeat(opens[i]), if again(r, i) { ")" } else { "" })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_power_of_a_power_is_marked_as_it_is_drawn() {
        let mut e = Editor::default();
        e.token("x"); e.token("³"); e.token("²");
        assert_eq!(e.linear(), "(x³)²");
        let x = crate::expr::parse(&e.linear()).unwrap();
        assert_eq!(x.eval(&[('x', 2.0)]), 64.0);
    }


    #[test]
    fn a_saved_answer_comes_back_as_it_was_typed() {
        for keys in ["((x+5)/3", "(1/2)+3", "(x^2)+1", "3^(1+2)", "r1/2R+3", "r(1+2)4R+5", "|1/2|+1", "2)", "((", "r1/r2^3", "1+2)-(3"] {
            let e = typed(keys);
            let back = Editor::saved(&e.linear());
            assert_eq!((back.linear(), back.latex(false)), (e.linear(), e.latex(false)), "{keys}");
        }
        let mut e = Editor::default();
        e.token("asin(");
        e.open(Kind::Root);
        e.token("3");
        e.right();
        e.token("8");
        e.right();
        e.open(Kind::Sci);
        e.token("−");
        e.token("4");
        assert_eq!(Editor::saved(&e.linear()).row, e.row);
        // anything else is left exactly as it is
        for t in ["A, C", "", "24/7", "x)(", "((a)/(b)", "((1)/(2)+3)", "√2", "^", "half-life", "1.2E-5"] {
            assert_eq!(Editor::saved(t).linear(), t);
        }
    }

    #[test]
    fn a_typed_bracket_closes_the_one_it_matches() {
        for (keys, is) in [
            ("(1/2)+3", "(((1)/(2)))+3"),
            ("(x^2)+1", "(x^(2))+1"),
            ("(1/(2+3))+4", "(((1)/((2+3))))+4"),
            ("3^(1+2)", "3^((1+2))"),
            ("r4R+5", "√(4)+5"),
            ("r1/2R+3", "√(((1)/(2)))+3"),
            ("r(1+2)4R+5", "√((1+2)4)+5"),
            ("|3|+1", "abs(3)+1"),
            ("|1/2|+1", "abs(((1)/(2)))+1"),
            ("1/2)", "((1)/(2)))"),
            ("2)", "2)"),
        ] {
            assert_eq!(typed(keys).linear(), is, "{keys}");
        }
    }

    fn typed(s: &str) -> Editor {
        let mut e = Editor::default();
        for c in s.chars() {
            match c {
                '/' => e.open(Kind::Frac),
                'r' => e.open(Kind::Sqrt),
                '^' => e.open(Kind::Pow),
                ')' => e.close(),
                'R' => e.close_root(),
                '|' => e.bar(),
                '>' => {
                    e.right();
                }
                '<' => {
                    e.left();
                }
                'u' => {
                    e.vertical(true);
                }
                '!' => e.delete(),
                '*' => e.token("×"),
                '-' => e.token("−"),
                c => e.token(&c.to_string()),
            }
        }
        e
    }

    #[test]
    fn typing_builds_boxes() {
        assert_eq!(typed("5r3").linear(), "5√(3)");
        assert_eq!(typed("2+12/7").linear(), "2+((12)/(7))");
        assert_eq!(typed("(1+x)/2>+3").linear(), "(((1+x))/(2))+3");
        assert_eq!(typed("/1>2>x^2").linear(), "((1)/(2))x^(2)");
        assert_eq!(typed("1/2u5").linear(), "((15)/(2))");
        assert_eq!(typed("3x^2>*2").linear(), "3x^(2)*2");
        for s in ["5r3", "2+12/7", "(1+x)/2>+3", "3x^2>*2"] {
            assert!(crate::expr::parse(&typed(s).linear()).is_ok(), "{s}");
        }
    }

    #[test]
    fn deleting_and_moving() {
        // delete steps into a full box, and an empty box goes in one press
        assert_eq!(typed("r3>!!").linear(), "√()");
        assert_eq!(typed("r3>!!!").linear(), "");
        assert_eq!(typed("1/2<!").linear(), "12");
        let mut e = typed("1/r2>+3");
        e.end();
        let mut n = 0;
        while e.left() {
            n += 1;
        }
        let mut m = 0;
        while e.right() {
            m += 1;
        }
        assert_eq!(n, m, "the same stops in both directions");
        e.end();
        for _ in 0..40 {
            e.delete();
        }
        assert!(e.is_empty());
    }

    #[test]
    fn typeset_forms_are_valid() {
        for k in [Kind::Frac, Kind::Sqrt, Kind::Root, Kind::Pow, Kind::Sci, Kind::Abs, Kind::Int, Kind::Diff, Kind::Diff2, Kind::Sum, Kind::Log] {
            let mut e = typed("4");
            e.open(k);
            e.token("2");
            let mut errs = vec![];
            for f in FUNCTIONS {
                e.token(f.0);
            }
            crate::tex::parse(&e.latex(true), &mut errs);
            crate::tex::parse(&e.latex(false), &mut errs);
            assert!(errs.is_empty(), "{k:?}: {errs:?}");
        }
    }
}
