//! The calculator itself: keys go in, and what is on the screen comes out.
//! The keys, tabs and menus follow the fx-CG100, so that what is learnt on one
//! works on the other. The pages only draw what this returns.

use super::constants::CONSTANTS;
use super::dist;
use super::edit::{Editor, Item, Kind, Row as Line};
use super::eval::{Ctx, Val};
use super::num::{Mat, Num, Res, Saved, decimal, err};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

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
    &[k("7", "7", "π", "π", "M"), k("8", "8", "∠", "∠", "N"), k("9", "9", "i", "i", "O"), p("del", "Delete"), p("clear", "AC")],
    &[k("4", "4", "", "", "P"), k("5", "5", "", "", "Q"), k("6", "6", "", "", "R"), k("×", "×", "", "", "S"), k("÷", "÷", "", "", "T")],
    &[k("1", "1", "", "", "U"), k("2", "2", "", "", "V"), k("3", "3", "", "", "W"), k("+", "+", "", "", "X"), k("−", "−", "neg", "(−)", "Y")],
    &[k("0", "0", "", "", "Z"), k(".", ".", "paste", "PASTE", ""), p("sci", "×10ˣ"), k("format", "FORMAT", "forms", "≡", "Ans"), k("exe", "EXE", "near", "≈", "")],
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
    pub points: Vec<(f64, f64)>,
    /// Where the pointer is while tracing or solving.
    pub at: Option<(f64, f64)>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "row", rename_all = "lowercase")]
pub enum Row {
    Text { text: String },
    Error { text: String },
    Input { id: String, label: String, latex: String, focus: bool },
    /// A line that is chosen, not typed in: `more` opens a menu.
    Item { id: String, key: String, label: String, value: String, latex: String, focus: bool, more: bool },
    Go { label: String, focus: bool },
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
    #[serde(skip)]
    scroll: i32,
}

fn typed(v: &Editor) -> bool {
    !v.is_empty()
}
fn is_entry(id: &str) -> bool {
    !id.is_empty() && id != "go" && !id.starts_with("menu:") && !id.starts_with("pick:")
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
        return None;
    }
    let Some(terms) = n.ex.as_ref().map(|e| e.0.terms()).filter(|t| t.iter().all(|t| t.3 >= 0)) else { return Some(toks(&crate::fmt::plain(n.re))) };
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
    ("Function Analysis", &[("Derivative", "diff"), ("Integration", "int"), ("Summation", "sum")]),
    ("Probability", &[("Factorial", "!"), ("Permutation", "nPr"), ("Combination", "nCr"), ("Random Integer", "ran(")]),
    ("Numeric Calc", &[("GCD", "gcd("), ("LCM", "lcm("), ("Absolute Value", "abs"), ("Integer Part", "int("), ("Round Off", "rnd("), ("Percent", "%")]),
    ("Vector", &[("Vct A", "VctA"), ("Vct B", "VctB"), ("Dot Product", "dot("), ("Cross Product", "cross("), ("Vector Angle", "angle("), ("Unit Vector", "unit("), ("Magnitude", "abs")]),
    ("Matrix", &[("Mat A", "MatA"), ("Mat B", "MatB"), ("Mat C", "MatC"), ("Inverse", "⁻¹"), ("Determinant", "det("), ("Transpose", "trn(")]),
    ("Complex Number", &[("Imaginary Unit", "i"), ("Argument", "arg("), ("Modulus", "abs"), ("Conjugate", "conj("), ("Real Part", "re("), ("Imaginary Part", "im("), ("Polar Form", "∠")]),
    ("Angle", &[("Degrees", "°"), ("Theta", "θ")]),
    ("Hyperbolic Calc", &[("sinh", "sinh("), ("cosh", "cosh("), ("tanh", "tanh("), ("Inverse sinh", "asinh("), ("Inverse cosh", "acosh("), ("Inverse tanh", "atanh(")]),
    ("Reciprocal Trig", &[("sec", "sec("), ("cosec", "cosec("), ("cot", "cot(")]),
    ("Powers and Logs", &[("Cube", "³"), ("Reciprocal", "⁻¹"), ("Constant e", "e"), ("Log to a Base", "logb")]),
];
const TAILS: [&str; 5] = [r"P(X\le x)", r"P(l\le X\le u)", r"P(X\ge x)", "P(X=x)", ""];
/// In the order they are listed, with the number each is stored as.
const DISTRIBUTIONS: [(&str, usize); 5] = [("Binomial", 0), ("Poisson", 2), ("Geometric", 3), ("Normal", 1), ("Chi-squared", 4)];
const STAT_KINDS: [&str; 4] = ["1-Variable", "1-Variable, with frequencies", "2-Variable", "Linear Regression (a+bx)"];
const POLYNOMIALS: [&str; 3] = ["$ax^2+bx+c=0$", "$ax^3+bx^2+cx+d=0$", "$ax^4+bx^3+cx^2+dx+e=0$"];
const SOLVES: [&str; 6] = ["", "Root", "Maximum Value", "Minimum Value", "Y-Intercept", "Intersection"];
const TRACE: usize = 6;
/// How many pieces each curve is drawn in.
const STEPS: usize = 600;

/// A drawn graph, and everything worth pointing at on it.
struct Plot {
    g: Graph,
    found: Vec<(usize, String, f64, f64)>,
    xs: Vec<f64>,
    all: Vec<Vec<f64>>,
    names: Vec<usize>,
}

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
fn put(e: &mut Editor, t: &str) {
    match t {
        "frac" => e.open(Kind::Frac),
        "mixed" => e.open(Kind::Mixed),
        "sqrt" => e.open(Kind::Sqrt),
        "root" => e.open(Kind::Root),
        "pow" => e.open(Kind::Pow),
        "sci" => e.open(Kind::Sci),
        "abs" => e.open(Kind::Abs),
        "int" => e.open(Kind::Int),
        "diff" => e.open(Kind::Diff),
        "sum" => e.open(Kind::Sum),
        "logb" => e.open(Kind::Log),
        "exp" => {
            e.token("e");
            e.open(Kind::Pow);
        }
        "neg" => e.token("−"),
        t => e.token(letter(t)),
    }
}

impl Past {
    fn result(&self) -> String {
        let n = self.val.map(Num::load);
        let special = match (self.form, &n) {
            (2, Some(n)) => mixed(n),
            (3, Some(n)) if n.is_real() => Some(sexagesimal(n.re)),
            (4, Some(n)) if n.is_real() => Some(engineering(n.re)),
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
fn engineering(v: f64) -> String {
    if v == 0.0 {
        return "0".into();
    }
    let mut p = (v.abs().log10() / 3.0).floor() as i32 * 3;
    let mut m = v / 10f64.powi(p);
    if m.abs() >= 999.999_999_95 {
        (p, m) = (p + 3, m / 1000.0);
    }
    format!("{}\\times 10^{{{p}}}", decimal(m))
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
            1 => return list(&["xmin", "xmax", "ymin", "ymax", "go"]),
            2 => return list(&["from", "to", "step", "go"]),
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
            (STATS, 0) => (0..self.stat_rows()).map(|r| (0..2).map(|c| format!("d{c}.{r}")).collect()).collect(),
            (STATS, 1) => list(&["menu:stat", "go"]),
            (DIST, 0) => choices("dist", DISTRIBUTIONS.len()),
            (DIST, 1) => {
                let mut v = list(&["menu:tail"]);
                v.extend(self.dist_ids().iter().map(|s| vec![s.to_string()]));
                v.extend(list(&["go"]));
                v
            }
            (GRAPH, 0) => list(&["menu:gsetup", "y1", "y2", "y3"]),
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
    fn dist_ids(&self) -> Vec<&'static str> {
        let mut v = match self.pick("dist") {
            0 => vec!["n", "p"],
            1 => vec!["mu", "sd"],
            2 => vec!["lam"],
            3 => vec!["p"],
            _ => vec!["df"],
        };
        v.extend(match self.pick("tail") {
            1 => vec!["lo", "hi"],
            4 => vec!["area"],
            _ => vec!["x"],
        });
        v
    }
    fn unknowns(&self) -> Vec<String> {
        let mut v = vec![];
        letters(&self.field("sf").row, &mut v);
        v
    }
    fn stat_rows(&self) -> usize {
        (0..400).rev().find(|r| (0..2).any(|c| typed(&self.field(&format!("d{c}.{r}"))))).map_or(4, |r| (r + 2).max(4))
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
            _ if self.dialog > 0 => "go".into(),
            _ => all.into_iter().next().unwrap_or_default(),
        }
    }
    fn go_to(&mut self, id: String) {
        self.focus.insert(self.place(), id);
    }

    fn ctx(&self) -> Ctx {
        let mut c = Ctx { deg: self.deg, ..Default::default() };
        c.seed.set(self.seed);
        c.vars = self.vars.iter().map(|(k, v)| (k.clone(), Num::load(*v))).collect();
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
        let (name, at) = self.menus.last()?;
        let one = |label: &str, act: &str| Opt { label: label.into(), act: act.into(), ..Default::default() };
        let sub = |label: &str, name: &str, value: &str| Opt { label: label.into(), act: format!("open:{name}"), value: value.into(), more: true, ..Default::default() };
        let tick = |label: &str, k: &str, n: usize| Opt { value: if self.pick(k) == n { "✓" } else { "" }.into(), ..one(label, &format!("set:{k}:{n}")) };
        let typing = |label: &str, t: &str| Opt { latex: sample(t), ..one(label, &format!("put:{t}")) };
        let (title, mut items): (&str, Vec<Opt>) = match name.as_str() {
            "settings" => ("Settings", vec![
                sub("Angle", "angle", if self.deg { "Degree" } else { "Radian" }),
                Opt { value: if self.decimal { "Off" } else { "On" }.into(), ..one("√π Result", "exact") },
            ]),
            "angle" => ("Angle", [("Degree", true), ("Radian", false)].iter().map(|(l, d)| Opt { value: if self.deg == *d { "✓" } else { "" }.into(), ..one(l, if *d { "deg" } else { "rad" }) }).collect()),
            "vars" => ("Variable", vec![sub("Alpha", "alpha", ""), sub("Vector", "c.3", ""), sub("Matrix", "c.4", "")]),
            "alpha" => ("Alpha", std::iter::once("Ans".to_string()).chain(('A'..='Z').map(String::from)).chain(["θ".to_string()]).map(|l| {
                let n = self.vars.get(letter(&l)).map_or(Num::int(0), |s| Num::load(*s));
                Opt { latex: self.show(&n), ..one(&l, &format!("put:{l}")) }
            }).collect()),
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
            "forms" => ("Format", vec![one("Standard ⇄ Decimal", "form:1"), one("Mixed ⇄ Improper Fraction", "form:2"), one("Sexagesimal", "form:3"), one("ENG Notation", "form:4")]),
            "tools" => ("Tools", self.tools().iter().map(|(l, a)| if let Some(m) = a.strip_prefix("open:") { sub(l, m, "") } else { one(l, a) }).collect()),
            "gsolve" => ("Graph Solve", (1..=5).map(|i| one(SOLVES[i], &format!("solve:{i}"))).collect()),
            "zoom" => ("Zoom", vec![one("Zoom Auto", "zoom:auto"), one("Zoom In", "zoom:in"), one("Zoom Out", "zoom:out"), one("Zoom Original", "zoom:all")]),
            "gsetup" => ("Setup", vec![one("View Window", "window"), one("Set Table Domain", "domain")]),
            "stat" => ("Calculate Statistics", STAT_KINDS.iter().enumerate().map(|(i, l)| tick(l, "stat", i)).collect()),
            "tail" => ("Tail", (0..5).filter(|i| *i != 3 || !self.continuous()).map(|i| Opt { latex: TAILS[i].into(), ..tick(if i == 4 { "Inverse" } else { "" }, "tail", i) }).collect()),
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
            (CALC, 0) if self.past.is_empty() => &[],
            (CALC, 0) => &[("Copy Result", "copy"), ("Delete Line", "delline"), ("Delete All", "delall")],
            (CALC, 1) => &[("Delete All", "wipe")],
            (CALC, _) => &[("Matrix", "open:mat"), ("Dimension", "open:dim"), ("Delete All", "wipe")],
            (STATS, 0) => &[("Delete All", "wipe")],
            (STATS, _) => &[("Calculate Statistics", "open:stat")],
            (DIST, 1..) => &[("Tail", "open:tail")],
            (GRAPH, 0) => &[("View Window", "window"), ("Set Table Domain", "domain"), ("Delete All", "wipe")],
            (GRAPH, 1) => &[("Graph Solve", "open:gsolve"), ("Trace", "solve:6"), ("Zoom", "open:zoom"), ("View Window", "window")],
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
        } else if verb == "deg" || verb == "rad" {
            self.menus.pop();
        }
        match verb {
            "put" => {
                if !rest.starts_with("k.") && rest.chars().count() > 0 && !(rest.len() == 1 && rest.chars().all(|c| c.is_ascii_uppercase())) && rest != "Ans" {
                    self.recent.retain(|r| r != rest);
                    self.recent.insert(0, rest.into());
                    self.recent.truncate(10);
                }
                self.insert(rest);
            }
            "set" => {
                if let Some((k, n)) = rest.rsplit_once(':') {
                    self.picks.insert(k.into(), n.parse().unwrap_or(0));
                }
            }
            "size" => {
                let m = self.pick("mat");
                for (k, d) in ["rows", "cols"].iter().zip(rest.bytes()) {
                    self.picks.insert(format!("{k}{m}"), 3 - (d - b'0').clamp(1, 3) as usize);
                }
            }
            "deg" | "rad" => self.deg = verb == "deg",
            "exact" => self.decimal = !self.decimal,
            "form" => self.form(rest.parse().unwrap_or(1)),
            "copy" => self.copy(),
            "delline" => {
                let i = self.sel.map_or(self.past.len().saturating_sub(1), |s| s.0);
                if i < self.past.len() {
                    self.past.remove(i);
                }
                (self.sel, self.editing) = (None, None);
            }
            "delall" => self.forget(),
            "wipe" => {
                for id in self.layout().concat().iter().filter(|i| is_entry(i)) {
                    self.fields.remove(id);
                }
            }
            "window" | "domain" => {
                if verb == "window" {
                    self.tab.insert(GRAPH, 1);
                }
                self.dialog = if verb == "window" { 1 } else { 2 };
                self.focus.remove(&self.place());
            }
            "solve" => {
                self.picks.insert("solve".into(), rest.parse().unwrap_or(0));
                self.picks.insert("nth".into(), if rest == "6" { STEPS / 2 } else { 0 });
                self.picks.insert("curve".into(), 0);
                if self.pointer().is_none() {
                    self.picks.insert("solve".into(), 0);
                    self.error = "There isn’t one in this window".into();
                }
            }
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
        self.picks.insert("solve".into(), 0);
    }
    fn show_tab(&mut self, to: usize) {
        self.close();
        self.tab.insert(self.app(), to);
        // as on the real one, drawing goes by way of the view window
        if (self.app(), to) == (GRAPH, 1) {
            self.dialog = 1;
            self.focus.remove(&901);
        }
    }
    fn turn(&mut self, forward: bool) {
        if self.dialog > 0 {
            if forward {
                self.dialog = 0;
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
            if window {
                self.tab.insert(GRAPH, 0);
            }
        } else if self.pick("solve") > 0 {
            self.picks.insert("solve".into(), 0);
        } else if self.sel.is_some() || self.editing.is_some() {
            (self.sel, self.editing) = (None, None);
        } else if self.tab() > 0 {
            self.show_tab(self.tab() - 1);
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
        }
    }
    /// OK, or a tap, on something highlighted.
    fn activate(&mut self, id: &str) {
        if let Some(m) = id.strip_prefix("menu:") {
            self.go_to(id.into());
            self.open(m);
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
        let down = [STATS * 10, 1].contains(&self.place());
        let order: Vec<String> = if down { (0..2).flat_map(|c| l.iter().map(move |r| r[c].clone())).collect() } else { l.concat() };
        let at = order.iter().position(|i| i == now).unwrap_or(0);
        if self.app() == STATS && self.tab() == 0 && at + 1 >= l.len() && now.starts_with("d0") {
            return;
        }
        self.go_to(order[(at + 1) % order.len()].clone());
    }

    pub fn tap(&mut self, id: &str) {
        self.error.clear();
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
                } else {
                    (self.sel, self.editing) = (Some((n, true)), None);
                }
            }
            _ if self.layout().iter().flatten().any(|i| i == id) => {
                (self.sel, self.editing) = (None, None);
                if is_entry(id) { self.go_to(id.into()) } else { self.activate(id) }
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
        if now == "c" && self.field("c").is_empty() && ["+", "−", "×", "÷", "²", "³", "⁻¹", "pow", "!", "%", "→", "nCr", "nPr", "∠"].contains(&t) && self.vars.contains_key("Ans") {
            // carry on from the last answer
            self.fields.entry("c".into()).or_default().token("Ans");
        }
        put(self.fields.entry(now).or_default(), t);
    }

    pub fn press(&mut self, key: &str) {
        self.error.clear();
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
            "paste" => self.paste(),
            "+" | "−" if (self.app(), self.tab(), self.dialog) == (GRAPH, 1, 0) => self.zoom(if key == "+" { "in" } else { "out" }),
            "del" => {
                let now = self.now();
                if is_entry(&now) && self.sel.is_none() {
                    self.fields.entry(now).or_default().delete();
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
        if is_entry(&now) && self.sel.is_none() {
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
        let l = self.layout();
        let Some((r, c)) = l.iter().enumerate().find_map(|(r, row)| row.iter().position(|i| *i == now).map(|c| (r, c))) else {
            self.scroll = dy as i32 * 2;
            return;
        };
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
        } else if is_entry(&now) {
            self.fields.remove(&now);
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
        self.past.push(Past { typed: e, exact: v.latex(true), decimal: v.latex(false), val: saved(&v), line: line_of(&v), form: (near || self.decimal) as u8 });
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
            let p = &mut self.past[i];
            (p.exact, p.decimal, p.val, p.line) = (v.latex(true), v.latex(false), saved(&v), line_of(&v));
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
            p.form = if p.form == f { 0 } else { f };
        }
    }
    fn copy(&mut self) {
        match self.answer() {
            Some(e) => {
                self.clip = e.row;
                self.error = "Copied. Press SHIFT then . to paste it".into();
            }
            None => self.error = "That answer can’t be copied into a calculation".into(),
        }
    }
    fn paste(&mut self) {
        if self.clip.is_empty() {
            self.error = "Highlight an answer and press OK to copy it first".into();
            return;
        }
        self.sel = None;
        let (now, clip) = (self.now(), self.clip.clone());
        if is_entry(&now) {
            self.fields.entry(now).or_default().paste(clip);
        }
    }

    /// The chosen answer as it would be typed, for putting into an answer box.
    pub fn answer(&self) -> Option<Editor> {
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
        Row::Input { id: id.into(), label: label.into(), latex: self.field(id).latex(f), focus: f }
    }
    fn item(&self, id: &str, label: &str, value: &str, latex: &str) -> Row {
        let key = id.strip_prefix("pick:").and_then(|t| t.rsplit_once(':')).map_or(String::new(), |t| option_key(t.1.parse().unwrap_or(0)));
        Row::Item { id: id.into(), key, label: label.into(), value: value.into(), latex: latex.into(), focus: self.now() == id, more: true }
    }
    fn go(&self, label: &str) -> Row {
        Row::Go { label: label.into(), focus: self.now() == "go" }
    }
    fn grid(&self, head: &[&str]) -> Row {
        let now = self.now();
        let cells = self.layout().into_iter().filter(|r| is_entry(&r[0])).map(|r| r.into_iter().map(|id| {
            let (f, e) = (id == now, self.field(&id));
            Cell { latex: if e.is_empty() && !f { String::new() } else { e.latex(f) }, focus: f, id }
        }).collect()).collect();
        Row::Grid { head: head.iter().map(|s| s.to_string()).collect(), cells }
    }
    fn show(&self, n: &Num) -> String {
        n.latex(!self.decimal)
    }

    pub fn screen(&self) -> Vec<Row> {
        let mut v = vec![];
        let r = match (self.dialog, self.app(), self.tab()) {
            (1, ..) => {
                for (id, l) in [("xmin", "$x$ Minimum"), ("xmax", "$x$ Maximum"), ("ymin", "$y$ Minimum"), ("ymax", "$y$ Maximum")] {
                    v.push(self.input(id, l));
                }
                v.push(self.go("Draw"));
                v.push(Row::Text { text: "Leave any of these blank and it is chosen to fit.".into() });
                Ok(())
            }
            (2, ..) => {
                v.extend([self.input("from", "Start"), self.input("to", "End"), self.input("step", "Step"), self.go("OK")]);
                Ok(())
            }
            (_, CALC, 0) => {
                for (i, p) in self.past.iter().enumerate() {
                    let editing = self.editing == Some(i);
                    v.push(Row::Past {
                        id: i,
                        latex: if editing { self.field("e").latex(true) } else { p.typed.latex(false) },
                        result: p.result(),
                        line: self.sel == Some((i, false)),
                        answer: self.sel == Some((i, true)),
                        editing,
                    });
                }
                if self.editing.is_none() {
                    let f = self.sel.is_none();
                    v.push(Row::Input { id: "c".into(), label: String::new(), latex: self.field("c").latex(f), focus: f });
                }
                Ok(())
            }
            (_, CALC, 1) => self.vectors(&mut v),
            (_, CALC, _) => self.matrices(&mut v),
            (_, STATS, 0) => {
                v.push(self.grid(&["List 1", "List 2"]));
                Ok(())
            }
            (_, STATS, 1) => {
                let k = self.pick("stat").min(3);
                v.push(self.item("menu:stat", "Calculate", STAT_KINDS[k], ""));
                v.push(Row::Text { text: ["XList is List 1.", "XList is List 1 and Freq is List 2.", "XList is List 1 and YList is List 2.", "XList is List 1 and YList is List 2."][k].into() });
                v.push(self.go("Execute"));
                Ok(())
            }
            (_, STATS, _) => self.statistics(&mut v),
            (_, DIST, 0) => {
                for (i, d) in DISTRIBUTIONS.iter().enumerate() {
                    v.push(self.item(&format!("pick:dist:{i}"), d.0, "", ""));
                }
                Ok(())
            }
            (_, DIST, t) => self.distributions(&mut v, t == 2),
            (_, GRAPH, 0) => {
                v.push(self.item("menu:gsetup", "Setup", "", ""));
                for i in 1..=3 {
                    v.push(self.input(&format!("y{i}"), &format!("$y_{i}=$")));
                }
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
            for (i, r) in roots(&m.d)?.iter().enumerate() {
                v.push(Row::Out { label: format!("$x_{}$", i + 1), latex: self.show(r) });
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
            v.push(self.go("Execute"));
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
        let (cols, rows) = (if kind == 0 { 1 } else { 2 }, self.stat_rows());
        let c = self.ctx();
        let mut d = vec![];
        for r in 0..rows {
            let (a, b) = (self.field(&format!("d0.{r}")), self.field(&format!("d1.{r}")));
            if a.is_empty() || cols == 2 && b.is_empty() {
                continue;
            }
            d.push((c.num(&a.row)?.to_real()?, if cols == 2 { c.num(&b.row)?.to_real()? } else { 1.0 }));
        }
        if d.is_empty() {
            return err("Type the data on the List Editor tab first");
        }
        let mut out = |l: &str, x: f64| v.push(Row::Out { label: l.into(), latex: decimal(x) });
        if kind >= 2 {
            let n = d.len() as f64;
            let s = |f: &dyn Fn(&(f64, f64)) -> f64| d.iter().map(f).sum::<f64>();
            let (sx, sy) = (s(&|p| p.0), s(&|p| p.1));
            let (mx, my) = (sx / n, sy / n);
            let (xx, yy, xy) = (s(&|p| (p.0 - mx).powi(2)), s(&|p| (p.1 - my).powi(2)), s(&|p| (p.0 - mx) * (p.1 - my)));
            out("$n$", n);
            out("$\\bar{x}$", mx);
            out("$\\bar{y}$", my);
            out("$\\sum x$", sx);
            out("$\\sum y$", sy);
            out("$\\sum x^2$", s(&|p| p.0 * p.0));
            out("$\\sum y^2$", s(&|p| p.1 * p.1));
            out("$\\sum xy$", s(&|p| p.0 * p.1));
            out("$S_{xx}$", xx);
            out("$S_{yy}$", yy);
            out("$S_{xy}$", xy);
            if xx > 0.0 && d.len() > 1 {
                let b = xy / xx;
                if yy > 0.0 {
                    out("$r$", xy / (xx * yy).sqrt());
                }
                out("$b$", b);
                out("$a$", my - b * mx);
                out("Residual sum of squares", (yy - b * xy).max(0.0));
                v.push(Row::Text { text: "The regression line is $y=a+bx$.".into() });
            }
            return Ok(());
        }
        if d.iter().any(|p| p.1 < 0.0 || p.1.fract() != 0.0) {
            return err("Frequencies need to be whole numbers");
        }
        d.retain(|p| p.1 > 0.0);
        d.sort_by(|a, b| a.0.total_cmp(&b.0));
        let n: f64 = d.iter().map(|p| p.1).sum();
        if n == 0.0 {
            return Ok(());
        }
        let mean = d.iter().map(|p| p.0 * p.1).sum::<f64>() / n;
        let ss = d.iter().map(|p| p.1 * (p.0 - mean).powi(2)).sum::<f64>();
        out("$n$", n);
        out("Mean $\\bar{x}$", mean);
        out("$\\sum x$", d.iter().map(|p| p.0 * p.1).sum());
        out("$\\sum x^2$", d.iter().map(|p| p.0 * p.0 * p.1).sum());
        out("Standard deviation $\\sigma$", (ss / n).sqrt());
        out("Variance $\\sigma^2$", ss / n);
        if n > 1.0 {
            out("Sample standard deviation $s$", (ss / (n - 1.0)).sqrt());
        }
        // the kth value, and the median of values from a to b
        let kth = |k: f64| {
            let mut seen = 0.0;
            d.iter().find(|p| { seen += p.1; seen >= k }).map_or(f64::NAN, |p| p.0)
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

    fn distributions(&self, v: &mut Vec<Row>, results: bool) -> Res<()> {
        let (d, tail) = (self.pick("dist").min(4), self.pick("tail").min(4));
        let label = |id: &str| match id {
            "n" => "Trials $n$",
            "p" => "Probability $p$",
            "mu" => "Mean $\\mu$",
            "sd" => "Standard deviation $\\sigma$",
            "lam" => "Mean $\\lambda$",
            "df" => "Degrees of freedom $\\nu$",
            "x" => "$x$",
            "lo" => "Lower",
            "hi" => "Upper",
            _ if d == 4 => "Area to the right (significance level)",
            _ => "Area to the left",
        };
        if !results {
            let shown = if tail == 4 { "Inverse" } else { "" };
            v.push(self.item("menu:tail", "Tail", shown, TAILS[tail]));
            for id in self.dist_ids() {
                v.push(self.input(id, label(id)));
            }
            v.push(self.go("Execute"));
            return Ok(());
        }
        let c = self.ctx();
        let opt = |id: &str| -> Res<Option<f64>> {
            let e = self.field(id);
            if e.is_empty() { Ok(None) } else { Ok(Some(c.num(&e.row)?.to_real()?)) }
        };
        let need = |id: &str| opt(id)?.ok_or("Fill in the values on the Setup tab first".to_string());
        let ids = self.dist_ids();
        let a = need(ids[0])?;
        let b = if d <= 1 { need(ids[1])? } else { 0.0 };
        match d {
            0 if a < 0.0 || a.fract() != 0.0 || a > 1e6 => return err("n needs to be a whole number"),
            0 if !(0.0..=1.0).contains(&b) => return err("p needs to be from 0 to 1"),
            1 if b <= 0.0 => return err("The standard deviation needs to be more than 0"),
            2 if a <= 0.0 => return err("The mean needs to be more than 0"),
            3 if a <= 0.0 || a > 1.0 => return err("p needs to be more than 0 and at most 1"),
            4 if a < 1.0 || a.fract() != 0.0 => return err("The degrees of freedom need to be a whole number"),
            _ => {}
        }
        let mass = |x: f64| match d {
            _ if x.fract() != 0.0 => 0.0,
            0 => dist::binomial(a, b, x),
            2 => dist::poisson(a, x),
            _ => dist::geometric(a, x),
        };
        let bottom = (d == 3) as u8 as f64;
        let below = |x: f64| -> f64 {
            match d {
                1 => dist::normal((x - a) / b),
                4 => if x <= 0.0 { 0.0 } else { 1.0 - dist::chi_upper(x, a) },
                3 => if x < 1.0 { 0.0 } else { 1.0 - (1.0 - a).powf(x.floor()) },
                0 if x >= a => 1.0,
                _ => {
                    // far out in the tail everything has been counted
                    let top = x.floor().min(a + 60.0 * (a.sqrt() + 1.0) + if d == 0 { a } else { 0.0 });
                    (0..=top.max(-1.0) as i64).map(|i| mass(i as f64)).sum::<f64>().min(1.0)
                }
            }
        };
        match tail {
            3 => {
                let x = need("x")?;
                v.push(Row::Out { label: "$P(X=x)$".into(), latex: decimal(mass(x)) });
            }
            0..=2 => {
                let (lo, hi) = match tail {
                    0 => (None, Some(need("x")?)),
                    2 => (Some(need("x")?), None),
                    _ => (Some(need("lo")?), Some(need("hi")?)),
                };
                if lo.zip(hi).is_some_and(|(l, h)| l > h) {
                    return err("The first value needs to be the smaller one");
                }
                let p = match (lo, hi, d) {
                    (Some(l), None, 1) => dist::normal((a - l) / b),
                    (Some(l), None, 4) => if l <= 0.0 { 1.0 } else { dist::chi_upper(l, a) },
                    (Some(l), Some(h), 1) if l > a => dist::normal((a - l) / b) - dist::normal((a - h) / b),
                    _ => hi.map_or(1.0, below) - lo.map_or(0.0, |l| if d == 1 || d == 4 { below(l) } else { below(l.ceil() - 1.0) }),
                };
                v.push(Row::Out { label: format!("${}$", TAILS[tail]), latex: decimal(p.max(0.0)) });
            }
            _ => {
                let p = need("area")?;
                if p <= 0.0 || p >= 1.0 {
                    return err("The area needs to be between 0 and 1");
                }
                if d == 1 || d == 4 {
                    let x = if d == 1 { a + b * dist::inv_normal(p) } else { dist::inv_chi(p, a) };
                    v.push(Row::Out { label: "$x$".into(), latex: decimal(x) });
                    return Ok(());
                }
                let mut x = bottom;
                let mut total = mass(x);
                while total < p && x < 1e6 {
                    x += 1.0;
                    total += mass(x);
                }
                v.push(Row::Text { text: "The smallest $x$ with at least that much to the left. Check the values on both sides for a critical region.".into() });
                for y in [x - 1.0, x] {
                    if y >= bottom {
                        v.push(Row::Out { label: format!("$P(X\\le {y})$"), latex: decimal(below(y)) });
                    }
                }
            }
        }
        Ok(())
    }

    /// The view window: what is typed, or else what fits.
    fn window(&self, c: &Ctx) -> Res<[Option<f64>; 4]> {
        let mut w = [None; 4];
        for (w, id) in w.iter_mut().zip(["xmin", "xmax", "ymin", "ymax"]) {
            let e = self.field(id);
            if typed(&e) {
                *w = Some(c.num(&e.row)?.to_real()?);
            }
        }
        let (a, b) = if self.deg { (-360.0, 360.0) } else { (-10.0, 10.0) };
        w[0] = w[0].or(Some(w[1].map_or(a, |h| if h > a { a } else { h - (b - a) })));
        w[1] = w[1].or(w[0].map(|l| if l < b { b } else { l + (b - a) }));
        Ok(w)
    }

    fn plot(&self) -> Res<Plot> {
        let mut c = self.ctx();
        let [Some(lo), Some(hi), low, high] = self.window(&c)? else { return err("") };
        if hi <= lo || low.zip(high).is_some_and(|(l, h)| h <= l) {
            return err("Each minimum in the view window needs to be less than its maximum");
        }
        let fs: Vec<(usize, Line)> = (1..=3).map(|i| (i, self.field(&format!("y{i}")).row)).filter(|f| !f.1.is_empty()).collect();
        if fs.is_empty() {
            return err("Type a function on the Function tab first");
        }
        let xs: Vec<f64> = (0..=STEPS).map(|i| lo + (hi - lo) * i as f64 / STEPS as f64).collect();
        let mut all = vec![];
        for (_, f) in &fs {
            // the first evaluation gives a proper message for a mistake
            c.vars.insert("x".into(), Num::real(xs[STEPS / 2] + 1e-7));
            if let Err(m) = c.eval(f)
                && (m.contains("sense") || m.contains("missing"))
            {
                return Err(m);
            }
            all.push(xs.iter().map(|x| c.at(f, *x)).collect::<Vec<f64>>());
        }
        // leave the wildest values off the top and bottom
        let mut ys: Vec<f64> = all.iter().flatten().copied().filter(|y| y.is_finite()).collect();
        if ys.is_empty() {
            return err("There is nothing to draw between those x values");
        }
        ys.sort_by(f64::total_cmp);
        let q = |t: f64| ys[((ys.len() - 1) as f64 * t) as usize];
        let (a, b) = (q(0.04), q(0.96));
        let room = (b - a).max(1e-9) * 0.6;
        let (mut y0, mut y1) = (ys[0].max(a - room).min(0.0), ys[ys.len() - 1].min(b + room).max(0.0));
        if y1 - y0 < 1e-9 {
            (y0, y1) = (y0 - 1.0, y1 + 1.0);
        }
        let pad = (y1 - y0) * 0.06;
        let (y0, y1) = (low.unwrap_or(high.map_or(y0 - pad, |h| (y0 - pad).min(h - 1.0))), high.unwrap_or(low.map_or(y1 + pad, |l| (y1 + pad).max(l + 1.0))));
        let tall = y1 - y0;
        let mut g = Graph { x: (lo, hi), y: (y0, y1), ..Default::default() };
        for y in &all {
            let mut parts = vec![vec![]];
            for i in 0..=STEPS {
                let jump = i > 0 && (y[i] - y[i - 1]).abs() > tall * 1.5;
                if (!y[i].is_finite() || jump) && !parts.last().is_some_and(Vec::is_empty) {
                    parts.push(vec![]);
                }
                if y[i].is_finite() {
                    let last = parts.len() - 1;
                    parts[last].push((xs[i], y[i]));
                }
            }
            parts.retain(|p| p.len() > 1);
            g.curves.push(parts);
        }
        // kind, which graph, its label, and where
        let mut found = vec![];
        for (k, (i, f)) in fs.iter().enumerate() {
            let y = c.at(f, 0.0);
            if lo <= 0.0 && hi >= 0.0 && y.is_finite() {
                found.push((4, format!("$y_{i}$ crosses the $y$-axis"), 0.0, y));
            }
            for x in crossings(&xs, &all[k], &mut |x| c.at(f, x), tall) {
                found.push((1, format!("$y_{i}$ root"), x, 0.0));
            }
            for x in turning(&xs, &all[k], &mut |x| c.at(f, x)) {
                let (y, side) = (c.at(f, x), c.at(f, x + (hi - lo) / STEPS as f64));
                let top = side < y;
                found.push((if top { 2 } else { 3 }, format!("$y_{i}$ {}", if top { "maximum" } else { "minimum" }), x, y));
            }
            for (m, (j, h)) in fs.iter().enumerate().skip(k + 1) {
                let gap: Vec<f64> = all[k].iter().zip(&all[m]).map(|(a, b)| a - b).collect();
                for x in crossings(&xs, &gap, &mut |x| c.at(f, x) - c.at(h, x), tall) {
                    found.push((5, format!("$y_{i}$ meets $y_{j}$"), x, c.at(f, x)));
                }
            }
        }
        g.points = found.iter().map(|p| (p.2, p.3)).collect();
        Ok(Plot { g, found, xs, all, names: fs.iter().map(|f| f.0).collect() })
    }

    /// Where Trace or Graph Solve is pointing, and what to call it.
    fn pointer(&self) -> Option<(String, f64, f64)> {
        let solve = self.pick("solve");
        if solve == 0 {
            return None;
        }
        let p = self.plot().ok()?;
        if solve == TRACE {
            let (k, i) = (self.pick("curve").min(p.all.len() - 1), self.pick("nth").min(STEPS));
            return Some((format!("$y_{}$", p.names[k]), p.xs[i], p.all[k][i]));
        }
        let mut hits: Vec<_> = p.found.into_iter().filter(|f| f.0 == solve).collect();
        let n = hits.len();
        (n > 0).then(|| hits.swap_remove(self.pick("nth").min(n - 1))).map(|f| (f.1, f.2, f.3))
    }

    /// The arrow keys on a graph: along the curve while tracing, and otherwise moving the window.
    fn steer(&mut self, dx: isize, dy: isize) {
        let solve = self.pick("solve");
        let Ok(p) = self.plot() else { return };
        if solve > 0 {
            let (nth, most, by) = if solve == TRACE { (self.pick("nth"), STEPS, 4) } else { (self.pick("nth"), p.found.iter().filter(|f| f.0 == solve).count().saturating_sub(1), 1) };
            self.picks.insert("nth".into(), (nth as isize + dx * by).clamp(0, most as isize) as usize);
            if solve == TRACE && dy != 0 {
                let n = p.all.len() as isize;
                self.picks.insert("curve".into(), (self.pick("curve") as isize + dy).rem_euclid(n) as usize);
            }
            return;
        }
        let (w, h) = ((p.g.x.1 - p.g.x.0) / 8.0 * dx as f64, (p.g.y.1 - p.g.y.0) / 8.0 * -dy as f64);
        self.set_window([p.g.x.0 + w, p.g.x.1 + w, p.g.y.0 + h, p.g.y.1 + h]);
    }
    fn zoom(&mut self, how: &str) {
        if how == "auto" || how == "all" {
            for id in ["ymin", "ymax", "xmin", "xmax"].iter().take(if how == "auto" { 2 } else { 4 }) {
                self.fields.remove(*id);
            }
            return;
        }
        let Ok(p) = self.plot() else { return };
        let f = if how == "in" { 0.25 } else { 1.0 };
        let around = |(a, b): (f64, f64)| ((a + b) / 2.0 - (b - a) * f, (a + b) / 2.0 + (b - a) * f);
        let ((a, b), (c, d)) = (around(p.g.x), around(p.g.y));
        self.set_window([a, b, c, d]);
    }
    fn set_window(&mut self, w: [f64; 4]) {
        for (id, span, v) in [("xmin", w[1] - w[0], w[0]), ("xmax", w[1] - w[0], w[1]), ("ymin", w[3] - w[2], w[2]), ("ymax", w[3] - w[2], w[3])] {
            // no more figures than the picture can show
            let places = (3.0 - span.log10().floor()).clamp(0.0, 12.0) as usize;
            let s = format!("{v:.places$}");
            let s = if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.') } else { &s };
            self.fields.insert(id.into(), Editor::of(if s == "-0" { "0" } else { s }));
        }
    }

    fn graphs(&self, v: &mut Vec<Row>) -> Res<()> {
        let mut p = self.plot()?;
        let tag = |x: f64, y: f64| format!("\\left({},\\,{}\\right)", Num::about(x).latex(!self.decimal), Num::about(y).latex(!self.decimal));
        if let Some((l, x, y)) = self.pointer() {
            p.g.at = y.is_finite().then_some((x, y));
            v.push(Row::Graph(p.g));
            let latex = if self.pick("solve") == TRACE { format!("x={},\\;y={}", decimal(x), if y.is_finite() { decimal(y) } else { "\\text{undefined}".into() }) } else { tag(x, y) };
            v.push(Row::Out { label: l, latex });
            return Ok(());
        }
        v.push(Row::Graph(p.g));
        let many = p.found.len() > 40;
        for (_, l, x, y) in p.found.into_iter().take(40) {
            v.push(Row::Out { label: l, latex: tag(x, y) });
        }
        if many {
            v.push(Row::Text { text: "Only the first 40 points are listed.".into() });
        }
        Ok(())
    }

    fn table(&self, v: &mut Vec<Row>) -> Res<()> {
        let c = self.ctx();
        let n = |id: &str, or: f64| -> Res<f64> {
            let e = self.field(id);
            if e.is_empty() { Ok(or) } else { c.num(&e.row)?.to_real() }
        };
        let fs: Vec<(usize, Line)> = (1..=3).map(|i| (i, self.field(&format!("y{i}")).row)).filter(|f| !f.1.is_empty()).collect();
        if fs.is_empty() {
            return err("Type a function on the Function tab first");
        }
        let (a, b, s) = (n("from", 1.0)?, n("to", 5.0)?, n("step", 1.0)?);
        if s <= 0.0 || b < a || (b - a) / s > 200.0 {
            return err("Use a step above 0, with no more than 200 rows");
        }
        let mut c2 = c.clone();
        let mut head = vec!["$x$".to_string()];
        head.extend(fs.iter().map(|f| format!("$y_{}$", f.0)));
        let cells = (0..=((b - a) / s + 1e-9) as usize)
            .map(|i| {
                let x = Num::found(a + s * i as f64);
                c2.vars.insert("x".into(), x.clone());
                let mut row = vec![self.show(&x)];
                row.extend(fs.iter().map(|f| c2.num(&f.1).map_or("\\text{ERROR}".into(), |y| self.show(&y))));
                row.into_iter().map(|latex| Cell { id: String::new(), latex, focus: false }).collect()
            })
            .collect();
        v.push(Row::Grid { head, cells });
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

fn crossings(xs: &[f64], ys: &[f64], f: &mut dyn FnMut(f64) -> f64, tall: f64) -> Vec<f64> {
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

fn turning(xs: &[f64], ys: &[f64], f: &mut dyn FnMut(f64) -> f64) -> Vec<f64> {
    let mut out = vec![];
    for i in 1..xs.len() - 1 {
        let (a, b, c) = (ys[i - 1], ys[i], ys[i + 1]);
        let top = b > a && b >= c;
        let low = b < a && b <= c;
        if !(a.is_finite() && b.is_finite() && c.is_finite()) || !(top || low) || b == c && b == a {
            continue;
        }
        let mut slope = |x: f64| super::eval::derivative(f, x).unwrap_or(f64::NAN);
        let (l, r) = (slope(xs[i - 1]), slope(xs[i + 1]));
        if l.is_finite() && r.is_finite() && l.signum() != r.signum() {
            let x = bisect(&mut slope, xs[i - 1], xs[i + 1]);
            if slope(x).abs() < 1e-4 * (1.0 + l.abs() + r.abs()) {
                out.push(x);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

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
        assert_eq!((out(&c, "Mean"), out(&c, "deviation $\\sigma")), ("5".into(), "2".into()));
        assert_eq!((out(&c, "Q_1"), out(&c, "Median"), out(&c, "Q_3")), ("4".into(), "4.5".into(), "6".into()));
        keys(&mut c, "back back tools 1 1 exe 2 exe 3 exe 4 exe 5 exe");
        c.tap("d1.0");
        keys(&mut c, "2 exe 4 exe 5 exe 4 exe 5 tabr ok 3 tabr");
        assert_eq!((out(&c, "$b$"), out(&c, "$a$"), out(&c, "S_{xy}")), ("0.6".into(), "2.2".into(), "6".into()));
        assert_eq!(out(&c, "$r$"), "0.7745966692");
        assert_eq!(out(&c, "Residual"), "2.4");
    }

    #[test]
    fn distributions_match_known_values() {
        let mut c = Calc::default();
        // B(10, 0.25): choose it, then each value and EXE, then Execute
        keys(&mut c, "home 3 1 down 1 0 exe . 2 5 exe 2 exe exe");
        assert!(out(&c, "X\\le x").starts_with("0.5255928"));
        keys(&mut c, "tools 1 3");
        assert!(out(&c, "X\\ge x").starts_with("0.75597"), "{:?}", outs(&c));
        keys(&mut c, "back back 4");
        fill(&mut c, &[("mu", "1 0 0"), ("sd", "1 5"), ("x", "clear 1 3 0")]);
        c.press("tabr");
        assert!(out(&c, "X\\ge x").starts_with("0.02275013"));
        keys(&mut c, "tools 1 4 back");
        fill(&mut c, &[("mu", "clear 0"), ("sd", "clear 1"), ("area", ". 9 7 5")]);
        c.press("tabr");
        assert_eq!(out(&c, "x"), "1.959963985");
        keys(&mut c, "back back 5");
        fill(&mut c, &[("df", "4"), ("area", "clear . 0 5")]);
        c.press("tabr");
        assert!(out(&c, "x").starts_with("9.48772"));
        keys(&mut c, "back back 2");
        fill(&mut c, &[("lam", "4 . 5"), ("area", "clear . 3 4")]);
        c.press("tabr");
        assert!(out(&c, "P(X\\le 3)").starts_with("0.3422959"));
        keys(&mut c, "back back 3 menu");
        c.tap("menu:tail");
        keys(&mut c, "4");
        fill(&mut c, &[("p", "clear . 2"), ("x", "clear 3")]);
        c.press("tabr");
        assert_eq!(out(&c, "P(X=x)"), "0.128");
        keys(&mut c, "tools 1 2 back");
        fill(&mut c, &[("lo", "2"), ("hi", "3")]);
        c.press("tabr");
        assert_eq!(out(&c, "l\\le"), "0.288");
    }

    fn graph(c: &Calc) -> Graph {
        c.screen().into_iter().find_map(|r| if let Row::Graph(g) = r { Some(g) } else { None }).unwrap_or_else(|| panic!("no graph: {:?}", c.screen()))
    }

    #[test]
    fn graphs_find_their_features() {
        let mut c = Calc::default();
        // the function tab, then the view window, then Draw
        keys(&mut c, "home 5 down x ² − 4 x + 1 exe x − 3 tabr");
        assert_eq!(c.now(), "go");
        c.press("ok");
        let o = outs(&c);
        let has = |l: &str, p: &str| assert!(o.iter().any(|x| x.0.contains(l) && x.1.contains(p)), "{l} {p} in {o:?}");
        has("y_1$ root", "0.2679491924");
        has("y_1$ minimum", "2,\\,-3");
        has("meets", "1,\\,-2");
        has("meets", "4,\\,1");
        has("y_2$ root", "3,\\,0");
        // Graph Solve steps between roots, and BACK leaves it
        keys(&mut c, "tools 1 1");
        let first = graph(&c).at.unwrap();
        c.press("right");
        assert!(graph(&c).at.unwrap().0 > first.0 + 3.0);
        c.press("back");
        assert_eq!(graph(&c).at, None);
        keys(&mut c, "tools 2 right down");
        assert_eq!(outs(&c)[0].0, "$y_2$");
        c.press("back");
        // the arrows move the window and + zooms in
        let was = graph(&c).x;
        c.press("right");
        assert!(graph(&c).x.0 > was.0);
        c.press("+");
        assert!(graph(&c).x.1 - graph(&c).x.0 < (was.1 - was.0) * 0.6);
        keys(&mut c, "tools 3 4");
        assert_eq!(graph(&c).x, (-10.0, 10.0));
        // the table is the next tab, and then round to the functions
        keys(&mut c, "tabr");
        let Some(Row::Grid { cells, .. }) = c.screen().pop() else { panic!() };
        assert_eq!(cells[0].iter().map(|x| x.latex.as_str()).collect::<Vec<_>>(), ["1", "-2", "-2"]);
        keys(&mut c, "tools 1");
        fill(&mut c, &[("from", "0"), ("to", "1"), ("step", ". 5 exe ok")]);
        let Some(Row::Grid { cells, .. }) = c.screen().pop() else { panic!() };
        assert_eq!(cells.iter().map(|r| r[1].latex.clone()).collect::<Vec<_>>(), ["1", "-\\frac{3}{4}", "-2"]);
        // no false roots at the asymptotes of tan
        keys(&mut c, "tabr");
        fill(&mut c, &[("y1", "clear tan( x )"), ("y2", "clear")]);
        c.press("tabr");
        fill(&mut c, &[("xmin", "clear − 5"), ("xmax", "clear 5")]);
        c.press("tabr");
        assert_eq!(outs(&c).iter().filter(|x| x.0.contains("root")).count(), 3, "{:?}", outs(&c));
        assert!(!outs(&c).iter().any(|x| x.0.contains("mum")));
        assert_eq!(graph(&c).curves[0].len(), 5, "tan breaks at its asymptotes");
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
