//! Questions, answers and marking.

use crate::expr;

#[derive(Clone, Copy, Debug)]
pub enum Tol {
    /// Whole numbers and exact values.
    Exact,
    /// Correct to about this many significant figures, with a little slack.
    Sf(i32),
    /// Within this distance.
    Abs(f64),
}

#[derive(Clone, Debug)]
pub enum Answer {
    Num { v: f64, tol: Tol },
    /// Several numbers in any order, separated by commas.
    List { v: Vec<f64>, tol: Tol },
    Expr { src: String, vars: &'static str, lo: f64, hi: f64, plus_c: bool },
    Text { accept: Vec<String> },
    Choice { options: Vec<String>, correct: usize },
}

#[derive(Clone, Debug)]
pub struct Field {
    pub label: String,
    pub unit: String,
    pub answer: Answer,
    /// How the answer is written in the worked solution.
    pub shown: String,
}

#[derive(Clone, Debug)]
pub enum Figure {
    Table { rows: Vec<Vec<String>>, header: bool },
    /// Nodes have positions from 0 to 1. Edges carry a label.
    Network { nodes: Vec<(String, f32, f32)>, edges: Vec<(usize, usize, String)>, directed: bool },
}

#[derive(Clone, Debug, Default)]
pub struct Question {
    pub text: String,
    pub figures: Vec<Figure>,
    pub fields: Vec<Field>,
    pub marks: u32,
    pub steps: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Verdict {
    Right,
    Wrong(String),
    Unread(String),
}

/// Last polish for generated text: "1\sin x" becomes "\sin x", and "a iron
/// nucleus" becomes "an iron nucleus".
fn neat(s: String) -> String {
    let mut s = s;
    for f in ["sin", "cos", "ln"] {
        let pat = format!("1\\{f}");
        let mut from = 0;
        while let Some(i) = s[from..].find(&pat).map(|i| i + from) {
            if s[..i].ends_with(|c: char| c.is_ascii_digit() || c == '.') {
                from = i + 1;
            } else {
                s.remove(i);
                from = i;
            }
        }
    }
    for w in ["aluminium", "iron", "oxygen"] {
        s = s.replace(&format!(" a {w}"), &format!(" an {w}"));
        if s.starts_with(&format!("A {w}")) {
            s.insert(1, 'n');
        }
    }
    s
}

pub fn q(marks: u32, text: impl Into<String>) -> Question {
    Question { text: neat(text.into()), marks, ..Default::default() }
}

impl Question {
    fn push(mut self, label: &str, unit: &str, answer: Answer, shown: String) -> Self {
        self.fields.push(Field { label: label.into(), unit: unit.into(), answer, shown });
        self
    }
    pub fn int(self, label: &str, v: i64) -> Self {
        self.push(label, "", Answer::Num { v: v as f64, tol: Tol::Exact }, format!("${v}$"))
    }
    /// Exact fraction; a decimal is accepted if it is accurate to 3 s.f.
    pub fn frac(self, label: &str, n: i64, d: i64) -> Self {
        self.push(label, "", Answer::Num { v: n as f64 / d as f64, tol: Tol::Sf(3) }, format!("${}$", crate::fmt::frac(n, d)))
    }
    /// Exact value given as text the parser can read, with its typeset form.
    pub fn exact(self, label: &str, v: f64, shown: &str) -> Self {
        self.push(label, "", Answer::Num { v, tol: Tol::Sf(4) }, format!("${shown}$"))
    }
    /// A measured or rounded value, shown to 3 s.f.
    pub fn num(self, label: &str, unit: &str, v: f64) -> Self {
        self.push(label, unit, Answer::Num { v, tol: Tol::Sf(3) }, format!("${}$", crate::fmt::s3(v)))
    }
    pub fn num_tol(self, label: &str, unit: &str, v: f64, tol: Tol, shown: String) -> Self {
        self.push(label, unit, Answer::Num { v, tol }, shown)
    }
    /// A probability, to 4 decimal places as in statistics mark schemes.
    pub fn prob(self, label: &str, v: f64) -> Self {
        self.push(label, "", Answer::Num { v, tol: Tol::Abs(0.000_61f64.max(v * 0.005)) }, format!("${v:.4}$"))
    }
    pub fn list(self, label: &str, v: Vec<f64>, tol: Tol, shown: String) -> Self {
        self.push(label, "", Answer::List { v, tol }, shown)
    }
    pub fn expr(self, label: &str, src: &str, vars: &'static str, lo: f64, hi: f64) -> Self {
        let shown = expr::parse(src).map(|e| e.tidy().latex()).unwrap_or_default();
        self.push(label, "", Answer::Expr { src: src.into(), vars, lo, hi, plus_c: false }, format!("${shown}$"))
    }
    pub fn integral(self, src: &str, lo: f64, hi: f64) -> Self {
        let shown = expr::parse(src).map(|e| e.tidy().latex()).unwrap_or_default();
        self.push("Integral", "", Answer::Expr { src: src.into(), vars: "x", lo, hi, plus_c: true }, format!("${shown} + c$"))
    }
    /// Replaces the automatic typesetting of the last answer.
    pub fn shown(mut self, s: impl Into<String>) -> Self {
        if let Some(f) = self.fields.last_mut() {
            f.shown = s.into();
        }
        self
    }
    pub fn text(self, label: &str, accept: &[&str]) -> Self {
        let shown = accept[0].to_string();
        self.push(label, "", Answer::Text { accept: accept.iter().map(|s| s.to_string()).collect() }, shown)
    }
    pub fn choice(self, label: &str, options: &[&str], correct: usize) -> Self {
        let shown = options[correct].to_string();
        self.push(label, "", Answer::Choice { options: options.iter().map(|s| s.to_string()).collect(), correct }, shown)
    }
    pub fn fig(mut self, f: Figure) -> Self {
        self.figures.push(f);
        self
    }
    pub fn step(mut self, s: impl Into<String>) -> Self {
        self.steps.push(neat(s.into()));
        self
    }
}

fn close(x: f64, v: f64, tol: Tol) -> bool {
    match tol {
        Tol::Exact => (x - v).abs() <= 1e-6 * (1.0 + v.abs()),
        Tol::Abs(d) => (x - v).abs() <= d + 1e-12,
        Tol::Sf(n) => {
            if v == 0.0 {
                return x.abs() < 1e-6;
            }
            // Half a unit in the last figure, plus the same again for rounding on the way.
            let unit = 10f64.powi(v.abs().log10().floor() as i32 - (n - 1));
            (x - v).abs() <= unit * 1.01
        }
    }
}

fn read_number(s: &str) -> Result<f64, String> {
    let s = s.trim().trim_end_matches(['%', '°']).trim();
    let s = s.split_once('=').map_or(s, |(_, r)| r);
    // 12,345 is a thousands separator only in this exact pattern
    let e = expr::parse(&s.replace(',', ""))?;
    let v = e.eval(&[]);
    if v.is_finite() { Ok(v) } else { Err("that needs to be a number".into()) }
}

/// Spots the usual slips, so the feedback says more than "wrong".
fn diagnose(x: f64, v: f64) -> String {
    let r = x / v;
    let near = |t: f64| (r - t).abs() < 0.012 * t.abs();
    if v == 0.0 || x == 0.0 {
        return String::new();
    }
    if near(-1.0) {
        return "The size is right but the sign is wrong.".into();
    }
    if r > 0.0 {
        let p = r.log10();
        if p.round() != 0.0 && (p - p.round()).abs() < 0.004 {
            return format!("The digits are right but you are out by a factor of $10^{{{}}}$. Check units and prefixes.", p.round());
        }
    }
    if near(1.0) {
        return "Very close. You may have rounded too early: keep full calculator accuracy until the end.".into();
    }
    for (t, m) in [(2.0, "Yours is twice the answer."), (0.5, "Yours is half the answer.")] {
        if near(t) {
            return m.into();
        }
    }
    if near(1.0 / v / v) {
        return "Yours is the reciprocal of the answer.".into();
    }
    if near(180.0 / std::f64::consts::PI) || near(std::f64::consts::PI / 180.0) {
        return "Check whether you need degrees or radians.".into();
    }
    if v > 0.0 && v < 1.0 && (x - (1.0 - v)).abs() < 0.002 {
        return "You found the probability of the opposite event.".into();
    }
    String::new()
}

fn norm(s: &str) -> String {
    s.chars()
        .filter(|c| !c.is_whitespace() && !",;-–—→>".contains(*c))
        .collect::<String>()
        .to_uppercase()
}

impl Field {
    pub fn check(&self, typed: &str) -> Verdict {
        use Verdict::*;
        if typed.trim().is_empty() {
            return Unread("Type an answer first.".into());
        }
        match &self.answer {
            Answer::Num { v, tol } => match read_number(typed) {
                Err(e) => Unread(format!("Couldn’t read that: {e}.")),
                Ok(x) if close(x, *v, *tol) => Right,
                Ok(x) => Wrong(diagnose(x, *v)),
            },
            Answer::List { v, tol } => {
                let mut xs = Vec::new();
                for part in typed.replace(" and ", ",").replace(" or ", ",").split([',', ';']) {
                    if part.trim().is_empty() {
                        continue;
                    }
                    match read_number(part) {
                        Ok(x) => xs.push(x),
                        Err(e) => return Unread(format!("Couldn’t read that: {e}.")),
                    }
                }
                let mut left = xs.clone();
                let mut hit = 0;
                for want in v {
                    if let Some(i) = left.iter().position(|x| close(*x, *want, *tol)) {
                        left.remove(i);
                        hit += 1;
                    }
                }
                if hit == v.len() && left.is_empty() {
                    Right
                } else if hit == v.len() {
                    Wrong("All the correct values are there, but so are some that should be rejected.".into())
                } else if hit > 0 {
                    Wrong(format!("{hit} of the {} values are right.", v.len()))
                } else {
                    Wrong(String::new())
                }
            }
            Answer::Expr { src, vars, lo, hi, plus_c } => {
                let t = typed.split_once('=').map_or(typed, |(_, r)| r);
                match (expr::parse(t), expr::parse(src)) {
                    (Err(e), _) | (_, Err(e)) => Unread(format!("Couldn’t read that: {e}.")),
                    (Ok(a), Ok(b)) => {
                        if expr::equivalent(&a, &b, vars, *lo, *hi, *plus_c) {
                            Right
                        } else {
                            let neg = expr::Expr::Neg(a.clone().into());
                            let twice = expr::Expr::Mul(expr::Expr::Num(2.0).into(), a.clone().into());
                            let half = expr::Expr::Div(a.into(), expr::Expr::Num(2.0).into());
                            let is = |e: &expr::Expr| expr::equivalent(e, &b, vars, *lo, *hi, *plus_c);
                            Wrong(if is(&neg) {
                                "Right form, wrong sign.".into()
                            } else if is(&twice) || is(&half) {
                                "Right form, but out by a factor of 2.".into()
                            } else {
                                String::new()
                            })
                        }
                    }
                }
            }
            Answer::Text { accept } => {
                let t = norm(typed);
                if accept.iter().any(|a| norm(a) == t) { Right } else { Wrong(String::new()) }
            }
            Answer::Choice { correct, .. } => {
                if typed.parse() == Ok(*correct) { Right } else { Wrong(String::new()) }
            }
        }
    }

    /// Something the student could type that should be marked right. Used by tests.
    #[cfg(test)]
    pub fn model_answer(&self) -> String {
        match &self.answer {
            Answer::Num { v, .. } => format!("{v}"),
            Answer::List { v, .. } => v.iter().rev().map(|x| x.to_string()).collect::<Vec<_>>().join(", "),
            Answer::Expr { src, .. } => src.clone(),
            Answer::Text { accept } => accept[0].to_lowercase(),
            Answer::Choice { correct, .. } => correct.to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn marking_is_fair() {
        let q = q(1, "").num("v", "", 23.456).int("n", 7).frac("p", 2, 3).list("r", vec![1.0, -2.0], Tol::Exact, String::new());
        let c = |i: usize, s: &str| q.fields[i].check(s);
        assert_eq!(c(0, "23.5"), Verdict::Right);
        assert_eq!(c(0, "23.456"), Verdict::Right);
        assert_eq!(c(0, "23.4"), Verdict::Right);
        assert!(matches!(c(0, "23.8"), Verdict::Wrong(_)));
        assert!(matches!(c(0, "2.35"), Verdict::Wrong(m) if m.contains("factor of")));
        assert!(matches!(c(0, "-23.5"), Verdict::Wrong(m) if m.contains("sign")));
        assert_eq!(c(1, "n = 7"), Verdict::Right);
        assert!(matches!(c(1, "7.01"), Verdict::Wrong(_)));
        assert_eq!(c(2, "2/3"), Verdict::Right);
        assert_eq!(c(2, "0.667"), Verdict::Right);
        assert!(matches!(c(2, "0.6"), Verdict::Wrong(_)));
        assert_eq!(c(3, "-2, 1"), Verdict::Right);
        assert!(matches!(c(3, "1"), Verdict::Wrong(m) if m.contains("1 of the 2")));
        assert!(matches!(c(3, "1,-2,5"), Verdict::Wrong(m) if m.contains("rejected")));
        assert!(matches!(c(1, "seven"), Verdict::Unread(_)));
        assert!(matches!(c(1, " "), Verdict::Unread(_)));
    }
}
