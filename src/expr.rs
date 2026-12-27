//! Reads algebra typed by the student ("3x^2 e^(2x)", "sin^2 x / 2", "5√3"),
//! evaluates it, and prints it back as typeset maths so they can see how it
//! was understood.

#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    Num(f64),
    Var(char),
    Const(&'static str),
    Neg(Box<Expr>),
    Add(Box<Expr>, Box<Expr>),
    Sub(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Div(Box<Expr>, Box<Expr>),
    Pow(Box<Expr>, Box<Expr>),
    Fun(&'static str, Box<Expr>),
}
use Expr::*;

/// Longest names first, so that "sinh" is not read as "sin" times "h".
const FUNS: &[(&str, &str)] = &[
    ("arcosech", "arcosech"), ("arsinh", "arsinh"), ("arcosh", "arcosh"), ("artanh", "artanh"),
    ("arcsin", "arcsin"), ("arccos", "arccos"), ("arctan", "arctan"), ("asinh", "arsinh"),
    ("acosh", "arcosh"), ("atanh", "artanh"), ("cosec", "cosec"), ("sinh", "sinh"),
    ("cosh", "cosh"), ("tanh", "tanh"), ("asin", "arcsin"), ("acos", "arccos"),
    ("atan", "arctan"), ("sqrt", "sqrt"), ("sin", "sin"), ("cos", "cos"), ("tan", "tan"),
    ("sec", "sec"), ("csc", "cosec"), ("cot", "cot"), ("exp", "exp"), ("log", "log"),
    ("abs", "abs"), ("ln", "ln"),
];

#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Num(f64),
    Var(char),
    Const(&'static str),
    Fun(&'static str),
    Op(char),
}

fn superscript(c: char) -> Option<char> {
    let i = "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().position(|s| s == c)?;
    char::from_digit(i as u32, 10)
}

fn lex(src: &str) -> Result<Vec<Tok>, String> {
    let s: Vec<char> = src.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < s.len() {
        let c = s[i];
        if c.is_whitespace() || c == '\u{200b}' {
            i += 1;
        } else if c.is_ascii_digit() || (c == '.' && s.get(i + 1).is_some_and(|d| d.is_ascii_digit())) {
            let st = i;
            while i < s.len() && (s[i].is_ascii_digit() || s[i] == '.') {
                i += 1;
            }
            // 2.5e6 and 2.5E-6, but not "2e" or "2e^x"
            if i < s.len() && (s[i] == 'e' || s[i] == 'E') {
                let mut j = i + 1;
                if j < s.len() && (s[j] == '-' || s[j] == '+' || s[j] == '−') {
                    j += 1;
                }
                let digits = j;
                while j < s.len() && s[j].is_ascii_digit() {
                    j += 1;
                }
                let signed = digits > i + 1;
                // "2e3" is standard form; "2e-x" is not
                if j > digits && (signed || s[i] == 'E' || s[i] == 'e') {
                    i = j;
                }
            }
            let t: String = s[st..i].iter().collect::<String>().replace('−', "-");
            out.push(Tok::Num(t.parse().map_err(|_| format!("“{t}” is not a number"))?));
        } else if c.is_alphabetic() && c != 'π' && c != 'θ' && c != 'λ' && c != 'µ' {
            let rest: String = s[i..].iter().take(8).collect::<String>().to_lowercase();
            if let Some((n, f)) = FUNS.iter().find(|(n, _)| rest.starts_with(n)) {
                out.push(Tok::Fun(f));
                i += n.chars().count();
            } else if rest.starts_with("theta") {
                out.push(Tok::Var('θ'));
                i += 5;
            } else if rest.starts_with("pi") {
                out.push(Tok::Const("pi"));
                i += 2;
            } else if c == 'e' {
                out.push(Tok::Const("e"));
                i += 1;
            } else {
                out.push(Tok::Var(c));
                i += 1;
            }
        } else if let Some(d) = superscript(c) {
            let mut t = String::from(d);
            i += 1;
            while let Some(d) = s.get(i).and_then(|c| superscript(*c)) {
                t.push(d);
                i += 1;
            }
            out.push(Tok::Op('^'));
            out.push(Tok::Num(t.parse().unwrap()));
        } else {
            i += 1;
            match c {
                'π' => out.push(Tok::Const("pi")),
                'θ' | 'λ' | 'µ' => out.push(Tok::Var(c)),
                '√' => out.push(Tok::Fun("sqrt")),
                '×' | '·' | '⋅' => out.push(Tok::Op('*')),
                '÷' => out.push(Tok::Op('/')),
                '−' | '–' => out.push(Tok::Op('-')),
                '[' | '{' => out.push(Tok::Op('(')),
                ']' | '}' => out.push(Tok::Op(')')),
                '*' if s.get(i) == Some(&'*') => {
                    i += 1;
                    out.push(Tok::Op('^'));
                }
                '+' | '-' | '*' | '/' | '^' | '(' | ')' | '|' => out.push(Tok::Op(c)),
                _ => return Err(format!("I can’t read “{c}”")),
            }
        }
    }
    Ok(out)
}

struct P {
    t: Vec<Tok>,
    i: usize,
    in_abs: usize,
}

impl P {
    fn peek(&self) -> Option<&Tok> {
        self.t.get(self.i)
    }
    fn eat(&mut self, c: char) -> bool {
        if self.peek() == Some(&Tok::Op(c)) {
            self.i += 1;
            true
        } else {
            false
        }
    }
    fn sum(&mut self) -> Result<Expr, String> {
        let mut a = self.product()?;
        loop {
            if self.eat('+') {
                a = Add(a.into(), self.product()?.into());
            } else if self.eat('-') {
                a = Sub(a.into(), self.product()?.into());
            } else {
                return Ok(a);
            }
        }
    }
    fn product(&mut self) -> Result<Expr, String> {
        let mut a = self.unary()?;
        loop {
            if self.eat('*') {
                a = Mul(a.into(), self.unary()?.into());
            } else if self.eat('/') {
                a = Div(a.into(), self.unary()?.into());
            } else if self.starts_atom() {
                a = Mul(a.into(), self.power()?.into());
            } else {
                return Ok(a);
            }
        }
    }
    fn starts_atom(&self) -> bool {
        match self.peek() {
            Some(Tok::Op('(')) => true,
            Some(Tok::Op('|')) => self.in_abs == 0,
            Some(Tok::Op(_)) | None => false,
            _ => true,
        }
    }
    fn unary(&mut self) -> Result<Expr, String> {
        if self.eat('-') {
            return Ok(Neg(self.unary()?.into()));
        }
        if self.eat('+') {
            return self.unary();
        }
        self.power()
    }
    fn power(&mut self) -> Result<Expr, String> {
        let base = self.atom()?;
        if self.eat('^') {
            let e = self.exponent()?;
            return Ok(Pow(base.into(), e.into()));
        }
        Ok(base)
    }
    fn exponent(&mut self) -> Result<Expr, String> {
        if self.eat('-') {
            return Ok(Neg(self.exponent()?.into()));
        }
        // e^2x is meant as e^(2x) by nearly everyone who types it
        let first = self.power()?;
        if let (Num(_), Some(Tok::Var(_))) = (&first, self.peek()) {
            let v = self.power()?;
            return Ok(Mul(first.into(), v.into()));
        }
        Ok(first)
    }
    fn atom(&mut self) -> Result<Expr, String> {
        let t = self.peek().cloned().ok_or("the expression is unfinished")?;
        self.i += 1;
        match t {
            Tok::Num(n) => Ok(Num(n)),
            Tok::Var(v) => Ok(Var(v)),
            Tok::Const(c) => Ok(Const(c)),
            Tok::Op('(') => {
                let abs = std::mem::take(&mut self.in_abs);
                let e = self.sum()?;
                self.in_abs = abs;
                // a missing final bracket is forgiven
                if !self.eat(')') && self.peek().is_some() {
                    return Err("a bracket is not closed".into());
                }
                Ok(e)
            }
            Tok::Op('|') => {
                self.in_abs += 1;
                let e = self.sum()?;
                self.in_abs -= 1;
                if !self.eat('|') {
                    return Err("a | is not closed".into());
                }
                Ok(Fun("abs", e.into()))
            }
            Tok::Fun(f) => self.function(f),
            Tok::Op(c) => Err(format!("something is missing before “{c}”")),
        }
    }
    fn function(&mut self, f: &'static str) -> Result<Expr, String> {
        let mut power = None;
        if f != "sqrt" && self.eat('^') {
            power = Some(if self.eat('-') {
                Neg(self.atom()?.into())
            } else {
                self.atom()?
            });
        }
        let arg = if self.peek() == Some(&Tok::Op('(')) || f == "sqrt" {
            self.atom()?
        } else {
            // sin 2x cos 3x: the argument runs until the next function or operator
            if self.eat('-') {
                Neg(self.power()?.into())
            } else {
                let mut a = self.power()?;
                while self.starts_atom() && !matches!(self.peek(), Some(Tok::Fun(_) | Tok::Op('('))) {
                    a = Mul(a.into(), self.power()?.into());
                }
                a
            }
        };
        Ok(match power {
            None => Fun(f, arg.into()),
            Some(Neg(p)) if *p == Num(1.0) && inverse(f).is_some() => Fun(inverse(f).unwrap(), arg.into()),
            Some(p) => Pow(Fun(f, arg.into()).into(), p.into()),
        })
    }
}

fn inverse(f: &str) -> Option<&'static str> {
    Some(match f {
        "sin" => "arcsin",
        "cos" => "arccos",
        "tan" => "arctan",
        "sinh" => "arsinh",
        "cosh" => "arcosh",
        "tanh" => "artanh",
        _ => return None,
    })
}

pub fn parse(src: &str) -> Result<Expr, String> {
    let t = lex(src)?;
    if t.is_empty() {
        return Err("nothing typed yet".into());
    }
    let mut p = P { t, i: 0, in_abs: 0 };
    let e = p.sum()?;
    match p.peek() {
        None => Ok(e),
        Some(Tok::Op(')')) => Err("there is an extra closing bracket".into()),
        _ => Err("I can’t read the end of that".into()),
    }
}

impl Expr {
    pub fn eval(&self, vars: &[(char, f64)]) -> f64 {
        match self {
            Num(n) => *n,
            Var(v) => vars.iter().find(|(c, _)| c == v).map_or(f64::NAN, |(_, x)| *x),
            Const("pi") => std::f64::consts::PI,
            Const(_) => std::f64::consts::E,
            Neg(a) => -a.eval(vars),
            Add(a, b) => a.eval(vars) + b.eval(vars),
            Sub(a, b) => a.eval(vars) - b.eval(vars),
            Mul(a, b) => a.eval(vars) * b.eval(vars),
            Div(a, b) => a.eval(vars) / b.eval(vars),
            Pow(a, b) => {
                let (x, y) = (a.eval(vars), b.eval(vars));
                // odd roots of negative numbers, e.g. (-8)^(1/3)
                if x < 0.0 && y.fract() != 0.0 {
                    let inv = 1.0 / y;
                    if (inv - inv.round()).abs() < 1e-9 && inv.round() as i64 % 2 != 0 {
                        return -(-x).powf(y);
                    }
                }
                x.powf(y)
            }
            Fun(f, a) => {
                let x = a.eval(vars);
                match *f {
                    "sin" => x.sin(),
                    "cos" => x.cos(),
                    "tan" => x.tan(),
                    "sec" => 1.0 / x.cos(),
                    "cosec" => 1.0 / x.sin(),
                    "cot" => 1.0 / x.tan(),
                    "sinh" => x.sinh(),
                    "cosh" => x.cosh(),
                    "tanh" => x.tanh(),
                    "arcsin" => x.asin(),
                    "arccos" => x.acos(),
                    "arctan" => x.atan(),
                    "arsinh" => x.asinh(),
                    "arcosh" => x.acosh(),
                    "artanh" => x.atanh(),
                    "arcosech" => (1.0 / x).asinh(),
                    "exp" => x.exp(),
                    "ln" => x.ln(),
                    "log" => x.log10(),
                    "sqrt" => x.sqrt(),
                    _ => x.abs(),
                }
            }
        }
    }

    pub fn vars(&self, out: &mut Vec<char>) {
        match self {
            Var(v) if !out.contains(v) => out.push(*v),
            Neg(a) | Fun(_, a) => a.vars(out),
            Add(a, b) | Sub(a, b) | Mul(a, b) | Div(a, b) | Pow(a, b) => {
                a.vars(out);
                b.vars(out);
            }
            _ => {}
        }
    }

    fn level(&self) -> u8 {
        match self {
            Add(..) | Sub(..) => 1,
            Neg(..) => 2,
            Mul(..) => 3,
            Pow(..) => 5,
            _ => 6,
        }
    }

    fn wrap(&self, min: u8) -> String {
        if self.level() < min {
            format!(r"\left({}\right)", self.latex())
        } else {
            self.latex()
        }
    }

    /// Collects constants and drops 1s and 0s, for printing model answers.
    /// What a student types is never tidied: they must see what they wrote.
    pub fn tidy(&self) -> Expr {
        match self {
            Num(_) | Var(_) | Const(_) => self.clone(),
            Fun(f, a) => Fun(f, Box::new(a.tidy())),
            Pow(a, b) => match (a.tidy(), b.tidy()) {
                (a, Num(1.0)) => a,
                (_, Num(0.0)) => Num(1.0),
                (a, b) => Pow(Box::new(a), Box::new(b)),
            },
            Add(a, b) | Sub(a, b) => {
                let (a, b) = (a.tidy(), b.tidy());
                let b = if matches!(self, Sub(..)) { Neg(Box::new(b)).tidy() } else { b };
                match (a, b) {
                    (Num(x), Num(y)) => Num(x + y),
                    (Num(0.0), b) => b,
                    (a, Num(0.0)) => a,
                    (a, b) => {
                        let (n, d, f) = b.split();
                        if n < 0.0 {
                            Sub(Box::new(a), Box::new(build(-n, d, f)))
                        } else {
                            Add(Box::new(a), Box::new(b))
                        }
                    }
                }
            }
            Neg(_) | Mul(..) | Div(..) => {
                let (n, d, f) = self.split();
                build(n, d, f)
            }
        }
    }

    /// Writes a product as (n / d) × factors.
    fn split(&self) -> (f64, f64, Vec<Expr>) {
        match self {
            Num(n) => (*n, 1.0, vec![]),
            Neg(a) => {
                let (n, d, f) = a.split();
                (-n, d, f)
            }
            Mul(a, b) => {
                let ((n, d, mut f), (m, e, g)) = (a.split(), b.split());
                f.extend(g);
                (n * m, d * e, f)
            }
            Div(a, b) => {
                let ((n, d, f), (m, e, g)) = (a.split(), b.split());
                if g.is_empty() {
                    (n * e, d * m, f)
                } else {
                    (n * e, d * m, vec![Div(Box::new(build(1.0, 1.0, f)), Box::new(build(1.0, 1.0, g)))])
                }
            }
            _ => match self.tidy() {
                e @ (Neg(_) | Mul(..) | Div(..) | Num(_)) => e.split(),
                e => (1.0, 1.0, vec![e]),
            },
        }
    }

    pub fn latex(&self) -> String {
        match self {
            Num(n) => crate::fmt::plain(*n),
            Var('θ') => r"\theta".into(),
            Var('λ') => r"\lambda".into(),
            Var('µ') => r"\mu".into(),
            Var(v) => v.to_string(),
            Const("pi") => r"\pi".into(),
            Const(_) => "e".into(),
            Neg(a) => format!("-{}", a.wrap(3)),
            Add(a, b) => format!("{}+{}", a.latex(), b.wrap(2)),
            Sub(a, b) => format!("{}-{}", a.latex(), b.wrap(3)),
            Mul(a, b) => {
                let r = b.wrap(3);
                let dot = r.starts_with(|c: char| c.is_ascii_digit() || c == '-') || (r.starts_with(r"\frac") && matches!(**a, Num(_)));
                format!("{}{}{}", a.wrap(3), if dot { r"\times " } else if matches!(**a, Num(_)) { "" } else { r"\," }, r)
            }
            Div(a, b) => format!(r"\frac{{{}}}{{{}}}", a.latex(), b.latex()),
            Pow(a, b) => match &**a {
                Fun(f, x) if *f != "sqrt" && *f != "abs" => {
                    format!(r"\{f}^{{{}}}\left({}\right)", b.latex(), x.latex())
                }
                _ => format!("{}^{{{}}}", a.wrap(6), b.latex()),
            },
            Fun("sqrt", a) => format!(r"\sqrt{{{}}}", a.latex()),
            Fun("abs", a) => format!(r"\left|{}\right|", a.latex()),
            Fun("exp", a) => format!("e^{{{}}}", a.latex()),
            Fun(f, a) => format!(r"\{f}\left({}\right)", a.latex()),
        }
    }
}

/// Puts (n / d) × factors back together: number first, then powers of the
/// variables, then functions.
fn build(mut n: f64, mut d: f64, mut f: Vec<Expr>) -> Expr {
    if n == 0.0 {
        return Num(0.0);
    }
    if d < 0.0 {
        (n, d) = (-n, -d);
    }
    if n.fract() == 0.0 && d.fract() == 0.0 {
        let (mut a, mut b) = (n.abs(), d);
        while b != 0.0 {
            (a, b) = (b, a % b);
        }
        (n, d) = (n / a, d / a);
    }
    f.sort_by_key(|e| match e {
        Var(_) => 0,
        Const(_) => 0,
        Pow(b, _) if matches!(**b, Var(_)) => 0,
        Pow(b, _) if matches!(**b, Const(_)) => 1,
        Fun(..) => 2,
        Pow(b, _) if matches!(**b, Fun(..)) => 2,
        _ => 1,
    });
    // a lone fraction takes the numbers inside it
    if let [Div(p, q)] = &f[..] {
        let one = |c: f64, e: &Expr| if *e == Num(1.0) { Num(c) } else { build(c, 1.0, vec![e.clone()]) };
        let whole = Div(Box::new(one(n.abs(), p)), Box::new(one(d, q)));
        return if n < 0.0 { Neg(Box::new(whole)) } else { whole };
    }
    let mut it = f.into_iter();
    let body = it.next().map(|first| it.fold(first, |a, b| Mul(Box::new(a), Box::new(b))));
    let top = match body {
        None => Num(n.abs()),
        Some(b) if n.abs() == 1.0 => b,
        Some(b) => Mul(Box::new(Num(n.abs())), Box::new(b)),
    };
    let whole = if d == 1.0 { top } else { Div(Box::new(top), Box::new(Num(d))) };
    match (n < 0.0, whole) {
        (true, Num(x)) => Num(-x),
        (true, e) => Neg(Box::new(e)),
        (false, e) => e,
    }
}

/// Compares two expressions by value at many points. `plus_c` allows them to
/// differ by a constant, for indefinite integrals.
pub fn equivalent(a: &Expr, b: &Expr, vars: &str, lo: f64, hi: f64, plus_c: bool) -> bool {
    let names: Vec<char> = vars.chars().collect();
    let mut used = Vec::new();
    a.vars(&mut used);
    if used.iter().any(|v| !names.contains(v) && !(plus_c && (*v == 'c' || *v == 'C'))) {
        return false;
    }
    let (mut good, mut offset) = (0, None);
    for k in 0..24 {
        let mut at: Vec<(char, f64)> = names
            .iter()
            .enumerate()
            .map(|(j, n)| {
                let u = ((k as f64 + 1.0) * (0.618_034 + 0.137_1 * j as f64) + 0.21 * j as f64).fract();
                (*n, lo + (hi - lo) * u)
            })
            .collect();
        if plus_c {
            at.push(('c', 0.0));
            at.push(('C', 0.0));
        }
        let (x, y) = (a.eval(&at), b.eval(&at));
        if !y.is_finite() {
            continue;
        }
        if !x.is_finite() {
            return false;
        }
        let shift = if plus_c { *offset.get_or_insert(x - y) } else { 0.0 };
        if (x - y - shift).abs() > 1e-6 * (1.0 + y.abs() + shift.abs()) {
            return false;
        }
        good += 1;
    }
    good >= 6
}

#[cfg(test)]
mod tests {
    use super::*;
    fn at(s: &str, x: f64) -> f64 {
        parse(s).unwrap().eval(&[('x', x)])
    }
    fn same(a: &str, b: f64) {
        let v = at(a, 0.7);
        assert!((v - b).abs() < 1e-9, "{a} gave {v}, expected {b}");
    }
    #[test]
    fn tidies_model_answers() {
        for (s, want) in [("2*x^1*cos(2x)", r"2x\,\cos\left(2x\right)"), ("x^2*(-2)*sin(x)", r"-2x^{2}\,\sin\left(x\right)"), ("2(4x^2+2)^7/56", r"\frac{\left(4x^{2}+2\right)^{7}}{28}"), ("(1+1*x)*e^((-1)*x)", r"\left(1+x\right)\,e^{-x}"), ("6*x^4+3/x^4", r"6x^{4}+\frac{3}{x^{4}}"), ("x+(-3)*x^2", "x-3x^{2}")] {
            assert_eq!(parse(s).unwrap().tidy().latex(), want, "{s}");
        }
    }
    #[test]
    fn reads_what_students_type() {
        let x: f64 = 0.7;
        same("3x^2 e^(2x)", 3.0 * x * x * (2.0 * x).exp());
        same("e^2x", (2.0 * x).exp());
        same("sin2xcos3x", (2.0 * x).sin() * (3.0 * x).cos());
        same("sin^2 x", x.sin().powi(2));
        same("sin(x)^2", x.sin().powi(2));
        same("tan^-1(x)", x.atan());
        same("-x^2", -x * x);
        same("2^-1", 0.5);
        same("xsinx", x * x.sin());
        same("ln|x|", x.ln());
        same("|x-1|/2", (x - 1.0).abs() / 2.0);
        same("1/2x", x / 2.0);
        same("5√3", 5.0 * 3f64.sqrt());
        same("√(x+1)", (x + 1.0).sqrt());
        same("2x³", 2.0 * x.powi(3));
        same("3.2e-4", 3.2e-4);
        same("3.2×10^-4", 3.2e-4);
        same("2pi/3", 2.0 * std::f64::consts::PI / 3.0);
        same("(x+1)(x-2)", (x + 1.0) * (x - 2.0));
        same("2(x+1)^3", 2.0 * (x + 1.0).powi(3));
        same("sinh^-1 x", x.asinh());
        same("x(1-x", x * (1.0 - x));
        assert!(parse("2+").is_err());
        assert!(parse("").is_err());
        assert!(parse("2)").is_err());
        assert!(parse("|x").is_err());
    }
    #[test]
    fn equivalence() {
        let e = |a: &str, b: &str, c| equivalent(&parse(a).unwrap(), &parse(b).unwrap(), "x", 0.3, 2.0, c);
        assert!(e("2sinxcosx", "sin 2x", false));
        assert!(!e("2sinx", "sin 2x", false));
        assert!(e("sin^2 x + c", "-cos(2x)/2", true));
        assert!(e("ln(3x)", "ln x", true));
        assert!(!e("x^2", "x^3", true));
        assert!(!e("x+k", "x", true));
    }
    #[test]
    fn latex_round_trip_is_readable() {
        assert_eq!(parse("(x+1)/(2x)").unwrap().latex(), r"\frac{x+1}{2x}");
        assert_eq!(parse("-(x+1)").unwrap().latex(), r"-\left(x+1\right)");
    }
}
