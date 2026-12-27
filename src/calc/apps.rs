//! The calculator itself: keys go in, and a list of rows to draw comes out.
//! The desktop and phone versions only draw what `screen` returns.

use super::constants::CONSTANTS;
use super::dist;
use super::edit::{Editor, FUNCTIONS, Item, Kind};
use super::eval::{Ctx, Val};
use super::num::{Mat, Num, Res, Saved, decimal, err};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const APPS: [&str; 8] = ["Calculate", "Equations", "Statistics", "Distributions", "Graphs", "Table", "Matrices", "Vectors"];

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
pub const KEYS: &[&[Key]] = &[
    &[k("on", "ON", "", "", ""), k("home", "HOME", "", "", ""), k("back", "BACK", "", "", ""), k("up", "▲", "", "", ""), k("vars", "VAR", "", "", ""), k("catalog", "CAT", "", "", "")],
    &[k("shift", "SHIFT", "", "", ""), k("alpha", "ALPHA", "", "", ""), k("left", "◀", "", "", ""), k("down", "▼", "", "", ""), k("right", "▶", "", "", ""), k("angle", "ANGLE", "", "", "")],
    &[k("x", "x", "y", "y", "A"), k("frac", "a/b", "abs", "|x|", "B"), k("sqrt", "√", "root", "ⁿ√", "C"), k("pow", "xⁿ", "⁻¹", "x⁻¹", "D"), k("²", "x²", "log(", "log", "E"), k("exp", "eˣ", "ln(", "ln", "F")],
    &[k(",", ",", "!", "x!", "G"), k("sin(", "sin", "asin(", "sin⁻¹", "H"), k("cos(", "cos", "acos(", "cos⁻¹", "I"), k("tan(", "tan", "atan(", "tan⁻¹", "J"), k("(", "(", "nCr", "nCr", "K"), k(")", ")", "nPr", "nPr", "L")],
    &[k("7", "7", "π", "π", "M"), k("8", "8", "e", "e", "N"), k("9", "9", "i", "i", "O"), k("del", "DEL", "", "", ""), k("clear", "AC", "", "", "")],
    &[k("4", "4", "int", "∫", "P"), k("5", "5", "diff", "d/dx", "Q"), k("6", "6", "sum", "Σ", "R"), k("×", "×", "%", "%", "S"), k("÷", "÷", "°", "°", "T")],
    &[k("1", "1", "sinh(", "sinh", "U"), k("2", "2", "cosh(", "cosh", "V"), k("3", "3", "tanh(", "tanh", "W"), k("+", "+", "arg(", "arg", "X"), k("−", "−", "conj(", "conj", "Y")],
    &[k("0", "0", "³", "x³", "Z"), k(".", ".", "logb", "logₐ", ""), k("sci", "×10ⁿ", "Ans", "Ans", ""), k("format", "FORMAT", "", "", ""), k("exe", "EXE", "", "", "")],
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
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "row", rename_all = "lowercase")]
pub enum Row {
    Text { text: String },
    Error { text: String },
    Input { id: String, label: String, latex: String, focus: bool },
    Pick { id: String, options: Vec<String>, selected: usize },
    Grid { head: Vec<String>, cells: Vec<Vec<Cell>> },
    Out { label: String, latex: String },
    Past { id: String, latex: String, result: String },
    Button { id: String, latex: String, note: String },
    Graph(Graph),
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
struct Past {
    typed: Editor,
    exact: String,
    decimal: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Calc {
    app: usize,
    fields: BTreeMap<String, Editor>,
    picks: BTreeMap<String, usize>,
    focus: BTreeMap<usize, String>,
    past: Vec<Past>,
    recall: Option<usize>,
    vars: BTreeMap<String, Saved>,
    deg: bool,
    decimal: bool,
    #[serde(skip)]
    shift: bool,
    #[serde(skip)]
    alpha: bool,
    /// 1 for the variables list, 2 for the catalogue, 3 for home
    #[serde(skip)]
    menu: u8,
    #[serde(skip)]
    error: String,
    seed: u64,
}

fn typed(v: &Editor) -> bool {
    !v.is_empty()
}

impl Calc {
    pub fn title(&self) -> &'static str {
        match self.menu {
            1 => "Variables",
            2 => "Catalogue",
            3 => "Apps",
            _ => APPS[self.app.min(APPS.len() - 1)],
        }
    }
    /// SHIFT on, ALPHA on, degrees, decimals.
    pub fn lights(&self) -> (bool, bool, bool, bool) {
        (self.shift, self.alpha, self.deg, self.decimal)
    }
    fn pick(&self, id: &str) -> usize {
        self.picks.get(id).copied().unwrap_or(0)
    }
    fn field(&self, id: &str) -> Editor {
        self.fields.get(id).cloned().unwrap_or_default()
    }

    /// The entries on this screen, in the order EXE moves through them.
    fn ids(&self) -> Vec<String> {
        let list = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        match self.app {
            0 => list(&["c"]),
            1 => match self.pick("eq") {
                t @ 0..=2 => (0..=t + 2).map(|i| format!("p{i}")).collect(),
                t @ 3..=5 => {
                    let n = t - 1;
                    (0..n * (n + 1)).map(|i| format!("s{}.{}", i / (n + 1), i % (n + 1))).collect()
                }
                _ => list(&["sf", "sg"]),
            },
            2 => {
                let cols = self.stat_cols();
                (0..self.stat_rows()).flat_map(|r| (0..cols).map(move |c| format!("d{c}.{r}"))).collect()
            }
            3 => {
                let (d, want) = (self.pick("dist"), self.pick("want"));
                let mut v = match d {
                    0 => list(&["n", "p"]),
                    1 => list(&["mu", "sd"]),
                    2 => list(&["lam"]),
                    3 => list(&["p"]),
                    _ => list(&["df"]),
                };
                v.extend(match want {
                    0 => list(&["x"]),
                    1 => list(&["lo", "hi"]),
                    _ => list(&["area"]),
                });
                v
            }
            4 => list(&["y1", "y2", "y3", "xmin", "xmax"]),
            5 => list(&["t1", "t2", "from", "to", "step"]),
            6 => {
                let (m, r, c) = self.mat_size(self.pick("mat"));
                (0..r * c).map(|i| format!("{m}.{}.{}", i / c, i % c)).collect()
            }
            _ => (0..2).flat_map(|v| (0..3).map(move |i| format!("v{v}.{i}"))).collect(),
        }
    }
    fn stat_cols(&self) -> usize {
        1 + (self.pick("stat") > 0) as usize
    }
    fn stat_rows(&self) -> usize {
        let cols = self.stat_cols();
        (0..400).rev().find(|r| (0..cols).any(|c| typed(&self.field(&format!("d{c}.{r}"))))).map_or(1, |r| r + 2)
    }
    fn mat_size(&self, m: usize) -> (String, usize, usize) {
        (format!("m{m}"), 3 - self.pick(&format!("rows{m}")).min(2), 3 - self.pick(&format!("cols{m}")).min(2))
    }
    fn now(&self) -> String {
        let ids = self.ids();
        self.focus.get(&self.app).filter(|f| ids.contains(f)).cloned().unwrap_or_else(|| ids[0].clone())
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

    pub fn tap(&mut self, id: &str) {
        self.error.clear();
        if let Some(i) = id.strip_prefix("app:").and_then(|i| i.parse().ok()) {
            (self.app, self.menu) = (usize::min(i, APPS.len() - 1), 0);
        } else if let Some(t) = id.strip_prefix("put:") {
            self.menu = 0;
            self.insert(t);
        } else if let Some(v) = id.strip_prefix("store:") {
            match self.vars.get("Ans").copied() {
                Some(a) => {
                    self.vars.insert(v.into(), a);
                }
                None => self.error = "Work something out first, then store it".into(),
            }
        } else if let Some(i) = id.strip_prefix("past:").and_then(|i| i.parse::<usize>().ok()) {
            if let Some(p) = self.past.get(i) {
                let mut e = p.typed.clone();
                e.end();
                self.fields.insert("c".into(), e);
            }
        } else if let Some((p, n)) = id.strip_prefix("pick:").and_then(|t| t.rsplit_once(':')) {
            self.picks.insert(p.into(), n.parse().unwrap_or(0));
            if p == "dist" && self.pick("dist") == 4 && self.pick("want") == 0 {
                self.picks.insert("want".into(), 1);
            }
        } else if id == "wipe" {
            for i in self.ids() {
                self.fields.remove(&i);
            }
        } else if self.ids().iter().any(|i| i == id) {
            self.focus.insert(self.app, id.into());
        }
    }

    fn insert(&mut self, t: &str) {
        let now = self.now();
        if self.app == 0 && self.field("c").is_empty() && self.recall.is_none() && ["+", "−", "×", "÷", "²", "³", "⁻¹", "pow", "!", "%"].contains(&t) && self.vars.contains_key("Ans") {
            // carry on from the last answer
            self.fields.entry("c".into()).or_default().token("Ans");
        }
        let e = self.fields.entry(now).or_default();
        match t {
            "frac" => e.open(Kind::Frac),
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
            t => e.token(t),
        }
    }

    pub fn press(&mut self, key: &str) {
        self.error.clear();
        let mut key = key;
        if let Some(k) = KEYS.iter().flat_map(|r| r.iter()).find(|k| k.id == key) {
            if self.shift && !k.shift.is_empty() {
                key = k.shift;
            } else if self.alpha && !k.alpha.is_empty() {
                key = k.alpha;
            }
        }
        if key != "shift" && key != "alpha" {
            (self.shift, self.alpha) = (false, false);
        }
        let now = self.now();
        match key {
            "shift" => (self.shift, self.alpha) = (!self.shift, false),
            "alpha" => (self.shift, self.alpha) = (false, !self.alpha),
            "home" => self.menu = if self.menu == 3 { 0 } else { 3 },
            "vars" => self.menu = if self.menu == 1 { 0 } else { 1 },
            "catalog" => self.menu = if self.menu == 2 { 0 } else { 2 },
            "on" => (self.app, self.menu) = (0, 0),
            "back" => self.menu = 0,
            "angle" => self.deg = !self.deg,
            "format" => self.decimal = !self.decimal,
            "del" => self.fields.entry(now).or_default().delete(),
            "clear" => {
                self.menu = 0;
                self.recall = None;
                self.fields.remove(&now);
            }
            "left" | "right" | "up" | "down" => self.arrow(key, &now),
            "exe" => self.exe(&now),
            t => {
                self.menu = 0;
                self.insert(t);
            }
        }
    }

    fn step(&mut self, by: isize) -> bool {
        let ids = self.ids();
        let at = ids.iter().position(|i| *i == self.now()).unwrap_or(0) as isize + by;
        let hit = at >= 0 && (at as usize) < ids.len();
        if hit {
            self.focus.insert(self.app, ids[at as usize].clone());
        }
        hit
    }

    fn arrow(&mut self, key: &str, now: &str) {
        let e = self.fields.entry(now.into()).or_default();
        let moved = match key {
            "left" => e.left(),
            "right" => e.right(),
            _ => e.vertical(key == "up"),
        };
        if moved {
            return;
        }
        if self.app == 0 {
            let n = self.past.len();
            let to = match (key, self.recall) {
                ("up", None) => n.checked_sub(1),
                ("up", Some(i)) => Some(i.saturating_sub(1)),
                ("down", Some(i)) if i + 1 < n => Some(i + 1),
                _ => return,
            };
            if let Some(i) = to {
                self.recall = to;
                self.tap(&format!("past:{i}"));
            }
            return;
        }
        // from cell to cell
        let across = match self.app {
            2 => self.stat_cols(),
            1 if (3..=5).contains(&self.pick("eq")) => self.pick("eq"),
            6 => self.mat_size(self.pick("mat")).2,
            _ => 1,
        } as isize;
        self.step(match key {
            "left" => -1,
            "right" => 1,
            "up" => -across,
            _ => across,
        });
    }

    fn exe(&mut self, now: &str) {
        self.menu = 0;
        if self.app != 0 {
            if self.app == 2 && self.stat_cols() == 1 || !self.step(1) {
                let ids = self.ids();
                let at = ids.iter().position(|i| i == now).unwrap_or(0);
                self.focus.insert(self.app, ids[(at + 1) % ids.len()].clone());
            }
            return;
        }
        let e = self.field("c");
        if e.is_empty() {
            return;
        }
        let c = self.ctx();
        match c.eval(&e.row) {
            Ok(v) => {
                self.seed = c.seed.get();
                self.past.push(Past { typed: e, exact: v.latex(true), decimal: v.latex(false) });
                if self.past.len() > 40 {
                    self.past.remove(0);
                }
                if let Val::N(n) = &v {
                    self.vars.insert("Ans".into(), n.save());
                }
                self.recall = None;
                self.fields.remove("c");
            }
            Err(m) => self.error = m,
        }
    }

    /// The last answer as plain text, for putting into an answer box.
    pub fn answer(&self) -> Option<Editor> {
        let v = self.vars.get("Ans")?;
        (v.1 == 0.0).then(|| Editor::of(&crate::fmt::plain(v.0)))
    }

    fn input(&self, id: &str, label: &str) -> Row {
        let f = self.now() == id;
        Row::Input { id: id.into(), label: label.into(), latex: self.field(id).latex(f), focus: f }
    }
    fn cell(&self, id: String) -> Cell {
        let f = self.now() == id;
        let e = self.field(&id);
        Cell { latex: if e.is_empty() && !f { String::new() } else { e.latex(f) }, focus: f, id }
    }
    fn choose(&self, id: &str, options: &[&str]) -> Row {
        Row::Pick { id: id.into(), options: options.iter().map(|s| s.to_string()).collect(), selected: self.pick(id) }
    }
    fn show(&self, n: &Num) -> String {
        n.latex(!self.decimal)
    }

    pub fn screen(&self) -> Vec<Row> {
        let mut v = match self.menu {
            1 => self.variables(),
            2 => catalogue(),
            3 => APPS.iter().enumerate().map(|(i, a)| Row::Button { id: format!("app:{i}"), latex: String::new(), note: a.to_string() }).collect(),
            _ => {
                let mut v = vec![];
                let r = match self.app {
                    0 => self.calculate(&mut v),
                    1 => self.equations(&mut v),
                    2 => self.statistics(&mut v),
                    3 => self.distributions(&mut v),
                    4 => self.graphs(&mut v),
                    5 => self.table(&mut v),
                    6 => self.matrices(&mut v),
                    _ => self.vectors(&mut v),
                };
                if let Err(m) = r
                    && !m.is_empty()
                {
                    v.push(Row::Error { text: m });
                }
                v
            }
        };
        if !self.error.is_empty() {
            v.push(Row::Error { text: self.error.clone() });
        }
        v
    }

    fn variables(&self) -> Vec<Row> {
        let mut v = vec![Row::Text { text: "Tap a letter to use it, or store your last answer in it.".into() }];
        if let Some(a) = self.vars.get("Ans") {
            v.push(Row::Button { id: "put:Ans".into(), latex: self.show(&Num::load(*a)), note: "Ans".into() });
        }
        for l in ["A", "B", "C", "D", "E", "F", "x", "y"] {
            let n = self.vars.get(l).map_or(Num::int(0), |s| Num::load(*s));
            v.push(Row::Button { id: format!("put:{l}"), latex: self.show(&n), note: l.into() });
            v.push(Row::Button { id: format!("store:{l}"), latex: String::new(), note: format!("Store Ans in {l}") });
        }
        v
    }

    fn calculate(&self, v: &mut Vec<Row>) -> Res<()> {
        for (i, p) in self.past.iter().enumerate() {
            v.push(Row::Past { id: format!("past:{i}"), latex: p.typed.latex(false), result: if self.decimal { p.decimal.clone() } else { p.exact.clone() } });
        }
        v.push(self.input("c", ""));
        Ok(())
    }

    fn equations(&self, v: &mut Vec<Row>) -> Res<()> {
        v.push(self.choose("eq", &["Quadratic", "Cubic", "Quartic", "2 unknowns", "3 unknowns", "4 unknowns", "Any equation"]));
        let c = self.ctx();
        let t = self.pick("eq");
        if t <= 2 {
            let n = t + 2;
            let names = ["a", "b", "c", "d", "e"];
            let form: Vec<String> = (0..=n).map(|i| format!("{}{}", names[i], match n - i { 0 => String::new(), 1 => "x".into(), p => format!("x^{p}") })).collect();
            v.push(Row::Text { text: format!("${} = 0$", form.join("+")) });
            for i in 0..=n {
                v.push(self.input(&format!("p{i}"), &format!("${}$", names[i])));
            }
            let m = self.cells(&c, 1, n + 1, |_, j| format!("p{j}"))?;
            if m.d[0].is_zero() {
                return err(if typed(&self.field("p0")) { "a can’t be 0" } else { "" });
            }
            for (i, r) in roots(&m.d)?.iter().enumerate() {
                v.push(Row::Out { label: format!("$x_{}$", i + 1), latex: self.show(r) });
            }
            return Ok(());
        }
        if t <= 5 {
            let n = t - 1;
            let names = ["x", "y", "z", "t"];
            let mut head: Vec<String> = names[..n].iter().map(|s| format!("${s}$")).collect();
            head.push("$=$".into());
            v.push(Row::Grid { head, cells: (0..n).map(|i| (0..=n).map(|j| self.cell(format!("s{i}.{j}"))).collect()).collect() });
            let a = self.cells(&c, n, n, |i, j| format!("s{i}.{j}"))?;
            let b = Mat::new(n, 1, |i, _| c.num(&self.field(&format!("s{i}.{n}")).row).unwrap_or(Num::int(0)));
            if (0..n).any(|i| (0..n).all(|j| a.at(i, j).is_zero())) {
                return Ok(());
            }
            match a.solve(&b)?.1 {
                Some(x) => x.d.iter().zip(names).for_each(|(r, s)| v.push(Row::Out { label: format!("${s}$"), latex: self.show(r) })),
                None => return err("There isn’t one unique solution. There are either none or infinitely many"),
            }
            return Ok(());
        }
        v.push(Row::Text { text: "Rearrange it so one side is 0, then type the other side.".into() });
        v.push(self.input("sf", "$0=$"));
        v.push(self.input("sg", "Start near $x=$"));
        let f = self.field("sf");
        if f.is_empty() {
            return Ok(());
        }
        let g = self.field("sg");
        let near = if g.is_empty() { 0.0 } else { c.num(&g.row)?.to_real()? };
        let mut c2 = c.clone();
        match solve(&mut |x| c2.at(&f.row, x), near) {
            Some(x) => v.push(Row::Out { label: "$x$".into(), latex: self.show(&Num::about(x)) }),
            None => return err("No solution found near there. Try a different starting value"),
        }
        Ok(())
    }

    fn statistics(&self, v: &mut Vec<Row>) -> Res<()> {
        let kind = self.pick("stat");
        v.push(self.choose("stat", &["One list", "Frequencies", "$x$ and $y$"]));
        let head = [vec!["$x$"], vec!["$x$", "Frequency"], vec!["$x$", "$y$"]][kind.min(2)].iter().map(|s| s.to_string()).collect();
        let (cols, rows) = (self.stat_cols(), self.stat_rows());
        v.push(Row::Grid { head, cells: (0..rows).map(|r| (0..cols).map(|c| self.cell(format!("d{c}.{r}"))).collect()).collect() });
        v.push(Row::Button { id: "wipe".into(), latex: String::new(), note: "Clear the data".into() });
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
            return Ok(());
        }
        let mut out = |l: &str, x: f64| v.push(Row::Out { label: l.into(), latex: decimal(x) });
        if kind == 2 {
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

    fn distributions(&self, v: &mut Vec<Row>) -> Res<()> {
        let (d, want) = (self.pick("dist"), self.pick("want"));
        v.push(self.choose("dist", &["Binomial", "Normal", "Poisson", "Geometric", "Chi-squared"]));
        v.push(self.choose("want", &[if d == 1 || d == 4 { "Height at $x$" } else { "$P(X=x)$" }, "Between two values", "Inverse"]));
        let label = |id: &str| match id {
            "n" => "Trials $n$",
            "p" => "Probability $p$",
            "mu" => "Mean $\\mu$",
            "sd" => "Standard deviation $\\sigma$",
            "lam" => "Mean $\\lambda$",
            "df" => "Degrees of freedom $\\nu$",
            "x" => "$x$",
            "lo" => "From (blank for no lower limit)",
            "hi" => "To (blank for no upper limit)",
            _ if d == 4 => "Area to the right (significance level)",
            _ => "Area to the left",
        };
        for id in self.ids() {
            v.push(self.input(&id, label(&id)));
        }
        let c = self.ctx();
        let opt = |id: &str| -> Res<Option<f64>> {
            let e = self.field(id);
            if e.is_empty() { Ok(None) } else { Ok(Some(c.num(&e.row)?.to_real()?)) }
        };
        let need = |id: &str| opt(id)?.ok_or(String::new());
        let ids = self.ids();
        let a = need(&ids[0])?;
        let b = if d <= 1 { need(&ids[1])? } else { 0.0 };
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
        match want {
            0 => {
                let x = need("x")?;
                let y = match d {
                    1 => (-((x - a) / b).powi(2) / 2.0).exp() / (b * std::f64::consts::TAU.sqrt()),
                    4 => if x <= 0.0 { 0.0 } else { ((a / 2.0 - 1.0) * x.ln() - x / 2.0 - a / 2.0 * 2f64.ln() - dist::ln_gamma(a / 2.0)).exp() },
                    _ => mass(x),
                };
                v.push(Row::Out { label: if d == 1 || d == 4 { "Height".into() } else { "$P(X=x)$".into() }, latex: decimal(y) });
            }
            1 => {
                let (lo, hi) = (opt("lo")?, opt("hi")?);
                if lo.is_none() && hi.is_none() {
                    return Ok(());
                }
                if lo.zip(hi).is_some_and(|(l, h)| l > h) {
                    return err("The first value needs to be the smaller one");
                }
                let p = match (lo, hi, d) {
                    (Some(l), None, 1) => dist::normal((a - l) / b),
                    (Some(l), None, 4) => if l <= 0.0 { 1.0 } else { dist::chi_upper(l, a) },
                    (Some(l), Some(h), 1) if l > a => dist::normal((a - l) / b) - dist::normal((a - h) / b),
                    _ => hi.map_or(1.0, below) - lo.map_or(0.0, |l| if d == 1 || d == 4 { below(l) } else { below(l.ceil() - 1.0) }),
                };
                v.push(Row::Out { label: "Probability".into(), latex: decimal(p.max(0.0)) });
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

    fn graphs(&self, v: &mut Vec<Row>) -> Res<()> {
        let c = self.ctx();
        let end = |id: &str, or: f64| -> Res<f64> {
            let e = self.field(id);
            if e.is_empty() { Ok(or) } else { c.num(&e.row)?.to_real() }
        };
        let (d0, d1) = if self.deg { (-360.0, 360.0) } else { (-10.0, 10.0) };
        for i in 1..=3 {
            v.push(self.input(&format!("y{i}"), &format!("$y_{i}=$")));
        }
        v.push(self.input("xmin", "$x$ from"));
        v.push(self.input("xmax", "$x$ to"));
        let (lo, hi) = (end("xmin", d0)?, end("xmax", d1)?);
        if hi <= lo {
            return err("The first x value needs to be the smaller one");
        }
        let fs: Vec<(usize, Vec<Item>)> = (1..=3).map(|i| (i, self.field(&format!("y{i}")).row)).filter(|f| !f.1.is_empty()).collect();
        if fs.is_empty() {
            return Ok(());
        }
        let mut c = c;
        const N: usize = 600;
        let xs: Vec<f64> = (0..=N).map(|i| lo + (hi - lo) * i as f64 / N as f64).collect();
        let mut all = vec![];
        for (_, f) in &fs {
            // the first evaluation gives a proper message for a mistake
            c.vars.insert("x".into(), Num::real(xs[N / 2] + 1e-7));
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
        let mut g = Graph { x: (lo, hi), y: (y0 - pad, y1 + pad), ..Default::default() };
        let tall = y1 - y0;
        for y in &all {
            let mut parts = vec![vec![]];
            for i in 0..=N {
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
        let mut found = vec![];
        let tag = |x: f64, y: f64| format!("\\left({},\\,{}\\right)", Num::about(x).latex(!self.decimal), Num::about(y).latex(!self.decimal));
        for (k, (i, f)) in fs.iter().enumerate() {
            let y = c.at(f, 0.0);
            if lo <= 0.0 && hi >= 0.0 && y.is_finite() {
                found.push((format!("$y_{i}$ crosses the $y$-axis"), 0.0, y));
            }
            for x in crossings(&xs, &all[k], &mut |x| c.at(f, x), tall) {
                found.push((format!("$y_{i}$ root"), x, 0.0));
            }
            for x in turning(&xs, &all[k], &mut |x| c.at(f, x)) {
                let (y, side) = (c.at(f, x), c.at(f, x + (hi - lo) / N as f64));
                found.push((format!("$y_{i}$ {}", if side < y { "maximum" } else { "minimum" }), x, y));
            }
            for (m, (j, h)) in fs.iter().enumerate().skip(k + 1) {
                let gap: Vec<f64> = all[k].iter().zip(&all[m]).map(|(a, b)| a - b).collect();
                for x in crossings(&xs, &gap, &mut |x| c.at(f, x) - c.at(h, x), tall) {
                    found.push((format!("$y_{i}$ meets $y_{j}$"), x, c.at(f, x)));
                }
            }
        }
        g.points = found.iter().map(|p| (p.1, p.2)).collect();
        v.insert(0, Row::Graph(g));
        let many = found.len() > 40;
        for (l, x, y) in found.into_iter().take(40) {
            v.push(Row::Out { label: l, latex: tag(x, y) });
        }
        if many {
            v.push(Row::Text { text: "Only the first 40 points are listed.".into() });
        }
        Ok(())
    }

    fn table(&self, v: &mut Vec<Row>) -> Res<()> {
        for (id, l) in [("t1", "$f(x)=$"), ("t2", "$g(x)=$"), ("from", "$x$ from"), ("to", "$x$ to"), ("step", "Step")] {
            v.push(self.input(id, l));
        }
        let c = self.ctx();
        let n = |id: &str, or: f64| -> Res<f64> {
            let e = self.field(id);
            if e.is_empty() { Ok(or) } else { c.num(&e.row)?.to_real() }
        };
        let (f, g) = (self.field("t1").row, self.field("t2").row);
        if f.is_empty() {
            return Ok(());
        }
        let (a, b, s) = (n("from", 1.0)?, n("to", 5.0)?, n("step", 1.0)?);
        if s <= 0.0 || b < a || (b - a) / s > 200.0 {
            return err("Use a step above 0, with no more than 200 rows");
        }
        let mut c2 = c.clone();
        let mut head = vec!["$x$".to_string(), "$f(x)$".into()];
        if !g.is_empty() {
            head.push("$g(x)$".into());
        }
        let cells = (0..=((b - a) / s + 1e-9) as usize)
            .map(|i| {
                let x = Num::found(a + s * i as f64);
                c2.vars.insert("x".into(), x.clone());
                let show = |r: &[Item]| c2.num(r).map_or("\\text{undefined}".into(), |y| self.show(&y));
                let mut row = vec![self.show(&x), show(&f)];
                if !g.is_empty() {
                    row.push(show(&g));
                }
                row.into_iter().map(|latex| Cell { id: String::new(), latex, focus: false }).collect()
            })
            .collect();
        v.push(Row::Grid { head, cells });
        Ok(())
    }

    fn matrices(&self, v: &mut Vec<Row>) -> Res<()> {
        let m = self.pick("mat");
        let (id, r, k) = self.mat_size(m);
        v.push(self.choose("mat", &["MatA", "MatB", "MatC"]));
        v.push(self.choose(&format!("rows{m}"), &["3 rows", "2 rows", "1 row"]));
        v.push(self.choose(&format!("cols{m}"), &["3 columns", "2 columns", "1 column"]));
        v.push(Row::Grid { head: vec![], cells: (0..r).map(|i| (0..k).map(|j| self.cell(format!("{id}.{i}.{j}"))).collect()).collect() });
        let name = ["MatA", "MatB", "MatC"][m.min(2)];
        v.push(Row::Text { text: format!("Use {name} in Calculate, from the catalogue.") });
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
        v.push(Row::Grid {
            head: vec!["VctA".into(), "VctB".into()],
            cells: (0..3).map(|i| (0..2).map(|k| self.cell(format!("v{k}.{i}"))).collect()).collect(),
        });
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

fn catalogue() -> Vec<Row> {
    let mut v = vec![Row::Text { text: "**Physics constants**".into() }];
    v.extend(CONSTANTS.iter().map(|c| Row::Button { id: format!("put:{}", c.token), latex: format!("{}={}{}", c.latex, crate::fmt::sci(c.value, 3), units(c.unit)), note: c.name.into() }));
    v.push(Row::Text { text: "**Matrices and vectors**".into() });
    v.extend(["MatA", "MatB", "MatC", "VctA", "VctB"].map(|m| Row::Button { id: format!("put:{m}"), latex: String::new(), note: m.into() }));
    v.push(Row::Text { text: "**Functions**".into() });
    v.extend(FUNCTIONS.iter().map(|(t, l)| Row::Button { id: format!("put:{t}"), latex: format!("{l}("), note: String::new() }));
    v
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
    fn fill(c: &mut Calc, app: usize, vals: &[(&str, &str)]) {
        c.tap(&format!("app:{app}"));
        for (id, k) in vals {
            c.tap(id);
            keys(c, k);
        }
    }
    fn last(c: &Calc) -> String {
        c.screen().into_iter().rev().find_map(|r| match r { Row::Past { result, .. } => Some(result), _ => None }).unwrap()
    }

    #[test]
    fn calculate_like_the_real_one() {
        let mut c = Calc::default();
        keys(&mut c, "sqrt 7 2 exe");
        assert_eq!(last(&c), "6\\sqrt{2}");
        c.press("format");
        assert_eq!(last(&c), "8.485281374");
        c.press("format");
        // carries on from the last answer
        keys(&mut c, "² exe");
        assert_eq!(last(&c), "72");
        // SHIFT and ALPHA only last for one key
        keys(&mut c, "shift 7 ÷ 6 exe");
        assert_eq!(last(&c), "\\frac{\\pi}{6}");
        keys(&mut c, "sin( shift sci ) exe");
        assert_eq!(last(&c), "\\frac{1}{2}");
        c.tap("store:A");
        keys(&mut c, "alpha x × 4 exe");
        assert_eq!(last(&c), "2");
        // up brings back the last line
        keys(&mut c, "up exe");
        assert_eq!(last(&c), "2");
        keys(&mut c, "1 ÷ 0 exe");
        assert!(matches!(c.screen().last(), Some(Row::Error { .. })));
        let kept: Calc = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
        assert_eq!(last(&kept), "2");
    }

    #[test]
    fn equations_have_exact_roots() {
        let mut c = Calc::default();
        fill(&mut c, 1, &[("p0", "1"), ("p1", "− 4"), ("p2", "1")]);
        assert_eq!(outs(&c), [("$x_1$".into(), "2+\\sqrt{3}".into()), ("$x_2$".into(), "2-\\sqrt{3}".into())]);
        fill(&mut c, 1, &[("p2", "clear 1 3")]);
        assert_eq!(out(&c, "x_1"), "2+3i");
        c.tap("pick:eq:1");
        fill(&mut c, 1, &[("p0", "clear 2"), ("p1", "clear − 3"), ("p2", "clear − 1 1"), ("p3", "6")]);
        let mut r: Vec<String> = outs(&c).into_iter().map(|o| o.1).collect();
        r.sort();
        assert_eq!(r, ["-2", "3", "\\frac{1}{2}"].map(String::from));
        c.tap("pick:eq:2");
        // z⁴ + 4 has roots ±1 ± i
        fill(&mut c, 1, &[("p0", "clear 1"), ("p1", "clear"), ("p2", "clear"), ("p3", "clear"), ("p4", "4")]);
        assert_eq!(outs(&c).len(), 4);
        c.press("format");
        assert_eq!(out(&c, "x_1"), "-1+i", "{:?}", outs(&c));
        c.press("format");
        c.tap("pick:eq:3");
        fill(&mut c, 1, &[("s0.0", "2"), ("s0.1", "1"), ("s0.2", "5"), ("s1.0", "1"), ("s1.1", "− 3"), ("s1.2", "6")]);
        assert_eq!(outs(&c), [("$x$".into(), "3".into()), ("$y$".into(), "-1".into())]);
        fill(&mut c, 1, &[("s1.0", "clear 4"), ("s1.1", "clear 2")]);
        assert!(out(&c, "error").contains("unique"));
        c.tap("pick:eq:6");
        fill(&mut c, 1, &[("sf", "cos( x ) − x"), ("sg", "1")]);
        assert_eq!(out(&c, "x"), "0.7390851332");
    }

    #[test]
    fn statistics_and_regression() {
        let mut c = Calc::default();
        fill(&mut c, 2, &[("d0.0", "2 exe 4 exe 4 exe 4 exe 5 exe 5 exe 7 exe 9")]);
        assert_eq!((out(&c, "Mean"), out(&c, "deviation $\\sigma")), ("5".into(), "2".into()));
        assert_eq!((out(&c, "Q_1"), out(&c, "Median"), out(&c, "Q_3")), ("4".into(), "4.5".into(), "6".into()));
        c.tap("wipe");
        c.tap("pick:stat:2");
        fill(&mut c, 2, &[("d0.0", "1 exe 2 exe 2 exe 4 exe 3 exe 5 exe 4 exe 4 exe 5 exe 5")]);
        assert_eq!((out(&c, "$b$"), out(&c, "$a$"), out(&c, "S_{xy}")), ("0.6".into(), "2.2".into(), "6".into()));
        assert_eq!(out(&c, "$r$"), "0.7745966692");
        assert_eq!(out(&c, "Residual"), "2.4");
    }

    #[test]
    fn distributions_match_known_values() {
        let mut c = Calc::default();
        c.tap("pick:want:1");
        fill(&mut c, 3, &[("n", "1 0"), ("p", ". 2 5"), ("hi", "2")]);
        assert!(out(&c, "Probability").starts_with("0.5255928"));
        fill(&mut c, 3, &[("lo", "3"), ("hi", "clear")]);
        assert!(out(&c, "Probability").starts_with("0.47440719"));
        c.tap("pick:dist:1");
        fill(&mut c, 3, &[("mu", "1 0 0"), ("sd", "1 5"), ("lo", "clear 1 3 0"), ("hi", "clear")]);
        assert!(out(&c, "Probability").starts_with("0.02275013"));
        c.tap("pick:want:2");
        fill(&mut c, 3, &[("mu", "clear 0"), ("sd", "clear 1"), ("area", ". 9 7 5")]);
        assert_eq!(out(&c, "x"), "1.959963985");
        c.tap("pick:dist:4");
        fill(&mut c, 3, &[("df", "4"), ("area", "clear . 0 5")]);
        assert!(out(&c, "x").starts_with("9.48772"));
        c.tap("pick:dist:2");
        fill(&mut c, 3, &[("lam", "4 . 5"), ("area", "clear . 3 4")]);
        assert!(out(&c, "P(X\\le 3)").starts_with("0.3422959"));
        c.tap("pick:dist:3");
        c.tap("pick:want:0");
        fill(&mut c, 3, &[("p", "clear . 2"), ("x", "3")]);
        assert_eq!(out(&c, "P(X=x)"), "0.128");
    }

    #[test]
    fn graphs_find_their_features() {
        let mut c = Calc::default();
        fill(&mut c, 4, &[("y1", "x ² − 4 x + 1"), ("y2", "x − 3")]);
        let o = outs(&c);
        let has = |l: &str, p: &str| assert!(o.iter().any(|x| x.0.contains(l) && x.1.contains(p)), "{l} {p} in {o:?}");
        has("y_1$ root", "0.2679491924");
        has("y_1$ minimum", "2,\\,-3");
        has("meets", "1,\\,-2");
        has("meets", "4,\\,1");
        has("y_2$ root", "3,\\,0");
        // no false roots at the asymptotes of tan
        fill(&mut c, 4, &[("y1", "clear tan( x )"), ("y2", "clear"), ("xmin", "− 5"), ("xmax", "5")]);
        assert_eq!(outs(&c).iter().filter(|x| x.0.contains("root")).count(), 3, "{:?}", outs(&c));
        assert!(!outs(&c).iter().any(|x| x.0.contains("mum")));
        let Row::Graph(g) = &c.screen()[0] else { panic!("no graph") };
        assert_eq!(g.curves[0].len(), 5, "tan breaks at its asymptotes");
    }

    #[test]
    fn matrices_vectors_and_tables() {
        let mut c = Calc::default();
        c.tap("pick:rows0:1");
        c.tap("pick:cols0:1");
        fill(&mut c, 6, &[("m0.0.0", "1"), ("m0.0.1", "2"), ("m0.1.0", "3"), ("m0.1.1", "4")]);
        assert_eq!(out(&c, "Determinant"), "-2");
        c.tap("app:0");
        c.tap("put:MatA");
        keys(&mut c, "² exe");
        assert_eq!(last(&c), "\\begin{pmatrix}7 & 10 \\\\ 15 & 22\\end{pmatrix}");
        fill(&mut c, 7, &[("v0.0", "1"), ("v0.1", "2"), ("v0.2", "2"), ("v1.0", "3"), ("v1.1", "0"), ("v1.2", "4")]);
        assert_eq!((out(&c, "Length of A"), out(&c, "Scalar")), ("3".into(), "11".into()));
        fill(&mut c, 5, &[("t1", "x ²"), ("from", "0"), ("to", "1"), ("step", ". 5")]);
        let Some(Row::Grid { cells, .. }) = c.screen().pop() else { panic!() };
        assert_eq!(cells.iter().map(|r| r[1].latex.clone()).collect::<Vec<_>>(), ["0", "\\frac{1}{4}", "1"]);
    }

    #[test]
    fn everything_shown_can_be_typeset() {
        let mut c = Calc::default();
        for menu in ["vars", "catalog", "home", "back"] {
            c.press(menu);
            for r in c.screen() {
                if let Row::Button { latex, .. } = r {
                    let mut e = vec![];
                    crate::tex::parse(&latex, &mut e);
                    assert!(e.is_empty(), "{latex}: {e:?}");
                }
            }
        }
        // no key does nothing or breaks an app
        for app in 0..APPS.len() {
            for m in ["", "shift", "alpha"] {
                for k in KEYS.iter().flat_map(|r| r.iter()) {
                    let mut c = Calc::default();
                    c.tap(&format!("app:{app}"));
                    if !m.is_empty() {
                        c.press(m);
                    }
                    let before = (c.screen(), c.lights(), c.title());
                    c.press(k.id);
                    let after = (c.screen(), c.lights(), c.title());
                    assert!(after != before || ["on", "back", "left", "right", "up", "down", "del", "clear", "exe", "format"].contains(&k.id), "{app} {m} {}", k.id);
                }
            }
        }
    }
}
