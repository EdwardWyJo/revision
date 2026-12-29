//! Checks working one line at a time: does each line follow from the ones above?
//!
//! Lines are compared by value, not by shape, so any correct method passes. A line is
//! only called wrong when the numbers prove it. If they can't, it says so instead.

use crate::expr::{Expr, parse};
use serde_json::{Value, json};
use std::ops::{Add, Div, Mul, Sub};

#[derive(Clone, Copy, Debug, PartialEq)]
struct Cx(f64, f64);
impl Add for Cx { type Output = Cx; fn add(self, o: Cx) -> Cx { Cx(self.0 + o.0, self.1 + o.1) } }
impl Sub for Cx { type Output = Cx; fn sub(self, o: Cx) -> Cx { Cx(self.0 - o.0, self.1 - o.1) } }
impl Mul for Cx {
    type Output = Cx;
    fn mul(self, o: Cx) -> Cx {
        if self.1 == 0.0 && o.1 == 0.0 { return Cx(self.0 * o.0, 0.0) }
        Cx(self.0 * o.0 - self.1 * o.1, self.0 * o.1 + self.1 * o.0)
    }
}
impl Div for Cx {
    type Output = Cx;
    fn div(self, o: Cx) -> Cx {
        if self.1 == 0.0 && o.1 == 0.0 { return Cx(self.0 / o.0, 0.0) }
        let d = o.0 * o.0 + o.1 * o.1;
        Cx((self.0 * o.0 + self.1 * o.1) / d, (self.1 * o.0 - self.0 * o.1) / d)
    }
}
const NAN: Cx = Cx(f64::NAN, 0.0);
const ONE: Cx = Cx(1.0, 0.0);
const I: Cx = Cx(0.0, 1.0);
fn re(x: f64) -> Cx { Cx(x, 0.0) }
impl Cx {
    fn abs(self) -> f64 { self.0.hypot(self.1) }
    fn ok(self) -> bool { self.0.is_finite() && self.1.is_finite() }
    fn neg(self) -> Cx { Cx(-self.0, if self.1 == 0.0 { 0.0 } else { -self.1 }) }
    fn exp(self) -> Cx { let k = self.0.exp(); if self.1 == 0.0 { re(k) } else { Cx(k * self.1.cos(), k * self.1.sin()) } }
    fn ln(self) -> Cx { Cx(self.abs().ln(), if self.1 == 0.0 && self.0 >= 0.0 { 0.0 } else { self.1.atan2(self.0) }) }
    fn sqrt(self) -> Cx {
        if self.1 == 0.0 { return if self.0 >= 0.0 { re(self.0.sqrt()) } else { Cx(0.0, (-self.0).sqrt()) } }
        let r = self.abs();
        Cx(((r + self.0) / 2.0).max(0.0).sqrt(), ((r - self.0) / 2.0).max(0.0).sqrt().copysign(self.1))
    }
    fn pow(self, p: Cx) -> Cx {
        if p.1 == 0.0 && p.0.fract() == 0.0 && p.0.abs() <= 64.0 {
            let mut out = ONE;
            for _ in 0..p.0.abs() as u32 { out = out * self }
            return if p.0 < 0.0 { ONE / out } else { out };
        }
        if self.1 == 0.0 && p.1 == 0.0 {
            if self.0 >= 0.0 { return re(self.0.powf(p.0)) }
            let inv = 1.0 / p.0;
            if (inv - inv.round()).abs() < 1e-9 && inv.round() as i64 % 2 != 0 { return re(-(-self.0).powf(p.0)) }
        }
        (self.ln() * p).exp()
    }
    fn sin(self) -> Cx { if self.1 == 0.0 { re(self.0.sin()) } else { Cx(self.0.sin() * self.1.cosh(), self.0.cos() * self.1.sinh()) } }
    fn cos(self) -> Cx { if self.1 == 0.0 { re(self.0.cos()) } else { Cx(self.0.cos() * self.1.cosh(), -self.0.sin() * self.1.sinh()) } }
}

/// How to read a line: angles in degrees, and whether i is the imaginary unit.
#[derive(Clone, Copy, Debug)]
struct Way { deg: bool, i: bool }
type At = Vec<(char, Cx)>;

fn eval(e: &Expr, at: &[(char, Cx)], w: Way) -> Cx {
    let go = |e: &Expr| eval(e, at, w);
    let v = match e {
        Expr::Num(n) => re(*n),
        Expr::Var('i') if w.i => I,
        Expr::Var(v) => at.iter().find(|x| x.0 == *v).map_or(NAN, |x| x.1),
        Expr::Const("pi") => re(std::f64::consts::PI),
        Expr::Const(_) => re(std::f64::consts::E),
        Expr::Neg(a) => go(a).neg(),
        Expr::Add(a, b) => go(a) + go(b),
        Expr::Sub(a, b) => go(a) - go(b),
        Expr::Mul(a, b) => go(a) * go(b),
        Expr::Div(a, b) => go(a) / go(b),
        Expr::Pow(a, b) => go(a).pow(go(b)),
        Expr::Fun(f, a) => {
            let k = if w.deg { std::f64::consts::PI / 180.0 } else { 1.0 };
            let x = go(a);
            let t = x * re(k);
            let real = |f: fn(f64) -> f64| if x.1 == 0.0 { re(f(x.0)) } else { NAN };
            match *f {
                "sin" => t.sin(),
                "cos" => t.cos(),
                "tan" => t.sin() / t.cos(),
                "sec" => ONE / t.cos(),
                "cosec" => ONE / t.sin(),
                "cot" => t.cos() / t.sin(),
                "sinh" => (x.exp() - x.neg().exp()) / re(2.0),
                "cosh" => (x.exp() + x.neg().exp()) / re(2.0),
                "tanh" => if x.1 == 0.0 { re(x.0.tanh()) } else { (x.exp() - x.neg().exp()) / (x.exp() + x.neg().exp()) },
                "arcsin" => real(f64::asin) / re(k),
                "arccos" => real(f64::acos) / re(k),
                "arctan" => real(f64::atan) / re(k),
                "arsinh" => real(f64::asinh),
                "arcosh" => real(f64::acosh),
                "artanh" => real(f64::atanh),
                "arcosech" => real(|x| (1.0 / x).asinh()),
                "exp" => x.exp(),
                "ln" => x.ln(),
                "log" => x.ln() / re(std::f64::consts::LN_10),
                "sqrt" => x.sqrt(),
                _ => re(x.abs()),
            }
        }
    };
    if !v.ok() || !w.i && v.1.abs() > 1e-11 * v.0.abs() { NAN } else { v }
}

fn trig(e: &Expr) -> bool {
    match e {
        Expr::Fun(f, a) => matches!(*f, "sin" | "cos" | "tan" | "sec" | "cosec" | "cot" | "arcsin" | "arccos" | "arctan") || trig(a),
        Expr::Neg(a) => trig(a),
        Expr::Add(a, b) | Expr::Sub(a, b) | Expr::Mul(a, b) | Expr::Div(a, b) | Expr::Pow(a, b) => trig(a) || trig(b),
        _ => false,
    }
}
fn letters(e: &Expr, w: Way) -> Vec<char> { let mut v = vec![]; e.vars(&mut v); if w.i { v.retain(|c| *c != 'i') } v }

#[derive(Clone, Copy, PartialEq, Debug)]
enum Rel { Eq, Lt, Gt, Le, Ge }

/// One side of a line, with how far off a rounded number may be.
#[derive(Clone, Debug)]
struct Side { e: Expr, off: Option<f64>, rough: bool }
#[derive(Clone, Debug)]
struct Fact { l: Side, r: Side, rel: Rel }
/// Any one of these is true, each made of facts that are all true.
#[derive(Clone, Debug)]
struct Stmt { alts: Vec<Vec<Fact>> }

/// dy/dx and integrals stand in the maths as letters nobody types.
#[derive(Clone, Debug)]
enum Mark { Slope(char, char, u8), Area(Expr, char) }
const FIRST: u32 = 0x0416;
#[derive(Default)]
struct Marks(Vec<Mark>);
impl Marks {
    fn letter(&mut self, m: Mark) -> char {
        let i = self.0.iter().position(|x| match (x, &m) {
            (Mark::Slope(a, b, c), Mark::Slope(d, e, f)) => (a, b, c) == (d, e, f),
            (Mark::Area(a, b), Mark::Area(c, d)) => a == c && b == d,
            _ => false,
        }).unwrap_or_else(|| { self.0.push(m); self.0.len() - 1 });
        char::from_u32(FIRST + i as u32).unwrap_or('Ж')
    }
    fn get(&self, c: char) -> Option<&Mark> { (c as u32).checked_sub(FIRST).and_then(|i| self.0.get(i as usize)) }
}

enum Line {
    /// Statements that are all claimed, the parts of a chain, and whether it began with =
    Says { all: Vec<Stmt>, chain: Vec<Side>, led: bool },
    Blank,
    Odd,
}

/// Cuts at any of the marks that aren't inside a bracket.
fn cut(t: &str, at: &[&str]) -> Vec<(String, String)> {
    let (mut out, mut from, mut depth, mut i) = (vec![], 0, 0, 0);
    let mut by = String::new();
    while i < t.len() {
        let c = t[i..].chars().next().unwrap();
        match c { '(' | '[' | '{' => depth += 1, ')' | ']' | '}' => depth -= 1, _ => {} }
        if depth == 0 && let Some(m) = at.iter().find(|m| t[i..].starts_with(**m)) {
            out.push((std::mem::replace(&mut by, m.to_string()), t[from..i].to_string()));
            i += m.len();
            from = i;
            continue;
        }
        i += c.len_utf8();
    }
    out.push((by, t[from..].to_string()));
    out
}

fn slopes(mut t: String, marks: &mut Marks) -> Option<String> {
    let is = |c: char| c.is_alphabetic() && c != 'd';
    let all: Vec<char> = { let mut v: Vec<char> = t.chars().filter(|c| is(*c)).collect(); v.sort(); v.dedup(); v };
    for &y in &all {
        for &x in &all {
            if x == y { continue }
            for (n, forms) in [
                (1, vec![format!("((d{y})/(d{x}))"), format!("d(({y})/(d{x}))"), format!("d{y}/d{x}")]),
                (2, vec![format!("((d^(2){y})/(d{x}^(2)))"), format!("((d²{y})/(d{x}²))"), format!("d^(2)(({y})/(d{x}^(2)))"), format!("d²(({y})/(d{x}²))"), format!("((d²{y})/(d{x}^(2)))"), format!("((d^(2){y})/(d{x}²))")]),
            ] {
                for f in forms {
                    if t.contains(&f) { let c = marks.letter(Mark::Slope(y, x, n)); t = t.replace(&f, &format!("({c})")) }
                }
            }
        }
    }
    (!t.contains("(d)/(d") && !t.contains("d/d")).then_some(t)
}

/// ∫ … dx, as one letter. Limits aren't something the keys can type.
fn areas(t: String, marks: &mut Marks) -> Option<String> {
    if !t.contains('∫') { return Some(t) }
    let (mut out, mut rest) = (String::new(), t.as_str());
    while let Some(i) = rest.find('∫') {
        out += &rest[..i];
        rest = &rest[i + '∫'.len_utf8()..];
        let mut depth = 0;
        let mut end = None;
        for (j, c) in rest.char_indices() {
            match c { '(' => depth += 1, ')' => depth -= 1, _ => {} }
            if depth < 0 { break }
            if depth == 0 && c == 'd' && let Some(x) = rest[j + 1..].chars().next().filter(|x| x.is_alphabetic()) { end = Some((j, x)); break }
        }
        let (j, x) = end?;
        let inside = if rest[..j].is_empty() { Expr::Num(1.0) } else { parse(&rest[..j]).ok()? };
        out += &format!("({})", marks.letter(Mark::Area(inside, x)));
        rest = &rest[j + 1 + x.len_utf8()..];
    }
    Some(out + rest)
}

/// How far a number written like this may be from the true one, if it's been rounded.
fn rounding(t: &str) -> Option<f64> {
    let plain = |t: &str| t.trim_start_matches(['-', '−', '+']).trim_matches(['(', ')']).to_string();
    let (t, by) = match t.split_once("*10^") { Some((a, b)) => (a, 10f64.powi(plain(b).parse::<i32>().ok().map(|n| if b.contains(['-', '−']) { -n } else { n })?)), None => (t, 1.0) };
    let n = plain(&t.replace("(-", "("));
    if n.is_empty() || !n.chars().all(|c| c.is_ascii_digit() || c == '.') { return None }
    if let Some((_, d)) = n.split_once('.') { return Some(1.01 * by * 10f64.powi(-(d.len() as i32))) }
    let sure = n.trim_end_matches('0').len();
    if n.len() < 2 { return None }
    Some(0.51 * by * if sure >= 2 { 10f64.powi((n.len() - sure) as i32) } else { 1.0 })
}

fn side(t: &str) -> Option<Side> {
    let e = parse(t).ok()?;
    let off = rounding(t);
    let mut rough = false;
    for n in t.replace("*10^", "").split(|c: char| !c.is_ascii_digit() && c != '.') {
        rough |= n.contains('.') && n.replace('.', "").trim_start_matches('0').len() >= 3;
    }
    Some(Side { e, off, rough })
}

fn read(src: &str, marks: &mut Marks) -> Line {
    let mut t: String = src.chars().filter(|c| !c.is_whitespace()).collect::<String>().replace('°', "").replace('≈', "=").replace("<=", "≤").replace(">=", "≥");
    while let Some(r) = t.strip_prefix(['⇒', '→', '∴']) { t = r.to_string() }
    if t.is_empty() { return Line::Blank }
    let inner = || -> Option<Line> {
        let t = areas(slopes(t.clone(), marks)?, marks)?;
        if t.contains(['≠', '⇒', '→']) { return None }
        let both: Vec<String> = if t.contains(['±', '∓']) { vec![t.replace('±', "+").replace('∓', "-"), t.replace('±', "-").replace('∓', "+")] } else { vec![t] };
        let rels = ["=", "<", ">", "≤", "≥"];
        let mut all: Vec<Stmt> = vec![];
        let mut chain = vec![];
        let mut led = false;
        let mut alts: Vec<Vec<Fact>> = vec![];
        for t in &both {
            let mut head: Option<String> = None;
            for (_, or) in cut(t, &["or"]) {
                for (k, (_, p)) in cut(&or, &[",", "and"]).into_iter().enumerate() {
                    let mut c = cut(&p, &rels);
                    if c.len() == 1 {
                        match &head {
                            Some(h) if !p.is_empty() => c = vec![(String::new(), h.clone()), ("=".into(), p.clone())],
                            _ if both.len() == 1 && k == 0 && alts.is_empty() && or == *t && p == *t => { return Some(Line::Says { all, chain: vec![side(&p)?], led }) }
                            _ => return None,
                        }
                    }
                    if c[0].1.is_empty() {
                        if both.len() > 1 || or != *t || p != *t || c[1].0 != "=" { return None }
                        led = true;
                        c.remove(0);
                    }
                    let sides: Vec<Side> = c.iter().map(|x| side(&x.1)).collect::<Option<_>>()?;
                    if led { return Some(Line::Says { all, chain: sides, led }) }
                    let same = head.as_deref() == Some(&c[0].1);
                    head = Some(c[0].1.clone());
                    let of = |s: &str| match s { "=" => Rel::Eq, "<" => Rel::Lt, ">" => Rel::Gt, "≤" => Rel::Le, _ => Rel::Ge };
                    let equal = c[1..].iter().all(|x| x.0 == "=");
                    let facts: Vec<Fact> = if equal { vec![Fact { l: sides[0].clone(), r: sides[sides.len() - 1].clone(), rel: Rel::Eq }] }
                        else { (1..c.len()).map(|i| Fact { l: sides[i - 1].clone(), r: sides[i].clone(), rel: of(&c[i].0) }).collect() };
                    if equal { chain = sides }
                    if k > 0 && !same {
                        // "x = 3, y = 1" claims both
                        if alts.len() == 1 { all.push(Stmt { alts: std::mem::take(&mut alts) }) } else { return None }
                    }
                    alts.push(facts);
                }
            }
        }
        if alts.len() > 1 || !all.is_empty() { chain.clear() }
        all.push(Stmt { alts });
        Some(Line::Says { all, chain, led })
    };
    let mut inner = inner;
    inner().unwrap_or(Line::Odd)
}

impl Fact {
    fn letters(&self, w: Way) -> Vec<char> { let mut v = letters(&self.l.e, w); for c in letters(&self.r.e, w) { if !v.contains(&c) { v.push(c) } } v }
    fn slack(&self) -> f64 { if self.l.rough || self.r.rough { 0.005 } else { 0.0 } }
    /// x = 3, and nothing more
    fn fixes(&self, w: Way) -> Option<(char, Cx, f64)> {
        let (v, c) = match (&self.l.e, &self.r.e) { (Expr::Var(v), _) if letters(&self.r.e, w).is_empty() => (*v, &self.r), (_, Expr::Var(v)) if letters(&self.l.e, w).is_empty() => (*v, &self.l), _ => return None };
        if self.rel != Rel::Eq || w.i && v == 'i' { return None }
        let x = eval(&c.e, &[], w);
        x.ok().then(|| (v, x, c.off.unwrap_or(0.0).max(x.abs() * if c.rough { 0.005 } else { 1e-7 })))
    }
    fn gap(&self, at: &[(char, Cx)], w: Way) -> Cx { eval(&self.l.e, at, w) - eval(&self.r.e, at, w) }
    /// Whether it's true at a point. None if it means nothing there.
    fn holds(&self, at: &[(char, Cx)], w: Way, slack: f64) -> Option<bool> {
        let (l, r) = (eval(&self.l.e, at, w), eval(&self.r.e, at, w));
        let v = l - r;
        if !v.ok() { return None }
        let size = l.abs() + r.abs();
        let mut zero = v.abs() <= 1e-12 * size;
        if !zero {
            let used = self.letters(w);
            let mut swing = 0f64;
            let mut at = at.to_vec();
            for k in 0..at.len() {
                if !used.contains(&at[k].0) { continue }
                let x = at[k].1;
                for d in [-0.01, 0.01] {
                    at[k].1 = if x.abs() < 1e-12 { re(d) } else { x * re(1.0 + d) };
                    let g = self.gap(&at, w);
                    if g.ok() { swing = swing.max(g.abs()) }
                }
                at[k].1 = x;
            }
            let slack = slack.max(self.slack());
            zero = if used.is_empty() || swing == 0.0 { v.abs() <= size * slack.max(1e-9) || self.l.off.or(self.r.off).is_some_and(|o| v.abs() <= o) }
                else { v.abs() <= swing * (slack * 100.0).max(1e-6) };
        }
        Some(match self.rel {
            Rel::Eq => zero,
            Rel::Le => zero || v.0 < 0.0,
            Rel::Ge => zero || v.0 > 0.0,
            Rel::Lt => !zero && v.0 < 0.0,
            Rel::Gt => !zero && v.0 > 0.0,
        })
    }
}

impl Stmt {
    fn letters(&self, w: Way) -> Vec<char> { let mut v = vec![]; for f in self.alts.iter().flatten() { for c in f.letters(w) { if !v.contains(&c) { v.push(c) } } } v }
    fn equal(&self) -> bool { self.alts.iter().flatten().all(|f| f.rel == Rel::Eq) }
    fn trig(&self) -> bool { self.alts.iter().flatten().any(|f| trig(&f.l.e) || trig(&f.r.e)) }
    fn slack(&self) -> f64 { self.alts.iter().flatten().map(Fact::slack).fold(0.0, f64::max) }
    fn fixes(&self, w: Way) -> Option<(char, Cx, f64)> { match &self.alts[..] { [a] if a.len() == 1 => a[0].fixes(w), _ => None } }
    fn holds(&self, at: &[(char, Cx)], w: Way, slack: f64) -> Option<bool> {
        let mut any = None;
        for a in &self.alts {
            let all: Option<Vec<bool>> = a.iter().map(|f| f.holds(at, w, slack)).collect();
            if let Some(b) = all { if b.iter().all(|x| *x) { return Some(true) } any = Some(false) }
        }
        any
    }
    /// The values of one letter that make it true, with the rest known.
    fn roots(&self, v: char, at: &[(char, Cx)], w: Way, fine: bool) -> Vec<Cx> {
        let mut out: Vec<Cx> = vec![];
        for a in &self.alts {
            let f = Fact { rel: Rel::Eq, ..a[0].clone() };
            for x in zeros(&f, v, at, w, fine) {
                let mut p = at.to_vec();
                p.push((v, x));
                if a[1..].iter().all(|g| g.rel != Rel::Eq || g.holds(&p, w, 0.0) != Some(false)) && !out.iter().any(|o| near(*o, x, 1e-6)) { out.push(x) }
            }
        }
        out
    }
    /// Points where it's true, with some letters already known.
    fn points(&self, known: &At, w: Way) -> Vec<At> {
        let free: Vec<char> = self.letters(w).into_iter().filter(|c| !known.iter().any(|k| k.0 == *c)).collect();
        match free.len() {
            0 => if self.holds(known, w, 0.0) == Some(true) { vec![known.clone()] } else { vec![] },
            1 => self.roots(free[0], known, w, true).into_iter().map(|x| { let mut p = known.clone(); p.push((free[0], x)); p }).collect(),
            n => {
                let mut out = vec![];
                for k in 0..10 {
                    let v = free[k % n];
                    let mut p = known.clone();
                    for (j, c) in free.iter().enumerate() { if *c != v { p.push((*c, re(sample(k, j)))) } }
                    for x in self.roots(v, &p, w, false).into_iter().take(4) { let mut q = p.clone(); q.push((v, x)); out.push(q) }
                }
                out
            }
        }
    }
}

fn near(a: Cx, b: Cx, by: f64) -> bool { (a - b).abs() <= by * (a.abs() + b.abs()).max(1e-9) }
/// Believable but unremarkable values.
fn sample(k: usize, j: usize) -> f64 { 0.4 + 2.7 * ((k as f64 + 1.0) * (0.618_034 + 0.137_1 * j as f64) + 0.29 * j as f64).fract() }

fn zeros(f: &Fact, v: char, at: &[(char, Cx)], w: Way, fine: bool) -> Vec<Cx> {
    let mut p = at.to_vec();
    p.push((v, ONE));
    let last = p.len() - 1;
    let real = Way { i: false, ..w };
    let mut g = |x: f64| { p[last].1 = re(x); let y = if w.i { let y = f.gap(&p, w); if y.1.abs() > 1e-9 * y.0.abs().max(1e-9) { y.abs() } else { y.0 } } else { f.gap(&p, real).0 }; if y.is_finite() { y } else { f64::NAN } };
    let n = if fine { 5000 } else { 1200 };
    let turn = trig(&f.l.e) || trig(&f.r.e);
    let place = |k: i32| {
        let t = (k as f64 + 0.317) / n as f64;
        if turn { t * if w.deg { 401.0 } else { 7.01 } } else { 0.5 * (t * if fine { 24.0 } else { 9.0 }).sinh() }
    };
    let mut out: Vec<f64> = vec![];
    let pts: Vec<(f64, f64)> = (-n..=n).map(|k| { let x = place(k); (x, g(x)) }).collect();
    let live = pts.iter().filter(|p| p.1.is_finite()).count();
    if live == 0 || pts.iter().filter(|p| p.1.abs() < 1e-13).count() > live / 2 { return vec![] }
    for k in 1..pts.len() {
        let ((a, fa), (b, fb)) = (pts[k - 1], pts[k]);
        if fb == 0.0 { out.push(b); continue }
        if fa.is_nan() != fb.is_nan() {
            // a root right at the edge of where it has a value, such as √(x − 2) = 0
            let (mut yes, mut no, top) = if fa.is_nan() { (b, a, fb.abs()) } else { (a, b, fa.abs()) };
            for _ in 0..80 { let m = (yes + no) / 2.0; if g(m).is_nan() { no = m } else { yes = m } }
            if g(yes).abs() <= 1e-5 * top { out.push(if (no - yes).abs() < 1e-9 && g(no).abs() <= g(yes).abs() { no } else { yes }) }
        }
        if fa * fb < 0.0 {
            let (mut lo, mut hi, mut fl) = (a, b, fa);
            for _ in 0..90 {
                let m = (lo + hi) / 2.0;
                let fm = g(m);
                if fm == 0.0 { lo = m; hi = m; break }
                if fm * fl < 0.0 { hi = m } else { lo = m; fl = fm }
            }
            let m = (lo + hi) / 2.0;
            if g(m).abs() <= 1e-6 * fa.abs().max(fb.abs()) { out.push(m) }
        } else if k + 1 < pts.len() && fb.abs() <= fa.abs() && fb.abs() <= pts[k + 1].1.abs() && fa * pts[k + 1].1 > 0.0 {
            // touching zero without crossing it
            let (mut lo, mut hi) = (a, pts[k + 1].0);
            for _ in 0..70 {
                let (c, d) = (lo + (hi - lo) * 0.382, lo + (hi - lo) * 0.618);
                if g(c).abs() < g(d).abs() { hi = d } else { lo = c }
            }
            let m = (lo + hi) / 2.0;
            let best = [m, (m * 1e6).round() / 1e6].into_iter().min_by(|a, b| g(*a).abs().total_cmp(&g(*b).abs())).unwrap();
            if g(best).abs() <= 1e-8 * fa.abs().max(pts[k + 1].1.abs()) { out.push(best) }
        }
        if out.len() > 60 { break }
    }
    let mut out: Vec<Cx> = out.into_iter().map(re).collect();
    if (out.is_empty() || w.i) && !turn && fine {
        // no real ones, so look for complex ones
        let c = Way { i: true, ..w };
        for k in 0..24 {
            let mut z = Cx(6.0 * sample(k, 0) - 9.0, 5.0 * sample(k, 1) - 5.0);
            for _ in 0..60 {
                p[last].1 = z;
                let y = f.gap(&p, c);
                p[last].1 = z + re(1e-6);
                let d = (f.gap(&p, c) - y) / re(1e-6);
                let step = y / d;
                if !step.ok() { break }
                z = z - step;
                if step.abs() < 1e-13 * (1.0 + z.abs()) { break }
            }
            p[last].1 = z;
            if z.ok() && f.holds(&p, c, 0.0) == Some(true) && !out.iter().any(|o| near(*o, z, 1e-5)) { out.push(z) }
        }
    }
    out
}

/// Whether two sides are equal whatever their letters are.
fn alike(a: &Side, b: &Side, known: &At, w: Way, marks: &Marks) -> Option<bool> {
    let area = [a, b].iter().flat_map(|s| letters(&s.e, w)).find_map(|c| match marks.get(c) { Some(Mark::Area(_, v)) => Some(*v), _ => None });
    if let Some(v) = area { return same_slope(&a.e, &b.e, v, w, marks) }
    let mut names = letters(&a.e, w);
    for c in letters(&b.e, w) { if !names.contains(&c) { names.push(c) } }
    names.retain(|c| !known.iter().any(|k| k.0 == *c));
    let slack = if a.rough || b.rough { 0.005 } else { 1e-9 };
    let off = a.off.or(b.off).unwrap_or(0.0);
    let (mut good, mut top, mut worst) = (0, 0f64, vec![]);
    let spans: &[(f64, f64)] = if names.is_empty() { &[(1.0, 1.0)] } else { &[(0.3, 2.2), (0.05, 0.95), (1.1, 6.0), (-2.4, -0.2)] };
    for (lo, hi) in spans {
        for k in 0..14 {
            let mut at = known.clone();
            for (j, c) in names.iter().enumerate() { at.push((*c, re(lo + (hi - lo) * (sample(k, j) - 0.4) / 2.7))) }
            let (x, y) = (eval(&a.e, &at, w), eval(&b.e, &at, w));
            if !x.ok() || !y.ok() { continue }
            good += 1;
            top = top.max(x.abs()).max(y.abs());
            worst.push(((x - y).abs(), x.abs() + y.abs()));
        }
        if good >= 6 { break }
    }
    if good == 0 || !names.is_empty() && good < 4 { return None }
    Some(worst.iter().all(|(d, s)| *d <= slack * s || *d <= 1e-12 * top || *d <= off))
}

fn slope(e: &Expr, v: char, at: &At, w: Way) -> Cx {
    let mut p = at.clone();
    let k = p.iter().position(|x| x.0 == v).unwrap_or_else(|| { p.push((v, ONE)); p.len() - 1 });
    let x = p[k].1;
    let h = 1e-3 * x.abs().max(0.1);
    let mut f = |d: f64| { p[k].1 = x + re(d * h); eval(e, &p, w) };
    // accurate to the fourth power of the step
    (re(8.0) * (f(1.0) - f(-1.0)) - (f(2.0) - f(-2.0))) / re(12.0 * h)
}
/// Whether two expressions with integrals in them have the same derivative.
fn same_slope(a: &Expr, b: &Expr, v: char, w: Way, marks: &Marks) -> Option<bool> {
    let mut names = vec![v];
    let mut areas: Vec<(char, &Expr)> = vec![];
    let mut todo: Vec<char> = letters(a, w).into_iter().chain(letters(b, w)).collect();
    while let Some(c) = todo.pop() {
        if names.contains(&c) { continue }
        names.push(c);
        if let Some(Mark::Area(g, u)) = marks.get(c) { if *u != v { return None } areas.push((c, g)); todo.extend(letters(g, w)) }
    }
    let mut good = 0;
    for k in 0..24 {
        let at: At = names.iter().enumerate().map(|(j, c)| (*c, re(sample(k, j) * if k % 2 == 0 { 1.0 } else { 0.3 }))).collect();
        let all = |e: &Expr| areas.iter().fold(slope(e, v, &at, w), |s, (c, g)| s + slope(e, *c, &at, w) * eval(g, &at, w));
        let (x, y) = (all(a), all(b));
        if !x.ok() || !y.ok() { continue }
        good += 1;
        if (x - y).abs() > 2e-6 * (x.abs() + y.abs() + eval(a, &at, w).abs() + eval(b, &at, w).abs() + 1e-6) { return Some(false) }
    }
    (good >= 4).then_some(true)
}
/// Whether g is the derivative of e.
fn slope_is(e: &Expr, v: char, g: &Expr, w: Way) -> Option<bool> {
    let mut names = letters(e, w);
    for c in letters(g, w).into_iter().chain([v]) { if !names.contains(&c) { names.push(c) } }
    let mut good = 0;
    for k in 0..24 {
        let at: At = names.iter().enumerate().map(|(j, c)| (*c, re(sample(k, j) * if k % 2 == 0 { 1.0 } else { 0.3 }))).collect();
        let (a, b) = (slope(e, v, &at, w), eval(g, &at, w));
        if !a.ok() || !b.ok() { continue }
        good += 1;
        let size = eval(e, &at, w).abs() + b.abs() + 1e-6;
        if (a - b).abs() > 2e-6 * size { return Some(false) }
    }
    (good >= 4).then_some(true)
}

#[derive(Clone, Debug, PartialEq)]
enum Link { Same, Extra, Lost(Lost), No }
#[derive(Clone, Copy, Debug, PartialEq)]
enum Lost { Zero, Sign, Other }

fn lost(gone: &[Cx], kept: &[Cx]) -> Lost {
    if gone.iter().any(|x| x.abs() < 1e-9) { Lost::Zero }
    else if gone.iter().all(|g| kept.iter().any(|k| near(k.neg(), *g, 1e-6))) { Lost::Sign }
    else { Lost::Other }
}

/// How a new line e is related to one above it, p, given some known values. None if they can't be compared.
fn link(p: &Stmt, e: &Stmt, known: &At, w: Way, marks: &Marks) -> Option<Link> {
    let free = |s: &Stmt| s.letters(w).into_iter().filter(|c| !known.iter().any(|k| k.0 == *c)).collect::<Vec<_>>();
    let (pv, ev) = (free(p), free(e));
    if let ([a], [b]) = (&p.alts[..], &e.alts[..]) && let ([a], [b]) = (&a[..], &b[..]) && a.rel == b.rel && a.l.e == b.l.e
        && pv.iter().chain(&ev).any(|c| matches!(marks.get(*c), Some(Mark::Area(..)))) {
        return alike(&a.r, &b.r, known, w, marks).map(|y| if y { Link::Same } else { Link::No });
    }
    if pv.is_empty() || ev.iter().any(|c| !pv.contains(c)) || ev.len() < pv.len() { return None }
    let slack = p.slack().max(e.slack());
    if !p.equal() || !e.equal() { return if p.equal() { None } else { region(p, e, known, &pv, w) } }
    if pv.len() == 1 {
        let v = pv[0];
        let had = p.roots(v, known, w, true);
        if had.is_empty() { return None }
        let with = |x: Cx| { let mut a = known.clone(); a.push((v, x)); a };
        if let Some((_, x, off)) = e.fixes(w) {
            let hit = had.iter().any(|h| (*h - x).abs() <= off) || p.holds(&with(x), w, slack) == Some(true);
            return Some(if !hit { Link::No } else if had.len() > 1 && !p.trig() { Link::Lost(lost(&had.iter().copied().filter(|h| (*h - x).abs() > off).collect::<Vec<_>>(), &[x])) } else { Link::Same });
        }
        let offs: Vec<f64> = e.alts.iter().filter_map(|a| a[0].fixes(w)).map(|f| f.2).collect();
        let off = |x: Cx| offs.iter().copied().fold(0.0, f64::max).max(x.abs() * slack.max(1e-6));
        let now = e.roots(v, known, w, true);
        let fits = |x: Cx, s: &Stmt, l: &[Cx]| s.holds(&with(x), w, slack) == Some(true) || l.iter().any(|h| (*h - x).abs() <= off(x));
        let (kept, gone): (Vec<Cx>, Vec<Cx>) = had.iter().partition(|x| fits(**x, e, &now));
        let more = now.iter().any(|x| !fits(*x, p, &had));
        return Some(match (kept.is_empty(), gone.is_empty(), more) {
            (_, true, false) => Link::Same,
            (_, true, true) => Link::Extra,
            (false, false, false) if !p.trig() => Link::Lost(lost(&gone, &kept)),
            (false, false, false) => Link::Same,
            _ => Link::No,
        });
    }
    let all = |a: &Stmt, b: &Stmt| {
        let r: Vec<bool> = a.points(known, w).iter().filter_map(|x| b.holds(x, w, slack)).collect();
        (r.len() >= 3).then(|| r.iter().all(|x| *x))
    };
    let on = all(p, e)?;
    if on { return Some(Link::Same) }
    Some(if all(e, p) == Some(true) { Link::Lost(Lost::Other) } else { Link::No })
}

/// Compares inequalities by which values make them true.
fn region(p: &Stmt, e: &Stmt, known: &At, vars: &[char], w: Way) -> Option<Link> {
    let mut pts: Vec<At> = vec![];
    let mut inner = usize::MAX;
    if let [v] = vars {
        let mut ends: Vec<f64> = vec![];
        for s in [p, e] { for f in s.alts.iter().flatten() { ends.extend(zeros(&Fact { rel: Rel::Eq, ..f.clone() }, *v, known, w, true).iter().filter(|x| x.1 == 0.0).map(|x| x.0)) } }
        // where something is undefined matters too, such as 1/x at 0
        ends.extend([0.0, -1.0, 1.0]);
        ends.sort_by(f64::total_cmp);
        ends.dedup_by(|a, b| (*a - *b).abs() <= 1e-7 * a.abs().max(1.0));
        let mut xs = vec![ends[0] - 1.7, ends[ends.len() - 1] + 1.7];
        xs.extend(ends.windows(2).map(|p| (p[0] + p[1]) / 2.0));
        if e.equal() {
            // the critical values, found with = in place of the inequality
            let had: Vec<Cx> = p.alts.iter().flatten().flat_map(|f| zeros(&Fact { rel: Rel::Eq, ..f.clone() }, *v, known, w, true)).collect();
            let now = e.roots(*v, known, w, true);
            return Some(if !now.is_empty() && now.iter().all(|x| had.iter().any(|h| near(*h, *x, 1e-6))) { Link::Same } else { Link::No });
        }
        inner = xs.len();
        xs.extend(ends);
        for x in xs { let mut a = known.clone(); a.push((*v, re(x))); pts.push(a) }
    } else {
        if e.equal() { return None }
        for k in 0..240 { let mut a = known.clone(); for (j, c) in vars.iter().enumerate() { a.push((*c, re((sample(k, j) - 1.75) * if k % 2 == 0 { 2.0 } else { 7.0 }))) } pts.push(a) }
    }
    let (mut more, mut less, mut both, mut wide, mut extra) = (false, false, false, false, false);
    for (k, a) in pts.iter().enumerate() {
        let (x, y) = (p.holds(a, w, 0.0) == Some(true), e.holds(a, w, 0.0) == Some(true));
        more |= y && !x;
        extra |= y && !x && k < inner;
        less |= x && !y;
        wide |= x && !y && k < inner;
        both |= x && y;
    }
    Some(match (more, less, both) { (false, false, true) => Link::Same, (true, false, true) if extra => Link::Extra, (false, true, true) if wide => Link::Lost(Lost::Other), _ => Link::No })
}

/// Points where two lines are both true.
fn meet(a: &Fact, b: &Fact, known: &At, w: Way) -> (usize, Vec<At>) {
    let mut free = a.letters(w);
    for c in b.letters(w) { if !free.contains(&c) { free.push(c) } }
    free.retain(|c| !known.iter().any(|k| k.0 == *c));
    let n = free.len();
    let mut out: Vec<At> = vec![];
    if n < 2 || a.rel != Rel::Eq || b.rel != Rel::Eq { return (n, out) }
    for k in 0..36 {
        let (i, j) = (k % n, (k + 1 + (k / n) % (n - 1)) % n);
        let mut p = known.clone();
        let from = p.len();
        for (m, c) in free.iter().enumerate() { p.push((*c, re(if (m == i || m == j) && k % 3 == 2 { sample(k, m) * 4.0 - 8.0 } else { sample(k, m) * if k % 3 == 1 { 3.0 } else { 1.0 } }))) }
        let (x, y) = (from + i, from + j);
        for _ in 0..50 {
            let (f, g) = (a.gap(&p, w).0, b.gap(&p, w).0);
            let mut d = |z: usize| { let q = p[z].1; let h = 1e-6 * q.abs().max(1e-3); p[z].1 = q + re(h); let r = ((a.gap(&p, w).0 - f) / h, (b.gap(&p, w).0 - g) / h); p[z].1 = q; r };
            let ((fx, gx), (fy, gy)) = (d(x), d(y));
            let t = fx * gy - fy * gx;
            let (u, v) = ((f * gy - g * fy) / t, (fx * g - gx * f) / t);
            if !u.is_finite() || !v.is_finite() || t.abs() <= 1e-7 * (fx * gy).abs().max((fy * gx).abs()) { p[x].1 = re(f64::INFINITY); break }
            p[x].1.0 -= u;
            p[y].1.0 -= v;
            if u.abs() <= 1e-14 * p[x].1.abs() && v.abs() <= 1e-14 * p[y].1.abs() { break }
        }
        if p.iter().any(|q| q.1.abs() > 1e9) { continue }
        if a.holds(&p, w, 0.0) == Some(true) && b.holds(&p, w, 0.0) == Some(true) && !out.iter().any(|o| o.iter().zip(&p).all(|(a, b)| near(a.1, b.1, 1e-6))) { out.push(p) }
    }
    (n, out)
}

/// What a line adds to its points: the values of dy/dx and d²y/dx² there.
fn with_slopes(p: &Stmt, pts: Vec<At>, wanted: &[(char, char, char, u8)], w: Way) -> Vec<At> {
    let [a] = &p.alts[..] else { return vec![] };
    let [f] = &a[..] else { return vec![] };
    pts.into_iter().filter_map(|mut at| {
        for (c, y, x, n) in wanted {
            let both = Expr::Sub(Box::new(f.l.e.clone()), Box::new(f.r.e.clone()));
            let d = |at: &At| slope(&both, *x, at, w).neg() / slope(&both, *y, at, w);
            let v = if *n == 1 { d(&at) } else {
                // move along the curve a little each way and see how the gradient changes
                let (xk, yk) = (at.iter().position(|a| a.0 == *x)?, at.iter().position(|a| a.0 == *y)?);
                let h = 1e-3 * at[xk].1.abs().max(0.1);
                let step = |s: f64| {
                    let mut q = at.clone();
                    let g = d(&at);
                    q[xk].1 = at[xk].1 + re(s);
                    q[yk].1 = at[yk].1 + g * re(s);
                    for _ in 0..20 { let k = eval(&both, &q, w) / slope(&both, *y, &q, w); if !k.ok() { return NAN } q[yk].1 = q[yk].1 - k }
                    d(&q)
                };
                (step(h) - step(-h)) / re(2.0 * h)
            };
            if !v.ok() { return None }
            at.push((*c, v));
        }
        Some(at)
    }).collect()
}

struct Said { mark: &'static str, say: String }
fn said(mark: &'static str, say: &str) -> Said { Said { mark, say: say.into() } }

struct Page { marks: Marks, w: Way, facts: Vec<(usize, Stmt)>, new: Vec<usize> }

impl Page {
    /// Known values to try: the latest for each letter, and each of a letter's other values in turn.
    fn known(&self, not: Option<char>, open: &[char]) -> Vec<At> {
        let mut all: Vec<(char, Vec<Cx>)> = vec![];
        for (_, s) in self.facts.iter().rev() {
            for a in &s.alts {
                if let [f] = &a[..] && let Some((c, x, _)) = f.fixes(self.w) && Some(c) != not {
                    match all.iter_mut().find(|k| k.0 == c) { Some(k) => k.1.push(x), None => all.push((c, vec![x])) }
                }
            }
        }
        if all.is_empty() { return vec![] }
        let base: At = all.iter().map(|k| (k.0, k.1[0])).collect();
        let mut out = vec![base.clone()];
        for (i, k) in all.iter().enumerate() { for x in k.1.iter().skip(1).take(3) { let mut b = base.clone(); b[i].1 = *x; out.push(b) } }
        if base.iter().any(|k| open.contains(&k.0)) {
            for b in out.clone() { let b: At = b.into_iter().filter(|k| !open.contains(&k.0)).collect(); if !b.is_empty() && !out.contains(&b) { out.push(b) } }
        }
        out
    }

    fn judge(&self, e: &Stmt) -> Said {
        let (w, marks) = (self.w, &self.marks);
        let vars = e.letters(w);
        let one = match &e.alts[..] { [a] if a.len() == 1 => Some(&a[0]), _ => None };
        if vars.is_empty() {
            return match e.holds(&[], w, 0.0) { Some(true) => said("ok", ""), Some(false) => said("bad", "This isn’t true. Work out both sides again."), None => said("ask", "I can’t work this one out.") };
        }
        if let Some(f) = one && f.rel == Rel::Eq && alike(&f.l, &f.r, &vec![], w, marks) == Some(true) {
            let bare = matches!(&f.l.e, Expr::Var(c) if matches!(marks.get(*c), Some(Mark::Area(..))));
            return said("ok", if bare && !self.has_c(&f.r.e, &f.l.e) { "Add $+\\,c$, as this integral has no limits." } else { "" });
        }
        if let Some(f) = one && matches!(&f.l.e, Expr::Var(c) if matches!(marks.get(*c), Some(Mark::Area(..)))) && alike(&f.l, &f.r, &vec![], w, marks) == Some(false) {
            return said("bad", "Check the integration. Differentiating this doesn’t give what’s inside the integral.");
        }
        // every line about these letters, or about letters those lines bring in
        let mut web = vars.clone();
        for _ in 0..4 { for (_, s) in &self.facts { let l = self.all(s); if l.iter().any(|c| web.contains(c)) { for c in l { if !web.contains(&c) { web.push(c) } } } } for c in web.clone() { if let Some(Mark::Slope(y, x, _)) = marks.get(c) { for c in [*y, *x] { if !web.contains(&c) { web.push(c) } } } } }
        if let Some((v, x, off)) = e.fixes(w) && self.facts.iter().any(|f| f.1.fixes(w).is_some_and(|g| g.0 == v && (g.1 - x).abs() <= off.max(g.2))) { return said("ok", "") }
        let put = e.fixes(w).map(|f| f.0);
        let near: Vec<&Stmt> = self.facts.iter().rev().filter(|f| put.is_none() || !self.new.contains(&f.0) || f.1.fixes(w).map(|x| x.0) != put).map(|f| &f.1).filter(|s| s.letters(w).iter().any(|c| web.contains(c))).take(9).collect();
        if near.is_empty() { return said("new", "") }
        let (mut soft, mut wrong): (Option<Link>, Option<&Stmt>) = (None, None);
        for (k, p) in near.iter().enumerate() {
            match link(p, e, &vec![], w, marks) {
                Some(Link::Same) => return said("ok", ""),
                Some(Link::No) => { wrong.get_or_insert(p); }
                Some(l) => if soft.is_none() && (k == 0 || matches!(l, Link::Lost(_))) { soft = Some(l) },
                None => {}
            }
        }
        let fixes = e.fixes(w).map(|f| f.0);
        let mut settled = false;
        for known in self.known(fixes, &vars) {
            if vars.iter().all(|c| known.iter().any(|k| k.0 == *c)) {
                match e.holds(&known, w, 0.005f64.min(e.slack())) { Some(true) => return said("ok", ""), Some(false) => settled = true, None => {} }
            }
            for p in &near {
                match link(p, e, &known, w, marks) {
                    Some(Link::Same | Link::Lost(_)) => return said("ok", ""),
                    Some(_) => settled = true,
                    None => {}
                }
            }
        }
        if let Some(l) = soft { return self.softly(l, e) }
        if let Some(s) = self.calculus(e, &near) { return s }
        let none = vec![vec![]];
        let known = self.known(fixes, &vars);
        for known in none.iter().chain(&known) {
            for (i, a) in near.iter().enumerate() {
                for b in &near[..i] {
                    if !a.equal() || !b.equal() {
                        if let ([x], [y]) = (&a.alts[..], &b.alts[..]) && known.is_empty() {
                            let both = Stmt { alts: vec![x.iter().chain(y).cloned().collect()] };
                            if both.letters(w).len() == vars.len() && !e.equal() && link(&both, e, known, w, marks) == Some(Link::Same) { return said("ok", "") }
                        }
                        continue;
                    }
                    for x in a.alts.iter().take(2) {
                        for y in b.alts.iter().take(2) {
                            let (n, pts) = meet(&x[0], &y[0], known, w);
                            if pts.is_empty() || n > 2 && pts.len() < 4 { continue }
                            let r: Vec<bool> = pts.iter().filter(|p| vars.iter().all(|c| p.iter().any(|k| k.0 == *c))).filter_map(|p| if let Some((v, x, off)) = e.fixes(w) { p.iter().find(|k| k.0 == v).map(|k| (k.1 - x).abs() <= off.max(1e-6 * x.abs())) } else { e.holds(p, w, e.slack()) }).collect();
                            if r.is_empty() { continue }
                            if r.iter().all(|x| *x) || fixes.is_some() && n == 2 && r.iter().any(|x| *x) { return said("ok", "") }
                            settled |= n == 2;
                        }
                    }
                }
            }
        }
        if w.i && near.iter().any(|p| p.letters(w).len() > 1) { return said("ask", "I can’t check this step with complex numbers.") }
        if let Some(p) = wrong { return self.blame(p, e) }
        if settled { return said("bad", "This doesn’t fit with the lines above.") }
        if fixes.is_some() || vars.iter().any(|c| !self.facts.iter().any(|f| f.1.letters(w).contains(c))) { return said("new", "") }
        said("ask", "I can’t tell if this follows. That’s fine if you’ve put in values from the question.")
    }

    /// Its letters, with the two in each dy/dx.
    fn all(&self, s: &Stmt) -> Vec<char> {
        let mut v = s.letters(self.w);
        for c in v.clone() { if let Some(Mark::Slope(y, x, _)) = self.marks.get(c) { v.extend([*y, *x]) } }
        v
    }

    /// Whether an integral's answer has a constant that wasn't in what was integrated.
    fn has_c(&self, answer: &Expr, area: &Expr) -> bool {
        let Expr::Var(c) = area else { return true };
        let Some(Mark::Area(g, v)) = self.marks.get(*c) else { return true };
        let had = letters(g, self.w);
        letters(answer, self.w).iter().any(|c| c != v && !had.contains(c))
    }

    fn softly(&self, l: Link, e: &Stmt) -> Said {
        if e.fixes(self.w).is_some() { return said("ok", "") }
        match l {
            Link::Extra if !e.equal() => said("note", "This lets in values that don’t fit the line above, so keep the line above in mind too."),
            Link::Extra => said("note", "This can add solutions that don’t fit the line above. Test your answers at the end."),
            Link::Lost(k) => said("note", missing(k)),
            _ => said("ok", ""),
        }
    }

    fn calculus(&self, e: &Stmt, near: &[&Stmt]) -> Option<Said> {
        let (w, marks) = (self.w, &self.marks);
        let vars = e.letters(w);
        let explicit = |s: &Stmt| -> Option<(char, Side)> { match &s.alts[..] { [a] => match &a[..] { [Fact { l: Side { e: Expr::Var(c), .. }, r, rel: Rel::Eq }] => Some((*c, r.clone())), _ => None }, _ => None } };
        let slope_of = |c: char| match marks.get(c) { Some(Mark::Slope(y, x, n)) => Some((c, *y, *x, *n)), _ => None };
        let wanted: Vec<_> = vars.iter().filter_map(|c| slope_of(*c)).collect();
        let mut wrong = false;
        if !wanted.is_empty() {
            for p in near {
                if let Some((c, r)) = explicit(p) && let Some((_, y, x, 1)) = slope_of(c) && let Some((d, s)) = explicit(e) && let Some((_, y2, x2, 2)) = slope_of(d) && (y, x) == (y2, x2) {
                    match slope_is(&r.e, x, &s.e, w) { Some(true) => return Some(said("ok", "")), Some(false) => wrong = true, None => {} }
                    continue;
                }
                let has = p.letters(w);
                if has.iter().any(|c| marks.get(*c).is_some()) || !wanted.iter().all(|k| has.contains(&k.1) && has.contains(&k.2)) { continue }
                for known in self.known(None, &[]).into_iter().chain([vec![]]) {
                    let known: At = known.into_iter().filter(|k| has.contains(&k.0) && !wanted.iter().any(|w| w.1 == k.0)).collect();
                    let r: Vec<bool> = with_slopes(p, p.points(&known, w), &wanted, w).iter().filter_map(|at| e.holds(at, w, 1e-6)).collect();
                    if r.is_empty() || known.is_empty() && r.len() < 3 { continue }
                    if r.iter().all(|x| *x) { return Some(said("ok", "")) }
                    if e.fixes(w).is_none() || !known.is_empty() { wrong = true }
                }
            }
            return wrong.then(|| said("bad", "Check the differentiation. This doesn’t match the line you started from."));
        }
        for p in near {
            // gradient = 0 at a stationary point
            for (c, ..) in p.letters(w).iter().filter_map(|c| slope_of(*c)) {
                if matches!(link(p, e, &vec![(c, re(0.0))], w, marks), Some(Link::Same | Link::Lost(_))) { return Some(said("ok", "")) }
            }
            // and back again: dy/dx = 2x gives y = x² + c
            if let Some((c, g)) = explicit(p) && let Some((_, y, x, n)) = slope_of(c) && let Some((d, f)) = explicit(e) && !letters(&f.e, w).is_empty() && (n == 1 && d == y || n == 2 && matches!(slope_of(d), Some((_, a, b, 1)) if (a, b) == (y, x))) && letters(&g.e, w).iter().all(|c| *c == x) {
                return Some(match slope_is(&f.e, x, &g.e, w) {
                    Some(true) => said("ok", if letters(&f.e, w).iter().any(|c| *c != x) { "" } else { "Add $+\\,c$, unless you’ve already found it." }),
                    _ => said("bad", "Check the integration. Differentiating this doesn’t give the line above."),
                });
            }
        }
        None
    }

    /// Looks for the slip in a line that doesn't follow.
    fn blame(&self, p: &Stmt, e: &Stmt) -> Said {
        if let [a] = &e.alts[..] && let [f] = &a[..] && e.fixes(self.w).is_none() {
            for left in [true, false] {
                let s = if left { &f.l } else { &f.r };
                for (new, term) in flips(&s.e) {
                    let t = Side { e: new, ..s.clone() };
                    let g = if left { Fact { l: t, ..f.clone() } } else { Fact { r: t, ..f.clone() } };
                    if link(p, &Stmt { alts: vec![vec![g]] }, &vec![], self.w, &self.marks) == Some(Link::Same) { return Said { mark: "bad", say: format!("Check the sign of ${}$.", self.show(&term)) } }
                }
            }
            if f.rel != Rel::Eq {
                let turned = |r| match r { Rel::Lt => Rel::Gt, Rel::Gt => Rel::Lt, Rel::Le => Rel::Ge, _ => Rel::Le };
                let edge = |r| match r { Rel::Lt => Rel::Le, Rel::Gt => Rel::Ge, Rel::Le => Rel::Lt, _ => Rel::Gt };
                let test = |rel| link(p, &Stmt { alts: vec![vec![Fact { rel, ..f.clone() }]] }, &vec![], self.w, &self.marks) == Some(Link::Same);
                if test(turned(f.rel)) { return said("bad", "The inequality sign should be the other way round. Multiplying or dividing by a negative number flips it.") }
                if test(edge(f.rel)) { return said("bad", "Check whether the end value is included. This changed between < and ≤, or > and ≥.") }
            }
        }
        if !e.equal() || !p.equal() { return said("bad", "This isn’t true for the same values as the line above.") }
        // a value that fits one line and not the other shows it best
        if let [v] = p.letters(self.w)[..] && self.marks.get(v).is_none() {
            let whole = |x: &&Cx| x.1 == 0.0 && (x.0 * 100.0 - (x.0 * 100.0).round()).abs() < 1e-7;
            if let Some(x) = p.roots(v, &vec![], self.w, true).iter().filter(whole).find(|x| e.holds(&[(v, **x)], self.w, 0.0) == Some(false)) {
                return Said { mark: "bad", say: format!("This doesn’t follow. ${} = {}$ fits the line above, but not this one.", Expr::Var(v).latex(), neat(x.0).replace('−', "-")) };
            }
        }
        if e.fixes(self.w).is_some() { return said("bad", "Put this value into the line above. The two sides don’t come out equal.") }
        // two different equations in the same letters may both be given, unless this one is the other made into a formula
        let subject = |s: &Stmt| match &s.alts[..] { [a] => match &a[..] { [Fact { l: Side { e: Expr::Var(c), .. }, r, .. }] if !letters(&r.e, self.w).contains(c) => Some(*c), _ => None }, _ => None };
        if p.letters(self.w).len() > 1 && (subject(e).is_none() || subject(e) == subject(p)) { return said("ask", "This isn’t the line above rearranged. That’s fine if it’s a second equation.") }
        said("bad", "This doesn’t follow from the line above.")
    }

    fn show(&self, e: &Expr) -> String {
        let mut t = e.latex();
        for (i, m) in self.marks.0.iter().enumerate() {
            let c = char::from_u32(FIRST + i as u32).unwrap_or('Ж');
            let name = match m { Mark::Slope(y, x, 1) => format!(r"\frac{{d{y}}}{{d{x}}}"), Mark::Slope(y, x, _) => format!(r"\frac{{d^{{2}}{y}}}{{d{x}^{{2}}}}"), Mark::Area(g, x) => format!(r"\int {}\,d{x}", g.latex()) };
            t = t.replace(c, &name);
        }
        t
    }

    /// Compares two values that should be equal, one written after the other.
    fn equals(&self, was: &Side, now: &Side, loose: bool) -> Said {
        let (w, marks) = (self.w, &self.marks);
        match alike(was, now, &vec![], w, marks) {
            Some(true) => {
                let area = matches!(&was.e, Expr::Var(c) if matches!(marks.get(*c), Some(Mark::Area(..)))) && !matches!(&now.e, Expr::Var(_));
                return said("ok", if area && !self.has_c(&now.e, &was.e) { "Add $+\\,c$, as this integral has no limits." } else { "" });
            }
            None => return said("ask", "I can’t compare this with the line above."),
            _ => {}
        }
        for known in self.known(None, &[]) { if alike(was, now, &known, w, marks) == Some(true) { return said("ok", "") } }
        let (mut a, b) = (letters(&was.e, w), letters(&now.e, w));
        // new letters, or letters replaced by numbers from the question
        if b.iter().any(|c| !a.contains(c)) || b.len() < a.len() && b.is_empty() { return said("ask", "I can’t tell if this follows. That’s fine if you’ve put in values from the question.") }
        if loose && a.len() == 1 {
            if slope_is(&was.e, a[0], &now.e, w) == Some(true) { return said("new", "This is the derivative of the line above, so write it as one, such as $\\frac{dy}{dx} = \\ldots$") }
            if slope_is(&now.e, a[0], &was.e, w) == Some(true) { return said("new", "This is the integral of the line above, so write it as one, with $+\\,c$.") }
        }
        for (new, term) in flips(&now.e) {
            if alike(was, &Side { e: new, ..now.clone() }, &vec![], w, marks) == Some(true) { return Said { mark: "bad", say: format!("Check the sign of ${}$.", self.show(&term)) } }
        }
        a.retain(|c| marks.get(*c).is_none());
        // a pair of values that shows the difference
        for x in [2.0, 3.0, 1.0, 5.0, 10.0, 30.0, 0.5] {
            let at: At = a.iter().enumerate().map(|(k, c)| (*c, re(x + k as f64))).collect();
            let (p, q) = (eval(&was.e, &at, w), eval(&now.e, &at, w));
            if p.ok() && q.ok() && p.1 == 0.0 && q.1 == 0.0 && (p - q).abs() > 1e-6 * (p.abs() + q.abs()) {
                let n = neat;
                if at.is_empty() { return Said { mark: "bad", say: format!("These aren’t equal: {} before, but {} here.", n(p.0), n(q.0)) } }
                let v: Vec<String> = at.iter().map(|k| format!("${} = {}$", Expr::Var(k.0).latex(), k.1.0)).collect();
                return Said { mark: "bad", say: format!("These aren’t equal. When {}, it was {} before, but it’s {} here.", v.join(" and "), n(p.0), n(q.0)) };
            }
        }
        said("bad", "This isn’t equal to what came before it.")
    }
}

/// 10 rather than 10.0, and three figures for anything that isn't whole.
fn neat(x: f64) -> String {
    if (x - x.round()).abs() < 1e-9 * x.abs().max(1.0) && x.abs() < 1e7 { format!("{}", x.round() + 0.0).replace('-', "−") } else { crate::lab::num(x) }
}

fn missing(k: Lost) -> &'static str {
    match k {
        Lost::Zero => "This loses the solution 0. Did you divide by something that could be 0? Take it out as a factor instead.",
        Lost::Sign => "The line above has a negative solution too. Did you leave out ±? If it can’t count here, say why.",
        Lost::Other => "This is only one of the cases of the line above. If the others can’t count, say why.",
    }
}

/// The same sum with one term's sign changed, for each of its terms.
fn flips(e: &Expr) -> Vec<(Expr, Expr)> {
    fn go(e: &Expr, up: bool, out: &mut Vec<(bool, Expr)>) {
        match e {
            Expr::Add(a, b) => { go(a, up, out); go(b, up, out) }
            Expr::Sub(a, b) => { go(a, up, out); go(b, !up, out) }
            Expr::Neg(a) => go(a, !up, out),
            e => out.push((up, e.clone())),
        }
    }
    let mut t = vec![];
    go(e, true, &mut t);
    let sum = |t: &[(bool, Expr)]| t.iter().fold(None, |a: Option<Expr>, (up, e)| Some(match (a, up) {
        (None, true) => e.clone(),
        (None, false) => Expr::Neg(Box::new(e.clone())),
        (Some(a), true) => Expr::Add(Box::new(a), Box::new(e.clone())),
        (Some(a), false) => Expr::Sub(Box::new(a), Box::new(e.clone())),
    })).unwrap_or(Expr::Num(0.0));
    (0..t.len().min(8)).filter(|k| t[*k].1 != Expr::Num(0.0)).map(|k| {
        let mut u = t.clone();
        u[k].0 = !u[k].0;
        (sum(&u), if t[k].0 { t[k].1.clone() } else { Expr::Neg(Box::new(t[k].1.clone())) })
    }).collect()
}

/// f(x) = … earlier on means f(2) later has its value put in.
fn functions(src: &[String]) -> Vec<String> {
    let mut known: Vec<(char, char, String)> = vec![];
    src.iter().map(|t| {
        let mut t: String = t.chars().filter(|c| !c.is_whitespace()).collect();
        let start = t.trim_start_matches(['⇒', '→', '∴']).to_string();
        let c: Vec<char> = start.chars().take(5).collect();
        let defines = c.len() == 5 && "fghpqFGH".contains(c[0]) && c[1] == '(' && c[2].is_alphabetic() && c[3] == ')' && c[4] == '=' && cut(&start, &["="]).len() >= 2;
        let had = known.iter().any(|k| defines && k.0 == c[0]);
        for (f, x, body) in &known {
            let mut from = 0;
            while let Some(i) = t[from..].find(&format!("{f}(")).map(|i| i + from) {
                let open = i + 1;
                let mut depth = 0;
                let Some(end) = t[open..].char_indices().find(|(_, c)| { depth += (*c == '(') as i32 - (*c == ')') as i32; depth == 0 }).map(|(k, _)| open + k) else { break };
                let arg = t[open + 1..end].to_string();
                let put: String = body.chars().map(|c| if c == *x { format!("({arg})") } else { c.to_string() }).collect();
                t = format!("{}({put}){}", &t[..i], &t[end + 1..]);
                from = i + put.len() + 2;
            }
        }
        if defines && !had {
            let sides = cut(&start, &["="]);
            known.push((c[0], c[2], sides[1].1.clone()));
            // the first line only says what it is, but its other sides can be checked
            t = sides[1..].iter().map(|s| s.1.clone()).collect::<Vec<_>>().join("=");
        }
        t
    }).collect()
}

fn run(src: &[String], given: &[usize], deg: bool) -> Vec<Said> {
    let src = functions(src);
    let mut marks = Marks::default();
    let lines: Vec<Line> = src.iter().map(|t| read(t, &mut marks)).collect();
    let i = src.iter().any(|t| parse_has_i(t)) && !src.iter().any(|t| t.contains('j'));
    let mut p = Page { marks, w: Way { deg, i }, facts: vec![], new: vec![] };
    let mut out: Vec<Said> = vec![];
    let mut last: Option<Side> = None;
    let mut loose = false;
    for (n, l) in lines.into_iter().enumerate() {
        let (all, chain, led) = match l {
            Line::Blank => { out.push(said("", "")); continue }
            Line::Odd => { out.push(said("ask", "I can’t read this line, so I’ve skipped it.")); last = None; continue }
            Line::Says { all, chain, led } => (all, chain, led),
        };
        let fresh = given.contains(&n);
        let mut say = said("new", "");
        // the parts of one line: a = b = c
        let inside = |p: &Page, from: usize| -> Option<Said> {
            let mut best = None;
            for k in from..chain.len() {
                let s = p.equals(&chain[k - 1], &chain[k], false);
                if s.mark == "bad" { return Some(s) }
                best = Some(if s.mark == "ask" || !s.say.is_empty() { s } else { best.unwrap_or(s) });
            }
            best
        };
        if all.is_empty() {
            // an expression by itself, or one that starts with =
            if let Some(was) = last.as_ref().filter(|_| !fresh) {
                say = p.equals(was, &chain[0], loose && !led);
                if say.mark == "bad" && !led && !loose { say = said("new", "") }
            } else if led { say = said("ask", "There’s nothing above this to compare it with.") }
            if say.mark != "bad" && let Some(s) = inside(&p, 1) && (s.mark == "bad" || say.mark == "new") { say = s }
            if led && let Some((_, s)) = p.facts.last().cloned() && let [a] = &s.alts[..] && let [f] = &a[..] && f.rel == Rel::Eq {
                p.facts.push((n, Stmt { alts: vec![vec![Fact { r: chain[chain.len() - 1].clone(), ..f.clone() }]] }));
            }
            loose = !led || loose;
            last = chain.last().cloned();
            out.push(say);
            continue;
        }
        loose = false;
        if !fresh && !p.facts.is_empty() || p.facts.is_empty() && all.iter().all(|s| s.letters(p.w).is_empty()) {
            let rank = |m: &str| ["new", "ok", "note", "ask", "bad"].iter().position(|x| *x == m).unwrap_or(0);
            for s in &all { let v = p.judge(s); if rank(v.mark) > rank(say.mark) || say.mark == "new" { say = v } }
        } else if let [s] = &all[..] && let [a] = &s.alts[..] && let [f] = &a[..] && f.rel == Rel::Eq && !fresh {
            let area = matches!(&f.l.e, Expr::Var(c) if matches!(p.marks.get(*c), Some(Mark::Area(..))));
            if area || alike(&f.l, &f.r, &vec![], p.w, &p.marks) == Some(true) { say = p.judge(s) }
        }
        if say.mark != "bad" && chain.len() > 2 && let Some(s) = inside(&p, 2) && (s.mark == "bad" || s.mark == "ok" && say.mark == "new") { say = s }
        last = chain.last().cloned();
        if say.mark == "new" { p.new.push(n) }
        p.facts.extend(all.into_iter().map(|s| (n, s)));
        out.push(say);
    }
    // answers given one to a line: have they all been given?
    let mut k = 0;
    while k < p.facts.len() {
        let Some((v, ..)) = p.facts[k].1.fixes(p.w) else { k += 1; continue };
        let mut end = k;
        while end + 1 < p.facts.len() && p.facts[end + 1].1.fixes(p.w).is_some_and(|f| f.0 == v) { end += 1 }
        if k > 0 && !given.contains(&p.facts[k].0) {
            let above = &p.facts[k - 1].1;
            if above.equal() && !above.trig() && above.letters(p.w) == [v] && above.fixes(p.w).is_none() {
                let got: Vec<(char, Cx, f64)> = p.facts[k..=end].iter().filter_map(|f| f.1.fixes(p.w)).collect();
                let had = above.roots(v, &vec![], p.w, true);
                let (kept, gone): (Vec<Cx>, Vec<Cx>) = had.iter().partition(|h| got.iter().any(|g| (**h - g.1).abs() <= g.2.max(1e-6 * h.abs())));
                let at = p.facts[end].0;
                if !gone.is_empty() && !kept.is_empty() && out[at].mark == "ok" { out[at] = said("note", missing(lost(&gone, &kept))) }
            }
        }
        k = end + 1;
    }
    out
}

fn parse_has_i(t: &str) -> bool {
    cut(t, &["=", "<", ">", "≤", "≥", ",", "or"]).iter().any(|s| parse(&s.1.replace('±', "+")).is_ok_and(|e| { let mut v = vec![]; e.vars(&mut v); v.contains(&'i') }))
}

/// Checks the lines, with the numbers of any that are new information.
pub fn check(src: &[String], given: &[usize]) -> Value {
    let turns = src.iter().any(|t| ["sin", "cos", "tan", "sec", "cot"].iter().any(|f| t.contains(f)));
    let degrees = src.iter().any(|t| t.contains('°'));
    let bad = |v: &[Said]| v.iter().filter(|s| s.mark == "bad").count();
    let mut best = run(src, given, degrees);
    let good = |v: &[Said]| v.iter().filter(|s| s.mark == "ok").count();
    if turns && !degrees { let d = run(src, given, true); if (bad(&d), good(&best)) < (bad(&best), good(&d)) { best = d } }
    let first = best.iter().position(|s| s.mark == "bad");
    json!({
        "lines": best.iter().map(|s| json!({"mark": s.mark, "say": crate::html::inline(&s.say)})).collect::<Vec<_>>(),
        "bad": best.iter().filter(|s| s.mark == "bad").count(),
        "first": first,
        "ok": best.iter().filter(|s| s.mark == "ok").count(),
        "unsure": best.iter().filter(|s| s.mark == "ask").count(),
        "notes": best.iter().filter(|s| s.mark == "note").count(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Lines split by ; and what each should get: o ok, n new, x wrong, ! note, ? unsure.
    fn t(src: &str, want: &str) -> Option<String> {
        let l: Vec<String> = src.split(';').map(|s| s.trim().to_string()).collect();
        let v = check(&l, &[]);
        let got: String = v["lines"].as_array().unwrap().iter().map(|x| match x["mark"].as_str().unwrap() { "ok" => 'o', "new" => 'n', "bad" => 'x', "note" => '!', "ask" => '?', _ => '-' }).collect();
        (got != want).then(|| format!("{src}\n   got {got}, wanted {want}: {}", v["lines"].as_array().unwrap().iter().map(|x| x["say"].as_str().unwrap()).collect::<Vec<_>>().join(" / ")))
    }
    #[test]
    fn working_is_judged_properly() {
        let cases = [
            // right, by any method
            ("2x+3=11; 2x=8; x=4", "noo"),
            ("3(x-2)=x+4; 3x-6=x+4; 2x=10; x=5", "nooo"),
            ("x^2-5x+6=0; (x-2)(x-3)=0; x=2; x=3", "nooo"),
            ("x^2-5x+6=0; (x-2)(x-3)=0; x=2 or x=3", "noo"),
            ("x^2-5x+6=0; x=2,3", "no"),
            ("x^2=9; x=±3", "no"),
            ("x^2+4x+1=0; (x+2)^2-4+1=0; (x+2)^2=3; x+2=±√(3); x=-2±√(3)", "noooo"),
            ("2x^2+3x-1=0; x=(-3±√(9+8))/4; x=0.281 or x=-1.78", "noo"),
            ("x^2-6x+9=0; (x-3)^2=0; x=3", "noo"),
            ("y=x^2+4x+1; y=(x+2)^2-3", "no"),
            ("v^2=u^2+2as; 2as=v^2-u^2; s=(v^2-u^2)/(2a)", "noo"),
            ("s=ut+1/2at^2; s-ut=1/2at^2; a=2(s-ut)/t^2", "noo"),
            ("3(x+2)-x; 3x+6-x; 2x+6", "noo"),
            ("(x+1)(x-1); =x^2-1", "no"),
            ("sin(x)^2/(1-cos(x)); =(1-cos(x)^2)/(1-cos(x)); =1+cos(x)", "noo"),
            ("2x+y=7; y=7-2x", "no"),
            ("2^x=10; x*ln(2)=ln(10); x=ln(10)/ln(2); x=3.32", "nooo"),
            ("e^(2x)=5; 2x=ln(5); x=ln(5)/2; x=0.805", "nooo"),
            ("ln(x)+ln(x-1)=ln(6); ln(x(x-1))=ln(6); x^2-x-6=0", "n!o"),
            ("√(x+2)=x; x+2=x^2; x^2-x-2=0; (x-2)(x+1)=0; x=2 or x=-1; x=2", "n!ooo!"),
            ("sin(x)=0.5; x=30; x=150", "noo"),
            ("sin(x)=1/2; x=π/6; x=5π/6", "noo"),
            ("tan(x)=3/4; x=arctan(3/4)=36.9", "no"),
            ("sin(2x)=sin(x); 2sin(x)cos(x)=sin(x); sin(x)(2cos(x)-1)=0", "noo"),
            ("2x+3>11; 2x>8; x>4", "noo"),
            ("5-2x≤1; -2x≤-4; x≥2", "noo"),
            ("x^2-5x+6>0; (x-2)(x-3)=0; x=2,3; x<2 or x>3", "nooo"),
            ("x^2-5x+6<0; 2<x<3", "no"),
            ("y=x^3-3x; ((dy)/(dx))=3x^2-3; 3x^2-3=0; x^2=1; x=±1", "noooo"),
            ("y=x^2*e^(x); ((dy)/(dx))=2x*e^(x)+x^2*e^(x); ((dy)/(dx))=x(x+2)e^(x)", "noo"),
            ("x^2+y^2=25; 2x+2y((dy)/(dx))=0; ((dy)/(dx))=-x/y", "noo"),
            ("y=x^4; ((dy)/(dx))=4x^3; ((d^(2)y)/(dx^(2)))=12x^2", "noo"),
            ("∫3x^2dx=x^3+c", "o"),
            ("y=∫(2x+1)dx; y=x^2+x+c", "no"),
            ("((dy)/(dx))=6x; y=3x^2+c", "no"),
            ("2x+y=7; x-y=2; 3x=9; x=3; y=1", "n?ooo"),
            ("y=2x+c; c=4; y=2x+4", "nno"),
            ("y=x^2+1; x=2; y=2^2+1=5", "nno"),
            ("y=x^2+1; x=2; y=5", "nno"),
            ("v=u+at; u=3; a=2; t=5; v=3+2*5=13", "nnnno"),
            ("x^4-5x^2+4=0; u=x^2; u^2-5u+4=0; (u-1)(u-4)=0; u=1; u=4; x^2=1; x=±1; x^2=4; x=±2", "nnoooooooo"),
            ("f(x)=x^2+2x; f(3)=9+6=15; f(x)=x(x+2)", "noo"),
            ("(2+i)(3-i); =6-2i+3i-i^2; =7+i", "noo"),
            ("z^2-4z+13=0; (z-2)^2+9=0; (z-2)^2=-9; z-2=±3i; z=2±3i", "noooo"),
            ("(x+1)/(x+2)=3; x+1=3(x+2); x+1=3x+6; -2x=5; x=-2.5", "noooo"),
            ("cosh(x)=2; (e^(x)+e^(-x))/2=2; e^(2x)-4e^(x)+1=0; e^(x)=2±√(3); x=ln(2±√(3))", "noooo"),
            ("1/(x(x+1)); =1/x-1/(x+1)", "no"),
            ("3+4=7", "o"),
            ("F=ma; F=2*9.81=19.6", "no"),
            ("R=5; R=√(3^2+4^2)=5", "no"),
            ("E=6.63*10^(-34)*5.00*10^(14); E=3.3*10^(-19)", "no"),
            ("θ=arctan(3/4); θ=37", "no"),
            ("3^(2x)-4*3^(x)+3=0; y=3^(x); y^2-4y+3=0; (y-3)(y-1)=0; y=3 or y=1; 3^(x)=3 or 3^(x)=1; x=1 or x=0", "nnooooo"),
            ("2log(x)-log(3)=1; log(x^2/3)=1; x^2/3=10; x^2=30; x=√(30); x=5.48", "n!ooo!"),
            ("(3x+5)/((x+1)(x+2)); =A/(x+1)+B/(x+2)", "n?"),
            ("3x+5=A(x+2)+B(x+1); x=-1; 2=A; x=-2; -1=-B; B=1", "nnonoo"),
            ("T-2g=2a; 3g-T=3a; g=5a; a=g/5", "n?oo"),
            ("T-2g=2a; 3g-T=3a; 3g-2g=5a", "n?o"),
            ("x+y+z=6; x-y+z=2; 2y=4; y=2; x+z=4", "n?ooo"),
            ("0=20t-4.9t^2; t(20-4.9t)=0; t=20/4.9; t=4.08", "noo!"),
            ("sin(x)^2+cos(x)^2=1; tan(x)^2+1=1/cos(x)^2", "oo"),
            ("2cos(x)^2+3sin(x)=3; 2(1-sin(x)^2)+3sin(x)=3; 2sin(x)^2-3sin(x)+1=0; (2sin(x)-1)(sin(x)-1)=0; sin(x)=1/2 or sin(x)=1; x=30,90,150", "nooooo"),
            ("3sin(x)+4cos(x)=5sin(x+53.13)", "o"),
            ("y=(2x+1)^5; ((dy)/(dx))=10(2x+1)^4; x=0; ((dy)/(dx))=10", "nono"),
            ("y=ln(x)/x; ((dy)/(dx))=(1-ln(x))/x^2; (1-ln(x))/x^2=0; ln(x)=1; x=e", "noooo"),
            ("y=ln(x)/x; ((dy)/(dx))=(ln(x)-1)/x^2", "nx"),
            ("∫xe^(x)dx=xe^(x)-∫e^(x)dx; =xe^(x)-e^(x)+c", "oo"),
            ("∫cos(3x)dx=sin(3x)/3+c", "o"),
            ("((dv)/(dt))=6t-2; v=3t^2-2t+c; t=0; v=5; c=5; v=3t^2-2t+5", "nonnoo"),
            ("1/f=1/u+1/v; 1/v=1/f-1/u; v=1/(1/f-1/u); v=uf/(u-f)", "nooo"),
            ("1/f=1/u+1/v; v=f-u", "nx"),
            ("√(x)=4; x=16", "no"), ("√(x)=4; x=2", "nx"),
            ("|x-3|=5; x-3=±5; x=8 or x=-2", "noo"), ("|x|<4; -4<x<4", "no"),
            ("x^2≥9; x≥3", "n!"), ("x^2≥9; x≤-3 or x≥3", "no"), ("x^2>9; x>±3", "nx"),
            ("e^(-2x)=0.1; -2x=ln(0.1); x=1.15", "noo"), ("A=πr^2; r=√(A/π)", "n!"),
            ("λ=h/(mv); v=h/(mλ)", "no"), ("pV=nRT; n=pV/(RT)", "no"), ("pV=nRT; n=RT/(pV)", "nx"),
            ("V=V_0", "?"), ("g=9.81; W=mg; m=3; W=29.4", "nnno"),
            ("2(x+3); 2x+3", "nx"), ("(2x)^2; 2x^2", "nx"), ("a/b+c/d; (ad+bc)/(bd)", "no"), ("a/b+c/d; (a+c)/(b+d)", "nx"),
            ("√(50)=5√(2)", "o"), ("1/(2+√(3))=2-√(3)", "o"), ("√(50)=2√(5)", "x"),
            ("x=0.333", "n"), ("7x=2; x=0.286; x=2/7", "noo"), ("(x-2)^2=0; x-2=0; x=2", "noo"),
            ("k^2-4k>0; k(k-4)>0; k<0 or k>4", "noo"), ("k^2-4k>0; 0<k<4", "nx"),
            ("arsinh(x)=2; x=sinh(2); x=3.63", "noo"), ("tanh(x)=1/2; x=ln(3)/2", "no"),
            ("x=3,y=4; x^2+y^2=25", "no"), ("2x+y=10,x-y=2; 3x=12; x=4; y=2", "nooo"),
            // wrong
            ("2x+3=11; 2x=14; x=7", "nxo"),
            ("3(x-2)=x+4; 3x-2=x+4", "nx"),
            ("(x+3)^2; x^2+9", "nx"),
            ("(x+3)^2; =x^2+3x+9", "nx"),
            ("-2(x-3); -2x-6", "nx"),
            ("x^2-5x+6=0; (x-2)(x+3)=0", "nx"),
            ("x^2-5x+6=0; x=2; x=4", "nox"),
            ("5-2x≤1; -2x≤-4; x≤2", "nox"),
            ("2x≥8; x>4", "nx"),
            ("2x>8; x≥4", "nx"), ("x>2; x>-2", "n!"), ("x^2<9; x<3", "n!"), ("1/x>2; 0<x<1/2", "no"), ("y≥2x+1; y-2x≥1", "no"), ("y≥2x+1; y≤2x+1", "nx"),
            ("y=x^3-3x; ((dy)/(dx))=3x^2", "nx"),
            ("∫3x^2dx=6x+c", "x"),
            ("ln(x)+ln(3)=2; ln(x+3)=2", "nx"),
            ("√(x^2+9)=5; x+3=5", "nx"),
            ("y=x^2+1; x=2; y=6", "nnx"),
            ("2x+y=7; y=7+2x", "nx"),
            ("3+4=8", "x"),
            ("y=x^2+1; x=2; y=2^2+1=6", "nnx"),
            ("(2+i)(3-i); =6-2i+3i+i^2; =5+i", "nxo"),
            // solutions lost, and constants forgotten
            ("x^2=9; x=3", "n!"),
            ("x^2=5x; x=5", "n!"),
            ("x^3=4x; x^2=4", "n!"),
            // not something it can judge
            ("P(X=2)=0.3", "?"),
            ("y=2x+c; 5=2+c; c=3; y=2x+3", "n?oo"),
        ];
        let wrong: Vec<String> = cases.iter().filter_map(|c| t(c.0, c.1)).collect();
        let say = |a: &str| { let l: Vec<String> = a.split(';').map(String::from).collect(); check(&l, &[])["lines"][l.len() - 1]["say"].as_str().unwrap().to_string() };
        assert!(say("3(x-2)=x+4;3x-2=x+4").contains("fits the line above"));
        assert!(say("2(x+3);2x+3").contains("it was 10 before"), "{}", say("2(x+3);2x+3"));
        assert!(say("(x-3)(x+1);x^2-2x+3").contains("Check the sign"));
        assert!(say("5-2x<1;x<2").contains("other way round"), "{}", say("5-2x<1;x<2"));
        assert!(wrong.is_empty(), "{} of {} wrong\n{}", wrong.len(), cases.len(), wrong.join("\n"));
    }
}
