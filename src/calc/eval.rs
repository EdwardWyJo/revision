//! Works out what has been typed.

use super::constants::CONSTANTS;
use super::edit::{Item, Kind};
use super::exact::{Exact, sin_deg};
use super::num::*;
use std::cell::Cell;
use std::collections::BTreeMap;
use std::f64::consts::PI;

#[derive(Clone, Debug, PartialEq)]
pub enum Val {
    N(Num),
    M(Mat),
    /// the solutions of an equation
    L(Vec<Num>),
}
use Val::{L, M, N};

impl Val {
    pub fn latex(&self, exact: bool) -> String {
        match self {
            N(n) => n.latex(exact),
            M(m) => m.latex(exact),
            L(l) => format!(r"\left\{{{}\right\}}", l.iter().map(|n| n.latex(exact)).collect::<Vec<_>>().join(r",\;")),
        }
    }
    pub fn has_exact(&self) -> bool {
        match self {
            N(n) => n.has_exact(),
            M(m) => m.d.iter().any(Num::has_exact),
            L(l) => l.iter().any(Num::has_exact),
        }
    }
    pub fn num(self) -> Res<Num> {
        match self {
            N(n) => Ok(n),
            M(_) => err("This needs a number, not a matrix"),
            L(_) => err("SolveN has to be on its own"),
        }
    }
    fn mat(self) -> Res<Mat> {
        match self {
            M(m) => Ok(m),
            _ => err("This needs a matrix or vector"),
        }
    }
}

/// The Complex Mode setting.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Complex {
    #[default]
    Rect,
    Polar,
    Real,
}
/// Put after a calculation to choose the form of its answer.
pub const TO_POLAR: &str = "▶r∠θ";
pub const TO_RECT: &str = "▶a+bi";

#[derive(Clone, Default)]
pub struct Ctx {
    pub deg: bool,
    pub complex: Complex,
    pub vars: BTreeMap<String, Num>,
    pub mats: BTreeMap<String, Mat>,
    /// y1, y2 and so on, from the Function tab.
    pub functions: BTreeMap<String, Vec<Item>>,
    /// How many functions of functions this is inside.
    pub deep: u8,
    pub seed: Cell<u64>,
}

impl Ctx {
    /// An answer in the form asked for at the end of the line, or else in the settings.
    pub fn write(&self, v: &Val, exact: bool, row: &[Item]) -> String {
        match (v, row.last()) {
            (N(n), Some(Item::Tok(t))) if t == TO_POLAR => self.polar(n, exact),
            (N(n), Some(Item::Tok(t))) if t == TO_RECT => n.latex(exact),
            (N(n), _) => self.number(n, exact),
            _ => v.latex(exact),
        }
    }
    pub fn number(&self, n: &Num, exact: bool) -> String {
        if self.complex == Complex::Polar && !n.is_real() { self.polar(n, exact) } else { n.latex(exact) }
    }
    fn polar(&self, n: &Num, exact: bool) -> String {
        if n.is_zero() {
            return "0".into();
        }
        format!("{}\\angle {}", n.modulus().latex(exact), self.from_rad(n.arg()).latex(exact))
    }
    /// In Real mode, real numbers may only give real answers.
    fn allow(&self, from: &[&Num], out: Num) -> Res<Num> {
        if self.complex == Complex::Real && !out.is_real() && from.iter().all(|n| n.is_real()) {
            return err("Non-Real ERROR. To get complex answers, change Complex Mode in Settings");
        }
        Ok(out)
    }

    pub fn eval(&self, row: &[Item]) -> Res<Val> {
        let row = match row {
            [sum @ .., Item::Tok(t)] if t == TO_POLAR || t == TO_RECT => sum,
            _ => row,
        };
        if row.is_empty() {
            return err("Something is missing");
        }
        let mut p = Parser { c: self, r: row, i: 0 };
        let v = p.sum()?;
        match p.tok() {
            _ if p.i >= row.len() => {}
            Some(")") => return err("There is a ) without a ("),
            Some(",") => return err("There is a comma out of place"),
            _ => return err("Something here doesn't make sense"),
        }
        if let N(n) = &v
            && !(n.re.is_finite() && n.im.is_finite())
        {
            return err("That number is too big");
        }
        Ok(v)
    }
    pub fn num(&self, row: &[Item]) -> Res<Num> {
        self.eval(row)?.num()
    }
    /// The value of a function of x, or NaN where it isn't defined.
    pub fn at(&mut self, row: &[Item], x: f64) -> f64 {
        self.along(row, "x", x)
    }
    pub fn along(&mut self, row: &[Item], letter: &str, x: f64) -> f64 {
        self.vars.insert(letter.into(), Num::real(x));
        self.num(row).and_then(|n| n.to_real()).unwrap_or(f64::NAN)
    }
    fn to_rad(&self, a: &Num) -> Res<f64> {
        Ok(if self.deg { a.to_real()?.to_radians() } else { a.to_real()? })
    }
    /// The angle as a whole number of degrees, if it is one.
    fn whole_degrees(&self, a: &Num) -> Option<i64> {
        let e = &a.ex.as_ref()?.0;
        if !self.deg {
            return whole_degrees(e);
        }
        let (n, d) = e.as_ratio()?;
        (d == 1).then(|| i64::try_from(n).ok()).flatten()
    }
    fn from_rad(&self, r: f64) -> Num {
        let d = r.to_degrees();
        let tidy = (d - d.round()).abs() < 1e-11 && d.round() as i64 % 15 == 0;
        if !self.deg {
            return angle(r);
        }
        if tidy { Num::int(d.round() as i128) } else { Num::real(d) }
    }
    fn sin_cos(&self, a: &Num) -> Res<(Num, Num)> {
        if !a.is_real() {
            return err("Angles have to be real numbers");
        }
        if let Some(d) = self.whole_degrees(a)
            && let (Some(s), Some(c)) = (sin_deg(d), sin_deg(d + 90))
        {
            return Ok((Num::exact(s), Num::exact(c)));
        }
        let r = self.to_rad(a)?;
        Ok((Num::real(r.sin()), Num::real(r.cos())))
    }
}

struct Parser<'a> {
    c: &'a Ctx,
    r: &'a [Item],
    i: usize,
}

fn numbers(a: Val, b: Val) -> Res<(Num, Num)> {
    Ok((a.num()?, b.num()?))
}

fn times(a: Val, b: Val) -> Res<Val> {
    Ok(match (a, b) {
        (N(a), N(b)) => N(a.mul(&b)),
        (N(k), M(m)) | (M(m), N(k)) => M(m.scale(&k)),
        (M(a), M(b)) => M(a.mul(&b)?),
        _ => return err("SolveN has to be on its own"),
    })
}

fn plus(a: Val, b: Val) -> Res<Val> {
    match (a, b) {
        (N(a), N(b)) => Ok(N(a.add(&b))),
        (M(a), M(b)) => Ok(M(a.add(&b)?)),
        _ => err("You can't add a number to a matrix"),
    }
}

fn negate(v: Val) -> Val {
    match v {
        N(n) => N(n.neg()),
        M(m) => M(m.scale(&Num::int(-1))),
        L(l) => L(l.iter().map(Num::neg).collect()),
    }
}

fn power(b: Val, p: Num) -> Res<Val> {
    match b {
        N(n) => Ok(N(n.pow(&p)?)),
        M(m) => {
            let Some(n) = p.whole().filter(|n| n.abs() <= 100) else { return err("Matrices need a whole number power") };
            let base = if n < 0 { m.inverse()? } else { m.clone() };
            let mut out = Mat::new(m.r, m.r, |i, j| Num::int((i == j) as i128));
            for _ in 0..n.abs() {
                out = out.mul(&base)?;
            }
            Ok(M(out))
        }
        L(_) => err("SolveN has to be on its own"),
    }
}

fn factorial(n: &Num) -> Res<Num> {
    match n.whole() {
        Some(k @ 0..=33) => Ok(Num::int((1..=k as i128).product())),
        Some(k @ 34..=170) => Ok(Num::real((1..=k).map(|x| x as f64).product())),
        Some(171..) => err("That number is too big"),
        _ => err("Factorials need a whole number that isn't negative"),
    }
}

fn choose(n: &Num, r: &Num, ordered: bool) -> Res<Num> {
    let (Some(n), Some(r)) = (n.whole(), r.whole()) else { return err("nCr and nPr need whole numbers. If you are multiplying by more after them, put × in between") };
    if n < 0 || r < 0 || r > n {
        return err("nCr and nPr need n to be at least r, and r at least 0");
    }
    let r = if ordered { r } else { r.min(n - r) };
    if r > 100_000 {
        return err("That number is too big");
    }
    let (mut whole, mut dec) = (Some(1i128), 1f64);
    for k in 0..r {
        let (a, b) = (n - k, if ordered { 1 } else { k + 1 });
        whole = whole.and_then(|w| w.checked_mul(a as i128)).map(|w| w / b as i128);
        dec = dec * a as f64 / b as f64;
    }
    if !dec.is_finite() {
        return err("That number is too big");
    }
    Ok(whole.map_or(Num::real(dec), Num::int))
}

impl Parser<'_> {
    fn tok(&self) -> Option<&str> {
        match self.r.get(self.i) {
            Some(Item::Tok(t)) => Some(t),
            _ => None,
        }
    }
    fn eat(&mut self, t: &str) -> bool {
        let hit = self.tok() == Some(t);
        self.i += hit as usize;
        hit
    }

    fn sum(&mut self) -> Res<Val> {
        let mut v = self.product()?;
        loop {
            if self.eat("+") {
                v = plus(v, self.product()?)?;
            } else if self.eat("−") {
                v = plus(v, negate(self.product()?))?;
            } else {
                return Ok(v);
            }
        }
    }
    fn product(&mut self) -> Res<Val> {
        let mut v = self.choices()?;
        loop {
            if self.eat("×") {
                v = times(v, self.choices()?)?;
            } else if self.eat("÷") {
                v = match (v, self.choices()?) {
                    (a, N(b)) => match a {
                        N(a) => N(a.div(&b)?),
                        M(m) => M(m.scale(&Num::int(1).div(&b)?)),
                        L(_) => return err("SolveN has to be on its own"),
                    },
                    _ => return err("You can't divide by a matrix"),
                };
            } else {
                return Ok(v);
            }
        }
    }
    fn choices(&mut self) -> Res<Val> {
        let mut v = self.signed()?;
        loop {
            if self.eat("∠") {
                // a length and an angle
                let (r, t) = numbers(v, self.signed()?)?;
                if !r.is_real() || !t.is_real() {
                    return err("Invalid Polar Form. Both parts of r∠θ have to be real numbers");
                }
                let (s, k) = self.c.sin_cos(&t)?;
                v = N(r.mul(&k.add(&s.mul(&Num::i()))));
                continue;
            }
            let ordered = match self.tok() {
                Some("nCr") => false,
                Some("nPr") => true,
                _ => return Ok(v),
            };
            self.i += 1;
            let (n, r) = numbers(v, self.signed()?)?;
            v = N(choose(&n, &r, ordered)?);
        }
    }
    fn signed(&mut self) -> Res<Val> {
        if self.eat("−") {
            return Ok(negate(self.signed()?));
        }
        if self.eat("+") {
            return self.signed();
        }
        // side by side means multiply, and binds tighter than ÷
        let mut v = self.postfix()?;
        while self.starts() {
            v = times(v, self.postfix()?)?;
        }
        Ok(v)
    }
    fn starts(&self) -> bool {
        match self.r.get(self.i) {
            None => false,
            Some(Item::Box(k, _)) => !matches!(k, Kind::Pow | Kind::Sci),
            Some(Item::Tok(t)) => !["+", "−", "×", "÷", ")", ",", "=", "nCr", "nPr", "∠", "→"].contains(&t.as_str()),
        }
    }
    fn postfix(&mut self) -> Res<Val> {
        let mut v = self.primary()?;
        loop {
            match self.r.get(self.i) {
                Some(Item::Box(Kind::Pow, s)) => {
                    let p = self.c.num(&s[0])?;
                    let from = if let N(n) = &v { n.clone() } else { Num::i() };
                    v = match power(v, p.clone())? {
                        N(n) => N(self.c.allow(&[&from, &p], n)?),
                        m => m,
                    };
                }
                Some(Item::Box(Kind::Sci, s)) => v = times(v, N(ten(&self.c.num(&s[0])?)?))?,
                Some(Item::Tok(t)) => match t.as_str() {
                    "²" => v = power(v, Num::int(2))?,
                    "³" => v = power(v, Num::int(3))?,
                    "⁻¹" => v = power(v, Num::int(-1))?,
                    "!" => v = N(factorial(&v.num()?)?),
                    "%" => v = N(v.num()?.div(&Num::int(100))?),
                    "°" => {
                        let n = v.num()?;
                        v = N(if self.c.deg { n } else { n.mul(&Num::exact(Exact::pi())).div(&Num::int(180))? });
                    }
                    _ => return Ok(v),
                },
                _ => return Ok(v),
            }
            self.i += 1;
        }
    }

    fn args(&mut self) -> Res<Vec<Val>> {
        let mut out = vec![self.sum()?];
        while self.eat(",") {
            out.push(self.sum()?);
        }
        // a bracket left open at the end is closed for you
        if !self.eat(")") && self.i < self.r.len() {
            return err("Something here doesn't make sense");
        }
        Ok(out)
    }

    fn primary(&mut self) -> Res<Val> {
        let Some(item) = self.r.get(self.i) else { return err("Something is missing at the end") };
        let t = match item {
            Item::Box(Kind::Sci, s) => {
                self.i += 1;
                return Ok(N(ten(&self.c.num(&s[0])?)?));
            }
            Item::Box(Kind::Pow, _) => return err("There is a power with nothing before it"),
            Item::Box(k, s) => {
                self.i += 1;
                return self.template(*k, s);
            }
            Item::Tok(t) => t.as_str(),
        };
        if t.starts_with(|c: char| c.is_ascii_digit() || c == '.') {
            return self.number();
        }
        self.i += 1;
        if t == "(" {
            let mut a = self.args()?;
            return if a.len() == 1 { Ok(a.remove(0)) } else { err("There is a comma out of place") };
        }
        if t == "solven(" {
            return self.solve_n();
        }
        if t.ends_with('(') {
            let a = self.args()?;
            return self.function(t, a);
        }
        if let Some(k) = CONSTANTS.iter().find(|k| k.token == t) {
            return Ok(N(Num::real(k.value)));
        }
        if t.len() == 2 && t.starts_with('y') {
            let Some(f) = self.c.functions.get(t) else { return Err(format!("y{} is empty. Type it on the Function tab of Graph&Table first", &t[1..])) };
            if self.c.deep >= 5 {
                return err("Functions can only go five deep inside each other");
            }
            let mut inner = self.c.clone();
            inner.deep += 1;
            if self.eat("(") {
                let mut a = self.args()?;
                if a.len() != 1 {
                    return err("There is a comma out of place");
                }
                inner.vars.insert("x".into(), a.remove(0).num()?);
            }
            return Ok(N(inner.num(f)?));
        }
        match t {
            "π" => Ok(N(Num::exact(Exact::pi()))),
            "e" => Ok(N(Num::real(std::f64::consts::E))),
            "i" => Ok(N(Num::i())),
            _ => {
                if let Some(m) = self.c.mats.get(t) {
                    return Ok(M(m.clone()));
                }
                if t.starts_with("Mat") || t.starts_with("Vct") {
                    return Err(format!("{t} hasn't been filled in yet"));
                }
                match self.c.vars.get(t) {
                    Some(v) => Ok(N(v.clone())),
                    None if t.chars().all(char::is_alphabetic) => Ok(N(Num::int(0))),
                    None => err("Something here doesn't make sense"),
                }
            }
        }
    }

    /// SolveN(equation, letter, lower, upper): every solution between the bounds.
    fn solve_n(&mut self) -> Res<Val> {
        let tok = |i: usize| if let Item::Tok(t) = &self.r[i] { t.as_str() } else { "" };
        let (mut depth, mut from, mut parts) = (0, self.i, vec![]);
        let mut i = self.i;
        while i < self.r.len() {
            match tok(i) {
                ")" if depth == 0 => break,
                ")" => depth -= 1,
                "," if depth == 0 => {
                    parts.push(&self.r[from..i]);
                    from = i + 1;
                }
                t if t.ends_with('(') => depth += 1,
                _ => {}
            }
            i += 1;
        }
        parts.push(&self.r[from..i]);
        self.i = (i + 1).min(self.r.len());
        let how = "SolveN needs an equation, then the letter, the lower bound and the upper bound, with commas between them";
        if ![1, 2, 4].contains(&parts.len()) || parts.iter().any(|p| p.is_empty()) {
            return err(how);
        }
        let name = match parts.get(1) {
            None => "x",
            Some([Item::Tok(t)]) if t == "X" => "x",
            Some([Item::Tok(t)]) if t.chars().count() == 1 && t.chars().all(char::is_alphabetic) => t,
            _ => return err(how),
        };
        let mut c = self.c.clone();
        let (lo, hi) = if parts.len() == 4 { (c.num(parts[2])?.to_real()?, c.num(parts[3])?.to_real()?) } else if c.deg { (-360.0, 360.0) } else { (-10.0, 10.0) };
        if hi <= lo {
            return err("The lower bound needs to be less than the upper bound");
        }
        let mut sides = parts[0].split(|i| *i == Item::Tok("=".into()));
        let (left, right) = (sides.next().unwrap_or(&[]), sides.next());
        if sides.next().is_some() {
            return err("An equation can only have one =");
        }
        // a mistake in the equation gets its own message
        c.vars.insert(name.into(), Num::real(lo + (hi - lo) * 0.437));
        for side in std::iter::once(left).chain(right) {
            if let Err(m) = c.eval(side)
                && (m.contains("sense") || m.contains("missing"))
            {
                return Err(m);
            }
        }
        let mut gap = |x: f64| c.along(left, name, x) - right.map_or(0.0, |r| c.along(r, name, x));
        const N: usize = 2400;
        let xs: Vec<f64> = (0..=N).map(|i| if i == N { hi } else { lo + (hi - lo) * i as f64 / N as f64 }).collect();
        let ys: Vec<f64> = xs.iter().map(|x| gap(*x)).collect();
        let mut out = super::apps::crossings(&xs, &ys, &mut gap, 1.0);
        // and where it only touches
        for x in super::apps::turning(&xs, &ys, &mut gap) {
            if gap(x).abs() < 1e-9 && !out.iter().any(|o| (o - x).abs() < (hi - lo) * 1e-6) {
                out.push(x);
            }
        }
        out.sort_by(f64::total_cmp);
        out.dedup_by(|a, b| (*a - *b).abs() < 1e-9 * (hi - lo));
        if out.is_empty() {
            return err("No solutions found between those bounds");
        }
        Ok(L(out.into_iter().take(40).map(Num::about).collect()))
    }

    fn number(&mut self) -> Res<Val> {
        let mut s = String::new();
        while let Some(t) = self.tok().filter(|t| t.starts_with(|c: char| c.is_ascii_digit() || c == '.')) {
            s += t;
            self.i += 1;
        }
        let Ok(v) = format!("0{s}").parse::<f64>() else { return err("That isn't a number") };
        let (a, b) = s.split_once('.').unwrap_or((&s, ""));
        let ex = (b.len() <= 12).then(|| Some((format!("0{a}{b}").parse::<i128>().ok()?, 10i128.pow(b.len() as u32)))).flatten();
        Ok(N(match ex.and_then(|(n, d)| Exact::ratio(n, d)) {
            Some(e) => Num::exact(e),
            None => Num::real(v),
        }))
    }

    fn template(&mut self, k: Kind, s: &[Vec<Item>]) -> Res<Val> {
        let c = self.c;
        let n = |i: usize| c.num(&s[i]);
        Ok(N(match k {
            Kind::Frac => {
                let b = n(1)?;
                match c.eval(&s[0])? {
                    N(a) => a.div(&b)?,
                    M(m) => return Ok(M(m.scale(&Num::int(1).div(&b)?))),
                    L(_) => return err("SolveN has to be on its own"),
                }
            }
            Kind::Mat(r, k) => {
                let d = (0..s.len()).map(n).collect::<Res<Vec<_>>>()?;
                return Ok(M(Mat { r: r as usize, c: k as usize, d }));
            }
            Kind::Mixed => n(0)?.add(&n(1)?.div(&n(2)?)?),
            Kind::Sqrt => {
                let z = n(0)?;
                c.allow(&[&z], z.sqrt())?
            }
            Kind::Root => {
                let (k, z) = (n(0)?, n(1)?);
                c.allow(&[&k, &z], z.root(&k)?)?
            }
            Kind::Abs => match c.eval(&s[0])? {
                N(a) => a.modulus(),
                M(m) => m.size()?,
                L(_) => return err("SolveN has to be on its own"),
            },
            Kind::Log => {
                let (b, a) = (n(0)?, n(1)?);
                if a.is_zero() || b.is_zero() || b == Num::int(1) {
                    return err("Logs need a number that isn’t 0, and a base that isn’t 0 or 1");
                }
                if !(b.is_real() && a.is_real() && b.re > 0.0 && a.re > 0.0) {
                    return Ok(N(c.allow(&[&b, &a], a.ln()?.div(&b.ln()?)?)?));
                }
                let v = a.re.ln() / b.re.ln();
                Exact::recognise(v).filter(|e| e.as_ratio().is_some_and(|r| r.1 < 20)).map_or(Num::real(v), Num::exact)
            }
            Kind::Int => {
                let (a, b) = (n(0)?.to_real()?, n(1)?.to_real()?);
                let mut inner = c.clone();
                let v = integrate(&mut |x| inner.at(&s[2], x), a, b)?;
                Num::about(v)
            }
            Kind::Diff => {
                let x = n(1)?.to_real()?;
                let mut inner = c.clone();
                Num::about(derivative(&mut |x| inner.at(&s[0], x), x)?)
            }
            Kind::Diff2 => {
                let x = n(1)?.to_real()?;
                let mut inner = c.clone();
                let mut f = |x: f64| inner.at(&s[0], x);
                derivative(&mut f, x)?;
                Num::within(second(&mut f, x)?, 1e-6)
            }
            Kind::Sum => {
                let (Some(a), Some(b)) = (n(0)?.whole(), n(1)?.whole()) else { return err("Sums need whole number limits") };
                if b - a > 100_000 {
                    return err("That sum has too many terms");
                }
                let mut inner = c.clone();
                let mut t = Num::int(0);
                for x in a..=b {
                    inner.vars.insert("x".into(), Num::int(x as i128));
                    t = t.add(&inner.num(&s[2])?);
                }
                t
            }
            Kind::Pow | Kind::Sci => return err("Something here doesn't make sense"),
        }))
    }

    fn function(&self, name: &str, mut a: Vec<Val>) -> Res<Val> {
        let c = self.c;
        let want = if ["dot(", "cross(", "angle(", "gcd(", "lcm(", "rnd(", "ran("].contains(&name) { 2 } else { 1 };
        if a.len() != want {
            return err(if want == 2 { "This function needs two values, separated by a comma" } else { "This function takes one value" });
        }
        let first = a.remove(0);
        match name {
            "det(" => return Ok(N(first.mat()?.det()?)),
            "trn(" => return Ok(M(first.mat()?.transpose())),
            "unit(" => {
                let m = first.mat()?;
                return Ok(M(m.scale(&Num::int(1).div(&m.size()?)?)));
            }
            "dot(" => return Ok(N(first.mat()?.dot(&a.remove(0).mat()?)?)),
            "cross(" => return Ok(M(first.mat()?.cross(&a.remove(0).mat()?)?)),
            "angle(" => {
                let (u, v) = (first.mat()?, a.remove(0).mat()?);
                let k = u.dot(&v)?.div(&u.size()?.mul(&v.size()?))?;
                return Ok(N(c.from_rad(k.to_real()?.clamp(-1.0, 1.0).acos())));
            }
            _ => {}
        }
        let z = first.num()?;
        let real = |lo: f64, hi: f64, why: &str| -> Res<f64> {
            let v = z.to_real()?;
            if v < lo || v > hi { err(why) } else { Ok(v) }
        };
        let inverse = "This only works for numbers from −1 to 1";
        Ok(N(match name {
            "sin(" => c.sin_cos(&z)?.0,
            "cos(" => c.sin_cos(&z)?.1,
            "tan(" | "sec(" | "cosec(" | "cot(" => {
                let (s, k) = c.sin_cos(&z)?;
                let one = Num::int(1);
                let (t, b) = match name {
                    "tan(" => (&s, &k),
                    "sec(" => (&one, &k),
                    "cosec(" => (&one, &s),
                    _ => (&k, &s),
                };
                t.div(b).map_err(|_| "This isn't defined at that angle".to_string())?
            }
            "asin(" => c.from_rad(real(-1.0, 1.0, inverse)?.asin()),
            "acos(" => c.from_rad(real(-1.0, 1.0, inverse)?.acos()),
            "atan(" => c.from_rad(z.to_real()?.atan()),
            "sinh(" => snap(z.to_real()?.sinh()),
            "cosh(" => snap(z.to_real()?.cosh()),
            "tanh(" => snap(z.to_real()?.tanh()),
            "asinh(" => snap(z.to_real()?.asinh()),
            "acosh(" => snap(real(1.0, f64::INFINITY, "cosh⁻¹ needs a number that is at least 1")?.acosh()),
            "atanh(" => {
                let v = z.to_real()?;
                if v.abs() >= 1.0 {
                    return err("tanh⁻¹ needs a number between −1 and 1");
                }
                snap(v.atanh())
            }
            "ln(" => c.allow(&[&z], z.ln()?)?,
            "log(" => {
                if z.is_real() && z.re > 0.0 { snap(z.re.log10()) } else { c.allow(&[&z], z.ln()?.div(&Num::real(10f64.ln()))?)? }
            }
            "arg(" => {
                if z.is_zero() {
                    return err("0 has no argument");
                }
                c.from_rad(z.arg())
            }
            "conj(" => z.conj(),
            "re(" => z.parts().0,
            "im(" => z.parts().1,
            "int(" => Num::int(z.re.trunc() as i128).add(&Num::int(z.im.trunc() as i128).mul(&Num::i())),
            "gcd(" | "lcm(" => {
                let w = a.remove(0).num()?;
                let (Some(x), Some(y)) = (z.whole(), w.whole()) else { return err("This needs whole numbers") };
                let (mut p, mut q) = (x.unsigned_abs() as i128, y.unsigned_abs() as i128);
                while q != 0 {
                    (p, q) = (q, p % q);
                }
                Num::int(if name == "gcd(" { p } else if p == 0 { 0 } else { (x as i128 * y as i128).abs() / p })
            }
            "rnd(" => {
                let Some(d @ 0..=12) = a.remove(0).num()?.whole() else { return err("Round to between 0 and 12 decimal places") };
                let r = |v: f64| Num::found(format!("{:.*}", d as usize, v).parse().unwrap_or(f64::NAN));
                if z.is_real() { r(z.re) } else { r(z.re).add(&r(z.im).mul(&Num::i())) }
            }
            "ran(" => {
                let (Some(lo), Some(hi)) = (z.whole(), a.remove(0).num()?.whole()) else { return err("This needs whole numbers") };
                if hi < lo || hi - lo > 1 << 40 {
                    return err("Put the smaller number first");
                }
                // splitmix64
                let s = c.seed.get().wrapping_add(0x9E37_79B9_7F4A_7C15);
                c.seed.set(s);
                let m = (s ^ (s >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
                let m = (m ^ (m >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
                Num::int(lo as i128 + ((m ^ (m >> 31)) % (hi - lo + 1) as u64) as i128)
            }
            _ => return err("Something here doesn't make sense"),
        }))
    }
}

fn ten(p: &Num) -> Res<Num> {
    match p.whole() {
        // written out so that 3×10⁸ is as precise as it can be
        Some(n @ -300..=300) if !(-30..=30).contains(&n) => Ok(Num::real(format!("1e{n}").parse().unwrap_or(0.0))),
        _ => Num::int(10).pow(p),
    }
}

/// Gauss–Kronrod (7, 15), halving the worst interval until it settles.
pub fn integrate(f: &mut dyn FnMut(f64) -> f64, a: f64, b: f64) -> Res<f64> {
    const X: [f64; 8] = [0.991455371120812639206854697526329, 0.949107912342758524526189684047851, 0.864864423359769072789712788640926, 0.741531185599394439863864773280788, 0.586087235467691130294144091693013, 0.405845151377397166906606412076961, 0.207784955007898467600689403773245, 0.0];
    const K: [f64; 8] = [0.022935322010529224963732008058970, 0.063092092629978553290700663189204, 0.104790010322250183839876322541518, 0.140653259715525918745189590510238, 0.169004726639267902826583426598550, 0.190350578064785409913256402421014, 0.204432940075298892414161999234649, 0.209482141084727828012999174891714];
    const G: [f64; 4] = [0.129484966168869693270611432679082, 0.279705391489276667901467771423780, 0.381830050505118944950369775488975, 0.417959183673469387755102040816327];
    let mut rule = |a: f64, b: f64| {
        let (m, h) = ((a + b) / 2.0, (b - a) / 2.0);
        let (mut k, mut g) = (0.0, 0.0);
        for i in 0..8 {
            let y = if i == 7 { f(m) } else { f(m - h * X[i]) + f(m + h * X[i]) };
            k += K[i] * y;
            if i % 2 == 1 {
                g += G[i / 2] * y;
            }
        }
        (k * h, ((k - g) * h).abs())
    };
    let first = rule(a, b);
    let mut parts = vec![(a, b, first.0, first.1)];
    for _ in 0..400 {
        let total: f64 = parts.iter().map(|p| p.2).sum();
        let bad: f64 = parts.iter().map(|p| p.3).sum();
        if !total.is_finite() {
            return err("The function isn't defined everywhere between those limits");
        }
        if bad <= 1e-13 * total.abs() + 1e-15 {
            return Ok(total);
        }
        let w = (0..parts.len()).max_by(|x, y| parts[*x].3.total_cmp(&parts[*y].3)).unwrap_or(0);
        let (a, b, ..) = parts.swap_remove(w);
        let m = (a + b) / 2.0;
        if m == a || m == b {
            break;
        }
        let (l, r) = (rule(a, m), rule(m, b));
        parts.push((a, m, l.0, l.1));
        parts.push((m, b, r.0, r.1));
    }
    let total: f64 = parts.iter().map(|p| p.2).sum();
    let bad: f64 = parts.iter().map(|p| p.3).sum();
    if total.is_finite() && bad <= 1e-7 * (1.0 + total.abs()) { Ok(total) } else { err("This integral didn't settle. The function may not be defined everywhere between those limits") }
}

/// The second derivative, by the same extrapolation.
fn second(f: &mut dyn FnMut(f64) -> f64, x: f64) -> Res<f64> {
    const N: usize = 9;
    let mut h = 0.2 * (1.0 + x.abs()).min(5.0);
    while h > 1e-4 && !(f(x + h).is_finite() && f(x - h).is_finite()) {
        h /= 2.0;
    }
    let here = f(x);
    let mut a = [[0.0; N]; N];
    let (mut best, mut bad) = (0.0, f64::MAX);
    for i in 0..N {
        a[0][i] = (f(x + h) - 2.0 * here + f(x - h)) / (h * h);
        h /= 1.6;
        let mut k = 2.56;
        for j in 1..=i {
            a[j][i] = (a[j - 1][i] * k - a[j - 1][i - 1]) / (k - 1.0);
            k *= 2.56;
            let e = (a[j][i] - a[j - 1][i]).abs().max((a[j][i] - a[j - 1][i - 1]).abs());
            if e <= bad {
                (bad, best) = (e, a[j][i]);
            }
        }
    }
    if best.is_finite() && bad < 1e-3 * (1.0 + best.abs()) { Ok(best) } else { err("The second derivative isn’t defined there") }
}

/// Ridders' method: central differences, extrapolated to a step of 0.
pub fn derivative(f: &mut dyn FnMut(f64) -> f64, x: f64) -> Res<f64> {
    const N: usize = 12;
    let mut h = 0.1 * (1.0 + x.abs()).min(10.0);
    // stay where the function is defined
    while h > 1e-7 && !(f(x + h).is_finite() && f(x - h).is_finite()) {
        h /= 2.0;
    }
    let mut a = [[0.0; N]; N];
    a[0][0] = (f(x + h) - f(x - h)) / (2.0 * h);
    let (mut best, mut bad) = (a[0][0], f64::MAX);
    for i in 1..N {
        h /= 1.6;
        a[0][i] = (f(x + h) - f(x - h)) / (2.0 * h);
        let mut k = 2.56;
        for j in 1..=i {
            a[j][i] = (a[j - 1][i] * k - a[j - 1][i - 1]) / (k - 1.0);
            k *= 2.56;
            let e = (a[j][i] - a[j - 1][i]).abs().max((a[j][i] - a[j - 1][i - 1]).abs());
            if e <= bad {
                (bad, best) = (e, a[j][i]);
            }
        }
    }
    let here = f(x);
    let jump = (f(x + 1e-9) - here).abs().max((f(x - 1e-9) - here).abs());
    if best.is_finite() && here.is_finite() && bad < 1e-4 * (1.0 + best.abs()) && jump < 1e-3 * (1.0 + here.abs()) {
        // a corner looks smooth to central differences
        let (l, r) = ((here - f(x - 1e-6)) / 1e-6, (f(x + 1e-6) - here) / 1e-6);
        if (l - r).abs() < 1e-2 * (1.0 + best.abs()) {
            return Ok(best);
        }
    }
    err("The gradient isn't defined there")
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::calc::edit::Editor;

    /// Types a line the way the keys would: / fraction, r root, ^ power, E ×10ˣ, > move out.
    pub fn typed(s: &str) -> Editor {
        let mut e = Editor::default();
        let mut rest = s;
        while !rest.is_empty() {
            if let Some((f, _)) = crate::calc::edit::FUNCTIONS.iter().find(|f| rest.starts_with(f.0)) {
                e.token(f);
                rest = &rest[f.len()..];
                continue;
            }
            if let Some(t) = ["nCr", "nPr", "MatA", "MatB", "VctA", "VctB", "⁻¹", "Ans"].iter().find(|t| rest.starts_with(**t)) {
                e.token(t);
                rest = &rest[t.len()..];
                continue;
            }
            let c = rest.chars().next().unwrap();
            rest = &rest[c.len_utf8()..];
            match c {
                '/' => e.open(Kind::Frac),
                'r' => e.open(Kind::Sqrt),
                '^' => e.open(Kind::Pow),
                'E' => e.open(Kind::Sci),
                '|' => e.open(Kind::Abs),
                '∫' => e.open(Kind::Int),
                'D' => e.open(Kind::Diff),
                'Σ' => e.open(Kind::Sum),
                'L' => e.open(Kind::Log),
                'R' => e.open(Kind::Root),
                '>' => {
                    e.right();
                }
                '-' => e.token("−"),
                '*' => e.token("×"),
                ':' => e.token("÷"),
                c => e.token(&c.to_string()),
            }
        }
        e
    }
    fn ctx(deg: bool) -> Ctx {
        Ctx { deg, ..Default::default() }
    }
    fn go(deg: bool, s: &str) -> Res<String> {
        Ok(ctx(deg).eval(&typed(s).row)?.latex(true))
    }
    fn val(deg: bool, s: &str) -> f64 {
        ctx(deg).num(&typed(s).row).unwrap_or_else(|e| panic!("{s}: {e}")).re
    }

    #[test]
    fn exact_answers() {
        for (s, want) in [
            ("1/2>+1/3", "\\frac{5}{6}"),
            ("r72", "6\\sqrt{2}"),
            ("(1+r3>)²", "4+2\\sqrt{3}"),
            ("1/r2", "\\frac{\\sqrt{2}}{2}"),
            ("0.1+0.2", "\\frac{3}{10}"),
            ("2π/3>*3", "2\\pi"),
            ("1:2π", "\\frac{1}{2\\pi}"),
            ("6:2(1+2)", "1"),
            ("-3²", "-9"),
            ("(-3)²", "9"),
            ("2^3^2", "512"),
            ("5!:3!", "20"),
            ("10nCr3", "120"),
            ("5nPr2", "20"),
            ("8^2/3", "4"),
            ("(-8)^1/3", "-2"),
            ("R3>8", "2"),
            ("5⁻¹", "\\frac{1}{5}"),
            ("log(1000)", "3"),
            ("ln(e^5>)", "5"),
            ("L2>32", "5"),
            ("sin(π/6>)", "\\frac{1}{2}"),
            ("cos(3π/4>)", "-\\frac{\\sqrt{2}}{2}"),
            ("tan(π/3>)", "\\sqrt{3}"),
            ("asin(1/2>)", "\\frac{\\pi}{6}"),
            ("sin(30°)", "\\frac{1}{2}"),
            ("∫x²>0>1", "\\frac{1}{3}"),
            ("∫sin(x)>0>π", "2"),
            ("∫1/1+x²>>0>1", "\\frac{\\pi}{4}"),
            ("Dx^3>>2", "12"),
            ("Dsin(x)>0", "1"),
            ("Σx²>1>10", "385"),
            ("Σ1/x>>1>4", "\\frac{25}{12}"),
            ("|3-5", "2"),
            ("r-4", "2i"),
            ("(2+3i)(1-i)", "5+i"),
            ("1/1+i", "\\frac{1}{2}-\\frac{1}{2}i"),
            ("(1+i)^8", "16"),
            ("|3+4i", "5"),
            ("arg(1+i)", "\\frac{\\pi}{4}"),
            ("r3+4i", "2+i"),
            ("gcd(84,36)", "12"),
            ("lcm(4,6)", "12"),
            ("re(2+3i)", "2"),
            ("im(2+3i)", "3"),
        ] {
            assert_eq!(go(false, s).as_deref(), Ok(want), "{s}");
        }
        assert_eq!(go(true, "sin(60)").unwrap(), "\\frac{\\sqrt{3}}{2}");
        assert_eq!(go(true, "atan(1)").unwrap(), "45");
        assert_eq!(go(true, "sin(π/6>)").unwrap(), go(true, "sin(0.5235987755982988)").unwrap());
    }

    #[test]
    fn complex_answers() {
        for (s, want) in [
            // Euler's form, exactly where there is an exact answer
            ("e^iπ", "-1"), ("e^iπ/3>>", "\\frac{1}{2}+\\frac{\\sqrt{3}}{2}i"), ("2e^iπ/4>>", "\\sqrt{2}+\\sqrt{2}i"), ("e^-iπ/2>>", "-i"), ("e^i", "0.5403023059+0.8414709848i"),
            ("2∠(π:3)", "1+\\sqrt{3}i"), ("4∠(-π:6)", "2\\sqrt{3}-2i"),
            // arguments are more than −π and at most π
            ("arg(-1)", "\\pi"), ("arg(conj(-1))", "\\pi"), ("arg(-1-i)", "-\\frac{3\\pi}{4}"), ("arg(3)", "0"), ("arg(-2i)", "-\\frac{\\pi}{2}"), ("arg(3+4i)", "0.927295218"),
            ("ln(-1)", "\\pi i"), ("ln(i)", "\\frac{\\pi}{2}i"), ("ln(1+i)", "0.3465735903+0.7853981634i"), ("L2>-8", "3+4.532360142i"), ("log(-100)", "2+1.364376354i"),
            // de Moivre
            ("(1+r3>i)^5", "16-16\\sqrt{3}i"), ("(1+i)^8", "16"), ("(1+i)^-3", "-\\frac{1}{4}-\\frac{1}{4}i"), ("(cos(π:5)+isin(π:5))^5", "-1"), ("(cos(π:12)+isin(π:12))^4", "\\frac{1}{2}+\\frac{\\sqrt{3}}{2}i"),
            // roots
            ("(8i)^1/3", "\\sqrt{3}+i"), ("(2+11i)^1/3", "2+i"), ("(-16)^1/4", "\\sqrt{2}+\\sqrt{2}i"), ("(-8)^1/3", "-2"), ("r3+4i", "2+i"), ("r-3-4i", "1-2i"), ("r-9", "3i"), ("r2i", "1+i"), ("(1+2i)^1/2", "1.27201965+0.7861513778i"),
            ("(2+3i):(1-i)", "-\\frac{1}{2}+\\frac{5}{2}i"), ("(1+i)⁻¹", "\\frac{1}{2}-\\frac{1}{2}i"), ("|3+4i", "5"), ("|1+i", "\\sqrt{2}"), ("i³", "-i"), ("i^i", "0.2078795764"),
            ("re(3+4i)", "3"), ("im(3-4i)", "-4"), ("im(e^2+i>)", "6.217676312"), ("conj(2-r5>i)", "2+\\sqrt{5}i"), ("int(2.7-3.2i)", "2-3i"), ("rnd(1.234+2.345i,1)", "\\frac{6}{5}+\\frac{23}{10}i"),
        ] {
            assert_eq!(go(false, s).unwrap(), want, "{s}");
        }
        assert_eq!(go(true, "2∠60").unwrap(), "1+\\sqrt{3}i");
        assert_eq!(go(true, "arg(-1)").unwrap(), "180");
        for (s, want) in [("sin(π:6+i)", "Angles"), ("cos(i)", "Angles"), ("2∠i", "Invalid Polar Form"), ("(1+i)∠2", "Invalid Polar Form"), ("sinh(i)", "real number"), ("arg(0)", "no argument"), ("L1>i", "base"), ("1:(i-i)", "divide by 0")] {
            let m = go(false, s).unwrap_err();
            assert!(m.contains(want), "{s}: {m}");
        }
        let real = Ctx { complex: Complex::Real, ..Default::default() };
        for s in ["r-9", "ln(-1)", "log(-1)", "(-2)^1/2", "(-2)^r2", "L2>-8", "R4>-16"] {
            assert!(real.eval(&typed(s).row).err().unwrap().starts_with("Non-Real"), "{s}");
        }
        for s in ["r9", "ln(2)", "(-8)^1/3", "R3>-8", "(1+i)^2", "r2i", "ln(i)", "e^iπ"] {
            assert!(real.eval(&typed(s).row).is_ok(), "{s}");
        }
    }

    #[test]
    fn complex_matrices() {
        let i = Num::i;
        let m = Mat { r: 2, c: 2, d: vec![Num::int(1).add(&i()), Num::int(2), i(), Num::int(1).sub(&i())] };
        assert_eq!(m.det().unwrap().latex(true), "2-2i");
        let one = m.mul(&m.inverse().unwrap()).unwrap();
        assert_eq!(one.d.iter().map(|n| n.latex(true)).collect::<Vec<_>>(), ["1", "0", "0", "1"]);
        // (1+i)x + 2y = 3+i and ix + (1−i)y = 1, where x = 1 and y = 1
        let b = Mat { r: 2, c: 1, d: vec![Num::int(3).add(&i()), Num::int(1)] };
        let x = m.solve(&b).unwrap().1.unwrap();
        assert_eq!(x.d.iter().map(|n| n.latex(true)).collect::<Vec<_>>(), ["1", "1"]);
    }

    /// Rules that hold for every complex number, tried on hundreds of them.
    #[test]
    fn complex_rules_always_hold() {
        let near = |a: &Num, b: &Num, what: &str| {
            assert!(a.sub(b).abs() < 1e-9 * (1.0 + a.abs()), "{what}: {a:?} and {b:?}");
            // an exact form has to agree with its own decimal
            for n in [a, b] {
                if let Some(e) = &n.ex {
                    assert!((e.0.value() - n.re).abs() + (e.1.value() - n.im).abs() < 1e-9 * (1.0 + n.abs()), "{what}: {n:?}");
                }
            }
        };
        let part = |k: i128| match k.rem_euclid(3) {
            0 => Num::int(k % 7),
            1 => Num::exact(Exact::surd(k % 5, 3, 2)),
            _ => Num::real(k as f64 * 0.377),
        };
        let mut n = 0;
        for a in -9..=9i128 {
            for b in -9..=9i128 {
                let z = part(a).add(&part(b).mul(&Num::i()));
                let w = part(b + 4).add(&part(a - 2).mul(&Num::i()));
                if z.is_zero() || w.is_zero() {
                    continue;
                }
                n += 1;
                near(&z.mul(&w).div(&w).unwrap(), &z, "zw ÷ w");
                near(&z.mul(&w).conj(), &z.conj().mul(&w.conj()), "conjugate of zw");
                near(&z.mul(&w).modulus(), &z.modulus().mul(&w.modulus()), "|zw|");
                near(&z.sqrt().mul(&z.sqrt()), &z, "√z squared");
                assert!(z.sqrt().re >= 0.0, "√z is the principal root");
                near(&z.ln().unwrap().exp(), &z, "e^ln z");
                assert!(z.arg() > -PI - 1e-15 && z.arg() <= PI, "arg {z:?}");
                assert!(z.is_real() || (z.arg() + z.conj().arg()).abs() < 1e-12);
                near(&z.modulus().mul(&angle(z.arg()).mul(&Num::i()).exp()), &z, "r e^iθ");
                for k in 2..=6 {
                    let r = z.pow(&Num::int(1).div(&Num::int(k)).unwrap()).unwrap();
                    near(&r.pow(&Num::int(k)).unwrap(), &z, "a root to its power");
                }
                near(&z.pow(&w).unwrap(), &w.mul(&z.ln().unwrap()).exp(), "z^w");
                near(&z.pow(&Num::int(-3)).unwrap().mul(&z).mul(&z).mul(&z), &Num::int(1), "z⁻³ z³");
            }
        }
        assert!(n > 300);
    }

    #[test]
    fn decimals() {
        for (s, want) in [
            ("6.63E-34>*3E8>:(5E-7>)", 3.978e-19),
            ("1:2E3", 1.0 / 2000.0),
            ("sinh(1)", 1f64.sinh()),
            ("acosh(2)", 2f64.acosh()),
            ("∫e^x²>>0>1", 1.462651745907181608),
            ("∫rx>>0>1", 2.0 / 3.0),
            ("∫ln(x)>1>e", 1.0),
            ("Dx²ln(x)>3", 6.0 * 3f64.ln() + 3.0),
            ("De^2x>>1", 2.0 * 2f64.exp()),
            ("70!", 1.197857166996989e100),
        ] {
            let v = val(false, s);
            assert!((v - want).abs() < 1e-9 * want.abs(), "{s}: {v} not {want}");
        }
        assert_eq!(decimal(3e8), "300000000");
        assert_eq!(decimal(1.6e-19), "1.6\\times 10^{-19}");
        assert_eq!(decimal(0.1 + 0.2), "0.3");
        assert_eq!(decimal(9999999999.6), "1\\times 10^{10}");
        assert_eq!(decimal(-2.0 / 3.0), "-0.6666666667");
        assert_eq!(Num::int(1).exp().latex(false), "2.718281828");
    }

    #[test]
    fn mistakes_are_explained() {
        for s in ["", "1/0", "2+", "*3", "1/", "(-3)!", "3nCr5", "asin(2)", "ln(0)", "tan(π/2>)", "∫1/x>>-1>1", "D|x>>0", "2)", "1.2.3", "171!", "0^-1", "gcd(4)", "MatA", "^2", "acosh(0)", "L1>5"] {
            assert!(go(false, s).is_err(), "{s} gave {:?}", go(false, s));
        }
    }

    #[test]
    fn matrices_and_vectors() {
        let m = |r, c, d: &[i128]| Mat { r, c, d: d.iter().map(|n| Num::int(*n)).collect() };
        let mut c = ctx(true);
        c.mats.insert("MatA".into(), m(2, 2, &[1, 2, 3, 4]));
        c.mats.insert("MatB".into(), m(3, 3, &[2, 0, 1, 1, 3, 2, 1, 1, 1]));
        c.mats.insert("VctA".into(), m(3, 1, &[1, 2, 3]));
        c.mats.insert("VctB".into(), m(3, 1, &[4, 5, 6]));
        let go = |s: &str| c.eval(&typed(s).row).map(|v| v.latex(true));
        assert_eq!(go("det(MatA)").unwrap(), "-2");
        assert_eq!(go("det(MatB)").unwrap(), "0");
        assert!(go("MatB⁻¹").is_err());
        assert_eq!(go("MatA⁻¹").unwrap(), "\\begin{pmatrix}-2 & 1 \\\\ \\frac{3}{2} & -\\frac{1}{2}\\end{pmatrix}");
        assert_eq!(go("MatAMatA⁻¹").unwrap(), "\\begin{pmatrix}1 & 0 \\\\ 0 & 1\\end{pmatrix}");
        assert_eq!(go("MatA²").unwrap(), "\\begin{pmatrix}7 & 10 \\\\ 15 & 22\\end{pmatrix}");
        assert_eq!(go("dot(VctA,VctB)").unwrap(), "32");
        assert_eq!(go("cross(VctA,VctB)").unwrap(), "\\begin{pmatrix}-3 \\\\ 6 \\\\ -3\\end{pmatrix}");
        assert_eq!(go("|VctA").unwrap(), "\\sqrt{14}");
        let a = c.num(&typed("angle(VctA,VctB)").row).unwrap().re;
        assert!((a - 12.933154491899135).abs() < 1e-10, "{a}");
        assert!(go("MatA+1").is_err() && go("MatAVctA").is_err());
    }
}
