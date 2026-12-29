//! The calculator itself: keys go in, and what is on the screen comes out.
//! The keys, tabs and menus follow the fx-CG100, so that what is learnt on one
//! works on the other. The pages only draw what this returns.

use super::constants::CONSTANTS;
use super::dist;
use super::edit::{Editor, Item, Kind, Row as Line};
use super::eval::{Complex, Ctx, TO_POLAR, TO_RECT, Val};
use super::exact::Exact;
use super::num::{Mat, Num, Res, Saved, Show, decimal, decimal_as, err, show_as};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

mod chance;
mod graph;
use graph::{BETWEEN, SOLVES, TYPES};

pub struct App {
    pub name: &'static str,
    /// The key that opens it from HOME, as on the real one.
    pub key: &'static str,
}
pub const APPS: [App; 6] = [
    App { name: "Calculate", key: "1" },
    App { name: "Statistics", key: "2" },
    App { name: "Distribution", key: "3" },
    App { name: "Graph&Table", key: "5" },
    App { name: "Equation", key: "A" },
    App { name: "Database", key: "G" },
];
const CALC: usize = 0;
const STATS: usize = 1;
const DIST: usize = 2;
const GRAPH: usize = 3;
const EQUATION: usize = 4;
const HOME_COLUMNS: usize = 3;

/// What a key does: itself, with SHIFT, and the letter it gives with ALPHA.
pub struct Key {
    pub id: &'static str,
    pub label: &'static str,
    pub shift: &'static str,
    pub shift_label: &'static str,
    pub alpha: &'static str,
}
const fn k(id: &'static str, label: &'static str, shift: &'static str, shift_label: &'static str, alpha: &'static str) -> Key {
    Key { id, label, shift, shift_label, alpha }
}
const fn p(id: &'static str, label: &'static str) -> Key {
    k(id, label, "", "", "")
}
pub const KEYS: &[&[Key]] = &[
    &[p("on", "ON"), p("home", "Home"), p("tabl", "Previous tab"), p("up", "Up"), p("tabr", "Next tab"), p("pgup", "Page up")],
    &[p("settings", "Settings"), p("back", "Back"), p("left", "Left"), p("ok", "OK"), p("right", "Right"), p("pgdn", "Page down")],
    &[p("shift", "Shift"), k("alpha", "ALPHA", "lock", "A-LOCK", ""), p("vars", "Variables"), p("down", "Down"), p("catalog", "Catalog"), p("tools", "Tools")],
    &[k("x", "x", "→", "→", "A"), k("frac", "a/b", "mixed", "a b/c", "B"), k("sqrt", "√", "root", "ⁿ√", "C"), k("pow", "xⁿ", "logb", "logₐ", "D"), k("²", "x²", "log(", "log", "E"), k("exp", "eˣ", "ln(", "ln", "F")],
    &[k(",", ",", "", "", "G"), k("sin(", "sin", "asin(", "sin⁻¹", "H"), k("cos(", "cos", "acos(", "cos⁻¹", "I"), k("tan(", "tan", "atan(", "tan⁻¹", "J"), k("(", "(", "=", "=", "K"), k(")", ")", "", "", "L")],
    &[k("7", "7", "π", "π", "M"), k("8", "8", "∠", "∠", "N"), k("9", "9", "i", "i", "O"), k("del", "Delete", "ins", "INS", ""), k("clear", "AC", "off", "OFF", "")],
    &[k("4", "4", "", "", "P"), k("5", "5", "", "", "Q"), k("6", "6", "", "", "R"), k("×", "×", "", "", "S"), k("÷", "÷", "", "", "T")],
    &[k("1", "1", "", "", "U"), k("2", "2", "", "", "V"), k("3", "3", "", "", "W"), k("+", "+", "", "", "X"), k("−", "−", "neg", "(−)", "Y")],
    &[k("0", "0", "clip", "CLIP", "Z"), k(".", ".", "paste", "PASTE", ""), p("sci", "×10ˣ"), k("format", "FORMAT", "forms", "≡", "Ans"), k("exe", "EXE", "near", "≈", "")],
];

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Cell {
    /// Empty for a cell that can't be typed in.
    pub id: String,
    pub latex: String,
    pub focus: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Graph {
    pub x: (f64, f64),
    pub y: (f64, f64),
    /// Each curve in pieces, broken where it isn't defined.
    pub curves: Vec<Vec<Vec<(f64, f64)>>>,
    /// The line of the Function tab each curve is from, for its colour.
    pub lines: Vec<usize>,
    pub shade: Vec<(f64, f64)>,
    /// Where, how high, and whether it is counted.
    pub bars: Vec<(f64, f64, bool)>,
    /// Where the pointer is while tracing or solving.
    pub at: Option<(f64, f64)>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "row", rename_all = "lowercase")]
pub enum Row {
    /// A heading in blue, as at the top of a list to choose from.
    Title { text: String },
    Text { text: String },
    Error { text: String },
    /// `pick` is highlighted whole, so that typing replaces it. `off` is a graph switched off.
    Input { id: String, label: String, latex: String, focus: bool, pick: bool, off: bool },
    /// A line that is chosen, not typed in: `more` opens a menu.
    Item { id: String, key: String, label: String, value: String, latex: String, focus: bool, more: bool },
    Go { id: String, label: String, focus: bool },
    Grid { head: Vec<String>, cells: Vec<Vec<Cell>> },
    Out { label: String, latex: String },
    Past { id: usize, latex: String, result: String, line: bool, answer: bool, editing: bool },
    Graph(Graph),
}

/// One line of a pop-up menu, and what choosing it does.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Opt {
    pub key: String,
    pub label: String,
    pub latex: String,
    pub value: String,
    pub more: bool,
    act: String,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Menu {
    pub title: String,
    pub items: Vec<Opt>,
    pub at: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Past {
    typed: Editor,
    exact: String,
    decimal: String,
    val: Option<Saved>,
    /// The answer as it would be typed.
    line: Option<Line>,
    /// 0 standard, 1 decimal, 2 mixed fraction, 3 degrees, minutes and seconds, 4 engineering
    form: u8,
    /// How many times three places the point has been moved in engineering form.
    eng: i8,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Calc {
    app: usize,
    tab: BTreeMap<usize, usize>,
    fields: BTreeMap<String, Editor>,
    picks: BTreeMap<String, usize>,
    focus: BTreeMap<usize, String>,
    past: Vec<Past>,
    vars: BTreeMap<String, Saved>,
    deg: bool,
    /// The √π Result setting, turned off.
    decimal: bool,
    /// The latest things chosen from the catalogue.
    recent: Vec<String>,
    seed: u64,
    /// The line of history that is highlighted, and whether that is its answer.
    #[serde(skip)]
    sel: Option<(usize, bool)>,
    #[serde(skip)]
    editing: Option<usize>,
    #[serde(skip)]
    clip: Line,
    #[serde(skip)]
    shift: bool,
    /// SHIFT and AC were just pressed: the screen should close.
    #[serde(skip)]
    pub off: bool,
    #[serde(skip)]
    alpha: bool,
    #[serde(skip)]
    lock: bool,
    #[serde(skip)]
    home: Option<usize>,
    /// Menus open on top of each other, and the line highlighted in each.
    #[serde(skip)]
    menus: Vec<(String, usize)>,
    /// 1 for the view window, 2 for the table's range
    #[serde(skip)]
    dialog: usize,
    #[serde(skip)]
    error: String,
    /// Something to say that isn't a mistake.
    #[serde(skip)]
    note: String,
    /// INS was pressed: the next root, fraction or function goes around what follows.
    #[serde(skip)]
    ins: bool,
    #[serde(skip)]
    scroll: i32,
    /// The cursor is in the highlighted entry. Otherwise typing replaces it.
    #[serde(skip)]
    typing: bool,
    /// Where Trace is: x, θ or T.
    #[serde(skip)]
    spot: Option<f64>,
    /// The view window before zooming.
    #[serde(skip)]
    before: Option<[f64; 4]>,
}

fn typed(v: &Editor) -> bool {
    !v.is_empty()
}
fn is_entry(id: &str) -> bool {
    !id.is_empty() && !id.starts_with("go") && !id.starts_with("menu:") && !id.starts_with("pick:")
}
/// The number or letter beside a menu line: 1 to 9, then A to L.
fn option_key(i: usize) -> String {
    match i {
        0..=8 => (i + 1).to_string(),
        9..=20 => char::from(b'A' + i as u8 - 9).to_string(),
        _ => String::new(),
    }
}
/// The letter used inside the calculator. X on the keys is the same as x.
fn letter(t: &str) -> &str {
    if t == "X" { "x" } else { t }
}
/// The unknowns in an equation.
fn letters(r: &[Item], out: &mut Vec<String>) {
    for it in r {
        match it {
            Item::Tok(t) => {
                let t = letter(t);
                if t.chars().count() == 1 && t.chars().all(char::is_alphabetic) && !["e", "i", "π"].contains(&t) && !out.iter().any(|o| o == t) {
                    out.push(t.into());
                }
            }
            Item::Box(_, s) => s.iter().for_each(|r| letters(r, out)),
        }
    }
}
/// The same line with two letters exchanged.
fn swap(r: &[Item], a: &str, b: &str) -> Line {
    r.iter()
        .map(|it| match it {
            Item::Tok(t) if letter(t) == a => Item::Tok(b.into()),
            Item::Tok(t) if letter(t) == b => Item::Tok(a.into()),
            Item::Tok(t) => Item::Tok(t.clone()),
            Item::Box(k, s) => Item::Box(*k, s.iter().map(|r| swap(r, a, b)).collect()),
        })
        .collect()
}
fn toks(s: &str) -> Line {
    Editor::of(s).row
}

/// A number as it would be typed, so an answer can go into another line.
fn as_typed(n: &Num) -> Option<Line> {
    if !n.is_real() {
        let (re, im) = n.parts();
        let mut out = if re.is_zero() { vec![] } else { as_typed(&re)? };
        let minus = Item::Tok("−".into());
        let mut im = as_typed(&im)?;
        let sum = im.iter().skip(1).any(|i| *i == minus || *i == Item::Tok("+".into()));
        if sum {
            im.insert(0, Item::Tok("(".into()));
            im.push(Item::Tok(")".into()));
        }
        if !out.is_empty() && im[0] != minus {
            out.push(Item::Tok("+".into()));
        }
        // 1i is written as i
        if im.last() == Some(&Item::Tok("1".into())) && (im.len() == 1 || im.len() == 2 && im[0] == minus) {
            im.pop();
        }
        out.append(&mut im);
        out.push(Item::Tok("i".into()));
        return Some(out);
    }
    let Some(terms) = n.ex.as_ref().filter(|e| e.0.as_ratio().is_some_and(|r| r.1 == 1) || e.0.latex().is_some()).map(|e| e.0.terms()).filter(|t| t.iter().all(|t| t.3 >= 0)) else { return Some(toks(&crate::fmt::plain(n.re))) };
    if terms.is_empty() {
        return Some(toks("0"));
    }
    let mut out = vec![];
    for (i, (n, d, root, pi)) in terms.into_iter().enumerate() {
        if n < 0 {
            out.push(Item::Tok("−".into()));
        } else if i > 0 {
            out.push(Item::Tok("+".into()));
        }
        let mut top = if n.abs() == 1 && (root > 1 || pi > 0) { vec![] } else { toks(&n.abs().to_string()) };
        if root > 1 {
            top.push(Item::Box(Kind::Sqrt, vec![toks(&root.to_string())]));
        }
        if pi > 0 {
            top.push(Item::Tok("π".into()));
        }
        if pi > 1 {
            top.push(Item::Box(Kind::Pow, vec![toks(&pi.to_string())]));
        }
        if d == 1 { out.append(&mut top) } else { out.push(Item::Box(Kind::Frac, vec![top, toks(&d.to_string())])) }
    }
    Some(out)
}

/// The groups in the catalogue, in the order of the real one where it has them.
const CATALOG: &[(&str, &[(&str, &str)])] = &[
    ("Function Analysis", &[("First Derivative", "diff"), ("Second Derivative", "diff2"), ("Integration", "int"), ("Summation", "sum"), ("SolveN", "solven(")]),
    ("Probability", &[("Factorial", "!"), ("Permutation", "nPr"), ("Combination", "nCr"), ("Random Integer", "ran(")]),
    ("Numeric Calc", &[("GCD", "gcd("), ("LCM", "lcm("), ("Absolute Value", "abs"), ("Integer Part", "int("), ("Round Off", "rnd("), ("Percent", "%")]),
    ("Vector", &[("Vct A", "VctA"), ("Vct B", "VctB"), ("Dot Product", "dot("), ("Cross Product", "cross("), ("Vector Angle", "angle("), ("Unit Vector", "unit("), ("Magnitude", "abs")]),
    ("Matrix", &[("Mat A", "MatA"), ("Mat B", "MatB"), ("Mat C", "MatC"), ("Inverse", "⁻¹"), ("Determinant", "det("), ("Transpose", "trn(")]),
    ("Complex Number", &[("Imaginary Unit", "i"), ("Argument", "arg("), ("Modulus", "abs"), ("Conjugate", "conj("), ("Real Part", "re("), ("Imaginary Part", "im("), ("Polar Form", "∠"), ("Convert to Polar", TO_POLAR), ("Convert to Rectangular", TO_RECT)]),
    ("Angle", &[("Degrees", "°"), ("Theta", "θ")]),
    ("Hyperbolic Calc", &[("sinh", "sinh("), ("cosh", "cosh("), ("tanh", "tanh("), ("Inverse sinh", "asinh("), ("Inverse cosh", "acosh("), ("Inverse tanh", "atanh(")]),
    ("Reciprocal Trig", &[("sec", "sec("), ("cosec", "cosec("), ("cot", "cot(")]),
    ("Powers and Logs", &[("Cube", "³"), ("Reciprocal", "⁻¹"), ("Constant e", "e"), ("Log to a Base", "logb")]),
];
const COMPLEX: [&str; 3] = ["$a+bi$", r"$r\angle \theta$", "Real"];
const TAILS: [&str; 4] = [r"P(X\le x)", r"P(l\le X\le u)", r"P(X\ge x)", "P(X=x)"];
/// In the order they are listed, with the number each is stored as.
const DISTRIBUTIONS: [(&str, usize); 5] = [("Binomial", 0), ("Poisson", 2), ("Geometric", 3), ("Normal", 1), ("Chi-squared", 4)];
const STAT_KINDS: [&str; 4] = ["1-Variable", "2-Variable", "Linear Regression (ax+b)", "Linear Regression (a+bx)"];
/// Lists in the List Editor.
const LISTS: usize = 3;
const POLYNOMIALS: [&str; 3] = ["$ax^2+bx+c=0$", "$ax^3+bx^2+cx+d=0$", "$ax^4+bx^3+cx^2+dx+e=0$"];

fn saved(v: &Val) -> Option<Saved> {
    if let Val::N(n) = v { Some(n.save()) } else { None }
}
fn line_of(v: &Val) -> Option<Line> {
    if let Val::N(n) = v { as_typed(n) } else { None }
}
/// Gives a blank entry a message of its own.
fn or(blank: &str) -> impl Fn(String) -> String + '_ {
    move |m| if m.is_empty() { blank.into() } else { m }
}
/// What the catalogue calls something.
fn name_of(t: &str) -> String {
    CATALOG.iter().flat_map(|c| c.1).find(|x| x.1 == t).map_or(t.trim_end_matches('(').into(), |x| x.0.into())
}

/// How something from the catalogue will look once it is typed.
fn sample(t: &str) -> String {
    let mut e = Editor::default();
    put(&mut e, t);
    e.latex(false)
}
/// The box that something on the keys or in the catalogue types.
fn kind_of(t: &str) -> Option<Kind> {
    Some(match t {
        "frac" => Kind::Frac,
        "mixed" => Kind::Mixed,
        "sqrt" => Kind::Sqrt,
        "root" => Kind::Root,
        "pow" => Kind::Pow,
        "sci" => Kind::Sci,
        "abs" => Kind::Abs,
        "int" => Kind::Int,
        "diff" => Kind::Diff,
        "diff2" => Kind::Diff2,
        "sum" => Kind::Sum,
        "logb" => Kind::Log,
        t => {
            let size = t.strip_prefix("mat")?.as_bytes();
            let n = |i: usize| size.get(i).filter(|b| (b'1'..=b'6').contains(b)).map(|b| b - b'0');
            Kind::Mat(n(0)?, n(1)?)
        }
    })
}
fn put(e: &mut Editor, t: &str) {
    if let Some(k) = kind_of(t) {
        return e.open(k);
    }
    match t {
        "exp" => {
            e.token("e");
            e.open(Kind::Pow);
        }
        "neg" => e.token("−"),
        "close" => e.close(),
        "endroot" => e.close_root(),
        "|" => e.bar(),
        t => e.token(letter(t)),
    }
}

impl Past {
    fn result(&self, mix: bool) -> String {
        let n = self.val.map(Num::load);
        let special = match (self.form, &n) {
            // whichever of the two the Fraction Result setting doesn't give
            (0, Some(n)) if mix => mixed(n),
            (2, Some(n)) if !mix => mixed(n),
            (3, Some(n)) if n.is_real() => Some(sexagesimal(n.re)),
            (4, Some(n)) if n.is_real() => Some(engineering(n.re, self.eng)),
            _ => None,
        };
        special.unwrap_or_else(|| if self.form == 1 { self.decimal.clone() } else { self.exact.clone() })
    }
}
fn mixed(n: &Num) -> Option<String> {
    let (a, b) = n.ex.as_ref().filter(|_| n.is_real())?.0.as_ratio()?;
    let (whole, rest) = (a.abs() / b, a.abs() % b);
    (whole > 0 && rest > 0).then(|| format!("{}{whole}\\frac{{{rest}}}{{{b}}}", if a < 0 { "-" } else { "" }))
}
fn sexagesimal(v: f64) -> String {
    // in hundredths of a second, so that 60 seconds never appears
    let t = (v.abs() * 360_000.0).round();
    let (d, m, s) = ((t / 360_000.0).floor(), (t / 6000.0).floor() % 60.0, t % 6000.0 / 100.0);
    format!("{}\\text{{{d}°{m}′{s}″}}", if v < 0.0 { "-" } else { "" })
}
fn engineering(v: f64, moved: i8) -> String {
    if v == 0.0 {
        return "0".into();
    }
    let mut p = (v.abs().log10() / 3.0).floor() as i32 * 3;
    let mut m = v / 10f64.powi(p);
    if m.abs() >= 999.999_999_95 {
        (p, m) = (p + 3, m / 1000.0);
    }
    let by = moved as i32 * 3;
    format!("{}\\times 10^{{{}}}", decimal_as(m / 10f64.powi(by), Show::Norm2), p + by)
}

impl Calc {
    pub fn title(&self) -> &'static str {
        if self.home.is_some() { "HOME" } else { APPS[self.app()].name }
    }
    /// SHIFT on, ALPHA on, degrees, answers shown as decimals.
    pub fn lights(&self) -> (bool, bool, bool, bool) {
        (self.shift, self.alpha || self.lock, self.deg, self.decimal)
    }
    /// The app highlighted on the HOME screen, if that is showing.
    pub fn home(&self) -> Option<usize> {
        self.home
    }
    /// How far the last key asked the screen to scroll, in lines.
    pub fn scroll(&self) -> i32 {
        self.scroll
    }
    fn app(&self) -> usize {
        self.app.min(APPS.len() - 1)
    }
    fn tab(&self) -> usize {
        self.tab.get(&self.app()).copied().unwrap_or(0).min(self.names().len() - 1)
    }
    fn names(&self) -> &'static [&'static str] {
        match self.app() {
            CALC => &["Calculation", "Vector", "Matrix"],
            STATS => &["List Editor", "Setup", "Results"],
            DIST => &["Select", "Setup", "Results"],
            GRAPH => &["Function", "Graph", "Table"],
            EQUATION => match self.pick("type") {
                0 => &["Type", "Unknowns", "Editor", "Result"],
                1 => &["Type", "Degree", "Editor", "Result"],
                _ => &["Type", "Setup", "Result"],
            },
            _ => &["Physical Constants"],
        }
    }
    pub fn tabs(&self) -> (&'static [&'static str], usize) {
        (self.names(), self.tab())
    }
    /// Tabs that lead back round to the first, instead of stopping at the end.
    fn round(&self) -> bool {
        [CALC, GRAPH].contains(&self.app())
    }
    fn pick(&self, id: &str) -> usize {
        self.picks.get(id).copied().unwrap_or(0)
    }
    fn field(&self, id: &str) -> Editor {
        self.fields.get(id).cloned().unwrap_or_default()
    }
    /// Remembers a separate highlight for every tab and dialog.
    fn place(&self) -> usize {
        if self.dialog > 0 { 900 + self.dialog } else { self.app() * 10 + self.tab() }
    }

    /// What can be highlighted on this tab, as it is laid out.
    fn layout(&self) -> Vec<Vec<String>> {
        let list = |v: &[&str]| v.iter().map(|s| vec![s.to_string()]).collect::<Vec<_>>();
        let choices = |k: &str, n: usize| (0..n).map(|i| vec![format!("pick:{k}:{i}")]).collect::<Vec<_>>();
        match self.dialog {
            1 => return list(&[&["menu:presets"], &self.window_ids()[..], &["go"]].concat()),
            2 => return list(&["from", "to", "step", "go"]),
            3 => return list(&["tx", "go"]),
            4 => return list(&["ilo", "ihi", "go"]),
            5 => return list(&["ycal", "go"]),
            _ => {}
        }
        match (self.app(), self.tab()) {
            (CALC, 0) => list(&["c"]),
            (CALC, 1) => (0..3).map(|i| (0..2).map(|v| format!("v{v}.{i}")).collect()).collect(),
            (CALC, _) => {
                let (m, r, c) = self.mat_size(self.pick("mat"));
                let mut v = list(&["menu:mat", "menu:dim"]);
                v.extend((0..r).map(|i| (0..c).map(|j| format!("{m}.{i}.{j}")).collect::<Vec<_>>()));
                v
            }
            (STATS, 0) => (0..self.stat_rows()).map(|r| (0..LISTS).map(|c| format!("d{c}.{r}")).collect()).collect(),
            (STATS, 1) if self.pick("stat") == 0 => list(&["menu:stat", "menu:xlist", "menu:freq", "go"]),
            (STATS, 1) => list(&["menu:stat", "menu:xlist", "menu:ylist", "menu:freq", "go"]),
            (DIST, 0) => choices("dist", DISTRIBUTIONS.len()),
            (DIST, 1) => {
                let mut v = list(&["menu:tail"]);
                v.extend(self.dist_ids().iter().map(|s| vec![s.to_string()]));
                v.extend(list(&["go"]));
                v
            }
            (DIST, 2) => {
                let mut v = self.bounds().to_vec();
                if self.tail() != 3 {
                    v.push("area");
                }
                list(&v)
            }
            (GRAPH, 0) => {
                let mut v = list(&["menu:gsetup"]);
                v.extend(self.function_ids().into_iter().map(|i| vec![i]));
                v.extend(list(&["go", "go:table"]));
                v
            }
            (EQUATION, 0) => choices("type", 3),
            (EQUATION, 1) if self.pick("type") == 2 => {
                let mut v = list(&["sf"]);
                let unknowns = self.unknowns();
                if !unknowns.is_empty() {
                    v.extend(list(&["menu:for"]));
                    v.extend(unknowns.iter().map(|l| vec![format!("w.{l}")]));
                }
                v.extend(list(&["go"]));
                v
            }
            (EQUATION, 1) => choices(if self.pick("type") == 0 { "unknowns" } else { "degree" }, 3),
            (EQUATION, 2) if self.pick("type") == 1 => (0..=self.pick("degree") + 2).map(|i| vec![format!("p{i}")]).collect(),
            (EQUATION, 2) if self.pick("type") == 0 => {
                let n = self.pick("unknowns") + 2;
                (0..n).map(|i| (0..=n).map(|j| format!("s{i}.{j}")).collect()).collect()
            }
            _ => vec![],
        }
    }
    fn unknowns(&self) -> Vec<String> {
        let mut v = vec![];
        letters(&self.field("sf").row, &mut v);
        v
    }
    fn stat_rows(&self) -> usize {
        (0..400).rev().find(|r| (0..LISTS).any(|c| typed(&self.field(&format!("d{c}.{r}"))))).map_or(4, |r| (r + 2).max(4))
    }
    fn mat_size(&self, m: usize) -> (String, usize, usize) {
        (format!("m{m}"), 3 - self.pick(&format!("rows{m}")).min(2), 3 - self.pick(&format!("cols{m}")).min(2))
    }
    /// What is highlighted, or nothing on a tab that only shows results.
    fn now(&self) -> String {
        if self.editing.is_some() && self.app() == CALC && self.tab() == 0 {
            return "e".into();
        }
        let all = self.layout().concat();
        match self.focus.get(&self.place()) {
            Some(f) if all.contains(f) => f.clone(),
            // the view window opens with Draw highlighted
            _ if self.dialog == 1 => "go".into(),
            _ => all.into_iter().next().unwrap_or_default(),
        }
    }
    fn go_to(&mut self, id: String) {
        self.focus.insert(self.place(), id);
        self.typing = false;
    }
    /// Whether the cursor is in this entry. The line being calculated always has it.
    fn writing(&self, id: &str) -> bool {
        id == "c" || id == "e" || self.typing
    }

    /// The Display setting: Norm1, Norm2, Fix 0 to 9, then Sci 1 to 10.
    fn style(&self) -> Show {
        match self.pick("display") {
            0 => Show::Norm1,
            1 => Show::Norm2,
            n @ 2..=11 => Show::Fix(n - 2),
            n => Show::Sci((n - 11).min(10)),
        }
    }
    /// Everything worked out or shown from here on follows the settings.
    fn look(&self) {
        show_as(self.style(), true);
    }
    /// The Display setting as the status bar says it, and whether fractions are mixed.
    pub fn display(&self) -> (String, bool) {
        let s = match self.style() {
            Show::Norm1 => "Norm1".into(),
            Show::Norm2 => "Norm2".into(),
            Show::Fix(n) => format!("Fix{n}"),
            Show::Sci(n) => format!("Sci{n}"),
        };
        (s, self.pick("mixed") == 1)
    }
    /// INS or CLIP, while one is waiting for the next key.
    pub fn mode(&self) -> &'static str {
        if self.ins { "INS" } else if self.clipping() { "CLIP" } else { "" }
    }
    fn clipping(&self) -> bool {
        self.fields.get(&self.now()).is_some_and(Editor::marking)
    }

    /// The Complex Mode setting. It starts on a+bi, so that nothing has to be set first.
    pub fn complex(&self) -> Complex {
        [Complex::Rect, Complex::Polar, Complex::Real][self.pick("complex").min(2)]
    }

    fn ctx(&self) -> Ctx {
        let mut c = Ctx { deg: self.deg, complex: self.complex(), ..Default::default() };
        c.seed.set(self.seed);
        c.vars = self.vars.iter().map(|(k, v)| (k.clone(), Num::load(*v))).collect();
        c.functions = self.fields.iter().filter(|(k, e)| typed(e) && k.len() == 2 && k.starts_with('y') && k.as_bytes()[1].is_ascii_digit()).map(|(k, e)| (k.clone(), e.row.clone())).collect();
        for m in 0..3 {
            let (id, r, k) = self.mat_size(m);
            if let Ok(v) = self.cells(&c, r, k, |i, j| format!("{id}.{i}.{j}")) {
                c.mats.insert(format!("Mat{}", ["A", "B", "C"][m]), v);
            }
        }
        for v in 0..2 {
            if let Ok(x) = self.cells(&c, 3, 1, |i, _| format!("v{v}.{i}")) {
                c.mats.insert(format!("Vct{}", ["A", "B"][v]), x);
            }
        }
        c
    }
    /// A block of cells as numbers. Blanks count as 0 once something is typed.
    fn cells(&self, c: &Ctx, rows: usize, cols: usize, id: impl Fn(usize, usize) -> String) -> Res<Mat> {
        let mut d = vec![];
        let mut any = false;
        for i in 0..rows * cols {
            let e = self.field(&id(i / cols, i % cols));
            any |= typed(&e);
            d.push(if typed(&e) { c.num(&e.row)? } else { Num::int(0) });
        }
        if any { Ok(Mat { r: rows, c: cols, d }) } else { err("") }
    }

    // ---- menus

    fn open(&mut self, name: &str) {
        self.menus.push((name.into(), 0));
        let items = self.menu().map_or(vec![], |m| m.items);
        if items.is_empty() {
            self.menus.pop();
            self.error = "There are no options here".into();
        } else if let Some(i) = items.iter().position(|o| o.value == "✓") {
            // a list of settings opens at the one in use
            if let Some(m) = self.menus.last_mut() {
                m.1 = i;
            }
        }
    }

    pub fn menu(&self) -> Option<Menu> {
        self.look();
        let (name, at) = self.menus.last()?;
        let one = |label: &str, act: &str| Opt { label: label.into(), act: act.into(), ..Default::default() };
        let sub = |label: &str, name: &str, value: &str| Opt { label: label.into(), act: format!("open:{name}"), value: value.into(), more: true, ..Default::default() };
        let tick = |label: &str, k: &str, n: usize| Opt { value: if self.pick(k) == n { "✓" } else { "" }.into(), ..one(label, &format!("set:{k}:{n}")) };
        let typing = |label: &str, t: &str| Opt { latex: sample(t), ..one(label, &format!("put:{t}")) };
        let (title, mut items): (&str, Vec<Opt>) = match name.as_str() {
            "settings" => ("Settings", vec![
                sub("Angle", "angle", if self.deg { "Degree" } else { "Radian" }),
                sub("Complex Mode", "complex", COMPLEX[self.pick("complex").min(2)]),
                sub("Display", "display", &self.display().0),
                sub("Fraction Result", "mixed", ["Improper", "Mixed"][self.pick("mixed").min(1)]),
                Opt { value: if self.decimal { "Off" } else { "On" }.into(), ..one("√π Result", "exact") },
            ]),
            "angle" => ("Angle", [("Degree", true), ("Radian", false)].iter().map(|(l, d)| Opt { value: if self.deg == *d { "✓" } else { "" }.into(), ..one(l, if *d { "deg" } else { "rad" }) }).collect()),
            "display" => ("Display", vec![sub("Fix", "fix", ""), sub("Sci", "sci", ""), tick("Norm1", "display", 0), tick("Norm2", "display", 1)]),
            "fix" => ("Fix", (0..10).map(|n| Opt { latex: decimal_as(0.1234567891, Show::Fix(n)), ..tick(&format!("Fix{n}"), "display", n + 2) }).collect()),
            "sci" => ("Sci", (1..=10).map(|n| Opt { latex: decimal_as(0.1234567891, Show::Sci(n)), ..tick(&format!("Sci{n}"), "display", n + 11) }).collect()),
            "mixed" => ("Fraction Result", vec![Opt { latex: r"\frac{3}{2}".into(), ..tick("Improper", "mixed", 0) }, Opt { latex: r"1\frac{1}{2}".into(), ..tick("Mixed", "mixed", 1) }]),
            "clip" => ("Clip", vec![one("Copy", "clip:copy"), one("Cut", "clip:cut")]),
            "rows" => ("m×n: rows", (1..=6).map(|r| sub(&r.to_string(), &format!("cols{r}"), "")).collect()),
            c if c.starts_with("cols") => ("m×n: columns", (1..=6).map(|n| one(&format!("{} × {n}", &c[4..]), &format!("put:mat{}{n}", &c[4..]))).collect()),
            "complex" => ("Complex Mode", [2, 0, 1].iter().map(|i| tick(COMPLEX[*i], "complex", *i)).collect()),
            "vars" => ("Variable", vec![sub("Alpha", "alpha", ""), sub("Function", "function", ""), sub("Vector", "c.3", ""), sub("Matrix", "c.4", "")]),
            "alpha" => ("Alpha", std::iter::once("Ans".to_string()).chain(('A'..='Z').map(String::from)).chain(["θ".to_string()]).map(|l| {
                let n = self.vars.get(letter(&l)).map_or(Num::int(0), |s| Num::load(*s));
                Opt { latex: self.show(&n), ..one(&l, &format!("put:{l}")) }
            }).collect()),
            "function" => ("Function", (1..=graph::LINES).filter(|i| self.kind_of(*i) == 0).map(|i| format!("y{i}")).map(|y| Opt { latex: self.field(&y).latex(false).replace("\\blank ", ""), ..one(&format!("$y_{}$", &y[1..]), &format!("put:{y}")) }).collect()),
            "catalog" => {
                let mut v = vec![if self.recent.is_empty() { Opt { value: "No Data".into(), ..one("History", "") } } else { sub("History", "c.history", "") }];
                v.extend(CATALOG.iter().enumerate().map(|(i, c)| sub(c.0, &format!("c.{i}"), "")));
                v.push(sub("Physics Constants", "c.constants", ""));
                v.push(sub("All", "c.all", "A to Z"));
                ("Catalog", v)
            }
            "c.history" => ("History", self.recent.iter().map(|t| typing(&name_of(t), t)).collect()),
            "c.constants" => ("Physics Constants", CONSTANTS.iter().map(|c| Opt { latex: c.latex.into(), ..one(c.name, &format!("put:{}", c.token)) }).collect()),
            "c.all" => {
                let mut v: Vec<(&str, &str)> = CATALOG.iter().flat_map(|c| c.1.iter().copied()).chain([("ln", "ln("), ("log", "log("), ("sin", "sin("), ("cos", "cos("), ("tan", "tan(")]).collect();
                v.sort_by_key(|x| x.0.to_lowercase());
                ("All", v.into_iter().map(|(l, t)| typing(l, t)).collect())
            }
            "forms" => ("Format", vec![one("Standard ⇄ Decimal", "form:1"), one("Mixed ⇄ Improper Fraction", "form:2"), one("Sexagesimal", "form:3"), one("ENG Notation", "form:4"), one("Reverse ENG Notation", "form:5")]),
            "tools" => ("Tools", self.tools().iter().map(|(l, a)| if let Some(m) = a.strip_prefix("open:") { sub(l, m, "") } else { one(l, a) }).collect()),
            "gsolve" => ("Graph Solve", (1..=8).map(|i| if i == 5 { sub(SOLVES[i], "area", "") } else { one(SOLVES[i], &format!("solve:{i}")) }).collect()),
            "area" => ("$\\int dx$", vec![one("$\\int dx$", "solve:5"), one("Between two graphs", &format!("solve:{BETWEEN}"))]),
            "gtype" => ("Type", TYPES.iter().enumerate().map(|(i, l)| tick(l, "gtype", i)).collect()),
            "presets" => ("Pre-set Windows", vec![one("Initialize", "preset:0"), one("Trigonometric", "preset:1"), one("Standard", "preset:2")]),
            "range" => ("Out of Drawing Range", vec![one("View Window", "window"), one("Auto Zoom", "zoom:auto"), one("Cancel", "")]),
            "xlist" | "ylist" => {
                let (k, by) = if name == "xlist" { ("xl", 0) } else { ("yl", 1) };
                (if by == 0 { "XList" } else { "YList" }, (0..LISTS).map(|i| tick(&format!("List {}", i + 1), k, (i + LISTS - by) % LISTS)).collect())
            }
            "freq" => ("Frequency", (0..=LISTS).map(|i| tick(&if i == 0 { "1".to_string() } else { format!("List {i}") }, "fr", i)).collect()),
            "zoom" => ("Zoom", vec![one("Zoom Auto", "zoom:auto"), one("Zoom In", "zoom:in"), one("Zoom Out", "zoom:out"), one("Zoom Original", "zoom:all")]),
            "gsetup" => ("Setup", vec![sub("Type", "gtype", TYPES[self.pick("gtype").min(2)]), one("View Window", "window"), one("Set Table Domain", "domain")]),
            "stat" => ("Calculate Statistics", STAT_KINDS.iter().enumerate().map(|(i, l)| tick(l, "stat", i)).collect()),
            "tail" => ("Tail", (0..4).filter(|i| *i != 3 || !self.continuous()).map(|i| Opt { latex: TAILS[i].into(), value: if i == self.tail() { "✓" } else { "" }.into(), ..one("", &format!("set:tail:{i}")) }).collect()),
            "mat" => ("Matrix", ["Mat A", "Mat B", "Mat C"].iter().enumerate().map(|(i, l)| tick(l, "mat", i)).collect()),
            "dim" => {
                let (_, r, c) = self.mat_size(self.pick("mat"));
                ("Dimension", (1..=3).flat_map(|a| (1..=3).map(move |b| (a, b))).map(|(a, b)| Opt { value: if (a, b) == (r, c) { "✓" } else { "" }.into(), ..one(&format!("{a} × {b}"), &format!("size:{a}{b}")) }).collect())
            }
            "for" => {
                let u = self.unknowns();
                let which = self.pick("for").min(u.len().saturating_sub(1));
                ("Solve for", u.iter().enumerate().map(|(i, l)| Opt { value: if i == which { "✓" } else { "" }.into(), ..one(l, &format!("set:for:{i}")) }).collect())
            }
            c => {
                let g = CATALOG.get(c.strip_prefix("c.")?.parse::<usize>().ok()?)?;
                (g.0, g.1.iter().map(|(l, t)| typing(l, t)).collect())
            }
        };
        if name != "c.all" && name != "alpha" {
            items.iter_mut().enumerate().for_each(|(i, o)| o.key = option_key(i));
        }
        let at = (*at).min(items.len().saturating_sub(1));
        Some(Menu { title: title.into(), items, at })
    }
    fn continuous(&self) -> bool {
        [1, 4].contains(&self.pick("dist"))
    }
    fn tools(&self) -> &'static [(&'static str, &'static str)] {
        match (self.app(), self.tab()) {
            (CALC, 0) if self.past.is_empty() => &[("m×n", "open:rows")],
            (CALC, 0) => &[("Copy Result", "copy"), ("Delete Line", "delline"), ("Delete All", "delall"), ("Prime Factorization", "factors"), ("m×n", "open:rows")],
            (CALC, 1) => &[("Delete All", "wipe")],
            (CALC, _) => &[("Matrix", "open:mat"), ("Dimension", "open:dim"), ("Delete All", "wipe")],
            (STATS, 0) => &[("Delete All", "wipe")],
            (STATS, _) => &[("Calculate Statistics", "open:stat")],
            (DIST, 1..) => &[("Tail", "open:tail")],
            (GRAPH, 0) => &[("Switch On or Off", "switch"), ("View Window", "window"), ("Set Table Domain", "domain"), ("Delete All", "wipe")],
            (GRAPH, 1) => &[("View Window", "window"), ("Graph Solve", "open:gsolve"), ("Trace", "solve:9"), ("Zoom", "open:zoom")],
            (GRAPH, _) => &[("Set Table Domain", "domain")],
            (EQUATION, 1) if self.pick("type") == 2 => &[("Delete All", "wipe")],
            (EQUATION, 2) if self.pick("type") < 2 => &[("Delete All", "wipe")],
            _ => &[],
        }
    }

    /// Carries out a line of a menu.
    fn act(&mut self, act: &str) {
        let (verb, rest) = act.split_once(':').unwrap_or((act, ""));
        if verb == "open" {
            return self.open(rest);
        }
        // a setting steps back to the Settings menu, and the rest close everything
        if self.menus.first().is_none_or(|m| m.0 != "settings") {
            self.menus.clear();
        } else if verb == "deg" || verb == "rad" || verb == "set" {
            self.menus.truncate(1);
        }
        match verb {
            "put" => {
                if !rest.starts_with("mat") && !(rest.len() == 2 && rest.starts_with('y')) && !rest.starts_with("k.") && rest.chars().count() > 0 && !(rest.len() == 1 && rest.chars().all(|c| c.is_ascii_uppercase())) && rest != "Ans" {
                    self.recent.retain(|r| r != rest);
                    self.recent.insert(0, rest.into());
                    self.recent.truncate(10);
                }
                self.insert(rest);
            }
            "set" => {
                if let Some((k, n)) = rest.rsplit_once(':') {
                    let n = n.parse().unwrap_or(0);
                    self.picks.insert(k.into(), n);
                    match k {
                        "display" => self.rewrite(),
                        "gtype" => self.set_type(n),
                        "tail" => {
                            self.picks.insert("inv".into(), 0);
                            // opens the next value to fill in
                            if self.tab() == 2 && self.bounds().iter().any(|b| !typed(&self.field(b))) {
                                self.show_tab(1);
                            }
                        }
                        _ => {}
                    }
                }
            }
            "size" => {
                let m = self.pick("mat");
                for (k, d) in ["rows", "cols"].iter().zip(rest.bytes()) {
                    self.picks.insert(format!("{k}{m}"), 3 - (d - b'0').clamp(1, 3) as usize);
                }
            }
            "deg" | "rad" => {
                self.deg = verb == "deg";
                // a full turn is 360 in one and 2π in the other
                self.fields.remove("tmin");
                self.fields.remove("tmax");
            }
            "exact" => self.decimal = !self.decimal,
            "form" => self.form(rest.parse().unwrap_or(1)),
            "copy" => self.copy(),
            "factors" => self.factors(),
            "clip" => {
                let now = self.now();
                self.clip = self.fields.entry(now).or_default().picked(rest == "cut");
                if !self.clip.is_empty() {
                    self.note = "Press SHIFT then . to paste it".into();
                }
            }
            "delline" => {
                let i = self.sel.map_or(self.past.len().saturating_sub(1), |s| s.0);
                if i < self.past.len() {
                    self.past.remove(i);
                }
                (self.sel, self.editing) = (None, None);
            }
            "delall" => self.forget(),
            "switch" => self.switch(),
            "preset" => self.set_preset(rest.parse().unwrap_or(0)),
            "wipe" if self.app() == GRAPH => self.wipe_functions(),
            "wipe" => {
                for id in self.layout().concat().iter().filter(|i| is_entry(i)) {
                    self.fields.remove(id);
                }
                // and start again from the first one
                self.focus.remove(&self.place());
                self.typing = false;
            }
            "window" | "domain" => {
                if verb == "window" {
                    self.tab.insert(GRAPH, 1);
                }
                self.open_dialog(if verb == "window" { 1 } else { 2 });
            }
            "solve" => self.solve_for(rest.parse().unwrap_or(0)),
            "zoom" => self.zoom(rest),
            _ => {}
        }
    }
    fn forget(&mut self) {
        self.past.clear();
        (self.sel, self.editing) = (None, None);
    }

    // ---- moving about

    fn start(&mut self, app: usize) {
        self.app = app.min(APPS.len() - 1);
        if !self.round() {
            self.tab.insert(self.app, 0);
        }
        self.home = None;
        self.close();
    }
    fn close(&mut self) {
        self.menus.clear();
        (self.sel, self.editing, self.dialog) = (None, None, 0);
        (self.typing, self.spot) = (false, None);
        self.picks.insert("solve".into(), 0);
    }
    fn show_tab(&mut self, to: usize) {
        self.close();
        self.tab.insert(self.app(), to);
        // as on the real one, drawing goes by way of the view window
        if (self.app(), to) == (GRAPH, 1) {
            self.open_dialog(1);
        }
    }
    fn turn(&mut self, forward: bool) {
        if self.dialog > 0 {
            if forward {
                self.dialog_done();
            } else {
                self.back();
            }
            return;
        }
        // what is highlighted is what gets chosen on the way to the next tab
        let now = self.now();
        if forward && now.starts_with("pick:") {
            self.choose(&now);
        }
        let (n, at) = (self.names().len(), self.tab());
        let to = if forward { at + 1 } else { at + n - 1 };
        if self.round() || forward && at + 1 < n || !forward && at > 0 {
            self.show_tab(to % n);
        }
    }
    fn back(&mut self) {
        if self.menus.pop().is_some() {
        } else if self.dialog > 0 {
            let window = self.dialog == 1;
            self.dialog = 0;
            self.typing = false;
            if window {
                self.tab.insert(GRAPH, 0);
            }
        } else if self.pick("solve") > 0 {
            self.picks.insert("solve".into(), 0);
        } else if self.sel.is_some() || self.editing.is_some() {
            (self.sel, self.editing) = (None, None);
        } else if self.tab() > 0 {
            // BACK goes to the functions from the graph and from the table
            self.show_tab(if self.app() == GRAPH { 0 } else { self.tab() - 1 });
        }
    }
    /// Stores the choice on a tab that is a list.
    fn choose(&mut self, id: &str) {
        self.go_to(id.into());
        if let Some((k, n)) = id.strip_prefix("pick:").and_then(|t| t.rsplit_once(':')) {
            let n = n.parse().unwrap_or(0);
            self.picks.insert(k.into(), if k == "dist" { DISTRIBUTIONS[n.min(4)].1 } else { n });
            if k == "dist" && self.continuous() && self.pick("tail") == 3 {
                self.picks.insert("tail".into(), 0);
            }
            if k == "dist" {
                self.picks.insert("inv".into(), 0);
            }
        }
    }
    /// OK, or a tap, on something highlighted.
    fn activate(&mut self, id: &str) {
        if let Some(m) = id.strip_prefix("menu:") {
            self.go_to(id.into());
            self.open(m);
        } else if id == "go:table" {
            self.go_to(id.into());
            self.show_tab(2);
        } else if id == "go" || id.starts_with("pick:") {
            self.go_to(id.into());
            self.turn(true);
        } else if is_entry(id) {
            self.next(id);
        }
    }
    /// The next box to type in: down a list, or along a row of a matrix.
    fn next(&mut self, now: &str) {
        let l = self.layout();
        if self.app() == DIST && self.tab() == 2 {
            return self.recalculate(now);
        }
        let down = [STATS * 10, 1].contains(&self.place());
        let order: Vec<String> = if down { (0..l[0].len()).flat_map(|c| l.iter().map(move |r| r[c].clone())).collect() } else { l.concat() };
        let at = order.iter().position(|i| i == now).unwrap_or(0);
        if self.app() == STATS && self.tab() == 0 && (at + 1) % l.len() == 0 {
            self.typing = false;
            return;
        }
        // the last coefficient, or the last value a dialog asks for, leads on to the answer
        let last = at + 1 == order.len();
        if last && (self.app(), self.tab()) == (EQUATION, 2) || self.dialog > 2 && order.get(at + 1).is_some_and(|i| i == "go") {
            return self.turn(true);
        }
        self.go_to(order[(at + 1) % order.len()].clone());
    }

    pub fn tap(&mut self, id: &str) {
        self.error.clear();
        self.note.clear();
        self.look();
        // a tap on a menu is still about what is highlighted
        if !id.starts_with("m:") {
            self.ins = false;
            self.fields.values_mut().for_each(Editor::unmark);
        }
        self.scroll = 0;
        let (verb, rest) = id.split_once(':').unwrap_or((id, ""));
        let n = rest.parse::<usize>().unwrap_or(0);
        match verb {
            "app" => self.start(n),
            "tab" if n < self.names().len() => {
                // tabs further on still take the highlighted choices with them
                while self.tab() < n && !self.round() {
                    self.turn(true);
                }
                self.show_tab(n);
            }
            "m" => {
                if let Some(o) = self.menu().and_then(|m| m.items.into_iter().nth(n)) {
                    if let Some(m) = self.menus.last_mut() {
                        m.1 = n;
                    }
                    self.act(&o.act);
                }
            }
            "line" if n < self.past.len() => self.edit(n, false),
            // the first tap picks an answer, and the second types it in
            "res" if n < self.past.len() => {
                if self.sel == Some((n, true)) {
                    self.copy();
                    self.sel = None;
                    self.paste();
                    self.error.clear();
                    self.note.clear();
                } else {
                    (self.sel, self.editing) = (Some((n, true)), None);
                }
            }
            _ if self.layout().iter().flatten().any(|i| i == id) => {
                (self.sel, self.editing) = (None, None);
                if !is_entry(id) {
                    self.activate(id);
                } else if self.now() == id && typed(&self.field(id)) {
                    // a second tap puts the cursor in
                    self.typing = true;
                    self.fields.entry(id.into()).or_default().end();
                } else {
                    self.go_to(id.into());
                }
            }
            _ => {}
        }
    }

    fn edit(&mut self, i: usize, from_start: bool) {
        let mut e = self.past[i].typed.clone();
        if from_start { e.start() } else { e.end() }
        self.fields.insert("e".into(), e);
        (self.sel, self.editing) = (None, Some(i));
    }

    fn insert(&mut self, t: &str) {
        if self.app() == CALC && self.tab() == 0 {
            self.sel = None;
        }
        let now = self.now();
        if !is_entry(&now) {
            return;
        }
        let t = if ["x", "X", "t"].contains(&t) && self.letter_here() != "x" { self.letter_here() } else { t };
        if !self.writing(&now) {
            // typing on something highlighted replaces it, unless it carries on from it
            if !["²", "³", "⁻¹", "pow", "!", "%", "+", "×", "÷", "°"].contains(&t) {
                self.fields.remove(&now);
            }
            self.fields.entry(now.clone()).or_default().end();
            self.typing = true;
        }
        if now == "c" && self.field("c").is_empty() && ["+", "−", "×", "÷", "²", "³", "⁻¹", "pow", "!", "%", "→", "nCr", "nPr", "∠", TO_POLAR, TO_RECT].contains(&t) && self.vars.contains_key("Ans") {
            // carry on from the last answer
            self.fields.entry("c".into()).or_default().token("Ans");
        }
        let e = self.fields.entry(now).or_default();
        if std::mem::take(&mut self.ins) {
            let done = match kind_of(t) {
                Some(k) => e.wrap(k),
                None if t == "exp" => e.wrap(Kind::Pow) && {
                    // the e goes in front of the power it has just made
                    e.before("e");
                    true
                },
                None => t.ends_with('(') && t.len() > 1 && e.wrap_in(t),
            };
            if done {
                return;
            }
        }
        put(e, t);
    }

    pub fn press(&mut self, key: &str) {
        self.error.clear();
        self.note.clear();
        self.look();
        self.scroll = 0;
        let known = KEYS.iter().flat_map(|r| r.iter()).find(|k| k.id == key);
        let mut key = key;
        let (shift, alpha) = (self.shift, self.alpha || self.lock);
        if !["shift", "alpha"].contains(&key) || shift {
            (self.shift, self.alpha) = (false, false);
        }
        // numbers and letters pick from whatever list is showing
        if let Some(k) = known
            && !shift
            && self.option(if k.id.len() == 1 && k.id.as_bytes()[0].is_ascii_digit() && !alpha { k.id } else { k.alpha })
        {
            return;
        }
        if let Some(k) = known {
            if shift && !k.shift.is_empty() {
                key = k.shift;
            } else if alpha && !k.alpha.is_empty() {
                key = k.alpha;
            }
        }
        if self.clipping() && self.menus.is_empty() && !["shift", "alpha"].contains(&key) {
            let now = self.now();
            let e = self.fields.entry(now).or_default();
            match key {
                "left" | "right" => return e.stretch(key == "right"),
                "up" | "down" => return,
                "ok" => return self.open("clip"),
                _ => e.unmark(),
            }
            if key == "back" || key == "clear" {
                return;
            }
        }
        if self.ins && !["shift", "alpha", "catalog"].contains(&key) && self.menus.is_empty() && kind_of(key).is_none() && !key.ends_with('(') && key != "exp" {
            self.ins = false;
        }
        match key {
            "shift" => self.shift = !shift,
            "alpha" => {
                self.alpha = !alpha;
                self.lock = false;
            }
            "lock" => self.lock = !self.lock,
            "on" => self.start(CALC),
            "home" => {
                self.close();
                self.home = Some(self.app());
            }
            "up" | "down" | "left" | "right" => self.arrow(key),
            "pgup" | "pgdn" => {
                let by = if key == "pgup" { -5 } else { 5 };
                if self.menus.is_empty() { self.scroll = by as i32 * 2 } else { self.highlight(by, false) }
            }
            "ok" | "exe" | "near" => self.ok(key == "near"),
            "back" if self.home.is_some() => self.home = None,
            "back" => self.back(),
            "clear" => self.clear(),
            // the screen closes; what was on it is there next time
            "off" => {
                self.menus.clear();
                self.off = true;
            }
            // nothing else does anything until an app is open
            _ if self.home.is_some() => {}
            "tabl" => self.turn_from_menu(false),
            "tabr" => self.turn_from_menu(true),
            "settings" | "catalog" | "tools" | "vars" | "forms" => {
                let again = self.menus.first().is_some_and(|m| m.0 == key);
                self.menus.clear();
                if !again {
                    self.open(key);
                }
            }
            "format" => {
                self.menus.clear();
                self.form(1);
            }
            _ if !self.menus.is_empty() => {}
            // a value typed while tracing jumps there
            t if self.tracing() && (t.len() == 1 && t.as_bytes()[0].is_ascii_digit() || [".", "π", "neg", "frac", "sqrt"].contains(&t)) => {
                self.open_dialog(3);
                self.insert(t);
            }
            "paste" => self.paste(),
            "clip" | "ins" => {
                let now = self.now();
                if !is_entry(&now) || self.sel.is_some() {
                    return;
                }
                self.typing = true;
                if key == "ins" {
                    self.ins = true;
                } else {
                    self.fields.entry(now).or_default().mark();
                }
            }
            "+" | "−" if (self.app(), self.tab(), self.dialog) == (GRAPH, 1, 0) => self.zoom(if key == "+" { "in" } else { "out" }),
            "del" => {
                let now = self.now();
                if is_entry(&now) && self.sel.is_none() {
                    if self.writing(&now) {
                        self.fields.entry(now).or_default().delete();
                    } else {
                        self.fields.remove(&now);
                    }
                }
            }
            t => self.insert(t),
        }
    }
    fn turn_from_menu(&mut self, forward: bool) {
        self.menus.clear();
        self.turn(forward);
    }

    /// A number or letter key choosing from HOME, a menu or a list. False if it isn't doing that.
    fn option(&mut self, key: &str) -> bool {
        if key.is_empty() {
            return false;
        }
        if self.home.is_some() {
            if let Some(i) = APPS.iter().position(|a| a.key == key) {
                self.start(i);
            }
            return true;
        }
        if let Some(m) = self.menu() {
            let name = self.menus.last().map_or("", |m| &m.0);
            if name == "c.all" || name == "alpha" {
                // letters jump down an alphabetical list
                if let (Some(i), Some(l)) = (m.items.iter().position(|o| o.label != "Ans" && o.label.to_uppercase().starts_with(key)), self.menus.last_mut()) {
                    l.1 = i;
                }
            } else if let Some(i) = m.items.iter().position(|o| o.key == key) {
                self.tap(&format!("m:{i}"));
            }
            return true;
        }
        let picks: Vec<String> = self.layout().concat().into_iter().filter(|i| i.starts_with("pick:")).collect();
        if picks.is_empty() {
            return false;
        }
        if let Some(i) = (0..picks.len()).find(|i| option_key(*i) == key) {
            self.activate(&picks[i]);
        }
        true
    }

    fn highlight(&mut self, by: isize, round: bool) {
        let n = self.menu().map_or(1, |m| m.items.len()).max(1) as isize;
        if let Some(m) = self.menus.last_mut() {
            let to = m.1 as isize + by;
            m.1 = if round { to.rem_euclid(n) } else { to.clamp(0, n - 1) } as usize;
        }
    }

    fn arrow(&mut self, key: &str) {
        let (dx, dy) = match key {
            "left" => (-1isize, 0isize),
            "right" => (1, 0),
            "up" => (0, -1),
            _ => (0, 1),
        };
        if let Some(h) = self.home {
            let to = h as isize + dx + dy * HOME_COLUMNS as isize;
            if (0..APPS.len() as isize).contains(&to) {
                self.home = Some(to as usize);
            }
            return;
        }
        if let Some(m) = self.menu() {
            match key {
                "left" => {
                    self.menus.pop();
                }
                "right" if m.items[m.at].more => self.act(&m.items[m.at].act.clone()),
                "right" => {}
                _ => self.highlight(dy, true),
            }
            return;
        }
        if (self.app(), self.tab(), self.dialog) == (GRAPH, 1, 0) {
            return self.steer(dx, dy);
        }
        let now = self.now();
        if self.app() == CALC && self.tab() == 0 && self.history(key, dx, dy) {
            return;
        }
        let l = self.layout();
        let alone = l.iter().any(|r| r.len() == 1 && r[0] == now);
        if is_entry(&now) && !self.writing(&now) && alone && dx != 0 && typed(&self.field(&now)) {
            // ◀ and ▶ put the cursor in at that end
            let e = self.fields.entry(now).or_default();
            if dx > 0 { e.start() } else { e.end() }
            self.typing = true;
            return;
        }
        if is_entry(&now) && self.sel.is_none() && self.writing(&now) {
            let e = self.fields.entry(now.clone()).or_default();
            let moved = match key {
                "left" => e.left(),
                "right" => e.right(),
                _ => e.vertical(dy < 0),
            };
            if moved {
                return;
            }
        }
        let Some((r, c)) = l.iter().enumerate().find_map(|(r, row)| row.iter().position(|i| *i == now).map(|c| (r, c))) else {
            self.scroll = dy as i32 * 2;
            return;
        };
        // a changed area is only used once EXE is pressed
        if now == "area" {
            self.fields.remove("area");
        }
        let (r2, c2) = (r as isize + dy, c as isize + dx);
        if r2 >= 0 && c2 >= 0 && let Some(row) = l.get(r2 as usize) {
            if dy != 0 {
                self.go_to(row[c.min(row.len() - 1)].clone());
            } else if let Some(id) = row.get(c2 as usize) {
                self.go_to(id.clone());
            }
        }
    }

    /// ▲ and ▼ go through the answers and calculations above the line being typed.
    fn history(&mut self, key: &str, dx: isize, dy: isize) -> bool {
        let n = self.past.len();
        if let Some((i, answer)) = self.sel {
            if dx != 0 {
                if !answer {
                    self.edit(i, key == "right");
                }
                return true;
            }
            self.sel = match (dy < 0, answer) {
                (true, true) => Some((i, false)),
                (true, false) if i > 0 => Some((i - 1, true)),
                (true, false) => self.sel,
                (false, false) => Some((i, true)),
                (false, true) if i + 1 < n => Some((i + 1, false)),
                (false, true) => None,
            };
            return true;
        }
        if dy == 0 || self.fields.entry(self.now()).or_default().vertical(dy < 0) {
            return dy != 0;
        }
        match self.editing.take() {
            Some(i) => self.sel = Some((i, dy > 0)),
            None if dy < 0 && n > 0 => self.sel = Some((n - 1, true)),
            None => {}
        }
        true
    }

    fn clear(&mut self) {
        if self.home.is_some() {
            return;
        }
        if !self.menus.is_empty() {
            return self.menus.clear();
        }
        if self.pick("solve") > 0 {
            self.picks.insert("solve".into(), 0);
            return;
        }
        let now = self.now();
        if self.sel.take().is_some() {
        } else if now == "c" && self.field("c").is_empty() {
            // AC on an empty line clears the whole tab
            self.forget();
        } else if (self.app(), self.tab(), self.dialog) == (GRAPH, 0, 0) && !(self.typing && typed(&self.field(&now))) {
            // and so does AC on the Function tab, unless a line is being typed
            self.wipe_functions();
        } else if is_entry(&now) {
            self.fields.remove(&now);
            self.typing = false;
        }
    }

    fn ok(&mut self, near: bool) {
        if let Some(h) = self.home {
            return self.start(h);
        }
        if let Some(m) = self.menu() {
            return self.act(&m.items[m.at].act.clone());
        }
        if self.app() != CALC || self.tab() != 0 {
            let now = self.now();
            return self.activate(&now);
        }
        match self.sel {
            Some((_, true)) => self.copy(),
            Some((i, false)) => self.edit(i, false),
            None => {
                let r = match self.editing {
                    Some(i) => {
                        self.past[i].typed = self.field("e");
                        self.again(i)
                    }
                    None => self.work_out(near),
                };
                match r {
                    Ok(()) => self.editing = None,
                    Err(m) => self.error = m,
                }
            }
        }
    }

    /// The value of a line, storing it first if it ends in → and a letter.
    fn line(&mut self, row: &[Item]) -> Res<Val> {
        let (sum, to) = match row {
            [sum @ .., Item::Tok(arrow), Item::Tok(l)] if arrow == "→" => {
                if l.chars().count() != 1 || !l.chars().all(char::is_alphabetic) || ["e", "i", "π"].contains(&l.as_str()) {
                    return err("Follow → with a letter to store it in");
                }
                (sum, Some(letter(l).to_string()))
            }
            _ if row.iter().any(|i| *i == Item::Tok("→".into())) => return err("Follow → with a letter to store it in"),
            _ => (row, None),
        };
        let c = self.ctx();
        let v = c.eval(sum)?;
        self.seed = c.seed.get();
        if let Val::N(n) = &v
            && n.abs() >= 1e100
        {
            return err("Math ERROR. The calculator can’t go as high as 10¹⁰⁰");
        }
        if let Val::N(n) = &v {
            self.vars.insert("Ans".into(), n.save());
            if let Some(l) = to {
                self.vars.insert(l, n.save());
            }
        } else if to.is_some() {
            return err("Only a number can be stored in a letter");
        }
        Ok(v)
    }
    fn work_out(&mut self, near: bool) -> Res<()> {
        let e = self.field("c");
        if e.is_empty() {
            return Ok(());
        }
        let v = self.line(&e.row)?;
        if matches!(v, Val::L(_)) {
            // it only looks for what it can see in the range
            self.note = "More solutions may exist".into();
        }
        let c = self.ctx();
        let (exact, decimal) = (c.write(&v, true, &e.row), c.write(&v, false, &e.row));
        self.past.push(Past { typed: e, exact, decimal, val: saved(&v), line: line_of(&v), form: (near || self.decimal) as u8, eng: 0 });
        if self.past.len() > 30 {
            self.past.remove(0);
        }
        self.fields.remove("c");
        Ok(())
    }
    /// Works out a changed line of history, and everything after it.
    fn again(&mut self, from: usize) -> Res<()> {
        if let Some(a) = from.checked_sub(1).and_then(|i| self.past[i].val) {
            self.vars.insert("Ans".into(), a);
        }
        for i in from..self.past.len() {
            let row = self.past[i].typed.row.clone();
            let v = self.line(&row)?;
            let c = self.ctx();
            let p = &mut self.past[i];
            (p.exact, p.decimal, p.val, p.line) = (c.write(&v, true, &row), c.write(&v, false, &row), saved(&v), line_of(&v));
        }
        Ok(())
    }

    /// The answer that is highlighted, or else the latest.
    fn chosen(&self) -> usize {
        self.sel.map(|s| s.0).or(self.editing).unwrap_or(self.past.len().saturating_sub(1))
    }
    fn form(&mut self, f: u8) {
        if self.app() != CALC || self.tab() != 0 {
            self.decimal = !self.decimal;
            return;
        }
        let i = self.chosen();
        if let Some(p) = self.past.get_mut(i) {
            match f {
                // every press after the first moves the point three more places
                4 | 5 => {
                    let by = if f == 4 { -1 } else { 1 };
                    p.eng = if p.form == 4 { (p.eng + by).clamp(-3, 3) } else { (f == 5) as i8 };
                    p.form = 4;
                }
                _ => p.form = if p.form == f { 0 } else { f },
            }
        }
    }
    /// Writes the answers already there again, after a change of setting.
    fn rewrite(&mut self) {
        self.look();
        let c = self.ctx();
        for p in &mut self.past {
            if let Some(n) = p.val {
                let v = Val::N(Num::load(n));
                (p.exact, p.decimal) = (c.write(&v, true, &p.typed.row), c.write(&v, false, &p.typed.row));
            }
        }
    }
    fn factors(&mut self) {
        let n = self.past.get(self.chosen()).and_then(|p| p.val).and_then(|n| Num::load(n).whole()).filter(|n| (2..10_000_000_000).contains(n));
        let Some(whole) = n else {
            self.error = "Prime Factorization needs a whole number from 2 to 9999999999".into();
            return;
        };
        let (mut n, mut p, mut out) = (whole, 2, vec![]);
        while n > 1 {
            if p * p > n {
                p = n;
            }
            let mut k = 0;
            while n % p == 0 {
                (n, k) = (n / p, k + 1);
            }
            match k {
                0 => {}
                1 => out.push(p.to_string()),
                _ => out.push(format!("{p}^{{{k}}}")),
            }
            p += 1;
        }
        self.note = format!("${whole}={}$", out.join("\\times "));
    }
    fn copy(&mut self) {
        match self.answer() {
            Some(e) => {
                self.clip = e.row;
                self.note = "Copied. Press SHIFT then . to paste it".into();
            }
            None => self.error = "That answer can’t be copied into a calculation".into(),
        }
    }
    fn paste(&mut self) {
        if self.clip.is_empty() {
            self.error = "Nothing has been copied yet. Highlight an answer and press OK, or use CLIP".into();
            return;
        }
        self.sel = None;
        let (now, clip) = (self.now(), self.clip.clone());
        if is_entry(&now) {
            if !self.writing(&now) {
                self.fields.remove(&now);
                self.typing = true;
            }
            self.fields.entry(now).or_default().paste(clip);
        }
    }

    /// The chosen answer as it would be typed, for putting into an answer box.
    pub fn answer(&self) -> Option<Editor> {
        self.look();
        let p = self.past.get(self.chosen())?;
        let n = Num::load(p.val?);
        let row = if p.form == 1 && n.is_real() { toks(&crate::fmt::plain(n.re)) } else { p.line.clone().or_else(|| as_typed(&n))? };
        let mut e = Editor::default();
        e.paste(row);
        Some(e)
    }

    // ---- what is on the screen

    fn input(&self, id: &str, label: &str) -> Row {
        let f = self.now() == id;
        let e = self.field(id);
        let pick = f && !self.writing(id) && typed(&e);
        Row::Input { id: id.into(), label: label.into(), latex: e.latex(f && !pick), focus: f, pick, off: false }
    }
    fn item(&self, id: &str, label: &str, value: &str, latex: &str) -> Row {
        let key = id.strip_prefix("pick:").and_then(|t| t.rsplit_once(':')).map_or(String::new(), |t| option_key(t.1.parse().unwrap_or(0)));
        Row::Item { id: id.into(), key, label: label.into(), value: value.into(), latex: latex.into(), focus: self.now() == id, more: true }
    }
    fn button(&self, id: &str, label: &str) -> Row {
        Row::Go { id: id.into(), label: label.into(), focus: self.now() == id }
    }
    fn grid(&self, head: &[&str]) -> Row {
        let now = self.now();
        let cells = self.layout().into_iter().filter(|r| is_entry(&r[0])).map(|r| r.into_iter().map(|id| {
            let (f, e) = (id == now, self.field(&id));
            Cell { latex: if e.is_empty() && !f { String::new() } else { e.latex(f && (self.typing || e.is_empty())) }, focus: f, id }
        }).collect()).collect();
        Row::Grid { head: head.iter().map(|s| s.to_string()).collect(), cells }
    }
    fn show(&self, n: &Num) -> String {
        Ctx { deg: self.deg, complex: self.complex(), ..Default::default() }.number(n, !self.decimal)
    }

    pub fn screen(&self) -> Vec<Row> {
        self.look();
        let mut v = vec![];
        let r = match (self.dialog, self.app(), self.tab()) {
            (1.., ..) => self.dialog_rows(&mut v),
            (_, CALC, 0) => {
                for (i, p) in self.past.iter().enumerate() {
                    let editing = self.editing == Some(i);
                    v.push(Row::Past {
                        id: i,
                        latex: if editing { self.field("e").latex(true) } else { p.typed.latex(false) },
                        result: p.result(self.pick("mixed") == 1),
                        line: self.sel == Some((i, false)),
                        answer: self.sel == Some((i, true)),
                        editing,
                    });
                }
                if self.editing.is_none() {
                    let f = self.sel.is_none();
                    v.push(Row::Input { id: "c".into(), label: String::new(), latex: self.field("c").latex(f), focus: f, pick: false, off: false });
                }
                Ok(())
            }
            (_, CALC, 1) => self.vectors(&mut v),
            (_, CALC, _) => self.matrices(&mut v),
            (_, STATS, 0) => {
                v.push(self.grid(&["List 1", "List 2", "List 3"]));
                Ok(())
            }
            (_, STATS, 1) => {
                let k = self.pick("stat").min(3);
                v.push(self.item("menu:stat", "Calculate", STAT_KINDS[k], ""));
                v.push(self.item("menu:xlist", "XList", &format!("List {}", self.pick("xl") % LISTS + 1), ""));
                if k > 0 {
                    v.push(self.item("menu:ylist", "YList", &format!("List {}", (self.pick("yl") + 1) % LISTS + 1), ""));
                }
                let f = self.pick("fr").min(LISTS);
                v.push(self.item("menu:freq", "Frequency", &if f == 0 { "1".to_string() } else { format!("List {f}") }, ""));
                v.push(self.button("go", "Execute"));
                Ok(())
            }
            (_, STATS, _) => self.statistics(&mut v),
            (_, DIST, 0) => {
                v.push(Row::Title { text: "Select Distribution".into() });
                for (i, d) in DISTRIBUTIONS.iter().enumerate() {
                    v.push(self.item(&format!("pick:dist:{i}"), d.0, "", ""));
                }
                Ok(())
            }
            (_, DIST, t) => {
                if t == 1 {
                    v.push(Row::Title { text: DISTRIBUTIONS[self.pick("dist").min(DISTRIBUTIONS.len() - 1)].0.into() });
                }
                self.distributions(&mut v, t == 2)
            }
            (_, GRAPH, 0) => {
                self.functions(&mut v);
                Ok(())
            }
            (_, GRAPH, 1) => self.graphs(&mut v),
            (_, GRAPH, _) => self.table(&mut v),
            (_, EQUATION, t) => self.equations(&mut v, t),
            _ => {
                for c in CONSTANTS {
                    v.push(Row::Out { label: c.name.into(), latex: format!("{}={}{}", c.latex, crate::fmt::sci(c.value, 3), units(c.unit)) });
                }
                Ok(())
            }
        };
        if let Err(m) = r
            && !m.is_empty()
        {
            v.push(Row::Error { text: m });
        }
        if !self.note.is_empty() {
            v.push(Row::Text { text: self.note.clone() });
        }
        if !self.error.is_empty() {
            v.push(Row::Error { text: self.error.clone() });
        }
        v
    }

    fn equations(&self, v: &mut Vec<Row>, tab: usize) -> Res<()> {
        let kind = self.pick("type");
        if tab == 0 {
            for (i, l) in ["Simultaneous", "Polynomial", "Solver"].iter().enumerate() {
                v.push(self.item(&format!("pick:type:{i}"), l, "", ""));
            }
            return Ok(());
        }
        let c = self.ctx();
        if kind == 1 {
            let n = self.pick("degree").min(2) + 2;
            if tab == 1 {
                (0..3).for_each(|i| v.push(self.item(&format!("pick:degree:{i}"), POLYNOMIALS[i], "", "")));
                return Ok(());
            }
            if tab == 2 {
                v.push(Row::Text { text: POLYNOMIALS[n - 2].into() });
                for (i, l) in ["$a=$", "$b=$", "$c=$", "$d=$", "$e=$"].iter().enumerate().take(n + 1) {
                    v.push(self.input(&format!("p{i}"), l));
                }
                return Ok(());
            }
            let m = self.cells(&c, 1, n + 1, |_, j| format!("p{j}")).map_err(or("Type the coefficients on the Editor tab first"))?;
            if m.d[0].is_zero() {
                return err("a can’t be 0");
            }
            let mut all = roots(&m.d)?;
            if all.iter().all(Num::is_real) {
                all.sort_by(|a, b| b.re.total_cmp(&a.re));
            }
            let found = all.len();
            if self.complex() == Complex::Real {
                all.retain(Num::is_real);
            }
            for (i, r) in all.iter().enumerate() {
                v.push(Row::Out { label: format!("$x_{}$", i + 1), latex: self.show(r) });
            }
            if all.len() < found {
                v.push(Row::Text { text: format!("{} of the solutions {} not real. To see {}, change Complex Mode in Settings.", found - all.len(), if found - all.len() == 1 { "is" } else { "are" }, if found - all.len() == 1 { "it" } else { "them" }) });
            }
            return Ok(());
        }
        if kind == 0 {
            let n = self.pick("unknowns").min(2) + 2;
            let names = ["$x$", "$y$", "$z$", "$t$"];
            if tab == 1 {
                (0..3).for_each(|i| v.push(self.item(&format!("pick:unknowns:{i}"), &format!("{} Unknowns", i + 2), "", "")));
                return Ok(());
            }
            if tab == 2 {
                let mut head = names[..n].to_vec();
                head.push("$=$");
                v.push(self.grid(&head));
                return Ok(());
            }
            let a = self.cells(&c, n, n, |i, j| format!("s{i}.{j}")).map_err(or("Type the coefficients on the Editor tab first"))?;
            let mut d = vec![];
            for i in 0..n {
                let e = self.field(&format!("s{i}.{n}"));
                d.push(if e.is_empty() { Num::int(0) } else { c.num(&e.row)? });
            }
            match a.solve(&Mat { r: n, c: 1, d })?.1 {
                Some(x) => x.d.iter().zip(names).for_each(|(r, s)| v.push(Row::Out { label: s.into(), latex: self.show(r) })),
                None => return err("There isn’t one unique solution. There are either none or infinitely many"),
            }
            return Ok(());
        }
        let (f, u) = (self.field("sf"), self.unknowns());
        let which = u.get(self.pick("for").min(u.len().saturating_sub(1)));
        if tab == 1 {
            v.push(self.input("sf", "Eq:"));
            if let Some(w) = which {
                v.push(self.item("menu:for", "Solve for", w, ""));
                for l in &u {
                    v.push(self.input(&format!("w.{l}"), &format!("${l}{}$", if l == w { r"\approx" } else { "=" })));
                }
            }
            v.push(self.button("go", "Execute"));
            return Ok(());
        }
        let Some(w) = which else { return err("Type an equation with a letter in it on the Setup tab first") };
        // the letter being found takes the place of x
        let row = swap(&f.row, w, "x");
        let mut sides = row.split(|i| *i == Item::Tok("=".into()));
        let (left, right) = (sides.next().unwrap_or(&[]), sides.next());
        if sides.next().is_some() {
            return err("An equation can only have one =");
        }
        let mut c = c;
        for l in &u {
            let e = self.field(&format!("w.{l}"));
            let n = if e.is_empty() { Num::int(0) } else { c.num(&e.row)? };
            c.vars.insert(if l == "x" { w.clone() } else if l == w { "x".into() } else { l.clone() }, n);
        }
        let near = c.vars.get("x").map_or(Ok(0.0), Num::to_real)?;
        let mut c2 = c.clone();
        let gap = &mut |x| c2.at(left, x) - right.map_or(0.0, |r| c2.at(r, x));
        let Some(x) = solve(gap, near) else { return err("No solution found near there. Try a different starting value") };
        v.push(Row::Out { label: format!("${w}$"), latex: self.show(&Num::about(x)) });
        v.push(Row::Out { label: "Lft".into(), latex: decimal(c.at(left, x)) });
        v.push(Row::Out { label: "Rgt".into(), latex: decimal(right.map_or(0.0, |r| c.at(r, x))) });
        Ok(())
    }

    fn statistics(&self, v: &mut Vec<Row>) -> Res<()> {
        let kind = self.pick("stat").min(3);
        let (xl, yl, fr) = (self.pick("xl") % LISTS, (self.pick("yl") + 1) % LISTS, self.pick("fr").min(LISTS));
        let c = self.ctx();
        let mut d = vec![];
        for r in 0..self.stat_rows() {
            let get = |l: usize| -> Res<Option<f64>> {
                let e = self.field(&format!("d{l}.{r}"));
                if e.is_empty() { Ok(None) } else { Ok(Some(c.num(&e.row)?.to_real()?)) }
            };
            let (x, y) = (get(xl)?, if kind > 0 { get(yl)? } else { Some(0.0) });
            let f = if fr > 0 { get(fr - 1)? } else { Some(1.0) };
            if let (Some(x), Some(y), Some(f)) = (x, y, f) {
                d.push((x, y, f));
            }
        }
        if d.iter().any(|p| p.2 < 0.0 || p.2.fract() != 0.0) {
            return err("Frequencies need to be whole numbers");
        }
        d.retain(|p| p.2 > 0.0);
        if d.is_empty() {
            return err("Type the data on the List Editor tab first");
        }
        let mut out = |l: &str, x: f64| v.push(Row::Out { label: l.into(), latex: decimal(x) });
        let n: f64 = d.iter().map(|p| p.2).sum();
        if kind >= 1 {
            let s = |f: &dyn Fn(&(f64, f64, f64)) -> f64| d.iter().map(|p| p.2 * f(p)).sum::<f64>();
            let (sx, sy) = (s(&|p| p.0), s(&|p| p.1));
            let (mx, my) = (sx / n, sy / n);
            let (xx, yy, xy) = (s(&|p| (p.0 - mx).powi(2)), s(&|p| (p.1 - my).powi(2)), s(&|p| (p.0 - mx) * (p.1 - my)));
            if kind >= 2 {
                if xx <= 0.0 {
                    return err("Regression needs at least two different values of x");
                }
                let b = xy / xx;
                let (slope, cut) = (b, my - b * mx);
                out("$a$", if kind == 2 { slope } else { cut });
                out("$b$", if kind == 2 { cut } else { slope });
                if yy > 0.0 {
                    let r = xy / (xx * yy).sqrt();
                    out("$r$", r);
                    out("$r^2$", r * r);
                }
                out("Residual sum of squares", (yy - b * xy).max(0.0));
            }
            out("$\\bar{x}$", mx);
            out("$\\sum x$", sx);
            out("$\\sum x^2$", s(&|p| p.0 * p.0));
            out("$\\sigma_x$", (xx / n).sqrt());
            if n > 1.0 {
                out("$s_x$", (xx / (n - 1.0)).sqrt());
            }
            out("$n$", n);
            out("$\\bar{y}$", my);
            out("$\\sum y$", sy);
            out("$\\sum y^2$", s(&|p| p.1 * p.1));
            out("$\\sigma_y$", (yy / n).sqrt());
            if n > 1.0 {
                out("$s_y$", (yy / (n - 1.0)).sqrt());
            }
            out("$\\sum xy$", s(&|p| p.0 * p.1));
            out("$S_{xx}$", xx);
            out("$S_{yy}$", yy);
            out("$S_{xy}$", xy);
            if kind >= 2 {
                v.push(Row::Text { text: if kind == 2 { "The regression line is $y=ax+b$." } else { "The regression line is $y=a+bx$." }.into() });
            }
            return Ok(());
        }
        d.sort_by(|a, b| a.0.total_cmp(&b.0));
        if n == 0.0 {
            return Ok(());
        }
        let mean = d.iter().map(|p| p.0 * p.2).sum::<f64>() / n;
        let ss = d.iter().map(|p| p.2 * (p.0 - mean).powi(2)).sum::<f64>();
        out("Mean $\\bar{x}$", mean);
        out("$\\sum x$", d.iter().map(|p| p.0 * p.2).sum());
        out("$\\sum x^2$", d.iter().map(|p| p.0 * p.0 * p.2).sum());
        out("Standard deviation $\\sigma_x$", (ss / n).sqrt());
        out("Variance $\\sigma_x^2$", ss / n);
        if n > 1.0 {
            out("Sample standard deviation $s_x$", (ss / (n - 1.0)).sqrt());
        }
        out("$n$", n);
        // the kth value, and the median of values from a to b
        let kth = |k: f64| {
            let mut seen = 0.0;
            d.iter().find(|p| { seen += p.2; seen >= k }).map_or(f64::NAN, |p| p.0)
        };
        let mid = |a: f64, b: f64| { let m = (a + b) / 2.0; (kth(m.floor()) + kth(m.ceil())) / 2.0 };
        let half = (n / 2.0).floor();
        out("Smallest", d[0].0);
        if n > 1.0 {
            out("Lower quartile $Q_1$", mid(1.0, half));
        }
        out("Median", mid(1.0, n));
        if n > 1.0 {
            out("Upper quartile $Q_3$", mid(n - half + 1.0, n));
        }
        out("Largest", d[d.len() - 1].0);
        Ok(())
    }

    fn matrices(&self, v: &mut Vec<Row>) -> Res<()> {
        let m = self.pick("mat").min(2);
        let (id, r, k) = self.mat_size(m);
        v.push(self.item("menu:mat", "Matrix", ["Mat A", "Mat B", "Mat C"][m], ""));
        v.push(self.item("menu:dim", "Dimension", &format!("{r} × {k}"), ""));
        v.push(self.grid(&[]));
        let a = self.cells(&self.ctx(), r, k, |i, j| format!("{id}.{i}.{j}"))?;
        if r == k {
            v.push(Row::Out { label: "Determinant".into(), latex: self.show(&a.det()?) });
            match a.inverse() {
                Ok(i) => v.push(Row::Out { label: "Inverse".into(), latex: i.latex(!self.decimal) }),
                Err(_) => v.push(Row::Text { text: "It is singular, so it has no inverse.".into() }),
            }
        }
        v.push(Row::Out { label: "Transpose".into(), latex: a.transpose().latex(!self.decimal) });
        Ok(())
    }

    fn vectors(&self, v: &mut Vec<Row>) -> Res<()> {
        v.push(self.grid(&["Vct A", "Vct B"]));
        let c = self.ctx();
        let (a, b) = (c.mats.get("VctA"), c.mats.get("VctB"));
        let mut out = |l: &str, latex: String| v.push(Row::Out { label: l.into(), latex });
        let e = !self.decimal;
        if let Some(a) = a {
            out("Length of A", a.size()?.latex(e));
        }
        if let Some(b) = b {
            out("Length of B", b.size()?.latex(e));
        }
        if let (Some(a), Some(b)) = (a, b) {
            let dot = a.dot(b)?;
            out("Scalar product", dot.latex(e));
            out("Vector product", a.cross(b)?.latex(e));
            let size = a.size()?.mul(&b.size()?);
            if !size.is_zero() {
                let t = (dot.re / size.re).clamp(-1.0, 1.0).acos();
                out("Angle between them", if self.deg { format!("{}\\degree", decimal(t.to_degrees())) } else { Num::about(t).latex(e) });
            }
        }
        Ok(())
    }
}

/// Units upright, with a small gap before each.
fn units(u: &str) -> String {
    u.split(' ').map(|w| { let (n, p) = w.split_at(w.find('^').unwrap_or(w.len())); format!("\\,\\mathrm{{{n}}}{p}") }).collect()
}

/// Every root of a polynomial with real or complex coefficients, highest power first.
fn roots(c: &[Num]) -> Res<Vec<Num>> {
    if c.len() == 3 {
        let four = Num::int(4);
        let d = c[1].mul(&c[1]).sub(&four.mul(&c[0]).mul(&c[2])).sqrt();
        let two = c[0].mul(&Num::int(2));
        return Ok(vec![d.sub(&c[1]).div(&two)?, c[1].neg().sub(&d).div(&two)?]);
    }
    let n = c.len() - 1;
    let c: Vec<Num> = c.iter().map(|x| x.div(&c[0])).collect::<Res<_>>()?;
    // take out whole number and simple fraction roots exactly
    if c.iter().all(|x| x.is_real() && x.ex.is_some()) {
        for d in 1..=12i128 {
            for p in 0..=240i128 {
                for s in [1, -1] {
                    let r = Num::int(p * s).div(&Num::int(d))?;
                    let v = c.iter().fold(Num::int(0), |a, k| a.mul(&r).add(k));
                    if v.is_zero() && v.ex.is_some() {
                        let mut q = vec![c[0].clone()];
                        for k in &c[1..n] {
                            q.push(q[q.len() - 1].mul(&r).add(k));
                        }
                        let mut out = vec![r];
                        out.extend(roots(&q)?);
                        return Ok(out);
                    }
                }
            }
        }
    }
    let given = c.clone();
    // Durand–Kerner, all roots at once
    let plain = |x: &Num| Num { re: x.re, im: x.im, ex: None };
    let c: Vec<Num> = c.iter().map(plain).collect();
    let size = 1.0 + c.iter().map(Num::abs).fold(0.0, f64::max);
    let mut z: Vec<Num> = (0..n).map(|k| { let t = 0.4 + std::f64::consts::TAU * k as f64 / n as f64; Num { re: size * 0.5 * t.cos(), im: size * 0.5 * t.sin(), ex: None } }).collect();
    for _ in 0..500 {
        let mut most = 0f64;
        for i in 0..n {
            let v = c.iter().fold(Num::real(0.0), |a, k| a.mul(&z[i]).add(k));
            let d = (0..n).filter(|j| *j != i).fold(Num::real(1.0), |a, j| a.mul(&z[i].sub(&z[j])));
            if d.is_zero() {
                continue;
            }
            let step = v.div(&d)?;
            most = most.max(step.abs());
            z[i] = z[i].sub(&step);
        }
        if most < 1e-15 * size {
            break;
        }
    }
    for r in &mut z {
        // a tidy exact number, if putting it back in the equation gives exactly 0.
        // Repeated roots are found less precisely, so they need the wider search
        let tidy = [1e-12, 1e-9, 1e-6].iter().find_map(|t| {
            let e = Exact::within(r.re, *t).zip(Exact::within(r.im, *t))?;
            let e = Num::exact(e.0).add(&Num::exact(e.1).mul(&Num::i()));
            let v = given.iter().fold(Num::int(0), |a, k| a.mul(&e).add(k));
            (v.is_zero() && v.ex.is_some()).then_some(e)
        });
        if let Some(e) = tidy {
            *r = e;
            continue;
        }
        if r.im.abs() < 1e-7 * (1.0 + r.re.abs()) {
            *r = Num::about(r.re);
        }
    }
    z.sort_by(|a, b| (!a.is_real()).cmp(&!b.is_real()).then(a.re.total_cmp(&b.re)).then(b.im.total_cmp(&a.im)));
    Ok(z)
}

fn bisect(f: &mut dyn FnMut(f64) -> f64, mut a: f64, mut b: f64) -> f64 {
    let up = f(a) < 0.0;
    for _ in 0..100 {
        let m = (a + b) / 2.0;
        if m == a || m == b {
            break;
        }
        if (f(m) < 0.0) == up { a = m } else { b = m }
    }
    if f(a).abs() < f(b).abs() { a } else { b }
}

/// Looks outwards from a starting value for a change of sign, then for a touching root.
fn solve(f: &mut dyn FnMut(f64) -> f64, near: f64) -> Option<f64> {
    if f(near) == 0.0 {
        return Some(near);
    }
    let mut h = 0.05;
    let (mut l, mut r) = (near, near);
    let (mut fl, mut fr) = (f(l), f(r));
    while h < 1e6 {
        let (l2, r2) = (l - h, r + h);
        let (gl, gr) = (f(l2), f(r2));
        for (a, b, fa, fb) in [(r, r2, fr, gr), (l2, l, gl, fl)] {
            if fa.is_finite() && fb.is_finite() && fa.signum() != fb.signum() {
                let x = bisect(f, a, b);
                if f(x).abs() < 1e-6 * (1.0 + fa.abs().min(fb.abs())) {
                    return Some(x);
                }
            }
        }
        (l, r, fl, fr) = (l2, r2, gl, gr);
        h *= 1.12;
    }
    // Newton's method finds roots where the curve only touches the axis
    let mut x = near;
    for _ in 0..200 {
        let y = f(x);
        if y.abs() < 1e-14 {
            return Some(x);
        }
        let d = super::eval::derivative(f, x).ok()?;
        if d == 0.0 {
            return None;
        }
        x -= y / d;
    }
    (f(x).abs() < 1e-10).then_some(x)
}

pub(super) fn crossings(xs: &[f64], ys: &[f64], f: &mut dyn FnMut(f64) -> f64, tall: f64) -> Vec<f64> {
    let mut out: Vec<f64> = vec![];
    for i in 0..xs.len() {
        let x = if ys[i] == 0.0 {
            Some(xs[i])
        } else if i > 0 && ys[i - 1] != 0.0 && ys[i].is_finite() && ys[i - 1].is_finite() && ys[i].signum() != ys[i - 1].signum() {
            // a jump through 0, as at an asymptote, isn't a root
            Some(bisect(f, xs[i - 1], xs[i])).filter(|x| f(*x).abs() < 1e-6 * (1.0 + tall))
        } else {
            None
        };
        if let Some(x) = x {
            out.push(x);
        }
    }
    // a curve lying along the axis doesn't have separate roots
    if out.len() > xs.len() / 4 { vec![] } else { out }
}

/// Peaks and troughs, corners included.
pub(super) fn turning(xs: &[f64], ys: &[f64], f: &mut dyn FnMut(f64) -> f64) -> Vec<f64> {
    let mut out: Vec<f64> = vec![];
    for i in 1..xs.len() - 1 {
        let (a, b, c) = (ys[i - 1], ys[i], ys[i + 1]);
        let top = b > a && b >= c;
        let low = b < a && b <= c;
        if !(a.is_finite() && b.is_finite() && c.is_finite()) || !(top || low) {
            continue;
        }
        let mut slope = |x: f64| super::eval::derivative(f, x).unwrap_or(f64::NAN);
        let (l, r) = (slope(xs[i - 1]), slope(xs[i + 1]));
        if l.is_finite() && r.is_finite() && l.signum() != r.signum() {
            let x = bisect(&mut slope, xs[i - 1], xs[i + 1]);
            if slope(x).abs() < 1e-4 * (1.0 + l.abs() + r.abs()) {
                out.push(x);
                continue;
            }
        }
        // a corner, as in |x|, has no gradient to go by
        let (mut l, mut r) = (xs[i - 1], xs[i + 1]);
        for _ in 0..110 {
            let (p, q) = (l + (r - l) * 0.382, l + (r - l) * 0.618);
            if (f(p) > f(q)) == top { r = q } else { l = p }
        }
        let x = (l + r) / 2.0;
        let y = f(x);
        let step = 1e-8 * (1.0 + x.abs());
        let calm = (f(x - step) - y).abs().max((f(x + step) - y).abs()) < 1e-3 * (1.0 + y.abs().min(1.0));
        // near an asymptote it runs away instead of settling
        if calm && (y - b).abs() <= 2.0 * (b - a).abs().max((b - c).abs()) {
            out.push(x);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_power_of_a_power_is_drawn_as_it_is_worked_out() {
        for (keys, drawn, answer) in [
            ("2 pow 3 right ²", "(2^{3})^{2}", "64"),
            ("1 2 ² ²", "(12^{2})^{2}", "20736"),
            ("5 + 2 ² ² ²", "5+((2^{2})^{2})^{2}", "261"),
            ("( 1 + 1 ) ² ³", "((1+1)^{2})^{3}", "64"),
            ("2 pow 3 ²", "2^{3^{2}}", "512"),
            ("4 × 3 ²", r"4\times 3^{2}", "36"),
        ] {
            let mut c = Calc::default();
            for k in keys.split(' ') { c.press(k); }
            let row = c.screen().into_iter().find_map(|r| match r { Row::Input { latex, .. } => Some(latex.replace(r"\caret ", "")), _ => None }).unwrap();
            assert_eq!(row, drawn, "{keys}");
            c.press("exe");
            assert_eq!(c.screen().into_iter().rev().find_map(|r| match r { Row::Past { result, .. } => Some(result), _ => None }).unwrap(), answer, "{keys}");
        }
    }


    fn keys(c: &mut Calc, s: &str) {
        for k in s.split(' ') {
            c.press(k);
        }
    }
    fn outs(c: &Calc) -> Vec<(String, String)> {
        c.screen().into_iter().filter_map(|r| match r { Row::Out { label, latex } => Some((label, latex)), Row::Error { text } => Some(("error".into(), text)), _ => None }).collect()
    }
    fn out(c: &Calc, l: &str) -> String {
        outs(c).into_iter().find(|o| o.0.contains(l)).unwrap_or_else(|| panic!("no {l} in {:?}", outs(c))).1
    }
    fn fill(c: &mut Calc, vals: &[(&str, &str)]) {
        for (id, k) in vals {
            c.tap(id);
            assert_eq!(c.now(), *id);
            keys(c, k);
        }
    }
    fn last(c: &Calc) -> String {
        c.screen().into_iter().rev().find_map(|r| match r { Row::Past { result, .. } => Some(result), _ => None }).unwrap()
    }
    fn after(k: &str) -> String {
        let mut c = Calc::default();
        keys(&mut c, k);
        last(&c)
    }

    #[test]
    fn the_keys_are_where_the_real_ones_are() {
        // rows and columns from the key codes Casio gives for Python's getkey()
        let at = |code: usize| KEYS[code / 10 - 1][code % 10 - 1].id;
        for (code, id) in [(14, "up"), (21, "settings"), (23, "left"), (24, "ok"), (25, "right"), (34, "down"), (61, "7"), (62, "8"), (63, "9"), (71, "4"), (72, "5"), (73, "6"), (81, "1"), (82, "2"), (83, "3"), (91, "0"), (95, "exe")] {
            assert_eq!(at(code), id);
        }
        assert_eq!(KEYS.iter().map(|r| r.len()).collect::<Vec<_>>(), [6, 6, 6, 6, 6, 5, 5, 5, 5]);
        let letters: String = KEYS.iter().flat_map(|r| r.iter()).map(|k| k.alpha).filter(|a| a.len() == 1).collect();
        assert_eq!(letters, ('A'..='Z').collect::<String>());
    }

    #[test]
    fn worked_examples_from_the_manual() {
        assert_eq!(after("7 × 8 − 4 × 5 exe"), "36");
        assert_eq!(after("shift − 8 × 7 − shift − 6 exe"), "-50");
        assert_eq!(after("2 frac 3 right + shift frac 1 right 1 down 2 exe"), "\\frac{13}{6}");
        assert_eq!(after("4 × 2 exe sqrt alpha format exe"), "2\\sqrt{2}");
        assert_eq!(after("5 × 3 exe × 4 exe"), "60");
        // 5 → A, then B + A over B − A
        let mut c = Calc::default();
        keys(&mut c, "5 shift x alpha x exe 7 shift x alpha frac exe frac alpha frac + alpha x down alpha frac − alpha x exe");
        assert_eq!(last(&c), "6");
        // standard, decimal, standard
        keys(&mut c, "sqrt 2 right × 3 exe");
        assert_eq!(last(&c), "3\\sqrt{2}");
        c.press("format");
        assert_eq!(last(&c), "4.242640687");
        c.press("format");
        assert_eq!(last(&c), "3\\sqrt{2}");
        // ≈ gives a decimal straight away
        assert_eq!(after("1 frac 4 shift exe"), "0.25");
        assert_eq!(after("5 frac 2 exe shift format 2"), "2\\frac{1}{2}");
        assert_eq!(after("2 . 5 exe shift format 3"), "\\text{2°30′0″}");
        assert_eq!(after("1 2 3 4 5 exe shift format 4"), "12.345\\times 10^{3}");
    }

    /// What the manual says about how answers are displayed.
    #[test]
    fn answers_are_shown_like_the_real_one() {
        // Norm1 is what a new one is set to
        assert_eq!(after("0 . 0 0 5 shift exe"), "5\\times 10^{-3}");
        assert_eq!(after("0 . 0 1 shift exe"), "0.01");
        assert_eq!(after("settings 3 4 clear 0 . 0 0 5 shift exe"), "0.005");
        // a fraction that needs more than ten places turns into a decimal
        assert_eq!(after("shift frac 1 right 1 down 1 2 3 4 5 6 exe"), "\\frac{123457}{123456}");
        assert_eq!(after("shift frac 1 right 1 down 1 2 3 4 5 6 7 exe"), "1.00000081");
        // surds: a below 100, b below 1000, and two terms at most
        assert_eq!(after("1 0 sqrt 2 right + 1 5 × 3 sqrt 3 exe"), "10\\sqrt{2}+45\\sqrt{3}");
        assert_eq!(after("9 9 sqrt 9 9 9 exe"), "297\\sqrt{111}".replace("297\\sqrt{111}", "3129.089165"));
        assert_eq!(after("1 0 0 0 sqrt 2 exe"), "1414.213562");
        assert_eq!(after("sqrt 2 right + sqrt 3 right + sqrt 5 exe"), "5.382332347");
        // but nothing is lost by it
        assert_eq!(after("1 0 0 0 sqrt 2 exe ÷ 1 0 0 0 exe"), "\\sqrt{2}");
        let mut c = Calc::default();
        keys(&mut c, "1 ÷ 3 shift exe settings 3 1 4");
        assert_eq!(c.menu().unwrap().title, "Settings");
        assert_eq!(c.display().0, "Fix3");
        assert_eq!(last(&c), "0.333", "answers already there change too");
        keys(&mut c, "settings settings 3 2 3");
        assert_eq!((c.display().0.as_str(), last(&c).as_str()), ("Sci3", "3.33\\times 10^{-1}"));
        keys(&mut c, "settings settings 3 3 settings settings 4 2 clear 5 frac 2 exe");
        assert_eq!(last(&c), "2\\frac{1}{2}");
        keys(&mut c, "shift format 2");
        assert_eq!(last(&c), "\\frac{5}{2}");
        // every ENG moves the point another three places
        keys(&mut c, "1 2 3 4 5 exe shift format 4 shift format 4");
        assert_eq!(last(&c), "12345\\times 10^{0}");
        keys(&mut c, "shift format 5 shift format 5");
        assert_eq!(last(&c), "0.012345\\times 10^{6}");
        keys(&mut c, "9 sci 9 9 right × 1 2 exe");
        assert!(matches!(c.screen().last(), Some(Row::Error { text }) if text.starts_with("Math ERROR")));
        // the example in the manual
        keys(&mut c, "clear 6 1 2 2 6 0 0 1 exe tools 4");
        assert!(matches!(c.screen().last(), Some(Row::Text { text }) if text.contains('=')), "{:?}", c.screen().last());
        keys(&mut c, "3 6 0 exe tools 4");
        assert_eq!(c.note, "$360=2^{3}\\times 3^{2}\\times 5$");
        show_as(Show::Norm2, false);
    }

    #[test]
    fn inserting_and_copying_like_the_real_one() {
        // the manual's example: 1+7/6 becomes 1+√(7/6)
        assert_eq!(after("1 + frac 7 right 6 left left left left shift del sqrt exe"), "\\frac{6+\\sqrt{42}}{6}");
        assert_eq!(after("7 6 left left shift del sqrt right + 1 exe"), "1+2\\sqrt{19}");
        assert_eq!(after("7 left shift del frac 2 exe"), "\\frac{7}{2}");
        assert_eq!(after("8 left shift del shift sqrt 3 exe"), "2");
        assert_eq!(after("( 1 + 3 ) left left left left left shift del sqrt exe"), "2");
        assert_eq!(after("0 left shift del cos( + 1 exe"), "2");
        assert_eq!(after("0 left shift del exp exe"), "1");
        // it only lasts for one key, and does nothing with nothing to go around
        let mut c = Calc::default();
        keys(&mut c, "7 left shift del");
        assert_eq!(c.mode(), "INS");
        keys(&mut c, "right sqrt 4 exe");
        assert_eq!((c.mode(), last(&c).as_str()), ("", "14"));
        // CLIP, highlight, OK, then Copy or Cut
        keys(&mut c, "1 + 2 3 shift 0 left left");
        assert_eq!(c.mode(), "CLIP");
        assert!(c.field("c").latex(true).contains("\\picked{23}"), "{}", c.field("c").latex(true));
        keys(&mut c, "ok 1 right right × shift . exe");
        assert_eq!(c.mode(), "");
        assert_eq!(last(&c), "530", "{:?}", c.past.last().unwrap().typed);
        keys(&mut c, "5 + sqrt 9 right shift 0 left ok 2 shift . shift . exe");
        assert_eq!(last(&c), "14");
        keys(&mut c, "1 2 shift 0 left back 3 exe");
        assert_eq!(last(&c), "132");
        // clipping carries on into a fraction's own line only
        keys(&mut c, "frac 1 2 shift 0 left left left left ok 1 down 4 exe");
        assert_eq!(last(&c), "3");
    }

    #[test]
    fn functions_can_be_used_anywhere() {
        let mut c = Calc::default();
        // y1 = 3x² and y2 = x + 1
        keys(&mut c, "home 5 down 3 x ² exe x + 1 exe home 1");
        keys(&mut c, "vars 2 1 ( 1 0 ) exe");
        assert_eq!(last(&c), "300", "{:?}", c.screen());
        keys(&mut c, "vars 2 1 ( vars 2 2 ( 4 ) ) + 1 exe");
        assert_eq!(last(&c), "76");
        // on its own it uses what x is now
        keys(&mut c, "2 shift x x exe vars 2 1 exe");
        assert_eq!(last(&c), "12");
        keys(&mut c, "vars 2 3 exe");
        assert!(matches!(c.screen().last(), Some(Row::Error { text }) if text.starts_with("y3 is empty")));
        // y3 = y3 can never be worked out, but must not hang
        keys(&mut c, "home 5");
        let mut own = Editor::default();
        own.row.push(Item::Tok("y3".into()));
        c.fields.insert("y3".into(), own);
        keys(&mut c, "home 1 clear vars 2 3 exe");
        assert!(matches!(c.screen().last(), Some(Row::Error { text }) if text.contains("five deep")));
    }

    #[test]
    fn matrices_typed_in_place() {
        // the manual's example, with TOOLS, m×n, then rows and columns
        assert_eq!(after("tools 1 2 2 1 right 3 right 2 right 4 right + tools 1 2 2 2 right 6 right 4 right 8 exe"), "\\begin{pmatrix}3 & 9 \\\\ 6 & 12\\end{pmatrix}");
        assert_eq!(after("tools 1 2 2 1 right 2 down 4 left left 3 right right right ² exe"), "\\begin{pmatrix}7 & 10 \\\\ 15 & 22\\end{pmatrix}");
        assert_eq!(after("tools 1 2 2 1 right 2 right 3 right 4 right × tools 1 2 1 5 down 6 exe"), "\\begin{pmatrix}17 \\\\ 39\\end{pmatrix}");
        let c = after("tools 1 2 2 4 right 0 right 0 right 2 right catalog 6 4 exe");
        assert_eq!(c, "\\begin{pmatrix}\\frac{1}{4} & 0 \\\\ 0 & \\frac{1}{2}\\end{pmatrix}");
        let mut c = Calc::default();
        keys(&mut c, "tools 1 2 2 1 exe");
        assert!(matches!(c.screen().last(), Some(Row::Error { .. })), "an empty cell is a mistake");
    }

    #[test]
    fn calculate_like_the_real_one() {
        let mut c = Calc::default();
        keys(&mut c, "sqrt 7 2 exe ² exe");
        assert_eq!(last(&c), "72");
        // SHIFT and ALPHA only last for one key, and A-LOCK until ALPHA
        keys(&mut c, "shift 7 ÷ 6 exe sin( alpha format ) exe");
        assert_eq!(last(&c), "\\frac{1}{2}");
        keys(&mut c, "shift alpha x");
        assert!(c.lights().1);
        keys(&mut c, "alpha clear");
        assert!(!c.lights().1);
        keys(&mut c, "1 ÷ 0 exe");
        assert!(matches!(c.screen().last(), Some(Row::Error { .. })));
        let mut kept: Calc = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
        assert_eq!(last(&kept), "\\frac{1}{2}");
        // AC clears the line, and then the tab
        keys(&mut kept, "clear");
        assert_eq!(kept.past.len(), 4);
        keys(&mut kept, "clear");
        assert!(kept.past.is_empty());
        // polar form, in degrees from the settings menu
        keys(&mut c, "clear settings 1 1 back 2 shift 8 6 0 exe");
        assert_eq!(last(&c), "1+\\sqrt{3}i");
    }

    #[test]
    fn complex_mode_and_conversions() {
        let mut c = Calc::default();
        // a new calculator needs nothing set first
        keys(&mut c, "sqrt neg 9 exe");
        assert_eq!(last(&c), "3i");
        keys(&mut c, "1 + sqrt 3 right shift 9 exe");
        assert_eq!(last(&c), "1+\\sqrt{3}i");
        // Settings, Complex Mode, r∠θ, which steps back to Settings
        keys(&mut c, "settings 2 3");
        assert_eq!(c.menu().unwrap().title, "Settings");
        assert_eq!(c.menu().unwrap().items[1].value, COMPLEX[1]);
        keys(&mut c, "clear 1 + sqrt 3 right shift 9 exe");
        assert_eq!(last(&c), "2\\angle \\frac{\\pi}{3}");
        keys(&mut c, "settings 1 1 clear 1 + shift 9 exe");
        assert_eq!(last(&c), "\\sqrt{2}\\angle 45");
        keys(&mut c, "3 + 4 shift 9 exe format");
        assert_eq!(last(&c), "5\\angle 53.13010235");
        // Real, where only a complex number typed in gives a complex answer
        keys(&mut c, "settings 2 1 clear sqrt neg 9 exe");
        assert!(matches!(c.screen().last(), Some(Row::Error { text }) if text.starts_with("Non-Real ERROR")));
        keys(&mut c, "clear ( 2 + shift 9 ) ² exe");
        assert_eq!(last(&c), "3+4i");
        let kept: Calc = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
        assert_eq!(kept.complex(), Complex::Real);
        // the two commands beat the setting, and carry on from the last answer
        let mut c = Calc::default();
        keys(&mut c, "2 + 2 shift 9 exe catalog 7 8 exe");
        assert_eq!(last(&c), "2\\sqrt{2}\\angle \\frac{\\pi}{4}");
        keys(&mut c, "settings 2 3 clear catalog 7 9 exe");
        assert_eq!(last(&c), "2+2i");
        // a complex answer can be stored, copied and used
        let mut c = Calc::default();
        keys(&mut c, "2 − shift 9 exe up ok down ( shift . ) ² exe");
        assert_eq!(last(&c), "3-4i");
        assert_eq!(c.answer().unwrap().linear(), "3-4i");
        for (typed, want) in [("sqrt 3 right shift 9 − 1", "-1+√(3)i"), ("neg shift 9", "-i"), ("( 1 + sqrt 5 right ) shift 9", "(1+√(5))i"), ("shift 9 ÷ 2", "((1)/(2))i"), ("1 1 shift 9", "11i")] {
            keys(&mut c, &format!("{typed} exe"));
            assert_eq!(c.answer().unwrap().linear(), want, "{typed}");
            let was = last(&c);
            let row = c.answer().unwrap().row;
            let v = c.line(&row).unwrap();
            assert_eq!(v.latex(true), was, "{typed} copied back");
        }
    }

    #[test]
    fn complex_roots() {
        let find = |c: &[i128]| roots(&c.iter().map(|n| Num::int(*n)).collect::<Vec<_>>()).unwrap().iter().map(|r| r.latex(true)).collect::<Vec<_>>();
        assert_eq!(find(&[1, -4, 13]), ["2+3i", "2-3i"]);
        assert_eq!(find(&[1, 0, 0, -1]), ["1", "-\\frac{1}{2}+\\frac{\\sqrt{3}}{2}i", "-\\frac{1}{2}-\\frac{\\sqrt{3}}{2}i"]);
        // (x² − 4x + 5)(x² − 2x + 10), as in Core Pure
        assert_eq!(find(&[1, -6, 23, -50, 50]), ["1+3i", "1-3i", "2+i", "2-i"]);
        assert_eq!(find(&[1, 0, 5, 0, 4]), ["2i", "i", "-i", "-2i"]);
        // (x² + 1)², where the roots are repeated
        assert_eq!(find(&[1, 0, 2, 0, 1]), ["i", "i", "-i", "-i"]);
        // z⁴ = −16 and z³ = 8i
        assert_eq!(find(&[1, 0, 0, 0, 16]), ["-\\sqrt{2}+\\sqrt{2}i", "-\\sqrt{2}-\\sqrt{2}i", "\\sqrt{2}+\\sqrt{2}i", "\\sqrt{2}-\\sqrt{2}i"]);
        let mut z3 = roots(&[Num::int(1), Num::int(0), Num::int(0), Num::int(-8).mul(&Num::i())]).unwrap().iter().map(|r| r.latex(true)).collect::<Vec<_>>();
        z3.sort();
        assert_eq!(z3, ["-2i", "-\\sqrt{3}+i", "\\sqrt{3}+i"]);
        // the Equation app follows the setting
        let mut c = Calc::default();
        c.tap("app:5");
        let at = APPS.iter().position(|a| a.name == "Equation").unwrap();
        c.start(at);
        c.picks.insert("type".into(), 1);
        for (i, t) in ["1", "0", "4"].iter().enumerate() {
            c.fields.insert(format!("p{i}"), Editor::of(t));
        }
        c.tab.insert(at, 3);
        let outs = |c: &Calc| c.screen().into_iter().filter_map(|r| if let Row::Out { latex, .. } = r { Some(latex) } else { None }).collect::<Vec<_>>();
        assert_eq!(outs(&c), ["2i", "-2i"]);
        c.picks.insert("complex".into(), 1);
        assert_eq!(outs(&c), ["2\\angle \\frac{\\pi}{2}", "2\\angle -\\frac{\\pi}{2}"]);
        c.picks.insert("complex".into(), 2);
        assert!(outs(&c).is_empty());
        assert!(matches!(c.screen().last(), Some(Row::Text { text }) if text.starts_with("2 of the solutions are not real")));
    }

    #[test]
    fn history_can_be_changed_and_reused() {
        let mut c = Calc::default();
        keys(&mut c, "2 + 3 exe × 1 0 exe up");
        assert_eq!(c.sel, Some((1, true)));
        keys(&mut c, "up up up");
        assert_eq!(c.sel, Some((0, false)));
        // changing the first line works out the second again
        keys(&mut c, "left del 4 exe");
        assert_eq!(last(&c), "60");
        // OK on an answer copies it exactly
        keys(&mut c, "sqrt 1 2 exe up ok down shift . + 1 exe");
        assert_eq!(last(&c), "1+2\\sqrt{3}");
        assert_eq!(c.answer().unwrap().linear(), "1+2√(3)");
        keys(&mut c, "tools 2");
        assert_eq!(c.past.len(), 3);
        c.tap("res:2");
        c.tap("res:2");
        keys(&mut c, "exe");
        assert_eq!(last(&c), "2\\sqrt{3}");
        keys(&mut c, "tools 3");
        assert!(c.past.is_empty());
    }

    #[test]
    fn menus_work_by_number_and_by_arrows() {
        let mut c = Calc::default();
        keys(&mut c, "catalog 3 3");
        assert_eq!(c.field("c").latex(false), "\\text{C}");
        assert!(c.menu().is_none());
        // the last thing used is first in History
        keys(&mut c, "clear 5 catalog 1 ok 2 exe");
        assert_eq!(last(&c), "10");
        keys(&mut c, "catalog down right");
        assert_eq!(c.menu().unwrap().title, "Function Analysis");
        keys(&mut c, "back");
        assert_eq!(c.menu().unwrap().title, "Catalog");
        keys(&mut c, "catalog");
        assert!(c.menu().is_none());
        // ▲ from the top goes to the bottom, and letters jump
        keys(&mut c, "catalog up ok sqrt");
        let m = c.menu().unwrap();
        assert!(m.items[m.at].label.starts_with('C'), "{}", m.items[m.at].label);
        keys(&mut c, "home");
        assert_eq!(c.home(), Some(0));
        keys(&mut c, "right down ok");
        assert_eq!(c.title(), "Equation");
        keys(&mut c, "home 5");
        assert_eq!(c.title(), "Graph&Table");
        keys(&mut c, "home x");
        assert_eq!(c.title(), "Equation");
    }

    #[test]
    fn equations_have_exact_roots() {
        // the manual's own examples
        let mut c = Calc::default();
        keys(&mut c, "home x 1 1 2 exe shift − 1 exe 5 exe 1 exe 2 exe 1 0 exe tabr");
        assert_eq!(outs(&c), [("$x$".into(), "4".into()), ("$y$".into(), "3".into())]);
        keys(&mut c, "back back back");
        assert_eq!(c.tabs().1, 0);
        keys(&mut c, "2 ok 1 exe 2 exe shift − 2 exe tabr");
        assert_eq!(outs(&c), [("$x_1$".into(), "-1+\\sqrt{3}".into()), ("$x_2$".into(), "-1-\\sqrt{3}".into())]);
        keys(&mut c, "back");
        fill(&mut c, &[("p1", "clear − 4"), ("p2", "clear 1 3")]);
        c.press("tabr");
        assert_eq!(out(&c, "x_1"), "2+3i");
        keys(&mut c, "back back 2");
        fill(&mut c, &[("p0", "clear 2"), ("p1", "clear − 3"), ("p2", "clear − 1 1"), ("p3", "6")]);
        c.press("tabr");
        let mut r: Vec<String> = outs(&c).into_iter().map(|o| o.1).collect();
        r.sort();
        assert_eq!(r, ["-2", "3", "\\frac{1}{2}"].map(String::from));
        // no unique solution
        keys(&mut c, "back back back 1 1");
        fill(&mut c, &[("s1.0", "clear 4"), ("s1.1", "clear shift − 2")]);
        c.press("tabr");
        assert!(out(&c, "error").contains("unique"));
        // H = VT − ½GT², for V
        keys(&mut c, "home x 3 alpha cos( clear");
        fill(&mut c, &[("sf", "alpha sin( shift ( alpha 2 alpha ÷ − 1 frac 2 right alpha , alpha ÷ ²")]);
        assert_eq!(c.unknowns(), ["H", "V", "T", "G"]);
        fill(&mut c, &[("w.H", "1 4"), ("w.T", "2"), ("w.G", "9 . 8")]);
        c.tap("menu:for");
        keys(&mut c, "2 tabr");
        assert_eq!(out(&c, "V"), "\\frac{84}{5}");
        assert_eq!((out(&c, "Lft"), out(&c, "Rgt")), ("14".into(), "14".into()));
        keys(&mut c, "back clear");
        fill(&mut c, &[("sf", "clear cos( x ) − x"), ("w.x", "1")]);
        c.press("tabr");
        assert_eq!(out(&c, "x"), "0.7390851332");
    }

    #[test]
    fn statistics_and_regression() {
        let mut c = Calc::default();
        keys(&mut c, "home 2 2 exe 4 exe 4 exe 4 exe 5 exe 5 exe 7 exe 9 exe tabr tabr");
        assert_eq!((out(&c, "Mean"), out(&c, "deviation $\\sigma_x")), ("5".into(), "2".into()));
        assert_eq!((out(&c, "Q_1"), out(&c, "Median"), out(&c, "Q_3")), ("4".into(), "4.5".into(), "6".into()));
        keys(&mut c, "back back tools 1 1 exe 2 exe 3 exe 4 exe 5 exe");
        c.tap("d1.0");
        keys(&mut c, "2 exe 4 exe 5 exe 4 exe 5 tabr ok 4 tabr");
        assert_eq!((out(&c, "$b$"), out(&c, "$a$"), out(&c, "S_{xy}")), ("0.6".into(), "2.2".into(), "6".into()));
        assert_eq!(out(&c, "$r$"), "0.7745966692");
        assert_eq!(out(&c, "Residual"), "2.4");
    }

    fn input(c: &Calc, id: &str) -> String {
        c.screen().into_iter().find_map(|r| match r { Row::Input { id: i, latex, .. } if i == id => Some(latex), _ => None }).unwrap_or_else(|| panic!("no {id} in {:?}", c.screen()))
    }

    #[test]
    fn distributions_match_known_values() {
        let mut c = Calc::default();
        // B(10, 0.25): choose it, then x, the parameters, and Execute
        keys(&mut c, "home 3 1 down 2 exe 1 0 exe . 2 5 exe exe");
        assert!(input(&c, "area").starts_with("0.5255928"));
        keys(&mut c, "tools 1 3");
        assert!(input(&c, "area").starts_with("0.75597"));
        keys(&mut c, "back back 4");
        fill(&mut c, &[("mu", "1 0 0"), ("sd", "1 5"), ("x", "1 3 0")]);
        c.press("tabr");
        assert!(input(&c, "area").starts_with("0.02275013"));
        // a new area works back to x
        keys(&mut c, "tools 1 1");
        fill(&mut c, &[("area", ". 9 7 5 exe")]);
        assert!(input(&c, "x").starts_with("129.39945"), "{}", input(&c, "x"));
        assert_eq!(input(&c, "area"), "0.975");
        keys(&mut c, "tools 1 2");
        assert_eq!(c.tabs().1, 1, "Lower and Upper still need filling in");
        fill(&mut c, &[("lo", "8 5"), ("hi", "1 1 5")]);
        c.press("tabr");
        assert!(input(&c, "area").starts_with("0.6826894"));
        fill(&mut c, &[("area", ". 9 5 exe")]);
        assert!(input(&c, "lo").starts_with("70.600540"), "{}", input(&c, "lo"));
        keys(&mut c, "back back 5 tools 1 3");
        fill(&mut c, &[("df", "4"), ("x", "1")]);
        c.press("tabr");
        fill(&mut c, &[("area", ". 0 5 exe")]);
        assert!(input(&c, "x").starts_with("9.48772"));
        // critical values: Po(4.5), 34% at the bottom, then 5% at the top
        keys(&mut c, "back back 2 tools 1 1");
        fill(&mut c, &[("lam", "4 . 5"), ("x", "1")]);
        c.press("tabr");
        fill(&mut c, &[("area", ". 3 4 exe")]);
        assert_eq!(input(&c, "x"), "3");
        assert!(out(&c, "P(X\\le 3)").starts_with("0.3422959"));
        assert!(out(&c, "P(X\\le 2)").starts_with("0.1735780"));
        keys(&mut c, "tools 1 3");
        fill(&mut c, &[("area", ". 0 5 exe")]);
        assert_eq!(input(&c, "x"), "8");
        assert!(out(&c, "P(X\\ge 9)").starts_with("0.0402573"), "{:?}", outs(&c));
        keys(&mut c, "back back 3");
        c.tap("menu:tail");
        keys(&mut c, "4");
        fill(&mut c, &[("p", ". 2"), ("x", "3")]);
        c.press("tabr");
        assert_eq!(out(&c, "P(X=x)"), "0.128");
        keys(&mut c, "tools 1 2");
        fill(&mut c, &[("lo", "2"), ("hi", "3")]);
        c.press("tabr");
        assert_eq!(input(&c, "area"), "0.288");
        // the whole of each picture adds up
        let g = graph(&c);
        assert!((g.bars.iter().map(|b| b.1).sum::<f64>() - 1.0).abs() < 0.01);
        assert_eq!(g.bars.iter().filter(|b| b.2).map(|b| b.0).collect::<Vec<_>>(), [2.0, 3.0]);
    }

    fn graph(c: &Calc) -> Graph {
        c.screen().into_iter().find_map(|r| if let Row::Graph(g) = r { Some(g) } else { None }).unwrap_or_else(|| panic!("no graph: {:?}", c.screen()))
    }
    fn at(c: &Calc) -> String {
        outs(c).pop().unwrap_or_default().1
    }

    #[test]
    fn graphs_find_their_features() {
        let mut c = Calc::default();
        // the function tab, then the view window, then Draw
        keys(&mut c, "home 5 down x ² − 4 x + 1 exe x − 3 tabr");
        assert_eq!(c.now(), "go");
        c.press("ok");
        assert!(outs(&c).is_empty(), "nothing is given away before Graph Solve");
        keys(&mut c, "tools 2 1");
        assert_eq!(at(&c), "x=0.2679491924,\\;y=0");
        c.press("right");
        assert_eq!(at(&c), "x=3.732050808,\\;y=0");
        c.press("right");
        assert_eq!(at(&c), "x=3,\\;y=0", "then the other graph's");
        c.press("back");
        assert_eq!(graph(&c).at, None);
        keys(&mut c, "tools 2 3");
        assert_eq!(at(&c), "x=2,\\;y=-3");
        keys(&mut c, "tools 2 4 right");
        assert_eq!(at(&c), "x=4,\\;y=1");
        keys(&mut c, "tools 2 6");
        assert_eq!(at(&c), "x=0,\\;y=1");
        keys(&mut c, "tools 2 2");
        assert!(at(&c).contains("Not found"));
        // x-Cal and y-Cal, and the area between the graphs
        keys(&mut c, "tools 2 7 6 exe right");
        assert_eq!(at(&c), "x=5,\\;y=6");
        keys(&mut c, "tools 2 8 5 exe");
        assert_eq!(at(&c), "x=5,\\;y=6");
        keys(&mut c, "tools 2 5 2 1 exe 4 exe");
        assert_eq!(at(&c), "-4.5,\\;\\text{area}=4.5");
        keys(&mut c, "tools 3 right down");
        assert_eq!(outs(&c)[0].0, "$y_2$");
        c.press("back");
        // the arrows move the window, + zooms in, and Original puts it back
        let was = graph(&c).x;
        assert_eq!(was, (-6.3, 6.3));
        c.press("right");
        assert!(graph(&c).x.0 > was.0);
        let moved = graph(&c).x;
        c.press("+");
        assert!(graph(&c).x.1 - graph(&c).x.0 < (was.1 - was.0) * 0.6);
        keys(&mut c, "tools 4 4");
        assert_eq!(graph(&c).x, was);
        // the table is the next tab, and then round to the functions
        c.press("tabr");
        let Some(Row::Grid { cells, .. }) = c.screen().pop() else { panic!() };
        assert_eq!(cells[0].iter().map(|x| x.latex.as_str()).collect::<Vec<_>>(), ["1", "-2", "-2"]);
        // no false roots at the asymptotes of tan, and nothing joined across them
        keys(&mut c, "tabr down clear tan( x ) tabr");
        fill(&mut c, &[("xmin", "neg 5"), ("xmax", "5")]);
        c.press("tabr");
        assert_eq!(c.hits_for_tests(1), 3);
        assert_eq!((c.hits_for_tests(2), c.hits_for_tests(3)), (0, 0));
        assert_eq!(graph(&c).curves[0].len(), 5, "tan breaks at its asymptotes");
        // a steep line isn't an asymptote
        keys(&mut c, "tabl clear 1 0 0 0 x tabr ok");
        assert_eq!(graph(&c).curves[0].len(), 1);
        // nothing on the screen offers to find it
        keys(&mut c, "tabl clear x ² + 5 0 tabr ok");
        assert_eq!(c.menu().unwrap().title, "Out of Drawing Range");
        c.press("2");
        let g = graph(&c);
        assert!(g.y.0 < 50.0 && g.y.1 > 50.0);
        // a function switched off isn't drawn
        keys(&mut c, "tabl tools 1 tabr ok");
        assert!(outs(&c)[0].1.contains("Type a function"));
    }

    #[test]
    fn polar_and_parametric() {
        let mut c = Calc::default();
        // r = 1 + cos θ
        keys(&mut c, "home 5 ok 1 2 down 1 + cos( x ) tabr ok");
        assert_eq!(c.field("y1").linear(), "1+cos(θ)");
        keys(&mut c, "tools 3 shift 7 ÷ 2 exe");
        assert_eq!(at(&c), "\\theta=1.570796327,\\;r=1");
        assert!((graph(&c).at.unwrap().1 - 1.0).abs() < 1e-12);
        keys(&mut c, "back back tabl");
        let Some(Row::Grid { head, .. }) = c.screen().pop() else { panic!() };
        assert_eq!(head[0], "$\\theta$");
    }

    #[test]
    fn typing_replaces_what_is_highlighted() {
        let mut c = Calc::default();
        keys(&mut c, "home 3 4 down 1 1 5 exe up 1 3 0");
        assert_eq!(c.field("x").linear(), "130");
        // an arrow or a second tap edits it instead
        keys(&mut c, "exe up left del 5");
        assert_eq!(c.field("x").linear(), "135");
        c.press("exe");
        c.tap("x");
        c.tap("x");
        c.press("0");
        assert_eq!(c.field("x").linear(), "1350");
        keys(&mut c, "exe up del");
        assert!(c.field("x").is_empty());
    }

    /// The questions worked through in Bicen Maths's video on the fx-CG100, pressed as they are there.
    #[test]
    fn the_same_keys_as_the_video() {
        let mut c = Calc::default();
        // 3|2 − x| + 3
        keys(&mut c, "home 5 down 3 catalog 4 3 2 − x right + 3 exe tabr ok");
        keys(&mut c, "up − + tools 2 6");
        assert_eq!(at(&c), "x=0,\\;y=9");
        keys(&mut c, "back tools 2 3");
        assert_eq!(at(&c), "x=2,\\;y=3");
        // where it meets 2x
        keys(&mut c, "back back 2 x exe tabr ok tools 2 4");
        assert_eq!(at(&c), "x=1.8,\\;y=3.6");
        c.press("right");
        assert_eq!(at(&c), "x=3,\\;y=6");
        let g = graph(&c);
        assert!(g.y.0 < 6.0 && g.y.1 > 6.0, "the view follows the point");
        // x = sin t, y = 2 cos 2t
        keys(&mut c, "back back clear up up up ok 1 3 down sin( x exe 2 cos( 2 x exe tabr");
        assert_eq!((c.field("xt1").linear(), c.field("yt1").linear()), ("sin(T".into(), "2cos(2T".into()));
        fill(&mut c, &[("tmax", "2 shift 7")]);
        keys(&mut c, "tabr + tools 3 shift 7 ÷ 3 exe");
        assert_eq!(at(&c), "T=1.047197551,\\;x=0.8660254038,\\;y=-1");
        // the table of 2 tan x, from 0 to π in quarters
        keys(&mut c, "back back clear");
        c.tap("menu:gsetup");
        keys(&mut c, "1 1 down 2 tan( x ) exe");
        c.tap("menu:gsetup");
        keys(&mut c, "3 0 exe shift 7 exe shift 7 ÷ 4 exe back");
        c.tap("go:table");
        let Some(Row::Grid { cells, .. }) = c.screen().pop() else { panic!() };
        assert_eq!(cells.iter().map(|r| r[1].latex.clone()).collect::<Vec<_>>(), ["0", "2", "\\text{ERROR}", "-2", "0"]);
        // ½x⁴ − 7/3 x³ + x² + 3x: turning points, and its integral from 0 to 1
        keys(&mut c, "back clear 1 frac 2 right x pow 4 right − 7 frac 3 right x pow 3 right + x ² + 3 x exe tabr ok − tools 2 2");
        assert!(at(&c).starts_with("x=1,\\;y="), "{}", at(&c));
        keys(&mut c, "tools 2 3");
        assert!(at(&c).starts_with("x=-0.5,"), "{}", at(&c));
        c.press("right");
        assert_eq!(at(&c), "x=3,\\;y=-4.5");
        keys(&mut c, "tools 2 5 1 0 exe 1 exe");
        assert_eq!(at(&c), "1.35");
        assert!(!graph(&c).shade.is_empty());
        // the range of 2 sin x − 3 from 0 to π
        keys(&mut c, "back back clear 2 sin( x ) − 3 exe tabr ok tools 3 0 exe");
        assert_eq!(at(&c), "x=0,\\;y=-3");
        keys(&mut c, "tools 2 2");
        assert!(at(&c).ends_with("y=-1"), "{}", at(&c));
        // simultaneous equations, and a cubic
        keys(&mut c, "home x 1 1 3 exe neg 2 exe 4 exe 2 exe 1 exe 1 1 exe");
        assert_eq!(outs(&c), [("$x$".into(), "\\frac{26}{7}".into()), ("$y$".into(), "\\frac{25}{7}".into())]);
        keys(&mut c, "back back back 2 2 1 exe neg 5 exe neg 5 exe 0 exe");
        assert_eq!(outs(&c).iter().map(|o| o.1.as_str()).collect::<Vec<_>>(), ["\\frac{5+3\\sqrt{5}}{2}", "0", "\\frac{5-3\\sqrt{5}}{2}"]);
        // an integral, a derivative and a sum, each typed before its limits
        keys(&mut c, "home 1 catalog 2 3 x ² right 1 right 3 exe");
        assert_eq!(last(&c), "\\frac{26}{3}");
        keys(&mut c, "catalog 2 1 x ² right 3 exe");
        assert_eq!(last(&c), "6");
        keys(&mut c, "catalog 2 4 2 x + 3 right 1 right 1 0 exe");
        assert_eq!(last(&c), "140");
        keys(&mut c, "catalog 2 2 x pow 3 right right 2 exe");
        assert_eq!(last(&c), "12");
        // letters
        keys(&mut c, "1 shift x alpha x exe neg 2 shift x alpha frac exe 3 shift x alpha sqrt exe alpha frac × alpha sqrt exe");
        assert_eq!(last(&c), "-6");
        // SolveN, in degrees and then exactly in radians
        keys(&mut c, "settings 1 1 clear catalog 2 5 sin( 2 x − 3 ) shift ( . 5 , x , neg 1 8 0 , 1 8 0 ) exe format");
        assert_eq!(last(&c), r"\left\{-163.5,\;-103.5,\;16.5,\;76.5\right\}");
        keys(&mut c, "settings 1 2 clear catalog 2 5 cos( 2 x ) shift ( . 5 , x , 0 , shift 7 ) exe");
        assert_eq!(last(&c), r"\left\{\frac{\pi}{6},\;\frac{5\pi}{6}\right\}");
        // 5 choose 3
        keys(&mut c, "5 catalog 3 3 3 exe");
        assert_eq!(last(&c), "10");
        // B(40, 0.2)
        keys(&mut c, "home 3 ok down 1 0 exe 4 0 exe . 2 exe tabr");
        assert!(input(&c, "area").starts_with("0.839"));
        keys(&mut c, "back up up up up ok 2 down 4 exe 7 exe tabr");
        assert!(input(&c, "area").starts_with("0.40868"), "{}", input(&c, "area"));
        keys(&mut c, "tools 1 4 4 exe tabr");
        assert!(out(&c, "X=x").starts_with("0.04745"));
        keys(&mut c, "tools 1 3 6 exe");
        assert!(input(&c, "area").starts_with("0.838") || input(&c, "area").starts_with("0.839"));
        // N(120, 5²), then a from P(Y < a) = 0.2 and b from P(Y > b) = 0.15
        keys(&mut c, "home 3 4");
        c.tap("menu:tail");
        keys(&mut c, "1 down 1 1 5 exe 1 2 0 exe 5 exe tabr");
        assert!(input(&c, "area").starts_with("0.1586"));
        keys(&mut c, "down . 2 exe");
        assert!(input(&c, "x").starts_with("115.7918"));
        keys(&mut c, "tools 1 3");
        fill(&mut c, &[("area", ". 1 5 exe")]);
        assert!(input(&c, "x").starts_with("125.1821"));
        // a frequency table, and then r
        keys(&mut c, "home 2 2 . 5 exe 3 . 5 exe 4 . 5 exe");
        c.tap("d1.0");
        keys(&mut c, "8 exe 1 6 exe 3 exe tabr");
        c.tap("menu:freq");
        keys(&mut c, "3 tabr");
        assert_eq!((out(&c, "Mean"), out(&c, "sigma_x$"), out(&c, "$n$")), ("3.314814815".into(), "0.6108304631".into(), "27".into()));
        keys(&mut c, "back back tools 1 1 exe 3 exe 4 exe 6 exe 7 exe");
        c.tap("d1.0");
        keys(&mut c, "2 . 4 exe 5 exe 6 exe 1 exe 1 0 exe tabr");
        c.tap("menu:stat");
        c.press("3");
        c.tap("menu:freq");
        keys(&mut c, "1 tabr");
        assert!(out(&c, "$r$").starts_with("0.4478"), "{:?}", outs(&c));
    }

    #[test]
    fn matrices_and_vectors() {
        let mut c = Calc::default();
        keys(&mut c, "tabr tabr down ok 5 down 1 exe 2 exe 3 exe 4");
        assert_eq!(out(&c, "Determinant"), "-2");
        keys(&mut c, "tabr catalog 6 1 ² exe");
        assert_eq!(last(&c), "\\begin{pmatrix}7 & 10 \\\\ 15 & 22\\end{pmatrix}");
        keys(&mut c, "tabr 1 exe 2 exe 2 exe 3 exe 0 exe 4");
        assert_eq!((out(&c, "Length of A"), out(&c, "Scalar")), ("3".into(), "11".into()));
    }

    /// Everything typeset, on the screen and in every menu.
    fn shown(c: &Calc) -> Vec<String> {
        let mut v: Vec<String> = c.menu().map_or(vec![], |m| m.items.into_iter().map(|o| o.latex).collect());
        for r in c.screen() {
            match r {
                Row::Input { latex, .. } | Row::Item { latex, .. } | Row::Out { latex, .. } => v.push(latex),
                Row::Past { latex, result, .. } => v.extend([latex, result]),
                Row::Grid { cells, .. } => v.extend(cells.into_iter().flatten().map(|c| c.latex)),
                _ => {}
            }
        }
        v
    }

    #[test]
    fn shift_ac_turns_it_off() {
        let mut c = Calc::default();
        for k in ["home", "exe", "2", "+", "3", "tools", "shift", "clear"] {
            c.press(k);
        }
        assert!(c.off && c.menus.is_empty() && !c.shift);
        // what was typed is still there, and AC alone doesn't turn it off
        assert_eq!(typed(&c.field("c")), true);
        c.off = false;
        c.press("clear");
        assert!(!c.off && !typed(&c.field("c")));
    }

    #[test]
    fn every_key_and_menu_everywhere() {
        let check = |c: &Calc, what: &str| {
            for l in shown(c) {
                let mut e = vec![];
                crate::tex::parse(&l, &mut e);
                assert!(e.is_empty(), "{what}: {l}: {e:?}");
            }
        };
        let mut starts = vec![];
        for (app, a) in APPS.iter().enumerate() {
            for tab in 0..4 {
                let mut c = Calc::default();
                c.tap(&format!("app:{app}"));
                assert_eq!(c.title(), a.name);
                c.tap(&format!("tab:{tab}"));
                starts.push(c);
            }
        }
        let menus = ["settings", "catalog", "vars", "tools", "forms"];
        for c in &starts {
            for m in ["", "shift", "alpha"] {
                for k in KEYS.iter().flat_map(|r| r.iter()) {
                    let mut c = c.clone();
                    if !m.is_empty() {
                        c.press(m);
                    }
                    c.press(k.id);
                    check(&c, k.id);
                    // and one more on top, which must never break it
                    for k2 in ["ok", "down", "back", "tabr", "clear", "7", "del"] {
                        let mut c = c.clone();
                        c.press(k2);
                        check(&c, k2);
                    }
                }
            }
            for m in menus {
                let mut c = c.clone();
                c.press(m);
                let n = c.menu().map_or(0, |m| m.items.len());
                for i in 0..n {
                    let mut c = c.clone();
                    c.tap(&format!("m:{i}"));
                    check(&c, m);
                    for j in 0..c.menu().map_or(0, |m| m.items.len()) {
                        let mut c = c.clone();
                        c.tap(&format!("m:{j}"));
                        check(&c, m);
                    }
                }
            }
        }
    }
}
