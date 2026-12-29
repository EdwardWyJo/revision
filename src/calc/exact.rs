//! Exact numbers: sums of (fraction) × √(whole number) × (power of π).
//! Every step is checked, and gives None when a result can't be held exactly.

use crate::fmt::split_surd;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Term {
    n: i128,
    d: i128,
    root: i64,
    pi: i32,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Exact(Vec<Term>);

fn gcd(a: i128, b: i128) -> i128 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

fn term(n: i128, d: i128, root: i64, pi: i32) -> Option<Term> {
    if d == 0 {
        return None;
    }
    let g = gcd(n, d).max(1) * d.signum();
    Some(Term { n: n / g, d: d / g, root, pi })
}

impl Term {
    fn mul(self, o: Term) -> Option<Term> {
        let (out, inside) = split_surd(self.root.checked_mul(o.root).filter(|r| *r < 1_000_000_000)?);
        term(self.n.checked_mul(o.n)?.checked_mul(out as i128)?, self.d.checked_mul(o.d)?, inside, self.pi + o.pi)
    }
    fn inverse(self) -> Option<Term> {
        // 1/(a√r) = √r/(ar)
        term(self.d, self.n.checked_mul(self.root as i128)?, self.root, -self.pi)
    }
    fn value(self) -> f64 {
        self.n as f64 / self.d as f64 * (self.root as f64).sqrt() * std::f64::consts::PI.powi(self.pi)
    }
}

impl Exact {
    pub fn int(n: i128) -> Exact {
        Exact(if n == 0 { vec![] } else { vec![Term { n, d: 1, root: 1, pi: 0 }] })
    }
    pub fn ratio(n: i128, d: i128) -> Option<Exact> {
        Some(if n == 0 { Exact(vec![]) } else { Exact(vec![term(n, d, 1, 0)?]) })
    }
    pub fn pi() -> Exact {
        Exact(vec![Term { n: 1, d: 1, root: 1, pi: 1 }])
    }
    /// n√r / d
    pub fn surd(n: i128, r: i64, d: i128) -> Exact {
        Exact::int(n).mul(&Exact::int(r as i128).sqrt().unwrap_or_default()).and_then(|e| e.div(&Exact::int(d))).unwrap_or_default()
    }
    pub fn is_zero(&self) -> bool {
        self.0.is_empty()
    }
    pub fn value(&self) -> f64 {
        self.0.iter().map(|t| t.value()).sum()
    }
    /// Each part as top, bottom, what is under the root, and the power of π.
    pub fn terms(&self) -> Vec<(i128, i128, i64, i32)> {
        self.0.iter().map(|t| (t.n, t.d, t.root, t.pi)).collect()
    }
    /// As a plain fraction, if it is one.
    pub fn as_ratio(&self) -> Option<(i128, i128)> {
        match self.0[..] {
            [] => Some((0, 1)),
            [t] if t.root == 1 && t.pi == 0 => Some((t.n, t.d)),
            _ => None,
        }
    }
    pub fn neg(&self) -> Exact {
        Exact(self.0.iter().map(|t| Term { n: -t.n, ..*t }).collect())
    }
    pub fn add(&self, o: &Exact) -> Option<Exact> {
        let mut v = self.0.clone();
        for t in &o.0 {
            if let Some(i) = v.iter().position(|x| x.root == t.root && x.pi == t.pi) {
                let x = v[i];
                let n = x.n.checked_mul(t.d)?.checked_add(t.n.checked_mul(x.d)?)?;
                v[i] = term(n, x.d.checked_mul(t.d)?, x.root, x.pi)?;
                if n == 0 {
                    v.remove(i);
                }
            } else {
                v.push(*t);
            }
        }
        v.sort_by_key(|t| (-t.pi, t.root));
        (v.len() <= 12).then_some(Exact(v))
    }
    pub fn sub(&self, o: &Exact) -> Option<Exact> {
        self.add(&o.neg())
    }
    pub fn mul(&self, o: &Exact) -> Option<Exact> {
        let mut out = Exact(vec![]);
        for a in &self.0 {
            for b in &o.0 {
                out = out.add(&Exact(vec![a.mul(*b)?]))?;
            }
        }
        Some(out)
    }
    pub fn div(&self, o: &Exact) -> Option<Exact> {
        match o.0[..] {
            [t] => self.mul(&Exact(vec![t.inverse()?])),
            // rationalise a two-term denominator
            [a, b] if a.pi == b.pi => {
                let conj = Exact(vec![a, Term { n: -b.n, ..b }]);
                self.mul(&conj)?.div(&o.mul(&conj)?)
            }
            _ => None,
        }
    }
    pub fn powi(&self, n: i64) -> Option<Exact> {
        if n < 0 {
            return Exact::int(1).div(&self.powi(-n)?);
        }
        if n > 64 {
            return None;
        }
        (0..n).try_fold(Exact::int(1), |a, _| a.mul(self))
    }
    pub fn sqrt(&self) -> Option<Exact> {
        let (n, d) = self.as_ratio()?;
        if n == 0 {
            return Some(Exact(vec![]));
        }
        let nd: i64 = n.checked_mul(d)?.try_into().ok().filter(|v| (1..1_000_000_000).contains(v))?;
        let (out, inside) = split_surd(nd);
        Some(Exact(vec![term(out as i128, d, inside, 0)?]))
    }
    /// The real nth root, if it is a fraction.
    pub fn root(&self, k: i64) -> Option<Exact> {
        if k == 2 {
            return self.sqrt();
        }
        let (n, d) = self.as_ratio()?;
        if n < 0 && k % 2 == 0 {
            return None;
        }
        let whole = |v: i128| -> Option<i128> {
            let r = (v.abs() as f64).powf(1.0 / k as f64).round() as i128;
            let mut p: i128 = 1;
            for _ in 0..k {
                p = p.checked_mul(r)?;
            }
            (p == v.abs()).then_some(r * v.signum())
        };
        Exact::ratio(whole(n)?, whole(d)?)
    }

    /// Whether the real calculator would show this exactly. A fraction can take up ten places,
    /// counting its whole part and the separators, and a surd form has at most two terms.
    fn fits(&self) -> bool {
        let digits = |v: i128| v.abs().to_string().len();
        if self.0.iter().any(|t| t.root > 1) {
            return self.0.len() <= 2 && self.0.iter().all(|t| t.n.abs() < 100 && t.d < 100 && t.root < 1000);
        }
        self.0.iter().all(|t| {
            let (whole, rest) = (t.n.abs() / t.d, t.n.abs() % t.d);
            t.d == 1 || digits(rest) + digits(t.d) + 1 + if whole > 0 { digits(whole) + 1 } else { 0 } <= 10
        })
    }

    /// Typeset, or None if a decimal would be clearer.
    pub fn latex(&self) -> Option<String> {
        if self.0.is_empty() {
            return Some("0".into());
        }
        if self.0.len() > 3 || super::num::limited() && !self.fits() {
            return None;
        }
        let mut den: i128 = 1;
        for t in &self.0 {
            den = den / gcd(den, t.d) * t.d;
        }
        let low = self.0.iter().map(|t| t.pi).min()?.min(0);
        if den > if super::num::limited() { 9_999_999_999 } else { 99_999 } || low < -4 || self.0.iter().any(|t| t.root > 9_999 || t.pi > 6) {
            return None;
        }
        let mut top = String::new();
        for (i, t) in self.0.iter().enumerate() {
            let n = t.n * (den / t.d);
            if n.abs() > 9_999_999_999 {
                return None;
            }
            top += if n < 0 { "-" } else if i > 0 { "+" } else { "" };
            let p = t.pi - low;
            if n.abs() != 1 || t.root == 1 && p == 0 {
                top += &n.abs().to_string();
            }
            if t.root != 1 {
                top += &format!("\\sqrt{{{}}}", t.root);
            }
            top += &pi_power(p);
        }
        if den == 1 && low == 0 {
            return Some(top);
        }
        let bottom = format!("{}{}", if den == 1 { String::new() } else { den.to_string() }, pi_power(-low));
        // keep the sign of a single term outside the fraction
        Some(match top.strip_prefix('-') {
            Some(t) if self.0.len() == 1 => format!("-\\frac{{{t}}}{{{bottom}}}"),
            _ => format!("\\frac{{{top}}}{{{bottom}}}"),
        })
    }

    /// Recognises a value that came from a numerical method, such as 0.3333… or 1.5707….
    pub fn recognise(v: f64) -> Option<Exact> {
        Exact::within(v, 4e-12)
    }

    pub fn within(v: f64, tol: f64) -> Option<Exact> {
        if !v.is_finite() || v.abs() > 1e6 {
            return None;
        }
        if v.abs() < tol * 2.5 {
            return Some(Exact(vec![]));
        }
        let near = |t: f64, most: i64| -> Option<(i128, i128)> {
            // continued fraction
            let (mut a, mut p, mut q) = (t, (1i64, 0i64), (0i64, 1i64));
            for _ in 0..12 {
                let f = a.floor();
                if f.abs() > 1e7 {
                    return None;
                }
                p = (p.0 * f as i64 + p.1, p.0);
                q = (q.0 * f as i64 + q.1, q.0);
                if q.0 > most || p.0.abs() > 1_000_000 {
                    return None;
                }
                if (p.0 as f64 / q.0 as f64 - t).abs() < tol * (1.0 + t.abs()) {
                    return Some((p.0 as i128, q.0 as i128));
                }
                a = 1.0 / (a - f);
            }
            None
        };
        if let Some((n, d)) = near(v, 999) {
            return Exact::ratio(n, d);
        }
        if let Some((n, d)) = near(v / std::f64::consts::PI, 99) {
            return Exact::ratio(n, d)?.mul(&Exact::pi());
        }
        for r in [2, 3, 5, 6, 7, 10] {
            if let Some((n, d)) = near(v / (r as f64).sqrt(), 99) {
                return Exact::ratio(n, d)?.mul(&Exact::int(r).sqrt()?);
            }
        }
        None
    }
}

fn pi_power(p: i32) -> String {
    match p {
        0 => String::new(),
        1 => "\\pi".into(),
        _ => format!("\\pi^{{{p}}}"),
    }
}

/// sin of a whole number of degrees, where that has a tidy exact value.
pub fn sin_deg(deg: i64) -> Option<Exact> {
    let a = deg.rem_euclid(360);
    let (a, neg) = if a >= 180 { (a - 180, true) } else { (a, false) };
    let a = if a > 90 { 180 - a } else { a };
    let v = match a {
        0 => Exact::int(0),
        15 => Exact::surd(1, 6, 4).sub(&Exact::surd(1, 2, 4))?,
        30 => Exact::ratio(1, 2)?,
        45 => Exact::surd(1, 2, 2),
        60 => Exact::surd(1, 3, 2),
        75 => Exact::surd(1, 6, 4).add(&Exact::surd(1, 2, 4))?,
        90 => Exact::int(1),
        _ => return None,
    };
    Some(if neg { v.neg() } else { v })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn surds_and_pi() {
        let s = |n| Exact::int(n).sqrt().unwrap();
        assert_eq!(s(72).latex().unwrap(), "6\\sqrt{2}");
        assert_eq!(s(2).mul(&s(8)).unwrap().latex().unwrap(), "4");
        let e = Exact::int(1).div(&Exact::int(2).sub(&s(3)).unwrap()).unwrap();
        assert_eq!(e.latex().unwrap(), "2+\\sqrt{3}");
        assert_eq!(Exact::ratio(3, 4).unwrap().sqrt().unwrap().latex().unwrap(), "\\frac{\\sqrt{3}}{2}");
        assert_eq!(Exact::ratio(-2, 6).unwrap().mul(&Exact::pi()).unwrap().latex().unwrap(), "-\\frac{\\pi}{3}");
        assert_eq!(Exact::int(1).div(&Exact::pi()).unwrap().latex().unwrap(), "\\frac{1}{\\pi}");
        assert_eq!(Exact::ratio(8, 27).unwrap().root(3).unwrap(), Exact::ratio(2, 3).unwrap());
        for d in (0..720).step_by(15) {
            let v = sin_deg(d).unwrap().value();
            assert!((v - (d as f64).to_radians().sin()).abs() < 1e-12, "sin {d}");
        }
    }
    #[test]
    fn recognises_only_what_is_there() {
        assert_eq!(Exact::recognise(1.0 / 3.0), Exact::ratio(1, 3));
        assert_eq!(Exact::recognise(-std::f64::consts::PI / 4.0).unwrap().latex().unwrap(), "-\\frac{\\pi}{4}");
        assert_eq!(Exact::recognise(2.0 * 3f64.sqrt() / 9.0).unwrap().latex().unwrap(), "\\frac{2\\sqrt{3}}{9}");
        for v in [1f64.exp(), 2f64.ln(), 1f64.sin(), 0.123456789] {
            assert_eq!(Exact::recognise(v), None, "{v}");
        }
    }
}
