//! Parser for the subset of LaTeX used by the question bank.

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Class {
    Ord,
    Bin,
    Rel,
    Punct,
    Op,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Face {
    Roman,
    Italic,
    Bold,
}

#[derive(Clone, Debug)]
pub enum Node {
    Sym(String, Face, Class),
    /// Ordinary words inside maths.
    Text(String),
    Row(Vec<Node>),
    Frac(Box<Node>, Box<Node>),
    /// Like a fraction but with no line, for binomial coefficients.
    Stack(Box<Node>, Box<Node>),
    Sqrt(Option<Box<Node>>, Box<Node>),
    Script { base: Box<Node>, sub: Option<Box<Node>>, sup: Option<Box<Node>> },
    Big(char),
    Delim(char, char, Box<Node>),
    Matrix(Vec<Vec<Node>>, bool),
    Over(Accent, Box<Node>),
    Space(f32),
    /// The typing cursor.
    Caret,
    /// Highlighted to be copied.
    Picked(Box<Node>),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Accent {
    Bar,
    Hat,
    Vec,
    Dot,
    Ddot,
}

const ORD: &[(&str, &str)] = &[
    ("alpha", "α"), ("beta", "β"), ("gamma", "γ"), ("delta", "δ"), ("epsilon", "ε"), ("varepsilon", "ε"), ("theta", "θ"),
    ("lambda", "λ"), ("mu", "μ"), ("nu", "ν"), ("pi", "π"), ("rho", "ρ"), ("sigma", "σ"), ("tau", "τ"),
    ("phi", "φ"), ("chi", "χ"), ("psi", "ψ"), ("omega", "ω"), ("eta", "η"),
    ("Delta", "Δ"), ("Omega", "Ω"), ("Sigma", "Σ"), ("Phi", "Φ"), ("Lambda", "Λ"), ("Pi", "Π"), ("Gamma", "Γ"),
    ("infty", "∞"), ("circ", "°"), ("degree", "°"), ("prime", "′"), ("partial", "∂"), ("ldots", "…"),
    ("cdots", "⋯"), ("dots", "…"), ("vdots", "⋮"), ("emptyset", "∅"), ("angle", "∠"), ("therefore", "∴"),
    ("forall", "∀"), ("exists", "∃"), ("neg", "¬"), ("hbar", "ħ"), ("ell", "ℓ"), ("%", "%"), ("&", "&"), ("#", "#"),
    ("$", "$"), ("_", "_"),
];
const BIN: &[(&str, &str)] = &[
    ("times", "×"), ("div", "÷"), ("cdot", "·"), ("pm", "±"), ("mp", "∓"), ("cup", "∪"), ("cap", "∩"),
    ("land", "∧"), ("lor", "∨"), ("oplus", "⊕"),
];
const REL: &[(&str, &str)] = &[
    ("le", "≤"), ("leq", "≤"), ("ge", "≥"), ("geq", "≥"), ("ne", "≠"), ("neq", "≠"), ("approx", "≈"),
    ("equiv", "≡"), ("to", "→"), ("rightleftharpoons", "⇌"), ("rightarrow", "→"), ("Rightarrow", "⇒"), ("Leftrightarrow", "⇔"),
    ("in", "∈"), ("propto", "∝"), ("sim", "~"), ("ll", "≪"), ("gg", "≫"), ("mid", "|"), ("mapsto", "↦"),
    ("iff", "⇔"), ("subset", "⊂"), ("notin", "∉"),
];
const NAMES: &[&str] = &[
    "sin", "cos", "tan", "sec", "cosec", "cot", "arcsin", "arccos", "arctan", "sinh", "cosh", "tanh", "arsinh",
    "arcosh", "artanh", "arcosech", "ln", "log", "exp", "lim", "max", "min", "det", "arg", "Re", "Im", "Var", "Po", "Geo", "NB",
];

struct P<'a> {
    s: Vec<char>,
    i: usize,
    errors: &'a mut Vec<String>,
}

pub fn parse(src: &str, errors: &mut Vec<String>) -> Node {
    let mut p = P { s: src.chars().collect(), i: 0, errors };
    let r = p.row(&[]);
    if p.i < p.s.len() {
        p.errors.push(format!("unexpected “{}” in {src}", p.s[p.i]));
    }
    r
}

impl P<'_> {
    fn peek(&self) -> Option<char> {
        self.s.get(self.i).copied()
    }
    fn command_ahead(&self) -> Option<String> {
        if self.peek() != Some('\\') {
            return None;
        }
        let w: String = self.s[self.i + 1..].iter().take_while(|c| c.is_ascii_alphabetic()).collect();
        Some(if w.is_empty() { self.s.get(self.i + 1).map(|c| c.to_string()).unwrap_or_default() } else { w })
    }
    fn skip_ws(&mut self) {
        while self.peek() == Some(' ') {
            self.i += 1;
        }
    }

    fn row(&mut self, stop: &[&str]) -> Node {
        let mut v: Vec<Node> = Vec::new();
        while let Some(c) = self.peek() {
            if c == '}' || c == '&' && stop.contains(&"&") {
                break;
            }
            if let Some(cmd) = self.command_ahead() {
                if stop.contains(&cmd.as_str()) {
                    break;
                }
            }
            if c == '^' || c == '_' {
                self.i += 1;
                let arg = self.arg();
                let prev = v.pop().unwrap_or(Node::Row(vec![]));
                v.push(match prev {
                    Node::Script { base, sub: None, sup } if c == '_' => Node::Script { base, sub: Some(arg.into()), sup },
                    Node::Script { base, sub, sup: None } if c == '^' => Node::Script { base, sub, sup: Some(arg.into()) },
                    b if c == '^' => Node::Script { base: b.into(), sub: None, sup: Some(arg.into()) },
                    b => Node::Script { base: b.into(), sub: Some(arg.into()), sup: None },
                });
                continue;
            }
            if let Some(n) = self.atom() {
                v.push(n);
            }
        }
        if v.len() == 1 { v.pop().unwrap() } else { Node::Row(v) }
    }

    fn arg(&mut self) -> Node {
        self.skip_ws();
        if self.peek() == Some('{') {
            self.i += 1;
            let r = self.row(&[]);
            if self.peek() == Some('}') {
                self.i += 1;
            } else {
                self.errors.push("missing }".into());
            }
            r
        } else {
            self.atom().unwrap_or(Node::Row(vec![]))
        }
    }

    fn raw_arg(&mut self) -> String {
        self.skip_ws();
        let mut out = String::new();
        if self.peek() == Some('{') {
            self.i += 1;
            while let Some(c) = self.peek() {
                self.i += 1;
                if c == '}' {
                    return out;
                }
                out.push(c);
            }
        }
        self.errors.push("missing { }".into());
        out
    }

    fn delim_char(&mut self) -> char {
        self.skip_ws();
        let c = self.peek().unwrap_or('.');
        self.i += 1;
        if c == '\\' {
            let d = self.peek().unwrap_or('.');
            self.i += 1;
            return d;
        }
        c
    }

    fn atom(&mut self) -> Option<Node> {
        use Class::*;
        let c = self.peek()?;
        if c == '{' {
            return Some(self.arg());
        }
        if c == '\\' {
            return self.command();
        }
        self.i += 1;
        let sym = |s: String, f, k| Some(Node::Sym(s, f, k));
        match c {
            ' ' => None,
            '\'' => sym("′".into(), Face::Roman, Ord),
            '-' => sym("−".into(), Face::Roman, Bin),
            '+' | '*' | '±' | '×' => sym(c.to_string(), Face::Roman, Bin),
            '=' | '<' | '>' | '≤' | '≥' | '≈' | '→' | '⇒' => sym(c.to_string(), Face::Roman, Rel),
            ',' | ';' => sym(c.to_string(), Face::Roman, Punct),
            _ if c.is_ascii_digit() || c == '.' => {
                let mut t = c.to_string();
                while let Some(d) = self.peek().filter(|d| d.is_ascii_digit() || *d == '.') {
                    t.push(d);
                    self.i += 1;
                }
                sym(t, Face::Roman, Ord)
            }
            _ if c.is_alphabetic() => sym(c.to_string(), Face::Italic, Ord),
            _ => sym(c.to_string(), Face::Roman, Ord),
        }
    }

    fn command(&mut self) -> Option<Node> {
        let name = self.command_ahead()?;
        self.i += 1 + name.chars().count();
        let find = |t: &[(&str, &str)]| t.iter().find(|(n, _)| *n == name).map(|(_, s)| s.to_string());
        if let Some(s) = find(ORD) {
            let face = if s.chars().all(|c| ('α'..='ω').contains(&c)) { Face::Italic } else { Face::Roman };
            return Some(Node::Sym(s, face, Class::Ord));
        }
        if let Some(s) = find(BIN) {
            return Some(Node::Sym(s, Face::Roman, Class::Bin));
        }
        if let Some(s) = find(REL) {
            return Some(Node::Sym(s, Face::Roman, Class::Rel));
        }
        if NAMES.contains(&name.as_str()) {
            return Some(Node::Sym(name, Face::Roman, Class::Op));
        }
        Some(match name.as_str() {
            "frac" => {
                let a = self.arg();
                Node::Frac(a.into(), self.arg().into())
            }
            "binom" => {
                let a = self.arg();
                Node::Delim('(', ')', Node::Stack(a.into(), self.arg().into()).into())
            }
            "sqrt" => {
                self.skip_ws();
                let mut idx = None;
                if self.peek() == Some('[') {
                    let end = self.s[self.i..].iter().position(|c| *c == ']').map_or(self.s.len(), |e| e + self.i);
                    let t: String = self.s[self.i + 1..end].iter().collect();
                    self.i = (end + 1).min(self.s.len());
                    idx = Some(Box::new(parse(&t, self.errors)));
                }
                Node::Sqrt(idx, self.arg().into())
            }
            "int" => Node::Big('∫'),
            "sum" => Node::Big('∑'),
            "prod" => Node::Big('∏'),
            "text" => Node::Text(self.raw_arg()),
            "mathbf" | "vb" => Node::Sym(self.raw_arg(), Face::Bold, Class::Ord),
            "mathrm" | "operatorname" => Node::Sym(self.raw_arg(), Face::Roman, Class::Ord),
            "bar" | "overline" => Node::Over(Accent::Bar, self.arg().into()),
            "picked" => Node::Picked(self.arg().into()),
            "hat" => Node::Over(Accent::Hat, self.arg().into()),
            "vec" | "overrightarrow" => Node::Over(Accent::Vec, self.arg().into()),
            "dot" => Node::Over(Accent::Dot, self.arg().into()),
            "ddot" => Node::Over(Accent::Ddot, self.arg().into()),
            "left" => {
                let l = self.delim_char();
                let body = self.row(&["right"]);
                if self.command_ahead().as_deref() == Some("right") {
                    self.i += 6;
                } else {
                    self.errors.push("\\left without \\right".into());
                }
                Node::Delim(l, self.delim_char(), body.into())
            }
            "begin" => {
                let env = self.raw_arg();
                let mut rows = vec![vec![]];
                loop {
                    let cell = self.row(&["&", "\\", "end"]);
                    rows.last_mut().unwrap().push(cell);
                    match self.command_ahead().as_deref() {
                        Some("\\") => {
                            self.i += 2;
                            rows.push(vec![]);
                        }
                        Some("end") => {
                            self.i += 4;
                            self.raw_arg();
                            break;
                        }
                        _ if self.peek() == Some('&') => self.i += 1,
                        _ => {
                            self.errors.push(format!("{env} is not closed"));
                            break;
                        }
                    }
                }
                let left = env == "cases";
                let m = Node::Matrix(rows, left);
                match env.as_str() {
                    "pmatrix" => Node::Delim('(', ')', m.into()),
                    "vmatrix" => Node::Delim('|', '|', m.into()),
                    "cases" => Node::Delim('{', '.', m.into()),
                    _ => m,
                }
            }
            "," => Node::Space(0.17),
            ";" | ":" => Node::Space(0.28),
            " " => Node::Space(0.28),
            "!" => Node::Space(-0.1),
            "caret" => Node::Caret,
            "blank" => Node::Sym("□".into(), Face::Roman, Class::Ord),
            "quad" => Node::Space(1.0),
            "qquad" => Node::Space(2.0),
            "{" | "}" | "|" => Node::Sym(name, Face::Roman, Class::Ord),
            _ => {
                self.errors.push(format!("unknown command \\{name}"));
                Node::Text(name)
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_common_forms() {
        for s in [
            r"\frac{1}{2}mv^2", r"\int_0^{\pi} x\sin x\,dx", r"\begin{pmatrix}1&2\\3&4\end{pmatrix}^{-1}",
            r"\left(\frac{a}{b}\right)^2", r"\sum_{r=1}^{n} r^2", r"\sqrt[3]{x}", r"x_1^2 + \bar{x}", r"\text{if } x < 2",
        ] {
            let mut e = vec![];
            parse(s, &mut e);
            assert!(e.is_empty(), "{s}: {e:?}");
        }
        for s in [r"\nope", r"\frac{1}{2", r"\left(x", "a}b"] {
            let mut e = vec![];
            parse(s, &mut e);
            assert!(!e.is_empty(), "{s} should be reported");
        }
    }
}

/// Every maths error in a piece of rich text. Used to test the content.
#[cfg(test)]
pub fn problems(text: &str) -> Vec<String> {
    let mut errs = vec![];
    if text.matches("```").count() % 2 != 0 {
        errs.push(format!("unbalanced code fence in {text}"));
    }
    let mut in_code = false;
    for line in text.split('\n') {
        if line.trim() == "```" {
            in_code = !in_code;
            continue;
        }
        if in_code {
            continue;
        }
        let bare = line.replace("$$", "$");
        let parts: Vec<&str> = bare.split('$').collect();
        if parts.len() % 2 == 0 {
            errs.push(format!("unbalanced $ in: {line}"));
        }
        for (i, p) in parts.iter().enumerate() {
            if i % 2 == 1 {
                parse(p, &mut errs);
                if p.trim().is_empty() {
                    errs.push(format!("empty maths in: {line}"));
                }
            } else if p.contains('\\') || p.contains('@') {
                errs.push(format!("maths outside $ in: {line}"));
            }
        }
    }
    errs
}
