//! The Distribution app: probabilities, their picture, and working back from an area.

use super::*;

const BINOMIAL: usize = 0;
const NORMAL: usize = 1;
const POISSON: usize = 2;
const GEOMETRIC: usize = 3;
const CHI: usize = 4;

/// A distribution with its parameters filled in.
struct Dist {
    kind: usize,
    a: f64,
    b: f64,
}

impl Dist {
    fn smooth(&self) -> bool {
        [NORMAL, CHI].contains(&self.kind)
    }
    fn bottom(&self) -> f64 {
        (self.kind == GEOMETRIC) as u8 as f64
    }
    fn mass(&self, x: f64) -> f64 {
        match self.kind {
            _ if x.fract() != 0.0 || x < self.bottom() => 0.0,
            BINOMIAL => dist::binomial(self.a, self.b, x),
            POISSON => dist::poisson(self.a, x),
            _ => dist::geometric(self.a, x),
        }
    }
    /// The height of a smooth curve.
    fn height(&self, x: f64) -> f64 {
        if self.kind == NORMAL {
            return (-((x - self.a) / self.b).powi(2) / 2.0).exp() / (self.b * std::f64::consts::TAU.sqrt());
        }
        let k = self.a / 2.0;
        if x <= 0.0 { 0.0 } else { ((k - 1.0) * x.ln() - x / 2.0 - k * 2f64.ln() - dist::ln_gamma(k)).exp() }
    }
    fn below(&self, x: f64) -> f64 {
        let (a, b) = (self.a, self.b);
        match self.kind {
            NORMAL => dist::normal((x - a) / b),
            CHI => if x <= 0.0 { 0.0 } else { 1.0 - dist::chi_upper(x, a) },
            GEOMETRIC => if x < 1.0 { 0.0 } else { 1.0 - (1.0 - a).powf(x.floor()) },
            BINOMIAL if x >= a => 1.0,
            _ => {
                // far out in the tail everything has been counted
                let top = x.floor().min(a + 60.0 * (a.sqrt() + 1.0) + if self.kind == BINOMIAL { a } else { 0.0 });
                (0..=top.max(-1.0) as i64).map(|i| self.mass(i as f64)).sum::<f64>().min(1.0)
            }
        }
    }
    fn above(&self, x: f64) -> f64 {
        match self.kind {
            NORMAL => dist::normal((self.a - x) / self.b),
            CHI => if x <= 0.0 { 1.0 } else { dist::chi_upper(x, self.a) },
            GEOMETRIC => if x <= 1.0 { 1.0 } else { (1.0 - self.a).powf(x.ceil() - 1.0) },
            _ => (1.0 - self.below(x.ceil() - 1.0)).max(0.0),
        }
    }
    fn between(&self, l: f64, h: f64) -> f64 {
        let p = if self.kind == NORMAL && l > self.a {
            self.above(l) - self.above(h)
        } else {
            self.below(h) - self.below(if self.smooth() { l } else { l.ceil() - 1.0 })
        };
        p.max(0.0)
    }
    /// The smallest whole number with at least p at or below it.
    fn reach(&self, p: f64) -> f64 {
        let mut x = self.bottom();
        let mut total = self.mass(x);
        while total < p - 1e-12 && x < 1e6 {
            x += 1.0;
            total += self.mass(x);
        }
        x
    }

    /// The curve or bars, with the part that is counted filled in.
    fn picture(&self, lo: f64, hi: f64) -> Graph {
        let (a, b) = (self.a, self.b);
        if self.smooth() {
            let (from, to) = if self.kind == NORMAL { (a - 4.0 * b, a + 4.0 * b) } else { (0.0, a + 5.0 * (2.0 * a).sqrt()) };
            let xs = |l: f64, h: f64| (0..=240).map(move |i| l + (h - l) * i as f64 / 240.0);
            // with 1 degree of freedom the curve starts infinitely high
            let first = from + (to - from) / 150.0;
            let most = xs(if self.kind == CHI { first } else { from }, to).map(|x| self.height(x)).fold(0.0, f64::max);
            let pt = |x: f64| { let y = self.height(x); (x, if x <= from && self.kind == CHI && a == 2.0 { 0.5 } else { y.min(most * 1.3) }) };
            let (l, h) = (lo.max(from), hi.min(to));
            let mut shade = vec![];
            if l < h {
                shade.push((l, 0.0));
                shade.extend(xs(l, h).map(pt));
                shade.push((h, 0.0));
            }
            return Graph { x: (from, to), y: (-most * 0.14, most * 1.12), curves: vec![vec![xs(from, to).map(pt).collect()]], lines: vec![0], shade, ..Default::default() };
        }
        let (mean, sd) = match self.kind {
            BINOMIAL => (a * b, (a * b * (1.0 - b)).sqrt()),
            POISSON => (a, a.sqrt()),
            _ => (1.0 / a, (1.0 - a).sqrt() / a),
        };
        let from = (mean - 4.5 * sd - 1.0).floor().max(self.bottom());
        let to = (mean + 4.5 * sd + 1.0).ceil().min(if self.kind == BINOMIAL { a } else { f64::MAX });
        let every = ((to - from) / 160.0).ceil().max(1.0);
        let bars: Vec<(f64, f64, bool)> = (0..=((to - from) / every) as i64).map(|i| { let x = from + every * i as f64; (x, self.mass(x), x >= lo && x <= hi) }).collect();
        let most = bars.iter().map(|b| b.1).fold(0.0, f64::max);
        Graph { x: (from - every, to + every), y: (-most * 0.14, most * 1.12), bars, ..Default::default() }
    }
}

/// A number as it would be typed, to 12 significant figures.
fn digits(x: f64) -> String {
    let places = if x == 0.0 { 0 } else { (11 - x.abs().log10().floor() as i32).clamp(1, 15) as usize };
    let s = format!("{x:.places$}");
    if !s.contains('.') {
        return s;
    }
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" { "0".into() } else { s.into() }
}

impl Calc {
    /// The inverse used to be a fifth tail, and is now done from the results.
    pub(super) fn tail(&self) -> usize {
        let t = self.pick("tail");
        if t > 3 || t == 3 && self.continuous() { 0 } else { t }
    }
    pub(super) fn bounds(&self) -> &'static [&'static str] {
        if self.tail() == 1 { &["lo", "hi"] } else { &["x"] }
    }
    fn params(&self) -> &'static [&'static str] {
        match self.pick("dist") {
            BINOMIAL => &["n", "p"],
            NORMAL => &["mu", "sd"],
            POISSON => &["lam"],
            GEOMETRIC => &["p"],
            _ => &["df"],
        }
    }
    /// The Setup tab, in the real one's order: where, then the parameters.
    pub(super) fn dist_ids(&self) -> Vec<&'static str> {
        [self.bounds(), self.params()].concat()
    }
    fn filled(&self, id: &str) -> Res<f64> {
        let e = self.field(id);
        if e.is_empty() { err("Fill in the values on the Setup tab first") } else { self.ctx().num(&e.row)?.to_real() }
    }
    fn dist(&self) -> Res<Dist> {
        let kind = self.pick("dist").min(4);
        let ids = self.params();
        let a = self.filled(ids[0])?;
        let b = if ids.len() > 1 { self.filled(ids[1])? } else { 0.0 };
        match kind {
            BINOMIAL if a < 0.0 || a.fract() != 0.0 || a > 1e6 => err("Numtrial needs to be a whole number"),
            BINOMIAL if !(0.0..=1.0).contains(&b) => err("p needs to be from 0 to 1"),
            NORMAL if b <= 0.0 => err("σ needs to be more than 0"),
            POISSON if a <= 0.0 || a > 1e6 => err("λ needs to be more than 0"),
            GEOMETRIC if a <= 0.0 || a > 1.0 => err("p needs to be more than 0 and at most 1"),
            CHI if a < 1.0 || a.fract() != 0.0 => err("The degrees of freedom need to be a whole number"),
            _ => Ok(Dist { kind, a, b }),
        }
    }
    /// Which values are counted, and their probability.
    fn chance(&self, d: &Dist) -> Res<(f64, f64, f64)> {
        let inf = f64::INFINITY;
        Ok(match self.tail() {
            0 => { let x = self.filled("x")?; (-inf, x, d.below(x)) }
            1 => {
                let (l, h) = (self.filled("lo")?, self.filled("hi")?);
                if l > h {
                    return err("Lower needs to be less than Upper");
                }
                (l, h, d.between(l, h))
            }
            2 => { let x = self.filled("x")?; (x, inf, d.above(x)) }
            _ => { let x = self.filled("x")?; (x, x, d.mass(x)) }
        })
    }

    pub(super) fn distributions(&self, v: &mut Vec<Row>, results: bool) -> Res<()> {
        let tail = self.tail();
        let label = |id: &str| match id {
            "n" => "Numtrial",
            "p" => "$p$",
            "mu" => "$\\mu$",
            "sd" => "$\\sigma$",
            "lam" => "$\\lambda$",
            "df" => "$df$",
            "lo" => "Lower",
            "hi" => "Upper",
            _ => "$x$",
        };
        if !results {
            v.push(self.item("menu:tail", "Tail", "", TAILS[tail]));
            for id in self.dist_ids() {
                v.push(self.input(id, label(id)));
            }
            v.push(self.button("go", "Execute"));
            return Ok(());
        }
        let d = self.dist()?;
        for id in self.bounds() {
            v.push(self.input(id, label(id)));
        }
        let (lo, hi, p) = self.chance(&d)?;
        let writing = self.now() == "area" && self.typing;
        if tail == 3 {
            v.push(Row::Out { label: format!("${}$", TAILS[3]), latex: decimal(p) });
        } else {
            let mut row = self.input("area", &format!("${}$", TAILS[tail]));
            if let Row::Input { latex, .. } = &mut row
                && !writing
            {
                *latex = decimal(p);
            }
            v.push(row);
        }
        v.push(Row::Graph(d.picture(lo, hi)));
        if self.pick("inv") == 1 && !d.smooth() && tail != 1 {
            // the values either side, for a critical region
            for x in if tail == 0 { [hi - 1.0, hi] } else { [lo, lo + 1.0] } {
                if x >= d.bottom() {
                    let (s, q) = if tail == 0 { ("\\le", d.below(x)) } else { ("\\ge", d.above(x)) };
                    v.push(Row::Out { label: format!("$P(X{s} {x})$"), latex: decimal(q) });
                }
            }
        }
        Ok(())
    }

    /// EXE on the results: a new value, or a new area to work back from.
    pub(super) fn recalculate(&mut self, id: &str) {
        let was = std::mem::take(&mut self.typing);
        if id != "area" {
            self.picks.insert("inv".into(), 0);
            return;
        }
        if !was {
            return;
        }
        let r = self.dist().and_then(|d| Ok((d, self.ctx().num(&self.field("area").row)?.to_real()?)));
        self.fields.remove("area");
        let (d, p) = match r {
            Ok(x) => x,
            Err(m) => {
                self.error = m;
                return;
            }
        };
        if p <= 0.0 || p >= 1.0 {
            self.error = "The area needs to be between 0 and 1".into();
            return;
        }
        // 0.2 comes back as 0.2, not 0.1999999999
        let smooth = |q: f64| if d.kind == NORMAL { d.a + d.b * dist::inv_normal(q) } else { dist::inv_chi(1.0 - q, d.a) };
        let x: Vec<(&str, f64)> = match self.tail() {
            1 if d.kind == NORMAL => vec![("lo", smooth((1.0 - p) / 2.0)), ("hi", smooth((1.0 + p) / 2.0))],
            1 => {
                self.error = "For Lower and Upper, this only works with the normal distribution".into();
                return;
            }
            0 if d.smooth() => vec![("x", smooth(p))],
            2 if d.kind == CHI => vec![("x", dist::inv_chi(p, d.a))],
            2 if d.smooth() => vec![("x", 2.0 * d.a - smooth(p))],
            0 => vec![("x", d.reach(p))],
            _ => {
                // the largest value with at least p at or above it
                let mut x = d.reach((1.0 - p).max(0.0));
                while d.above(x + 1.0) >= p - 1e-12 && x < 1e6 {
                    x += 1.0;
                }
                while x > d.bottom() && d.above(x) < p - 1e-12 {
                    x -= 1.0;
                }
                vec![("x", x)]
            }
        };
        for (id, x) in x {
            self.fields.insert(id.into(), Editor::of(&digits(x)));
        }
        self.picks.insert("inv".into(), 1);
    }
}
