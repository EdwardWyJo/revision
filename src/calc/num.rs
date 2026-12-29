//! Numbers and matrices, carrying an exact form alongside the decimal while there is one.

use super::exact::{Exact, sin_deg};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Num {
    pub re: f64,
    pub im: f64,
    pub ex: Option<(Exact, Exact)>,
}

/// How numbers are kept between visits: the exact form is found again on loading.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Saved(pub f64, pub f64);

pub type Res<T> = Result<T, String>;

pub fn err<T>(s: &str) -> Res<T> {
    Err(s.into())
}

impl Num {
    pub fn real(v: f64) -> Num {
        Num { re: v, im: 0.0, ex: None }
    }
    pub fn int(n: i128) -> Num {
        Num::exact(Exact::int(n))
    }
    pub fn exact(e: Exact) -> Num {
        Num { re: e.value(), im: 0.0, ex: Some((e, Exact::int(0))) }
    }
    pub fn i() -> Num {
        Num { re: 0.0, im: 1.0, ex: Some((Exact::int(0), Exact::int(1))) }
    }
    /// A decimal that may be a tidy exact value.
    pub fn found(v: f64) -> Num {
        Exact::recognise(v).map_or(Num::real(v), Num::exact)
    }
    /// The same for results of numerical calculus, which are a little less precise.
    pub fn about(v: f64) -> Num {
        Exact::within(v, 1e-9).map_or(Num::real(v), Num::exact)
    }
    /// A less certain value, taken as a tidy one if it is this close.
    pub fn within(v: f64, tol: f64) -> Num {
        let r = (v * 1000.0).round() / 1000.0;
        if (v - r).abs() < tol * (1.0 + v.abs()) { Num::found(r) } else { Num::real(v) }
    }
    pub fn save(&self) -> Saved {
        Saved(self.re, self.im)
    }
    pub fn load(s: Saved) -> Num {
        let (a, b) = (Num::found(s.0), Num::found(s.1));
        Num { re: s.0, im: s.1, ex: a.ex.zip(b.ex).map(|(a, b)| (a.0, b.0)) }
    }
    fn of(re: f64, im: f64, ex: Option<(Exact, Exact)>) -> Num {
        match ex {
            Some(e) => Num { re: e.0.value(), im: e.1.value(), ex: Some(e) },
            None => Num { re, im, ex: None },
        }
    }
    pub fn is_real(&self) -> bool {
        self.im == 0.0
    }
    pub fn is_zero(&self) -> bool {
        self.re == 0.0 && self.im == 0.0
    }
    pub fn to_real(&self) -> Res<f64> {
        if self.is_real() { Ok(self.re) } else { err("This needs a real number") }
    }
    pub fn whole(&self) -> Option<i64> {
        (self.is_real() && self.re.fract() == 0.0 && self.re.abs() < 9e15).then_some(self.re as i64)
    }
    pub fn abs(&self) -> f64 {
        self.re.hypot(self.im)
    }
    /// From −π to π. Adding 0 turns −0 into 0, so a negative number gives π and not −π.
    pub fn arg(&self) -> f64 {
        (self.im + 0.0).atan2(self.re + 0.0)
    }
    pub fn modulus(&self) -> Num {
        if self.is_real() {
            return if self.re < 0.0 { self.neg() } else { self.clone() };
        }
        let r = self.mul(&self.conj()).sqrt();
        if r.ex.is_some() { r } else { Num::real(self.abs()) }
    }
    /// The real and imaginary parts, each as a number of its own.
    pub fn parts(&self) -> (Num, Num) {
        let z = Exact::int(0);
        let one = |v: f64, e: Option<&Exact>| Num::of(v, 0.0, e.map(|e| (e.clone(), z.clone())));
        (one(self.re, self.ex.as_ref().map(|e| &e.0)), one(self.im, self.ex.as_ref().map(|e| &e.1)))
    }
    /// cos θ + i sin θ exactly, for a whole number of degrees that has an exact form.
    fn cis(deg: i64) -> Option<Num> {
        let (s, c) = (sin_deg(deg)?, sin_deg(deg + 90)?);
        Some(Num::of(0.0, 0.0, Some((c, s))))
    }
    pub fn neg(&self) -> Num {
        Num::of(-self.re, -self.im, self.ex.as_ref().map(|e| (e.0.neg(), e.1.neg())))
    }
    pub fn conj(&self) -> Num {
        Num::of(self.re, -self.im, self.ex.as_ref().map(|e| (e.0.clone(), e.1.neg())))
    }
    pub fn add(&self, o: &Num) -> Num {
        let ex = self.ex.as_ref().zip(o.ex.as_ref()).and_then(|(a, b)| Some((a.0.add(&b.0)?, a.1.add(&b.1)?)));
        Num::of(self.re + o.re, self.im + o.im, ex)
    }
    pub fn sub(&self, o: &Num) -> Num {
        self.add(&o.neg())
    }
    pub fn mul(&self, o: &Num) -> Num {
        let ex = self.ex.as_ref().zip(o.ex.as_ref()).and_then(|(a, b)| {
            Some((a.0.mul(&b.0)?.sub(&a.1.mul(&b.1)?)?, a.0.mul(&b.1)?.add(&a.1.mul(&b.0)?)?))
        });
        if self.is_real() && o.is_real() {
            return Num::of(self.re * o.re, 0.0, ex);
        }
        Num::of(self.re * o.re - self.im * o.im, self.re * o.im + self.im * o.re, ex)
    }
    pub fn div(&self, o: &Num) -> Res<Num> {
        if o.is_zero() {
            return err("You can't divide by 0");
        }
        let ex = self.ex.as_ref().zip(o.ex.as_ref()).and_then(|(a, b)| {
            if b.1.is_zero() {
                return Some((a.0.div(&b.0)?, a.1.div(&b.0)?));
            }
            let m = b.0.mul(&b.0)?.add(&b.1.mul(&b.1)?)?;
            let re = a.0.mul(&b.0)?.add(&a.1.mul(&b.1)?)?;
            let im = a.1.mul(&b.0)?.sub(&a.0.mul(&b.1)?)?;
            Some((re.div(&m)?, im.div(&m)?))
        });
        if o.is_real() {
            return Ok(Num::of(self.re / o.re, self.im / o.re, ex));
        }
        let m = o.re * o.re + o.im * o.im;
        Ok(Num::of((self.re * o.re + self.im * o.im) / m, (self.im * o.re - self.re * o.im) / m, ex))
    }
    pub fn exp(&self) -> Num {
        if self.is_zero() {
            return Num::int(1);
        }
        let m = self.re.exp();
        let turn = self.ex.as_ref().and_then(|e| whole_degrees(&e.1)).and_then(Num::cis);
        if let Some(t) = turn.filter(|_| !self.is_real()) {
            return if self.re == 0.0 { t } else { t.mul(&Num::real(m)) };
        }
        if self.is_real() { Num::real(m) } else { Num { re: tidy(m * self.im.cos(), m), im: tidy(m * self.im.sin(), m), ex: None } }
    }
    pub fn ln(&self) -> Res<Num> {
        if self.is_zero() {
            return err("The log of 0 isn't defined");
        }
        if self.is_real() && self.re > 0.0 {
            return Ok(snap(self.re.ln()));
        }
        let (re, im) = (snap(self.abs().ln()), angle(self.arg()));
        Ok(Num { re: re.re, im: im.re, ex: re.ex.zip(im.ex).map(|(a, b)| (a.0, b.0)) })
    }
    pub fn sqrt(&self) -> Num {
        if self.is_real() {
            let ex = self.ex.as_ref().and_then(|e| if self.re < 0.0 { e.0.neg().sqrt() } else { e.0.sqrt() });
            let v = self.re.abs().sqrt();
            let z = Exact::int(0);
            return if self.re < 0.0 { Num::of(0.0, v, ex.map(|e| (z, e))) } else { Num::of(v, 0.0, ex.map(|e| (e, z))) };
        }
        // the larger part first, and the other from it, so that neither loses figures
        let big = ((self.abs() + self.re.abs()) / 2.0).sqrt();
        let small = self.im / (2.0 * big);
        let (re, im) = if self.re >= 0.0 { (big, small) } else { (small.abs(), big * self.im.signum()) };
        Num { re, im, ex: None }.if_exact(|z| z.mul(z).ex == self.ex)
    }
    /// The tidy exact number this is close to, if that passes the check.
    fn if_exact(self, right: impl Fn(&Num) -> bool) -> Num {
        let (a, b) = (Num::found(tidy(self.re, self.abs())), Num::found(tidy(self.im, self.abs())));
        match a.ex.zip(b.ex) {
            Some((a, b)) => Some(Num::of(0.0, 0.0, Some((a.0, b.0)))).filter(|z| right(z)).unwrap_or(self),
            None => self,
        }
    }
    /// A power that is a fraction, for numbers with no real answer: r^p at p times the angle.
    fn turned(&self, a: i64, b: i64, p: &Num) -> Option<Num> {
        let whole = self.pow(&Num::int(a as i128)).ok()?;
        let d = whole_degrees(&angle(self.arg()).ex?.0);
        if let (Some(d), Some(r)) = (d, self.modulus().pow(p).ok().filter(|r| r.ex.is_some()))
            && d * a % b == 0
            && let Some(t) = Num::cis(d * a / b)
        {
            return Some(t.mul(&r));
        }
        whole.ex.as_ref()?;
        let z = p.mul(&self.ln().ok()?).exp().if_exact(|z| z.pow(&Num::int(b as i128)).is_ok_and(|w| w.ex == whole.ex));
        z.ex.is_some().then_some(z)
    }
    /// The real root where there is one, so ³√−8 is −2.
    pub fn root(&self, k: &Num) -> Res<Num> {
        if k.is_zero() {
            return err("There is no 0th root");
        }
        if let (Some(n @ 1..=99), true) = (k.whole(), self.is_real()) {
            if n == 2 {
                return Ok(self.sqrt());
            }
            if self.re >= 0.0 || n % 2 == 1 {
                let v = self.re.abs().powf(1.0 / n as f64) * self.re.signum();
                return Ok(Num::of(if self.re == 0.0 { 0.0 } else { v }, 0.0, self.ex.as_ref().and_then(|e| e.0.root(n)).map(|e| (e, Exact::int(0)))));
            }
        }
        self.pow(&Num::int(1).div(k)?)
    }
    pub fn pow(&self, p: &Num) -> Res<Num> {
        if self.is_zero() {
            return if p.is_real() && p.re > 0.0 {
                Ok(Num::int(0))
            } else {
                err("0 can only be raised to a positive power")
            };
        }
        if let Some(n) = p.whole().filter(|n| n.abs() <= 1000) {
            if self.is_real() {
                let v = self.re.powi(n as i32);
                if !v.is_finite() {
                    return err("That number is too big");
                }
                return Ok(Num::of(v, 0.0, self.ex.as_ref().and_then(|e| e.0.powi(n)).map(|e| (e, Exact::int(0)))));
            }
            let mut out = Num::int(1);
            for _ in 0..n.abs() {
                out = out.mul(self);
            }
            return if n < 0 { Num::int(1).div(&out) } else { Ok(out) };
        }
        if self.is_real() && p.is_real() {
            if let Some((a, b)) = p.ex.as_ref().and_then(|e| e.0.as_ratio())
                && b <= 99
                && a.abs() <= 1000
                && (self.re > 0.0 || b % 2 == 1)
            {
                let r = self.root(&Num::int(b))?;
                if r.ex.is_some() || self.re < 0.0 {
                    return r.pow(&Num::int(a));
                }
            }
            if self.re > 0.0 {
                let v = self.re.powf(p.re);
                return if v.is_finite() { Ok(Num::real(v)) } else { err("That number is too big") };
            }
        }
        if let Some((a, b)) = p.ex.as_ref().filter(|_| p.is_real()).and_then(|e| e.0.as_ratio())
            && b <= 12
            && a.abs() <= 60
        {
            if (a, b) == (1, 2) {
                return Ok(self.sqrt());
            }
            if let Some(z) = self.turned(a as i64, b as i64, p) {
                return Ok(z);
            }
        }
        let z = p.mul(&self.ln()?).exp();
        Ok(if z.ex.is_some() { z } else { Num { re: tidy(z.re, z.abs()), im: tidy(z.im, z.abs()), ex: None } })
    }

    /// Typeset: exact if asked for and possible, otherwise to 10 significant figures.
    pub fn latex(&self, exact: bool) -> String {
        if exact
            && let Some((a, b)) = &self.ex
            && let (Some(re), Some(im)) = (a.latex(), b.latex())
        {
            return join(a.is_zero(), re, b.is_zero(), im);
        }
        let (re, im) = (tidy(self.re, self.abs()), tidy(self.im, self.abs()));
        join(re == 0.0, decimal(re), im == 0.0, decimal(im))
    }
    /// Whether the exact form says something the decimal doesn't.
    pub fn has_exact(&self) -> bool {
        self.latex(true) != self.latex(false)
    }
}

/// An angle in radians as a whole number of degrees, if it is exactly that.
pub fn whole_degrees(rad: &Exact) -> Option<i64> {
    let (n, d) = rad.div(&Exact::pi())?.mul(&Exact::int(180))?.as_ratio()?;
    (d == 1).then(|| i64::try_from(n).ok()).flatten()
}
/// An angle in radians, in terms of π if it is a multiple of 15 degrees.
pub fn angle(r: f64) -> Num {
    let d = r.to_degrees();
    if (d - d.round()).abs() < 1e-11 && d.round() as i64 % 15 == 0 && let Some(e) = Exact::ratio(d.round() as i128, 180).and_then(|q| q.mul(&Exact::pi())) {
        Num::exact(e)
    } else {
        Num::real(r)
    }
}

/// Drops the rounding dust left in one part of a complex number.
fn tidy(v: f64, size: f64) -> f64 {
    if v.abs() < 1e-14 * size { 0.0 } else { v }
}

/// Values within rounding of a whole number are that number.
pub fn snap(v: f64) -> Num {
    if v.abs() < 1e6 && (v - v.round()).abs() < 1e-13 * (1.0 + v.abs()) { Num::int(v.round() as i128) } else { Num::real(v) }
}

fn join(no_re: bool, re: String, no_im: bool, im: String) -> String {
    if no_im {
        return re;
    }
    let im = match im.as_str() {
        "1" => "i".into(),
        "-1" => "-i".into(),
        // a sum needs brackets before the i
        s if s[1..].contains(['+', '-']) && !s.contains("10^") && !s.starts_with("\\frac") && !s.starts_with("-\\frac") => format!("({s})i"),
        s if s.ends_with("\\pi") => format!("{s} i"),
        s => format!("{s}i"),
    };
    if no_re {
        im
    } else if im.starts_with('-') {
        re + &im
    } else {
        re + "+" + &im
    }
}

/// The Display setting.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Show {
    /// Powers of ten below 0.01, as a new calculator is set.
    Norm1,
    /// Powers of ten only below 10⁻⁹.
    #[default]
    Norm2,
    Fix(usize),
    Sci(usize),
}
thread_local! {
    /// How numbers are shown, and whether exact forms stop where the real calculator's do.
    static SHOW: std::cell::Cell<(Show, bool)> = const { std::cell::Cell::new((Show::Norm2, false)) };
}
pub fn show_as(s: Show, limits: bool) {
    SHOW.set((s, limits));
}
/// Whether exact answers are only as long as the real calculator allows.
pub fn limited() -> bool {
    SHOW.get().1
}

/// 10 significant figures, unless the Display setting says otherwise.
pub fn decimal(v: f64) -> String {
    decimal_as(v, SHOW.get().0)
}
pub fn decimal_as(v: f64, show: Show) -> String {
    if !v.is_finite() {
        return "\\text{undefined}".into();
    }
    match show {
        Show::Fix(n) if v.abs() < 1e10 => {
            let s = format!("{v:.n$}");
            // no minus sign on a zero
            return if s.starts_with('-') && !s.contains(|c: char| ('1'..='9').contains(&c)) { s[1..].into() } else { s };
        }
        Show::Sci(n) => {
            let s = format!("{v:.*e}", n.clamp(1, 10) - 1);
            let (m, e) = s.split_once('e').unwrap_or((&s, "0"));
            return format!("{m}\\times 10^{{{e}}}");
        }
        _ => {}
    }
    if v == 0.0 {
        return "0".into();
    }

    let s = format!("{v:.9e}");
    let (m, e) = s.split_once('e').unwrap_or((&s, "0"));
    let e: i32 = e.parse().unwrap_or(0);
    let trim = |t: &str| if t.contains('.') { t.trim_end_matches('0').trim_end_matches('.').to_string() } else { t.to_string() };
    if (if show == Show::Norm1 { -2 } else { -9 }..10).contains(&e) {
        let r: f64 = s.parse().unwrap_or(v);
        trim(&format!("{r:.*}", (9 - e).max(0) as usize))
    } else {
        format!("{}\\times 10^{{{e}}}", trim(m))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Mat {
    pub r: usize,
    pub c: usize,
    pub d: Vec<Num>,
}

impl Mat {
    pub fn new(r: usize, c: usize, f: impl Fn(usize, usize) -> Num) -> Mat {
        Mat { r, c, d: (0..r * c).map(|k| f(k / c, k % c)).collect() }
    }
    pub fn at(&self, i: usize, j: usize) -> &Num {
        &self.d[i * self.c + j]
    }
    pub fn add(&self, o: &Mat) -> Res<Mat> {
        if (self.r, self.c) != (o.r, o.c) {
            return err("These are different sizes, so they can't be added");
        }
        Ok(Mat::new(self.r, self.c, |i, j| self.at(i, j).add(o.at(i, j))))
    }
    pub fn scale(&self, k: &Num) -> Mat {
        Mat::new(self.r, self.c, |i, j| self.at(i, j).mul(k))
    }
    pub fn mul(&self, o: &Mat) -> Res<Mat> {
        if self.c != o.r {
            return err("The first matrix needs as many columns as the second has rows");
        }
        Ok(Mat::new(self.r, o.c, |i, j| (0..self.c).fold(Num::int(0), |s, k| s.add(&self.at(i, k).mul(o.at(k, j))))))
    }
    pub fn transpose(&self) -> Mat {
        Mat::new(self.c, self.r, |i, j| self.at(j, i).clone())
    }
    /// Reduces [self | o] and gives the determinant, and self⁻¹o unless it is 0.
    pub fn solve(&self, o: &Mat) -> Res<(Num, Option<Mat>)> {
        if self.r != self.c {
            return err("Only square matrices have a determinant or inverse");
        }
        let (n, mut a, mut b, mut det) = (self.r, self.clone(), o.clone(), Num::int(1));
        let size = self.d.iter().map(Num::abs).fold(0.0, f64::max);
        for k in 0..n {
            let best = (k..n).max_by(|x, y| a.at(*x, k).abs().total_cmp(&a.at(*y, k).abs())).unwrap_or(k);
            let p = a.at(best, k).clone();
            if p.is_zero() || p.ex.is_none() && p.abs() < 1e-12 * size {
                return Ok((Num::int(0), None));
            }
            if best != k {
                for m in [&mut a, &mut b] {
                    for j in 0..m.c {
                        m.d.swap(k * m.c + j, best * m.c + j);
                    }
                }
                det = det.neg();
            }
            det = det.mul(&p);
            for m in [&mut a, &mut b] {
                for j in 0..m.c {
                    let v = m.at(k, j).div(&p)?;
                    m.d[k * m.c + j] = v;
                }
            }
            for i in (0..n).filter(|i| *i != k) {
                let f = a.at(i, k).clone();
                for m in [&mut a, &mut b] {
                    for j in 0..m.c {
                        let v = m.at(i, j).sub(&f.mul(m.at(k, j)));
                        m.d[i * m.c + j] = v;
                    }
                }
            }
        }
        Ok((det, Some(b)))
    }
    pub fn det(&self) -> Res<Num> {
        Ok(self.solve(&Mat::new(self.r, 0, |_, _| Num::int(0)))?.0)
    }
    pub fn inverse(&self) -> Res<Mat> {
        let n = self.r;
        self.solve(&Mat::new(n, n, |i, j| Num::int((i == j) as i128)))?.1.ok_or_else(|| "This matrix is singular, so it has no inverse".into())
    }
    pub fn dot(&self, o: &Mat) -> Res<Num> {
        if self.d.len() != o.d.len() || self.c != 1 || o.c != 1 {
            return err("This needs two vectors of the same size");
        }
        Ok(self.d.iter().zip(&o.d).fold(Num::int(0), |s, (a, b)| s.add(&a.mul(b))))
    }
    pub fn cross(&self, o: &Mat) -> Res<Mat> {
        if self.d.len() != 3 || o.d.len() != 3 {
            return err("The vector product needs two vectors with 3 parts");
        }
        let (a, b) = (&self.d, &o.d);
        Ok(Mat::new(3, 1, |i, _| {
            let (j, k) = ((i + 1) % 3, (i + 2) % 3);
            a[j].mul(&b[k]).sub(&a[k].mul(&b[j]))
        }))
    }
    pub fn size(&self) -> Res<Num> {
        Ok(self.dot(self)?.sqrt())
    }
    pub fn latex(&self, exact: bool) -> String {
        let rows: Vec<String> = (0..self.r).map(|i| (0..self.c).map(|j| self.at(i, j).latex(exact)).collect::<Vec<_>>().join(" & ")).collect();
        format!("\\begin{{pmatrix}}{}\\end{{pmatrix}}", rows.join(" \\\\ "))
    }
}
