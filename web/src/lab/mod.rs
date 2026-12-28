//! Experiments to try: each has settings to change, a picture that moves,
//! readings with believable uncertainty, and a graph whose gradient gives a result.
//!
//! A picture is worked out from the settings and the time alone, so nothing here
//! needs remembering between one frame and the next.

mod astro;
mod chemistry;
mod electric;
mod fields;
mod mechanics;
mod particles;
mod thermal;
mod waves;

use crate::html::{inline, rich};
use crate::rng::Rng;
use crate::syllabus;
use serde_json::{Value, json};
use std::fmt::Write;

pub const W: f64 = 360.0;
pub const H: f64 = 220.0;
pub const PI: f64 = std::f64::consts::PI;
pub const G: f64 = 9.81;
pub const E: f64 = 1.6e-19;
pub const ME: f64 = 9.11e-31;
pub const PLANCK: f64 = 6.63e-34;
pub const C: f64 = 3e8;
pub const EPS: f64 = 8.85e-12;

/// Something that can be changed: a slider, or a choice if it has names.
pub struct Set {
    pub name: &'static str,
    pub unit: &'static str,
    pub min: f64,
    pub max: f64,
    pub step: f64,
    pub start: f64,
    pub names: &'static [&'static str],
}
pub const fn s(name: &'static str, unit: &'static str, min: f64, max: f64, step: f64, start: f64) -> Set {
    Set { name, unit, min, max, step, start, names: &[] }
}
pub const fn c(name: &'static str, names: &'static [&'static str]) -> Set {
    Set { name, unit: "", min: 0.0, max: names.len() as f64 - 1.0, step: 1.0, start: 0.0, names }
}

/// A column of readings: its uncertainty as a fraction of the value, and its decimal places.
pub struct Col(pub &'static str, pub &'static str, pub f64, pub usize);

pub struct Res {
    pub name: &'static str,
    pub value: f64,
    pub unit: &'static str,
    pub want: f64,
}
pub fn res(name: &'static str, value: f64, unit: &'static str, want: f64) -> Res {
    Res { name, value, unit, want }
}

type Axis = (&'static str, fn(&[f64], &[f64]) -> f64);
/// What to plot, from a row of readings and the settings, and what the line gives.
pub struct Graph {
    pub x: Axis,
    pub y: Axis,
    /// The gradient, the intercept and the settings. None if it isn't a straight line.
    pub fit: Option<fn(f64, f64, &[f64]) -> Vec<Res>>,
}

pub struct Lab {
    pub id: &'static str,
    pub topic: &'static str,
    pub name: &'static str,
    /// The number of the required practical, or 0.
    pub rp: u8,
    pub about: &'static str,
    pub set: &'static [Set],
    /// How long it runs, in seconds: 0 for a still picture.
    pub run: fn(&[f64]) -> f64,
    pub pic: fn(&[f64], f64, &mut Pic),
    pub cols: &'static [Col],
    /// The true values for a row, or why there's nothing to measure.
    pub read: fn(&[f64], f64) -> Result<Vec<f64>, &'static str>,
    /// The setting to change between readings. None if it's the time.
    pub vary: Option<usize>,
    pub graph: Option<Graph>,
    pub steps: &'static [&'static str],
    pub asks: &'static [(&'static str, &'static str)],
}

pub const STILL: fn(&[f64]) -> f64 = |_| 0.0;
pub const ON: fn(&[f64]) -> f64 = |_| f64::INFINITY;
pub const NONE: fn(&[f64], f64) -> Result<Vec<f64>, &'static str> = |_, _| Err("There’s nothing to record here");

/// A drawing, 360 by 220, and the values shown under it.
#[derive(Default)]
pub struct Pic {
    pub svg: String,
    pub out: Vec<(String, String)>,
}

fn ink(c: &str) -> &str {
    match c {
        "ink" => "var(--text)",
        "mut" => "var(--muted)",
        "a" => "var(--accent)",
        "red" => "var(--bad)",
        "blue" => "var(--s0)",
        "org" => "var(--s1)",
        "green" => "var(--s2)",
        "pur" => "var(--s3)",
        "line" => "var(--line)",
        "side" => "var(--side)",
        "card" => "var(--surface)",
        c => c,
    }
}

impl Pic {
    pub fn line(&mut self, x1: f64, y1: f64, x2: f64, y2: f64, col: &str, w: f64) {
        let _ = write!(self.svg, r#"<path d="M{x1:.1} {y1:.1}L{x2:.1} {y2:.1}" stroke="{}" stroke-width="{w}" fill="none"/>"#, ink(col));
    }
    pub fn dash(&mut self, x1: f64, y1: f64, x2: f64, y2: f64, col: &str) {
        let _ = write!(self.svg, r#"<path d="M{x1:.1} {y1:.1}L{x2:.1} {y2:.1}" stroke="{}" stroke-dasharray="4 4" fill="none"/>"#, ink(col));
    }
    pub fn rect(&mut self, x: f64, y: f64, w: f64, h: f64, fill: &str, edge: &str) {
        let _ = write!(self.svg, r#"<rect x="{x:.1}" y="{y:.1}" width="{:.1}" height="{:.1}" fill="{}" stroke="{}"/>"#, w.max(0.0), h.max(0.0), ink(fill), ink(edge));
    }
    pub fn glow(&mut self, x: f64, y: f64, w: f64, h: f64, fill: &str, level: f64) {
        let _ = write!(self.svg, r#"<rect x="{x:.1}" y="{y:.1}" width="{:.1}" height="{:.1}" fill="{}" opacity="{:.3}"/>"#, w.max(0.0), h.max(0.0), ink(fill), level.clamp(0.0, 1.0));
    }
    pub fn circ(&mut self, x: f64, y: f64, r: f64, fill: &str, edge: &str) {
        let _ = write!(self.svg, r#"<circle cx="{x:.1}" cy="{y:.1}" r="{:.1}" fill="{}" stroke="{}"/>"#, r.max(0.0), ink(fill), ink(edge));
    }
    pub fn path(&mut self, pts: impl IntoIterator<Item = (f64, f64)>, col: &str, w: f64) {
        self.svg.push_str("<path d=\"");
        for (i, (x, y)) in pts.into_iter().enumerate() {
            let _ = write!(self.svg, "{}{x:.1} {y:.1}", if i == 0 { 'M' } else { 'L' });
        }
        let _ = write!(self.svg, r#"" fill="none" stroke="{}" stroke-width="{w}" stroke-linejoin="round" stroke-linecap="round"/>"#, ink(col));
    }
    pub fn area(&mut self, pts: impl IntoIterator<Item = (f64, f64)>, col: &str, edge: &str) {
        self.svg.push_str("<path d=\"");
        for (i, (x, y)) in pts.into_iter().enumerate() {
            let _ = write!(self.svg, "{}{x:.1} {y:.1}", if i == 0 { 'M' } else { 'L' });
        }
        let _ = write!(self.svg, r#"Z" fill="{}" stroke="{}"/>"#, ink(col), ink(edge));
    }
    /// Many small dots of one colour, as a single shape.
    pub fn dots(&mut self, pts: impl IntoIterator<Item = (f64, f64)>, r: f64, col: &str) {
        self.svg.push_str("<path d=\"");
        for (x, y) in pts {
            let _ = write!(self.svg, "M{x:.1} {y:.1}h0");
        }
        let _ = write!(self.svg, r#"" stroke="{}" stroke-width="{}" stroke-linecap="round" fill="none"/>"#, ink(col), 2.0 * r);
    }
    /// `at` is l, m or r for which part of the words is at x.
    pub fn text(&mut self, x: f64, y: f64, at: char, col: &str, t: &str) {
        if t.is_empty() { return }
        let a = match at { 'm' => "middle", 'r' => "end", _ => "start" };
        let t = t.replace('&', "&amp;").replace('<', "&lt;");
        let _ = write!(self.svg, r#"<text x="{x:.1}" y="{y:.1}" text-anchor="{a}" fill="{}">{t}</text>"#, ink(col));
    }
    pub fn arrow(&mut self, x1: f64, y1: f64, x2: f64, y2: f64, col: &str) {
        let (dx, dy) = (x2 - x1, y2 - y1);
        let l = dx.hypot(dy);
        if l < 2.0 { return }
        let (ux, uy, k) = (dx / l, dy / l, l.min(8.0));
        self.line(x1, y1, x2 - ux * k * 0.7, y2 - uy * k * 0.7, col, 2.0);
        self.area([(x2, y2), (x2 - ux * k - uy * k * 0.5, y2 - uy * k + ux * k * 0.5), (x2 - ux * k + uy * k * 0.5, y2 - uy * k - ux * k * 0.5)], col, "none");
    }
    pub fn spring(&mut self, x: f64, y1: f64, y2: f64) {
        let n = 24;
        self.path((0..=n).map(|i| (x + if i < 2 || i > n - 2 { 0.0 } else if i % 2 == 0 { 8.0 } else { -8.0 }, y1 + (y2 - y1) * i as f64 / n as f64)), "ink", 1.5);
    }
    /// An instrument with its reading.
    pub fn meter(&mut self, x: f64, y: f64, name: &str, val: &str) {
        self.rect(x - 38.0, y - 17.0, 76.0, 34.0, "side", "mut");
        self.text(x, y - 4.0, 'm', "mut", name);
        self.text(x, y + 11.0, 'm', "ink", val);
    }
    pub fn axes(&mut self, x: f64, y: f64, w: f64, h: f64, xn: &str, yn: &str) {
        self.path([(x, y), (x, y + h), (x + w, y + h)], "mut", 1.2);
        self.text(x + w, y + h + 13.0, 'r', "mut", xn);
        self.text(x + 4.0, y + 8.0, 'l', "mut", yn);
    }
    pub fn out(&mut self, name: &str, val: String) {
        self.out.push((name.into(), val));
    }
}

/// Three significant figures, in standard form if it's very large or small.
pub fn num(x: f64) -> String {
    if x == 0.0 || !x.is_finite() { return "0".into() }
    let e = x.abs().log10().floor() as i32;
    if (-3..5).contains(&e) {
        let t = format!("{:.*}", (2 - e).max(0) as usize, x);
        return t.replace('-', "−");
    }
    let sup: String = e.to_string().chars().map(|c| match c { '-' => '⁻', '1' => '¹', '2' => '²', '3' => '³', c => char::from_u32(c as u32 - '0' as u32 + 0x2070).unwrap_or(c) }).collect();
    format!("{:.2} × 10{sup}", x / 10f64.powi(e)).replace('-', "−")
}
pub fn with(x: f64, unit: &str) -> String {
    format!("{}{}{unit}", num(x), if unit.is_empty() || unit == "°" || unit == "%" { "" } else { " " })
}
/// To a fixed number of decimal places, for things that change as you watch.
pub fn fixed(x: f64, dp: usize, unit: &str) -> String {
    let t = format!("{x:.dp$}");
    let t = if t.trim_start_matches(['-', '0', '.']).is_empty() { t.replace('-', "") } else { t.replace('-', "−") };
    format!("{t}{}{unit}", if unit.is_empty() || unit == "°" || unit == "%" { "" } else { " " })
}

/// Roughly how light of a wavelength in nanometres looks.
pub fn colour(nm: f64) -> String {
    let (r, g, b) = match nm {
        x if x < 380.0 => (0.45, 0.2, 0.75),
        x if x < 440.0 => ((440.0 - x) / 60.0 * 0.6, 0.0, 1.0),
        x if x < 490.0 => (0.0, (x - 440.0) / 50.0, 1.0),
        x if x < 510.0 => (0.0, 1.0, (510.0 - x) / 20.0),
        x if x < 580.0 => ((x - 510.0) / 70.0, 1.0, 0.0),
        x if x < 645.0 => (1.0, (645.0 - x) / 65.0, 0.0),
        x if x < 750.0 => (1.0, 0.0, 0.0),
        _ => (0.55, 0.0, 0.0),
    };
    let k = |v: f64| (v * 215.0 + 40.0) as u8;
    format!("#{:02x}{:02x}{:02x}", k(r), k(g), k(b))
}

pub fn all() -> impl Iterator<Item = &'static Lab> {
    [mechanics::LABS, waves::LABS, electric::LABS, particles::LABS, thermal::LABS, fields::LABS, astro::LABS, chemistry::LABS].into_iter().flatten()
}
/// The ones for the science being studied.
pub fn mine() -> impl Iterator<Item = &'static Lab> {
    all().filter(|l| l.topic.starts_with("ch.") == syllabus::alfie())
}
pub fn find(id: &str) -> Option<&'static Lab> {
    all().find(|l| l.id == id)
}

/// The settings sent, kept inside their limits.
fn settings(l: &Lab, v: &Value) -> Vec<f64> {
    l.set.iter().enumerate().map(|(i, s)| v[i].as_f64().unwrap_or(s.start).clamp(s.min, s.max)).collect()
}

pub fn list() -> Value {
    json!(mine().map(|l| json!({"id": l.id, "name": l.name, "rp": l.rp, "topic": l.topic, "topicName": syllabus::topic(l.topic).map(|t| t.name), "about": inline(l.about)})).collect::<Vec<_>>())
}

pub fn open(id: &str) -> Value {
    let Some(l) = find(id) else { return json!({"error": "That experiment isn’t here"}) };
    json!({
        "id": l.id, "name": l.name, "rp": l.rp, "topic": l.topic, "topicName": syllabus::topic(l.topic).map(|t| t.name), "about": rich(l.about),
        "set": l.set.iter().map(|s| json!({"name": s.name, "unit": s.unit, "min": s.min, "max": s.max, "step": s.step, "start": s.start, "names": s.names})).collect::<Vec<_>>(),
        "cols": l.cols.iter().map(|c| json!({"name": inline(c.0), "unit": c.1, "dp": c.3})).collect::<Vec<_>>(),
        "vary": l.vary, "graph": l.graph.as_ref().map(|g| json!({"x": inline(g.x.0), "y": inline(g.y.0), "line": g.fit.is_some()})),
        "steps": l.steps.iter().map(|s| inline(s)).collect::<Vec<_>>(),
        "asks": l.asks.iter().map(|(q, a)| json!([inline(q), rich(a)])).collect::<Vec<_>>(),
    })
}

pub fn frame(id: &str, v: &Value, t: f64) -> Value {
    let Some(l) = find(id) else { return Value::Null };
    let v = settings(l, v);
    let end = (l.run)(&v);
    let mut p = Pic::default();
    (l.pic)(&v, t.clamp(0.0, end.max(0.0)), &mut p);
    json!({"svg": p.svg, "out": p.out, "end": if end.is_finite() { json!(end) } else { Value::Null }})
}

/// One set of readings, a little out as real ones are.
pub fn reading(id: &str, v: &Value, t: f64, seed: u64) -> Value {
    let Some(l) = find(id) else { return Value::Null };
    let v = settings(l, v);
    match (l.read)(&v, t.min((l.run)(&v))) {
        Err(e) => json!({"error": e}),
        Ok(row) => {
            let mut r = Rng::new(seed);
            json!({"row": row.iter().zip(l.cols).map(|(x, c)| {
                let off = (0..12).map(|_| r.int(0, 10_000) as f64 / 10_000.0).sum::<f64>() - 6.0;
                let k = 10f64.powi(c.3 as i32);
                (x * (1.0 + c.2 * off.clamp(-2.2, 2.2)) * k).round() / k
            }).collect::<Vec<_>>()})
        }
    }
}

fn line_of(pts: &[(f64, f64)]) -> Option<(f64, f64)> {
    let n = pts.len() as f64;
    let (mx, my) = (pts.iter().map(|p| p.0).sum::<f64>() / n, pts.iter().map(|p| p.1).sum::<f64>() / n);
    let (sxy, sxx) = pts.iter().fold((0.0, 0.0), |a, p| (a.0 + (p.0 - mx) * (p.1 - my), a.1 + (p.0 - mx).powi(2)));
    let spread = pts.iter().map(|p| p.0.abs()).fold(0.0, f64::max);
    (pts.len() >= 3 && sxx > (spread * 1e-6).powi(2)).then(|| (sxy / sxx, my - sxy / sxx * mx))
}

/// A round step that splits a range into about five.
fn tick(span: f64) -> f64 {
    let raw = span / 5.0;
    let k = 10f64.powf(raw.log10().floor());
    k * [1.0, 2.0, 5.0, 10.0].into_iter().find(|m| m * k >= raw * 0.999).unwrap_or(10.0)
}

pub fn graph(id: &str, v: &Value, rows: &Value) -> Value {
    let Some((l, g)) = find(id).and_then(|l| l.graph.as_ref().map(|g| (l, g))) else { return Value::Null };
    let v = settings(l, v);
    let rows: Vec<Vec<f64>> = serde_json::from_value(rows.clone()).unwrap_or_default();
    let pts: Vec<(f64, f64)> = rows.iter().filter(|r| r.len() == l.cols.len()).map(|r| ((g.x.1)(r, &v), (g.y.1)(r, &v))).filter(|p| p.0.is_finite() && p.1.is_finite()).collect();
    if pts.is_empty() { return Value::Null }
    let fit = g.fit.and_then(|f| line_of(&pts).map(|(m, c)| (m, c, f(m, c, &v))));
    // both axes include zero, except where that would squash everything into a corner
    let range = |vals: Vec<f64>| {
        let (a, b) = vals.iter().fold((f64::MAX, f64::MIN), |a, x| (a.0.min(*x), a.1.max(*x)));
        let (a, b) = if a > 0.0 && a < b * 0.7 || a == b && a > 0.0 { (0.0, b) } else if b < 0.0 && b > a * 0.7 || a == b && b < 0.0 { (a, 0.0) } else { (a, b) };
        let (a, b) = if b - a < 1e-300 { (a - 1.0, b + 1.0) } else { (a, b) };
        let k = tick(b - a);
        ((a / k + 1e-9).floor() * k, (b / k - 1e-9).ceil() * k, k)
    };
    let (x0, x1, xk) = range(pts.iter().map(|p| p.0).collect());
    let (y0, y1, yk) = range(pts.iter().map(|p| p.1).collect());
    let (l0, t0, w, h) = (52.0, 12.0, 292.0, 170.0);
    let at = |x: f64, y: f64| (l0 + (x - x0) / (x1 - x0) * w, t0 + h - (y - y0) / (y1 - y0) * h);
    let mut p = Pic::default();
    // a power of ten is taken out of big and small scales
    let power = |a: f64, b: f64| { let e = a.abs().max(b.abs()).log10().floor() as i32; if (-2..4).contains(&e) { 0 } else { e } };
    let (xe, ye) = (power(x0, x1), power(y0, y1));
    let name = |v: f64, k: f64, e: i32| { let (v, k) = (v / 10f64.powi(e), k / 10f64.powi(e)); fixed(v, (-(k.log10() + 1e-9).floor()).max(0.0) as usize, "") };
    for i in 0..=((x1 - x0) / xk).round() as usize {
        let x = x0 + i as f64 * xk;
        let (px, _) = at(x, y0);
        p.line(px, t0, px, t0 + h, if x.abs() < xk * 1e-6 { "mut" } else { "line" }, 1.0);
        p.text(px, t0 + h + 14.0, 'm', "mut", &name(x, xk, xe));
    }
    for i in 0..=((y1 - y0) / yk).round() as usize {
        let y = y0 + i as f64 * yk;
        let (_, py) = at(x0, y);
        p.line(l0, py, l0 + w, py, if y.abs() < yk * 1e-6 { "mut" } else { "line" }, 1.0);
        p.text(l0 - 5.0, py + 4.0, 'r', "mut", &name(y, yk, ye));
    }
    if let Some((m, c, _)) = &fit {
        // only as much of the line as fits on the axes
        let mut ends = vec![];
        for i in 0..=200 {
            let x = x0 + (x1 - x0) * i as f64 / 200.0;
            let y = m * x + c;
            if y >= y0 - 1e-9 * (y1 - y0) && y <= y1 + 1e-9 * (y1 - y0) { ends.push(at(x, y)) }
        }
        if let (Some(a), Some(b)) = (ends.first(), ends.last()) { p.line(a.0, a.1, b.0, b.1, "a", 2.0) }
    }
    for q in &pts {
        let (x, y) = at(q.0, q.1);
        p.line(x - 4.0, y - 4.0, x + 4.0, y + 4.0, "ink", 1.8);
        p.line(x - 4.0, y + 4.0, x + 4.0, y - 4.0, "ink", 1.8);
    }
    let scale = |t: &str, e: i32| if e == 0 { inline(t) } else { inline(&format!("{t}, scale × $10^{{{e}}}$")) };
    json!({
        "svg": p.svg, "x": scale(g.x.0, xe), "y": scale(g.y.0, ye), "n": pts.len(), "line": g.fit.is_some(),
        "gradient": fit.as_ref().map(|f| num(f.0)), "intercept": fit.as_ref().map(|f| num(f.1)),
        "results": fit.map(|f| f.2.iter().map(|r| json!({"name": inline(r.name), "value": with(r.value, r.unit), "want": with(r.want, r.unit), "off": ((r.value - r.want) / r.want * 1000.0).abs().round() / 10.0})).collect::<Vec<_>>()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every number a picture uses must be a number, and every word must be on it.
    fn look(l: &Lab, v: &[f64], t: f64) {
        let mut p = Pic::default();
        (l.pic)(v, t, &mut p);
        assert!(!p.svg.contains("NaN") && !p.svg.contains("inf") && p.svg.len() > 80, "{} {v:?} at {t}", l.id);
        assert!(p.svg.len() < 60_000, "{} is too much to draw: {}", l.id, p.svg.len());
        for x in p.svg.split("<text ").skip(1) {
            let get = |k: &str| x.split(&format!("{k}=\"")).nth(1).unwrap().split('"').next().unwrap().to_string();
            let (px, py): (f64, f64) = (get("x").parse().unwrap(), get("y").parse().unwrap());
            let words = x.split('>').nth(1).unwrap().split('<').next().unwrap();
            let len = words.chars().count() as f64 * 5.7;
            let (a, b) = match get("text-anchor").as_str() { "middle" => (px - len / 2.0, px + len / 2.0), "end" => (px - len, px), _ => (px, px + len) };
            assert!(a >= -4.0 && b <= W + 6.0 && (8.0..=H).contains(&py), "{} {v:?} at {t}: “{words}” is off the picture at {a:.0} to {b:.0}, {py}", l.id);
        }
        for (a, b) in &p.out {
            assert!(!a.is_empty() && !b.contains("NaN") && !b.contains("inf"), "{} {v:?}: {a} {b}", l.id);
        }
    }

    #[test]
    fn every_picture_can_be_drawn() {
        let mut ids: Vec<_> = all().map(|l| l.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), all().count());
        for l in all() {
            assert!(syllabus::topic(l.topic).is_some(), "{}", l.id);
            assert!(!l.steps.is_empty() && !l.asks.is_empty() && !l.about.is_empty(), "{}", l.id);
            for t in l.steps.iter().copied().chain([l.about]).chain(l.asks.iter().flat_map(|a| [a.0, a.1])) {
                assert!(crate::tex::problems(t).is_empty(), "{}: {t}", l.id);
            }
            let start: Vec<f64> = l.set.iter().map(|s| s.start).collect();
            let mut tries = vec![start.clone()];
            for i in 0..l.set.len() {
                let s = &l.set[i];
                assert!(s.min <= s.start && s.start <= s.max && s.step > 0.0, "{} {}", l.id, s.name);
                for k in 0..=8 {
                    let mut v = start.clone();
                    v[i] = if s.names.is_empty() { s.min + (s.max - s.min) * k as f64 / 8.0 } else { (k as f64).min(s.max) };
                    tries.push(v);
                }
            }
            for bits in 0..1u32 << l.set.len() {
                tries.push(l.set.iter().enumerate().map(|(i, s)| if bits >> i & 1 == 1 { s.max } else { s.min }).collect());
            }
            for v in &tries {
                let end = (l.run)(v);
                assert!(end >= 0.0 && (end <= 120.0 || end.is_infinite()), "{} runs for {end}", l.id);
                for k in [0.0, 0.13, 0.5, 0.87, 1.0] {
                    look(l, v, k * end.min(20.0));
                }
                for k in [0.2, 0.7] {
                    if let Ok(r) = (l.read)(v, k * end.min(20.0)) {
                        assert!(r.len() == l.cols.len() && r.iter().all(|x| x.is_finite()), "{} {v:?}: {r:?}", l.id);
                    }
                }
            }
        }
    }

    /// Does each experiment properly and checks that its graph gives the right answer.
    #[test]
    fn every_graph_gives_the_right_answer() {
        for l in all() {
            let Some(g) = &l.graph else { continue };
            assert!(l.cols.len() >= 2, "{}", l.id);
            let Some(fit) = g.fit else { continue };
            // every choice, with the rest where they start
            let mut tries = vec![l.set.iter().map(|s| s.start).collect::<Vec<f64>>()];
            for i in (0..l.set.len()).filter(|i| Some(*i) != l.vary) {
                for k in [0.0, 0.5, 1.0] {
                    let mut v = tries[0].clone();
                    let s = &l.set[i];
                    v[i] = if s.names.is_empty() { ((s.max - s.min) * k / s.step).round() * s.step + s.min } else { (s.max * k).round() };
                    tries.push(v);
                }
            }
            let mut worked = 0;
            for mut v in tries {
                let (mut rows, mut real) = (vec![], vec![]);
                for k in 0..=12 {
                    let mut t = 0.0;
                    match l.vary {
                        Some(i) => v[i] = ((l.set[i].max - l.set[i].min) * k as f64 / 12.0 / l.set[i].step).round() * l.set[i].step + l.set[i].min,
                        None => t = (l.run)(&v).min(60.0) * k as f64 / 14.0,
                    }
                    let Ok(r) = (l.read)(&v, t) else { continue };
                    let p = ((g.x.1)(&r, &v), (g.y.1)(&r, &v));
                    if p.0.is_finite() && p.1.is_finite() { rows.push(p) }
                    if let Some(r) = serde_json::from_value::<Vec<f64>>(reading(l.id, &json!(v), t, 40 + k)["row"].clone()).ok() { real.push(r) }
                }
                let Some((m, c)) = line_of(&rows) else { continue };
                let out = fit(m, c, &v);
                for r in &out {
                    assert!((r.value / r.want - 1.0).abs() < 0.03, "{} {v:?}: {} is {} but should be {}", l.id, r.name, r.value, r.want);
                    worked += 1;
                }
                // and with the uncertainty in, close enough to be useful
                let j = graph(l.id, &json!(v), &json!(real));
                assert!(!j["svg"].as_str().unwrap().contains("NaN"), "{}", l.id);
                for r in j["results"].as_array().unwrap() {
                    if r["off"].as_f64().unwrap() > 15.0 { println!("{} {v:?}: {r}", l.id) }
                }
            }
            assert!(worked > 0, "{} never gives a result", l.id);
        }
    }

    #[test]
    fn numbers_read_well() {
        assert_eq!([num(9.812), num(0.0456), num(6.63e-34), num(-1234.0), num(299_792_458.0)], ["9.81", "0.0456", "6.63 × 10⁻³⁴", "−1234", "3.00 × 10⁸"]);
        assert_eq!(all().filter(|l| l.rp > 0 && !l.topic.starts_with("ch.")).map(|l| l.rp).collect::<std::collections::BTreeSet<_>>().len(), 12);
    }
}
