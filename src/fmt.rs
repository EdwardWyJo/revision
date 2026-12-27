//! Number and algebra formatting, and the `f!` template macro.

/// Fills `@name` or `@{name}` in a template. Used instead of `format!` because
/// typeset maths is full of braces. Also tidies "+ -3" into "- 3".
pub fn fill(t: &str, args: &[(&str, String)]) -> String {
    let mut out = String::with_capacity(t.len() + 32);
    let mut rest = t;
    while let Some(i) = rest.find('@') {
        out.push_str(&rest[..i]);
        rest = &rest[i + 1..];
        let braced = rest.starts_with('{');
        let body = if braced { &rest[1..] } else { rest };
        let n = body.find(|c: char| !c.is_ascii_alphanumeric() && c != '_').unwrap_or(body.len());
        let v = args.iter().find(|(k, _)| *k == &body[..n]);
        debug_assert!(v.is_some(), "no value for @{} in {t}", &body[..n]);
        if let Some((_, v)) = v {
            out.push_str(v);
        }
        rest = &body[n + braced as usize..];
    }
    out.push_str(rest);
    tidy(&out)
}

pub fn tidy(s: &str) -> String {
    s.replace("+ -", "- ").replace("- -", "+ ").replace("+-", "-").replace("--", "+")
}

#[macro_export]
macro_rules! kv {
    ($k:ident) => { (stringify!($k), $k.to_string()) };
    ($k:ident = $v:expr) => { (stringify!($k), ($v).to_string()) };
}

#[macro_export]
macro_rules! f {
    ($s:expr $(, $k:ident $(= $v:expr)?)* $(,)?) => {
        $crate::fmt::fill($s, &[$($crate::kv!($k $(= $v)?)),*])
    };
}

/// A plain decimal without trailing zeros.
pub fn plain(v: f64) -> String {
    if v == v.round() && v.abs() < 1e15 {
        return format!("{}", v as i64);
    }
    let a = v.abs();
    if !(1e-4..1e7).contains(&a) {
        return sci(v, 4);
    }
    let s = format!("{v:.8}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

pub fn round_sf(v: f64, n: i32) -> f64 {
    if v == 0.0 || !v.is_finite() {
        return v;
    }
    let p = 10f64.powi(n - 1 - v.abs().log10().floor() as i32);
    (v * p).round() / p
}

/// Standard form as typeset maths. Whole trailing zeros are dropped.
pub fn sci(v: f64, n: usize) -> String {
    let s = format!("{:.*e}", n - 1, v);
    let (m, e) = s.split_once('e').unwrap();
    let m = if m.contains('.') { m.trim_end_matches('0').trim_end_matches('.') } else { m };
    if e == "0" { m.to_string() } else { format!(r"{m}\times 10^{{{e}}}") }
}

/// `n` significant figures, switching to standard form when that is clearer.
pub fn sf(v: f64, n: i32) -> String {
    let r = round_sf(v, n);
    let a = r.abs();
    if a != 0.0 && !(1e-3..1e5).contains(&a) {
        let s = format!("{:.*e}", n as usize - 1, v);
        let (m, e) = s.split_once('e').unwrap();
        return format!(r"{m}\times 10^{{{e}}}");
    }
    let digits = if a == 0.0 { 0 } else { (n - 1 - a.log10().floor() as i32).max(0) };
    format!("{r:.*}", digits as usize)
}

pub fn s3(v: f64) -> String {
    sf(v, 3)
}

pub fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 { a.abs().max(1) } else { gcd(b, a % b) }
}

pub fn reduce(n: i64, d: i64) -> (i64, i64) {
    let g = gcd(n, d) * if d < 0 { -1 } else { 1 };
    (n / g, d / g)
}

/// A fraction in lowest terms, typeset.
pub fn frac(n: i64, d: i64) -> String {
    let (n, d) = reduce(n, d);
    if d == 1 {
        n.to_string()
    } else if n < 0 {
        format!(r"-\frac{{{}}}{{{d}}}", -n)
    } else {
        format!(r"\frac{{{n}}}{{{d}}}")
    }
}

/// A coefficient in front of a letter: 1 is dropped and -1 becomes "-".
pub fn co(n: i64) -> String {
    match n {
        1 => String::new(),
        -1 => "-".into(),
        _ => n.to_string(),
    }
}

pub fn cofrac(n: i64, d: i64) -> String {
    let (n, d) = reduce(n, d);
    if d == 1 { co(n) } else { frac(n, d) }
}

/// Joins terms such as `(-3, "x^2")` into "-3x^2 + ...", skipping zeros.
pub fn terms(ts: &[(i64, &str)]) -> String {
    let mut out = String::new();
    for &(c, v) in ts {
        if c == 0 {
            continue;
        }
        if out.is_empty() {
            if c < 0 {
                out.push('-');
            }
        } else {
            out.push_str(if c < 0 { " - " } else { " + " });
        }
        let a = c.abs();
        if a != 1 || v.is_empty() {
            out.push_str(&a.to_string());
        }
        out.push_str(v);
    }
    if out.is_empty() { "0".into() } else { out }
}

/// Polynomial in `v`, highest power first.
pub fn poly_in(c: &[i64], v: &str) -> String {
    let n = c.len();
    let names: Vec<String> = (0..n)
        .map(|i| match n - 1 - i {
            0 => String::new(),
            1 => v.to_string(),
            p => format!("{v}^{{{p}}}"),
        })
        .collect();
    let ts: Vec<(i64, &str)> = c.iter().zip(&names).map(|(c, n)| (*c, n.as_str())).collect();
    terms(&ts)
}

pub fn poly(c: &[i64]) -> String {
    poly_in(c, "x")
}

pub fn eval_poly(c: &[i64], x: f64) -> f64 {
    c.iter().fold(0.0, |a, c| a * x + *c as f64)
}

/// `n√r` with square factors taken out, typeset.
pub fn surd(n: i64) -> String {
    let (o, i) = split_surd(n);
    match (o, i) {
        (o, 1) => o.to_string(),
        (1, i) => format!(r"\sqrt{{{i}}}"),
        (o, i) => format!(r"{o}\sqrt{{{i}}}"),
    }
}

pub fn split_surd(n: i64) -> (i64, i64) {
    let (mut o, mut i) = (1, n);
    let mut k = 2;
    while k * k <= i {
        while i % (k * k) == 0 {
            i /= k * k;
            o *= k;
        }
        k += 1;
    }
    (o, i)
}

pub fn col(v: &[i64]) -> String {
    let b: Vec<String> = v.iter().map(|x| x.to_string()).collect();
    format!(r"\begin{{pmatrix}}{}\end{{pmatrix}}", b.join(r"\\"))
}

pub fn mat(rows: &[&[i64]]) -> String {
    let b: Vec<String> = rows
        .iter()
        .map(|r| r.iter().map(|x| x.to_string()).collect::<Vec<_>>().join("&"))
        .collect();
    format!(r"\begin{{pmatrix}}{}\end{{pmatrix}}", b.join(r"\\"))
}

pub fn choose(n: u64, r: u64) -> f64 {
    if r > n { 0.0 } else { (0..r).fold(1.0, |a, i| a * (n - i) as f64 / (i + 1) as f64).round() }
}

pub fn binom_pmf(n: u64, p: f64, k: u64) -> f64 {
    choose(n, k) * p.powi(k as i32) * (1.0 - p).powi((n - k) as i32)
}
pub fn binom_cdf(n: u64, p: f64, k: i64) -> f64 {
    (0..=k).map(|i| binom_pmf(n, p, i as u64)).sum()
}
pub fn pois_pmf(l: f64, k: u64) -> f64 {
    (1..=k).fold((-l).exp(), |a, i| a * l / i as f64)
}
pub fn pois_cdf(l: f64, k: i64) -> f64 {
    (0..=k).map(|i| pois_pmf(l, i as u64)).sum()
}

/// Simpson's rule, for the normal distribution and for checking answers.
pub fn integrate(g: impl Fn(f64) -> f64, a: f64, b: f64) -> f64 {
    let n = 2000;
    let h = (b - a) / n as f64;
    let mut s = g(a) + g(b);
    for i in 1..n {
        s += g(a + i as f64 * h) * if i % 2 == 1 { 4.0 } else { 2.0 };
    }
    s * h / 3.0
}

pub fn phi(z: f64) -> f64 {
    let c = 1.0 / (2.0 * std::f64::consts::PI).sqrt();
    if z.abs() > 9.0 {
        return if z > 0.0 { 1.0 } else { 0.0 };
    }
    0.5 + integrate(|t| c * (-t * t / 2.0).exp(), 0.0, z)
}

pub fn inv_phi(p: f64) -> f64 {
    let (mut a, mut b) = (-9.0, 9.0);
    for _ in 0..45 {
        let m = (a + b) / 2.0;
        if phi(m) < p { a = m } else { b = m }
    }
    (a + b) / 2.0
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn formatting() {
        assert_eq!(sf(0.045_67, 3), "0.0457");
        assert_eq!(sf(1234.5, 3), "1230");
        assert_eq!(sf(9.999, 3), "10.0");
        assert_eq!(sf(6.0e24, 3), r"6.00\times 10^{24}");
        assert_eq!(poly(&[1, -3, 0, 2]), "x^{3} - 3x^{2} + 2");
        assert_eq!(terms(&[(-1, "x"), (1, "")]), "-x + 1");
        assert_eq!(frac(6, -4), r"-\frac{3}{2}");
        assert_eq!(surd(72), r"6\sqrt{2}");
        let (a, bb) = (3, -4);
        assert_eq!(f!("@{a}x + @bb = @c", a, bb, c = 1 + 1), "3x - 4 = 2");
    }
    #[test]
    fn distributions() {
        assert!((phi(1.96) - 0.975_002).abs() < 1e-5);
        assert!((inv_phi(0.95) - 1.644_854).abs() < 1e-5);
        assert!((binom_cdf(20, 0.3, 4) - 0.2375).abs() < 1e-4);
        assert!((pois_cdf(3.0, 2) - 0.4232).abs() < 1e-4);
    }
}
