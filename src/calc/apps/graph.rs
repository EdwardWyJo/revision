//! Graph&Table: functions of three kinds, what Graph Solve finds on them,
//! tracing along them, and their tables.

use super::super::eval::integrate;
use super::*;

pub(super) const LINES: usize = 6;
pub(super) const TYPES: [&str; 3] = ["$y=$", "$r=$", "Param"];
/// Graph Solve, in the order of the real one's menu.
pub(super) const SOLVES: [&str; 9] = ["", "Root", "Maximum Value", "Minimum Value", "Intersection", "$\\int dx$", "$y$-Intercept", "$x$-Cal", "$y$-Cal"];
const ROOT: usize = 1;
const TOP: usize = 2;
const LOW: usize = 3;
const MEET: usize = 4;
const AREA: usize = 5;
const UP: usize = 6;
const XCAL: usize = 7;
const YCAL: usize = 8;
pub(super) const TRACE: usize = 9;
pub(super) const BETWEEN: usize = 10;
/// How many pieces each curve is drawn in.
const STEPS: usize = 600;
const WINDOW: [&str; 6] = ["xmin", "xmax", "ymin", "ymax", "tmin", "tmax"];

/// One function: which line it is on, its type, and what was typed.
struct Curve {
    line: usize,
    kind: usize,
    f: Vec<Line>,
}
impl Curve {
    fn letter(&self) -> &'static str {
        ["x", "θ", "T"][self.kind]
    }
    /// The point where x, θ or T is t.
    fn point(&self, c: &mut Ctx, t: f64) -> (f64, f64) {
        match self.kind {
            0 => (t, c.along(&self.f[0], "x", t)),
            1 => {
                let r = c.along(&self.f[0], "θ", t);
                let a = if c.deg { t.to_radians() } else { t };
                (r * a.cos(), r * a.sin())
            }
            _ => (c.along(&self.f[0], "T", t), c.along(&self.f[1], "T", t)),
        }
    }
    fn name(&self) -> String {
        match self.kind {
            0 => format!("$y_{}$", self.line),
            1 => format!("$r_{}$", self.line),
            _ => format!("Graph {}", self.line),
        }
    }
}

/// Where the pointer is, what it says there, and any area shaded.
pub(super) struct Pointing {
    pub label: String,
    pub latex: String,
    pub at: Option<(f64, f64)>,
    pub shade: Vec<(f64, f64)>,
}

fn steps(lo: f64, hi: f64) -> Vec<f64> {
    (0..=STEPS).map(|i| lo + (hi - lo) * i as f64 / STEPS as f64).collect()
}
fn plain(v: f64) -> String {
    Num::about(v).latex(false)
}

impl Calc {
    pub(super) fn kind_of(&self, line: usize) -> usize {
        self.pick(&format!("ty{line}")).min(2)
    }
    fn parts(&self, line: usize) -> Vec<String> {
        if self.kind_of(line) == 2 { vec![format!("xt{line}"), format!("yt{line}")] } else { vec![format!("y{line}")] }
    }
    /// The lines on the Function tab: those used, and at least one more.
    pub(super) fn function_ids(&self) -> Vec<String> {
        let used = (1..=LINES).rev().find(|i| self.parts(*i).iter().any(|p| typed(&self.field(p)))).unwrap_or(0);
        (1..=(used + 1).clamp(3, LINES)).flat_map(|i| self.parts(i)).collect()
    }
    pub(super) fn functions(&self, v: &mut Vec<Row>) {
        v.push(self.item("menu:gsetup", "Setup", "", ""));
        for id in self.function_ids() {
            let line = id.trim_start_matches(|c: char| !c.is_ascii_digit()).to_string();
            let name = match (self.kind_of(line.parse().unwrap_or(1)), id.starts_with('x')) {
                (0, _) => format!("$y_{line}=$"),
                (1, _) => format!("$r_{line}=$"),
                (_, true) => format!("$x_{line}=$"),
                _ => format!("$y_{line}=$"),
            };
            let mut row = self.input(&id, &name);
            if let Row::Input { off, .. } = &mut row {
                *off = self.pick(&format!("off{line}")) == 1;
            }
            v.push(row);
        }
        v.push(self.button("go", "Draw Graph"));
        v.push(self.button("go:table", "Display Table"));
    }
    /// A new type applies to the lines that are still empty.
    pub(super) fn set_type(&mut self, kind: usize) {
        for i in 1..=LINES {
            if !self.parts(i).iter().any(|p| typed(&self.field(p))) {
                self.picks.insert(format!("ty{i}"), kind.min(2));
            }
        }
    }
    pub(super) fn wipe_functions(&mut self) {
        for i in 1..=LINES {
            for id in [format!("y{i}"), format!("xt{i}"), format!("yt{i}")] {
                self.fields.remove(&id);
            }
            self.picks.remove(&format!("off{i}"));
        }
        self.set_type(self.pick("gtype"));
        self.dialog = 0;
        if let Some(first) = self.function_ids().into_iter().next() {
            self.go_to(first);
        }
    }
    /// Turns the highlighted function's graph off or on.
    pub(super) fn switch(&mut self) {
        let now = self.now();
        let line = now.trim_start_matches(|c: char| !c.is_ascii_digit());
        if line.is_empty() || now.starts_with("go") {
            self.error = "Highlight a function first".into();
            return;
        }
        let k = format!("off{line}");
        self.picks.insert(k.clone(), 1 - self.pick(&k).min(1));
    }
    /// The letter the x key types here.
    pub(super) fn letter_here(&self) -> &'static str {
        let now = self.now();
        if now == "tx" {
            return "x";
        }
        if (self.app(), self.tab(), self.dialog) != (GRAPH, 0, 0) {
            "x"
        } else if now.starts_with("xt") || now.starts_with("yt") {
            "T"
        } else if now.starts_with('y') && self.kind_of(now[1..].parse().unwrap_or(1)) == 1 {
            "θ"
        } else {
            "x"
        }
    }

    fn curves(&self) -> Res<Vec<Curve>> {
        let mut c = self.ctx();
        let v: Vec<Curve> = (1..=LINES)
            .filter(|i| self.pick(&format!("off{i}")) == 0)
            .map(|i| Curve { line: i, kind: self.kind_of(i), f: self.parts(i).iter().map(|p| self.field(p).row).collect() })
            .filter(|f| f.f.iter().all(|r| !r.is_empty()))
            .collect();
        if v.is_empty() {
            return err("Type a function on the Function tab first");
        }
        // the first evaluation gives a proper message for a mistake
        for f in &v {
            c.vars.insert(f.letter().into(), Num::real(0.7391));
            for r in &f.f {
                if let Err(m) = c.eval(r)
                    && (m.contains("sense") || m.contains("missing") || m.contains("comma"))
                {
                    return Err(m);
                }
            }
        }
        Ok(v)
    }

    fn preset(&self, i: usize) -> [String; 6] {
        let w = match (i, self.deg) {
            (1, true) => ["-540", "540", "-1.6", "1.6"],
            (1, false) => ["-3π", "3π", "-1.6", "1.6"],
            (2, _) => ["-10", "10", "-10", "10"],
            _ => ["-6.3", "6.3", "-3.8", "3.8"],
        };
        let t = if self.deg { "360" } else { "2π" };
        [w[0], w[1], w[2], w[3], "0", t].map(String::from)
    }
    pub(super) fn set_preset(&mut self, i: usize) {
        for (id, v) in WINDOW.iter().zip(self.preset(i)) {
            self.fields.insert(id.to_string(), Editor::of(&v));
        }
        self.go_to("go".into());
    }
    pub(super) fn window_ids(&self) -> Vec<&'static str> {
        let t = (1..=LINES).any(|i| self.kind_of(i) > 0 && self.parts(i).iter().all(|p| typed(&self.field(p))));
        WINDOW[..if t { 6 } else { 4 }].to_vec()
    }
    /// Opens a dialog with its usual values in any gaps.
    pub(super) fn open_dialog(&mut self, d: usize) {
        self.dialog = d;
        self.typing = false;
        self.focus.remove(&self.place());
        let usual: Vec<(&str, String)> = match d {
            1 => WINDOW.into_iter().zip(self.preset(0)).collect(),
            2 => [("from", "1"), ("to", "5"), ("step", "1")].map(|x| (x.0, x.1.to_string())).to_vec(),
            _ => vec![],
        };
        for (id, v) in usual {
            if !typed(&self.field(id)) {
                self.fields.insert(id.into(), Editor::of(&v));
            }
        }
        if d > 2 {
            for id in ["tx", "ilo", "ihi", "ycal"] {
                self.fields.remove(id);
            }
        }
    }
    pub(super) fn dialog_rows(&self, v: &mut Vec<Row>) -> Res<()> {
        match self.dialog {
            1 => {
                v.push(self.item("menu:presets", "Pre-set Windows", "", ""));
                for id in self.window_ids() {
                    let t = if (1..=LINES).any(|i| self.kind_of(i) == 2) { "T" } else { "\\theta" };
                    let l = if id.starts_with('t') { t } else { &id[..1] };
                    v.push(self.input(id, &format!("${l}$ {}", if id.ends_with("min") { "Minimum" } else { "Maximum" })));
                }
                v.push(self.button("go", "Draw Graph"));
            }
            2 => v.extend([self.input("from", "Start"), self.input("to", "End"), self.input("step", "Step"), self.button("go", "OK")]),
            d => {
                match d {
                    3 => {
                        let f = self.curves()?;
                        let l = ["$x$", "$\\theta$", "$T$"][f[self.pick("curve") % f.len()].kind];
                        v.push(self.input("tx", l));
                    }
                    4 => v.extend([self.input("ilo", "Lower"), self.input("ihi", "Upper")]),
                    _ => v.push(self.input("ycal", "$y$")),
                }
                v.push(self.button("go", "OK"));
                self.graphs(v)?;
            }
        }
        Ok(())
    }
    /// OK on a dialog.
    pub(super) fn dialog_done(&mut self) {
        let d = std::mem::take(&mut self.dialog);
        self.typing = false;
        match d {
            1 => {
                self.before = None;
                if self.plot().is_ok_and(|g| !g.curves.iter().flatten().flatten().any(|p| p.1 >= g.y.0 && p.1 <= g.y.1 && p.0 >= g.x.0 && p.0 <= g.x.1)) {
                    self.open("range");
                }
            }
            3..=5 => {
                let id = ["tx", "ilo", "ycal"][d - 3];
                let v = self.ctx().num(&self.field(id).row).and_then(|n| n.to_real());
                match (d, v) {
                    (_, Err(m)) => {
                        self.error = m;
                        self.dialog = d;
                    }
                    (3, Ok(t)) => {
                        self.spot = Some(t);
                        self.reveal();
                    }
                    _ => {
                        let s = if d == 5 { XCAL } else { self.pick("area").max(AREA) };
                        self.picks.insert("solve".into(), s);
                        self.picks.insert("nth".into(), 0);
                        self.picks.insert("curve".into(), 0);
                        self.check();
                    }
                }
            }
            _ => {}
        }
    }
    /// Leaves Graph Solve again if it has nothing to show.
    fn check(&mut self) {
        if let Err(m) = self.pointing() {
            self.picks.insert("solve".into(), 0);
            self.error = m;
        }
        self.reveal();
    }
    /// Moves the view when the point it has found is off the screen.
    fn reveal(&mut self) {
        let (Ok(Some(Pointing { at: Some((x, y)), .. })), Ok(w)) = (self.pointing(), self.window(&self.ctx())) else { return };
        let inside = |v: f64, a: f64, b: f64| v >= a && v <= b;
        if inside(x, w[0], w[1]) && inside(y, w[2], w[3]) {
            return;
        }
        // just far enough for the point to sit a quarter of the way in
        let slide = |v: f64, a: f64, b: f64| {
            let q = (b - a) / 4.0;
            if v < a { v - q - a } else if v > b { v + q - b } else { 0.0 }
        };
        let (dx, dy) = (slide(x, w[0], w[1]), slide(y, w[2], w[3]));
        self.before.get_or_insert([w[0], w[1], w[2], w[3]]);
        self.set_window([w[0] + dx, w[1] + dx, w[2] + dy, w[3] + dy]);
    }
    pub(super) fn solve_for(&mut self, what: usize) {
        self.picks.insert("nth".into(), 0);
        self.picks.insert("curve".into(), 0);
        self.spot = None;
        if [AREA, BETWEEN].contains(&what) {
            self.picks.insert("area".into(), what);
            return self.open_dialog(4);
        }
        if what == XCAL {
            return self.open_dialog(5);
        }
        self.picks.insert("solve".into(), what);
        self.check();
        if what == YCAL && self.error.is_empty() {
            self.open_dialog(3);
        }
    }
    pub(super) fn tracing(&self) -> bool {
        (self.app(), self.tab(), self.dialog) == (GRAPH, 1, 0) && [TRACE, YCAL].contains(&self.pick("solve"))
    }

    fn window(&self, c: &Ctx) -> Res<[f64; 6]> {
        let mut w = [0.0; 6];
        for ((w, id), usual) in w.iter_mut().zip(WINDOW).zip(self.preset(0)) {
            let e = self.field(id);
            *w = c.num(&if typed(&e) { e } else { Editor::of(&usual) }.row)?.to_real()?;
        }
        if w[0] >= w[1] || w[2] >= w[3] || w[4] >= w[5] {
            return err("Each minimum in the view window needs to be less than its maximum");
        }
        Ok(w)
    }
    fn span(f: &Curve, w: &[f64; 6]) -> (f64, f64) {
        if f.kind == 0 { (w[0], w[1]) } else { (w[4], w[5]) }
    }

    pub(super) fn plot(&self) -> Res<Graph> {
        let mut c = self.ctx();
        let w = self.window(&c)?;
        let mut g = Graph { x: (w[0], w[1]), y: (w[2], w[3]), ..Default::default() };
        for f in self.curves()? {
            let (lo, hi) = Calc::span(&f, &w);
            let mut parts: Vec<Vec<(f64, f64)>> = vec![vec![]];
            let mut last: Option<(f64, f64, f64)> = None;
            for t in steps(lo, hi) {
                let (x, y) = f.point(&mut c, t);
                if !(x.is_finite() && y.is_finite()) {
                    parts.push(vec![]);
                    last = None;
                    continue;
                }
                // a long way in one step is an asymptote, unless the middle is on the way
                if let Some((s, a, b)) = last
                    && ((y - b).abs() > (w[3] - w[2]) * 0.75 || (x - a).abs() > (w[1] - w[0]) * 0.75)
                {
                    let (p, q) = f.point(&mut c, (s + t) / 2.0);
                    let on = |m: f64, a: f64, b: f64, big: f64| m.is_finite() && m >= a.min(b) - big * 0.2 && m <= a.max(b) + big * 0.2;
                    if !on(q, y, b, (y - b).abs()) || !on(p, x, a, (x - a).abs()) || f.kind == 0 && y.signum() != b.signum() && q.abs() > y.abs().max(b.abs()) {
                        parts.push(vec![]);
                    }
                }
                last = Some((t, x, y));
                if let Some(p) = parts.last_mut() {
                    p.push((x, y));
                }
            }
            parts.retain(|p| p.len() > 1);
            g.curves.push(parts);
            g.lines.push(f.line - 1);
        }
        Ok(g)
    }

    /// Everything of one kind that Graph Solve can point at.
    fn hits(&self, what: usize) -> Res<Vec<(String, f64, f64)>> {
        let mut c = self.ctx();
        let w = self.window(&c)?;
        let level = if what == XCAL { c.num(&self.field("ycal").row)?.to_real()? } else { 0.0 };
        let curves = self.curves()?;
        let mut out = vec![];
        for (k, f) in curves.iter().enumerate() {
            let (lo, hi) = Calc::span(f, &w);
            let ts = steps(lo, hi);
            let pts: Vec<(f64, f64)> = ts.iter().map(|t| f.point(&mut c, *t)).collect();
            let ys: Vec<f64> = pts.iter().map(|p| p.1).collect();
            let tall = w[3] - w[2];
            let mut add = |c: &mut Ctx, t: f64, flat: Option<f64>| {
                let (x, y) = f.point(c, t);
                out.push((f.name(), x, flat.unwrap_or(y)));
            };
            match what {
                ROOT | XCAL => {
                    let gap: Vec<f64> = ys.iter().map(|y| y - level).collect();
                    let mut at = crossings(&ts, &gap, &mut |t| f.point(&mut c, t).1 - level, tall);
                    // and where it only touches
                    for t in turning(&ts, &gap, &mut |t| f.point(&mut c, t).1 - level) {
                        if (f.point(&mut c, t).1 - level).abs() < 1e-9 * (1.0 + tall) && !at.iter().any(|a| (a - t).abs() < (hi - lo) * 1e-6) {
                            at.push(t);
                        }
                    }
                    at.sort_by(f64::total_cmp);
                    at.into_iter().for_each(|t| add(&mut c, t, Some(level)));
                }
                TOP | LOW => {
                    for t in turning(&ts, &ys, &mut |t| f.point(&mut c, t).1) {
                        let side = f.point(&mut c, t + (hi - lo) / STEPS as f64).1;
                        if (side < f.point(&mut c, t).1) == (what == TOP) {
                            add(&mut c, t, None);
                        }
                    }
                }
                UP if f.kind == 0 => add(&mut c, 0.0, None),
                UP => {
                    let xs: Vec<f64> = pts.iter().map(|p| p.0).collect();
                    for t in crossings(&ts, &xs, &mut |t| f.point(&mut c, t).0, w[1] - w[0]) {
                        add(&mut c, t, None);
                    }
                }
                _ => {
                    for h in curves[k + 1..].iter().filter(|h| h.kind == 0 && f.kind == 0) {
                        let gap: Vec<f64> = ts.iter().zip(&ys).map(|(t, y)| y - h.point(&mut c, *t).1).collect();
                        for t in crossings(&ts, &gap, &mut |t| f.point(&mut c, t).1 - h.point(&mut c, t).1, tall) {
                            out.push((format!("$y_{}$ and $y_{}$", f.line, h.line), t, f.point(&mut c, t).1));
                        }
                    }
                }
            }
        }
        out.retain(|h| h.1.is_finite() && h.2.is_finite());
        Ok(out)
    }

    #[cfg(test)]
    pub(super) fn hits_for_tests(&self, what: usize) -> usize {
        self.hits(what).unwrap().len()
    }

    /// Where Trace or Graph Solve is pointing.
    pub(super) fn pointing(&self) -> Res<Option<Pointing>> {
        let what = self.pick("solve");
        if what == 0 {
            return Ok(None);
        }
        let mut c = self.ctx();
        let w = self.window(&c)?;
        let curves = self.curves()?;
        let which = self.pick("curve") % curves.len();
        let f = &curves[which];
        if [TRACE, YCAL].contains(&what) {
            let (lo, hi) = Calc::span(f, &w);
            let t = self.spot.unwrap_or((lo + hi) / 2.0);
            let (x, y) = f.point(&mut c, t);
            let show = |v: f64| if v.is_finite() { plain(v) } else { "\\text{ERROR}".into() };
            let latex = match f.kind {
                0 => format!("x={},\\;y={}", plain(x), show(y)),
                1 => format!("\\theta={},\\;r={}", plain(t), show(c.along(&f.f[0], "θ", t))),
                _ => format!("T={},\\;x={},\\;y={}", plain(t), show(x), show(y)),
            };
            return Ok(Some(Pointing { label: f.name(), latex, at: (x.is_finite() && y.is_finite()).then_some((x, y)), shade: vec![] }));
        }
        if [AREA, BETWEEN].contains(&what) {
            let flat: Vec<&Curve> = curves.iter().filter(|f| f.kind == 0).collect();
            let (a, b) = (c.num(&self.field("ilo").row)?.to_real()?, c.num(&self.field("ihi").row)?.to_real()?);
            let Some(f) = flat.get(which % flat.len().max(1)) else { return err("This needs a function of the type y=") };
            let mut other = c.clone();
            let mut under = |x: f64| if what == BETWEEN { flat.get(1).map_or(f64::NAN, |g| other.along(&g.f[0], "x", x)) } else { 0.0 };
            if what == BETWEEN && flat.len() < 2 {
                return err("This needs two functions of the type y=");
            }
            let f = if what == BETWEEN { flat[0] } else { *f };
            let total = integrate(&mut |x| f.point(&mut c, x).1 - under(x), a, b)?;
            let xs: Vec<f64> = (0..=160).map(|i| a + (b - a) * i as f64 / 160.0).collect();
            let mut shade: Vec<(f64, f64)> = xs.iter().map(|x| f.point(&mut c, *x)).collect();
            shade.extend(xs.iter().rev().map(|x| (*x, under(*x))));
            let mut latex = plain(total);
            if what == BETWEEN {
                let area = integrate(&mut |x| (f.point(&mut c, x).1 - under(x)).abs(), a, b).unwrap_or(total);
                latex = format!("{latex},\\;\\text{{area}}={}", plain(area));
            }
            let label = if what == BETWEEN { "$\\int(y_1-y_2)\\,dx$".to_string() } else { format!("$\\int y_{}\\,dx$", f.line) };
            shade.retain(|p| p.1.is_finite());
            return Ok(Some(Pointing { label, latex, at: None, shade }));
        }
        let mut hits = self.hits(what)?;
        if hits.is_empty() {
            return err(if what == MEET && curves.len() < 2 { "This needs two graphs" } else { "Not found in this window" });
        }
        let n = hits.len();
        let (label, x, y) = hits.swap_remove(self.pick("nth").min(n - 1));
        Ok(Some(Pointing { label, latex: format!("x={},\\;y={}", plain(x), plain(y)), at: Some((x, y)), shade: vec![] }))
    }

    /// The arrow keys on a graph: along the curve, between points, or moving the window.
    pub(super) fn steer(&mut self, dx: isize, dy: isize) {
        let what = self.pick("solve");
        let c = self.ctx();
        let (Ok(w), Ok(curves)) = (self.window(&c), self.curves()) else { return };
        if what == 0 {
            let (a, b) = ((w[1] - w[0]) / 8.0 * dx as f64, (w[3] - w[2]) / 8.0 * -dy as f64);
            return self.set_window([w[0] + a, w[1] + a, w[2] + b, w[3] + b]);
        }
        let which = self.pick("curve") % curves.len();
        if [TRACE, YCAL, AREA].contains(&what) && dy != 0 {
            self.picks.insert("curve".into(), (which as isize + dy).rem_euclid(curves.len() as isize) as usize);
            // different types run over different values
            if curves.iter().any(|f| f.kind != curves[which].kind) {
                self.spot = None;
            }
        } else if [TRACE, YCAL].contains(&what) {
            let (lo, hi) = Calc::span(&curves[which], &w);
            let step = (hi - lo) / 150.0;
            let t = self.spot.unwrap_or((lo + hi) / 2.0) + step * dx as f64;
            self.spot = Some(t.clamp(lo.min(t - step), hi.max(t + step)));
        } else if ![AREA, BETWEEN].contains(&what) {
            let most = self.hits(what).map_or(0, |h| h.len().saturating_sub(1));
            let d = if dx != 0 { dx } else { dy };
            self.picks.insert("nth".into(), (self.pick("nth") as isize + d).clamp(0, most as isize) as usize);
        }
        self.reveal();
    }

    pub(super) fn zoom(&mut self, how: &str) {
        let c = self.ctx();
        let Ok(w) = self.window(&c) else { return };
        let now = [w[0], w[1], w[2], w[3]];
        if how == "all" {
            if let Some(b) = self.before.take() {
                self.set_window(b);
            }
            return;
        }
        self.before.get_or_insert(now);
        if how == "auto" {
            if let Some(b) = self.fitted(&w) {
                self.set_window(b);
            }
            return;
        }
        let f = if how == "in" { 0.25 } else { 1.0 };
        let around = |a: f64, b: f64| ((a + b) / 2.0 - (b - a) * f, (a + b) / 2.0 + (b - a) * f);
        let ((a, b), (c, d)) = (around(w[0], w[1]), around(w[2], w[3]));
        self.set_window([a, b, c, d]);
    }
    /// A window that shows the graphs, without the wildest values.
    fn fitted(&self, w: &[f64; 6]) -> Option<[f64; 4]> {
        let mut c = self.ctx();
        let curves = self.curves().ok()?;
        let pts: Vec<(f64, f64)> = curves.iter().flat_map(|f| { let (a, b) = Calc::span(f, w); steps(a, b).into_iter().map(|t| f.point(&mut c, t)).collect::<Vec<_>>() }).filter(|p| p.0.is_finite() && p.1.is_finite()).collect();
        let fit = |mut v: Vec<f64>| -> Option<(f64, f64)> {
            v.sort_by(f64::total_cmp);
            let q = |t: f64| v.get(((v.len().max(1) - 1) as f64 * t) as usize).copied();
            let (a, b) = (q(0.04)?, q(0.96)?);
            let room = (b - a).max(1e-9) * 0.6;
            let (lo, hi) = (q(0.0)?.max(a - room), q(1.0)?.min(b + room));
            let pad = ((hi - lo) * 0.08).max(if hi - lo < 1e-9 { 1.0 } else { 0.0 });
            Some((lo - pad, hi + pad))
        };
        let y = fit(pts.iter().map(|p| p.1).collect())?;
        let x = if curves.iter().any(|f| f.kind == 0) { (w[0], w[1]) } else { fit(pts.iter().map(|p| p.0).collect())? };
        Some([x.0, x.1, y.0, y.1])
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

    pub(super) fn graphs(&self, v: &mut Vec<Row>) -> Res<()> {
        let mut g = self.plot()?;
        let p = if self.dialog == 0 { self.pointing()? } else { None };
        if let Some(p) = &p {
            g.at = p.at;
            g.shade = p.shade.clone();
        }
        v.push(Row::Graph(g));
        if let Some(p) = p {
            v.push(Row::Out { label: p.label, latex: p.latex });
        }
        Ok(())
    }

    pub(super) fn table(&self, v: &mut Vec<Row>) -> Res<()> {
        let c = self.ctx();
        let n = |id: &str, or: f64| -> Res<f64> {
            let e = self.field(id);
            if e.is_empty() { Ok(or) } else { c.num(&e.row)?.to_real() }
        };
        let mut fs = self.curves()?;
        let kind = fs[0].kind;
        fs.retain(|f| f.kind == kind);
        let (a, b, s) = (n("from", 1.0)?, n("to", 5.0)?, n("step", 1.0)?);
        if s <= 0.0 || b < a || (b - a) / s > 200.0 {
            return err("Use a step above 0, with no more than 200 rows");
        }
        let mut c2 = c.clone();
        let mut head = vec![["$x$", "$\\theta$", "$T$"][kind].to_string()];
        for f in &fs {
            head.extend(if kind == 2 { vec![format!("$x_{}$", f.line), format!("$y_{}$", f.line)] } else { vec![f.name()] });
        }
        let cells = (0..=((b - a) / s + 1e-9) as usize)
            .map(|i| {
                let x = Num::found(a + s * i as f64);
                c2.vars.insert(fs[0].letter().into(), x.clone());
                let mut row = vec![self.show(&x)];
                row.extend(fs.iter().flat_map(|f| &f.f).map(|f| c2.num(f).map_or("\\text{ERROR}".into(), |y| self.show(&y))));
                row.into_iter().map(|latex| Cell { id: String::new(), latex, focus: false }).collect()
            })
            .collect();
        v.push(Row::Grid { head, cells });
        Ok(())
    }
}
