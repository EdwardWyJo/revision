//! Edexcel's large data set: reads Pearson's own spreadsheet, and explores it.
//!
//! The spreadsheet isn't part of the program. Each person's copy is handed over
//! when they open the section, so everything here has to cope without it.

use crate::rng::Rng;
use chrono::{Datelike, NaiveDate};
use serde_json::{Value, json};
use std::cell::RefCell;
use std::fmt::Write;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Cell { Num(f64), Trace, Gone }
pub struct Set { pub place: String, pub year: i64, days: Vec<(NaiveDate, Vec<Cell>)> }
/// name, unit, column in a UK sheet, column in an overseas sheet, decimal places, whether it's discrete
pub const VARS: [(&str, &str, usize, usize, usize, bool); 9] = [
    ("Daily mean temperature", "°C", 1, 1, 1, false), ("Daily total rainfall", "mm", 2, 2, 1, false), ("Daily total sunshine", "hours", 3, 0, 1, false),
    ("Daily mean windspeed", "kn", 4, 4, 0, false), ("Daily maximum gust", "kn", 6, 0, 0, false), ("Daily maximum relative humidity", "%", 7, 0, 0, false),
    ("Daily mean cloud cover", "oktas", 8, 0, 0, true), ("Daily mean visibility", "dam", 9, 0, 0, false), ("Daily mean pressure", "hPa", 10, 3, 0, false),
];
const HOME: [&str; 5] = ["Camborne", "Heathrow", "Hurn", "Leeming", "Leuchars"];

thread_local! { static DATA: RefCell<Vec<Set>> = const { RefCell::new(vec![]) } }

// ---- The spreadsheet, which is in the old Excel format: a small file system
// holding one stream of records
fn u16_(b: &[u8], i: usize) -> Option<usize> { Some(u16::from_le_bytes(b.get(i..i + 2)?.try_into().ok()?) as usize) }
fn u32_(b: &[u8], i: usize) -> Option<usize> { Some(u32::from_le_bytes(b.get(i..i + 4)?.try_into().ok()?) as usize) }

fn workbook(b: &[u8]) -> Option<Vec<u8>> {
    if !b.starts_with(&[0xd0, 0xcf, 0x11, 0xe0]) { return None }
    let size = 1usize.checked_shl(u16_(b, 30)? as u32).filter(|s| (512..=4096).contains(s))?;
    let sector = |n: usize| b.get(n.checked_add(1)?.checked_mul(size)?..).map(|s| &s[..s.len().min(size)]);
    let mut fat: Vec<usize> = vec![];
    for i in 0..109 {
        let n = u32_(b, 76 + i * 4)?;
        if n >= 0xffff_fff0 { break }
        let s = sector(n)?;
        fat.extend((0..s.len() / 4).filter_map(|k| u32_(s, k * 4)));
    }
    let chain = |mut n: usize| { let mut out = vec![]; let mut left = fat.len(); while n < 0xffff_fff0 && left > 0 { out.extend_from_slice(sector(n)?); n = *fat.get(n)?; left -= 1 } Some(out) };
    let dir = chain(u32_(b, 48)?)?;
    let e = dir.chunks_exact(128).find(|e| { let n: String = e[..64].chunks_exact(2).map(|c| c[0] as char).take_while(|c| *c != '\0').collect(); n == "Workbook" || n == "Book" })?;
    let mut s = chain(u32_(e, 116)?)?;
    s.truncate(u32_(e, 120)?);
    Some(s)
}
/// Text shared between cells. A string may run over from one record into the next.
fn shared(parts: &[&[u8]]) -> Option<Vec<String>> {
    let (mut p, mut i) = (0, 8);
    let count = u32_(parts.first()?, 4)?;
    let mut out = vec![];
    while out.len() < count {
        // some files say they have more strings than they do
        while parts.get(p).is_some_and(|b| i >= b.len()) { i -= parts[p].len(); p += 1 }
        if p >= parts.len() { break }
        let b = parts[p];
        let n = u16_(b, i)?;
        let f = *b.get(i + 2)?;
        i += 3;
        let runs = if f & 8 != 0 { i += 2; u16_(b, i - 2)? * 4 } else { 0 };
        let more = if f & 4 != 0 { i += 4; u32_(b, i - 4)? } else { 0 };
        let mut wide = f & 1 != 0;
        let mut s = String::new();
        for _ in 0..n {
            if i >= parts[p].len() { p += 1; wide = parts.get(p)?.first()? & 1 != 0; i = 1 }
            let c = if wide { u16_(parts[p], i)? } else { *parts[p].get(i)? as usize };
            i += if wide { 2 } else { 1 };
            s.push(char::from_u32(c as u32).unwrap_or('?'));
        }
        i += runs + more;
        out.push(s);
    }
    Some(out)
}
fn read(file: &[u8]) -> Option<Vec<Set>> {
    let b = workbook(file)?;
    let next = |i: usize| { let n = u16_(&b, i + 2)?; Some((u16_(&b, i)?, b.get(i + 4..i + 4 + n)?, i + 4 + n)) };
    let (mut sheets, mut words, mut i) = (vec![], vec![], 0);
    while let Some((kind, r, to)) = next(i) {
        i = to;
        match kind {
            0x85 => sheets.push((u32_(r, 0)?, r.get(8..)?.chunks(if r.get(7)? & 1 != 0 { 2 } else { 1 }).map(|c| c[0] as char).collect::<String>())),
            0xfc => { let mut parts = vec![r]; while let Some((0x3c, r, to)) = next(i) { parts.push(r); i = to } words = shared(&parts)?; }
            0x0a => break,
            _ => {}
        }
    }
    let rk = |v: usize| { let x = if v & 2 != 0 { ((v as u32 as i32) >> 2) as f64 } else { f64::from_bits(((v & 0xffff_fffc) as u64) << 32) }; if v & 1 != 0 { x / 100.0 } else { x } };
    let mut out = vec![];
    for (at, name) in sheets {
        let Some((place, year)) = name.trim().split_once(" May-Oct ") else { continue };
        let mut rows: std::collections::BTreeMap<usize, [Cell; 16]> = Default::default();
        let mut i = at;
        while let Some((kind, r, to)) = next(i) {
            i = to;
            if kind == 0x0a { break }
            let mut put = |row: usize, col: usize, c: Cell| if col < 16 { rows.entry(row).or_insert([Cell::Gone; 16])[col] = c };
            match kind {
                0x203 => put(u16_(r, 0)?, u16_(r, 2)?, Cell::Num(f64::from_le_bytes(r.get(6..14)?.try_into().ok()?))),
                0x06 if r.get(12..14) != Some(&[255, 255]) => put(u16_(r, 0)?, u16_(r, 2)?, Cell::Num(f64::from_le_bytes(r.get(6..14)?.try_into().ok()?))),
                0x27e => put(u16_(r, 0)?, u16_(r, 2)?, Cell::Num(rk(u32_(r, 6)?))),
                0xbd => { let from = u16_(r, 2)?; for k in 0..r.len().saturating_sub(6) / 6 { put(u16_(r, 0)?, from + k, Cell::Num(rk(u32_(r, 6 + k * 6)?))) } }
                0xfd => if words.get(u32_(r, 6)?).is_some_and(|w| w.trim().eq_ignore_ascii_case("tr")) { put(u16_(r, 0)?, u16_(r, 2)?, Cell::Trace) },
                _ => {}
            }
        }
        let start = NaiveDate::from_ymd_opt(1899, 12, 30)?;
        let days: Vec<_> = rows.into_values().filter_map(|c| if let Cell::Num(d) = c[0] { if (30000.0..45000.0).contains(&d) { Some((start + chrono::Days::new(d as u64), c.to_vec())) } else { None } } else { None }).collect();
        if days.len() > 150 { out.push(Set { place: place.trim().into(), year: year.trim().parse().ok()?, days }) }
    }
    out.sort_by_key(|s| (!HOME.contains(&s.place.as_str()), s.place.clone(), s.year));
    (out.len() == 16).then_some(out)
}
fn decode(s: &str) -> Vec<u8> {
    let (mut out, mut n, mut k) = (Vec::with_capacity(s.len() * 3 / 4), 0u32, 0);
    for c in s.bytes() {
        let v = match c { b'A'..=b'Z' => c - b'A', b'a'..=b'z' => c - b'a' + 26, b'0'..=b'9' => c - b'0' + 52, b'+' => 62, b'/' => 63, _ => continue };
        n = n << 6 | v as u32;
        k += 1;
        if k % 4 != 1 { out.push((n >> [0, 4, 2, 0][if k % 4 == 0 { 3 } else { k % 4 - 1 }]) as u8) }
        if k % 4 == 0 { n = 0 }
    }
    out
}
pub fn load(b64: &str) -> Value {
    match read(&decode(b64)) {
        Some(d) => { DATA.with(|x| *x.borrow_mut() = d); about() }
        _ => json!({"error": "That file isn’t the large data set"}),
    }
}
pub fn about() -> Value {
    DATA.with(|d| {
        let d = d.borrow();
        json!({"ready": !d.is_empty(), "sets": d.iter().map(|s| json!({"place": s.place, "year": s.year, "uk": HOME.contains(&s.place.as_str())})).collect::<Vec<_>>(),
            "vars": VARS.iter().map(|v| json!({"name": v.0, "unit": v.1, "abroad": v.3 > 0})).collect::<Vec<_>>()})
    })
}

// ---- Statistics
struct Sum { n: usize, mean: f64, sd: f64, min: f64, max: f64, q1: f64, q2: f64, q3: f64 }
/// Quartiles as Edexcel finds them from a list: halfway to the next value when n/4
/// is whole, or else the next value up.
fn part(s: &[f64], k: usize) -> f64 {
    let n = s.len() * k;
    if n % 4 == 0 { (s[n / 4 - 1] + s[(n / 4).min(s.len() - 1)]) / 2.0 } else { s[n / 4] }
}
fn sum(v: &[f64]) -> Option<Sum> {
    if v.is_empty() { return None }
    let mut s = v.to_vec();
    s.sort_by(f64::total_cmp);
    let n = s.len() as f64;
    let mean = s.iter().sum::<f64>() / n;
    let sd = (s.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / n).sqrt();
    let q = |k: usize| if s.len() < 4 { s[(s.len() * k / 4).min(s.len() - 1)] } else { part(&s, k) };
    Some(Sum { n: s.len(), mean, sd, min: s[0], max: s[s.len() - 1], q1: q(1), q2: q(2), q3: q(3) })
}
fn col(s: &Set, v: usize) -> usize { let x = VARS[v.min(8)]; if HOME.contains(&s.place.as_str()) { x.2 } else { x.3 } }
fn value(c: Cell) -> Option<f64> { match c { Cell::Num(x) => Some(x), Cell::Trace => Some(0.0), _ => None } }
/// The days asked for, with trace counted as 0 and missing ones left out.
fn values(s: &Set, v: usize, month: u32) -> Vec<(NaiveDate, f64)> {
    let c = col(s, v);
    if c == 0 { return vec![] }
    s.days.iter().filter(|d| month == 0 || d.0.month() == month).filter_map(|d| Some((d.0, value(d.1[c])?))).collect()
}
fn show(x: f64, dp: usize) -> String { crate::lab::fixed(x, dp, "") }
/// As few decimal places as it needs, up to three.
fn short(x: f64) -> String { let t = show(x, 3); t.trim_end_matches('0').trim_end_matches('.').to_string() }
fn unit(v: usize) -> String { match VARS[v].1 { "%" => "%".into(), u => format!(" {u}") } }
fn step(span: f64) -> f64 {
    let raw = (span / 6.0).max(1e-9);
    let k = 10f64.powf(raw.log10().floor());
    k * [1.0, 2.0, 5.0, 10.0].into_iter().find(|m| m * k >= raw * 0.999).unwrap_or(10.0)
}
fn scale(lo: f64, hi: f64) -> (f64, f64, f64) { let k = step((hi - lo).max(1e-6)); ((lo / k + 1e-9).floor() * k, (hi / k - 1e-9).ceil().max((lo / k + 1e-9).floor() + 1.0) * k, k) }
fn dps(k: f64) -> usize { if k < 0.999 { 1 } else { 0 } }
const L: f64 = 44.0; const T: f64 = 12.0; const W: f64 = 300.0; const H: f64 = 164.0;
fn text(s: &mut String, x: f64, y: f64, a: &str, t: &str) { let _ = write!(s, "<text x=\"{x:.1}\" y=\"{y:.1}\" text-anchor=\"{a}\" fill=\"var(--muted)\">{t}</text>"); }
fn axis(s: &mut String, (a, b, k): (f64, f64, f64), across: bool) {
    for i in 0..=((b - a) / k).round() as usize {
        let v = a + i as f64 * k;
        if across { let x = L + (v - a) / (b - a) * W; let _ = write!(s, "<path d=\"M{x:.1} {:.1}v4\" stroke=\"var(--muted)\"/>", T + H); text(s, x, T + H + 16.0, "middle", &show(v, dps(k))); }
        else { let y = T + H - (v - a) / (b - a) * H; let _ = write!(s, "<path d=\"M{L} {y:.1}h{W}\" stroke=\"var(--line)\"/>"); text(s, L - 5.0, y + 4.0, "end", &show(v, dps(k))); }
    }
    if across { let _ = write!(s, "<path d=\"M{L} {:.1}h{W}\" stroke=\"var(--muted)\"/>", T + H); }
}
fn bars(v: &[f64], kind: usize) -> String {
    let mut s = String::new();
    let (lo, hi) = v.iter().fold((f64::MAX, f64::MIN), |a, x| (a.0.min(*x), a.1.max(*x)));
    if VARS[kind].5 {
        let n: Vec<usize> = (0..=9).map(|k| v.iter().filter(|x| x.round() as usize == k).count()).collect();
        let top = scale(0.0, *n.iter().max().unwrap_or(&1) as f64);
        axis(&mut s, top, false);
        for (k, n) in n.iter().enumerate().take(9) {
            let (x, h) = (L + (k as f64 + 0.5) * W / 9.0, *n as f64 / top.1 * H);
            let _ = write!(s, "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"14\" height=\"{h:.1}\" fill=\"var(--s0)\"/>", x - 7.0, T + H - h);
            text(&mut s, x, T + H + 16.0, "middle", &k.to_string());
        }
        return s;
    }
    let (a, b, mut k) = scale(lo, hi);
    let x = (a, b, k);
    if v.len() > 40 { k /= 2.0 }
    let m = ((b - a) / k).round() as usize;
    let mut n = vec![0usize; m];
    for y in v { n[(((y - a) / k + 1e-9) as usize).min(m - 1)] += 1 }
    let top = scale(0.0, *n.iter().max().unwrap_or(&1) as f64);
    axis(&mut s, top, false);
    axis(&mut s, x, true);
    for (i, n) in n.iter().enumerate() {
        let h = *n as f64 / top.1 * H;
        let _ = write!(s, "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{h:.1}\" fill=\"var(--s0)\" stroke=\"var(--surface)\" stroke-width=\"1.5\"/>", L + i as f64 * W / m as f64, T + H - h, W / m as f64);
    }
    s
}
/// Box plots, one above another on the same scale, with outliers as crosses.
fn boxes(all: &[(String, Vec<f64>)]) -> (String, f64) {
    let mut s = String::new();
    let (lo, hi) = all.iter().flat_map(|a| &a.1).fold((f64::MAX, f64::MIN), |a, x| (a.0.min(*x), a.1.max(*x)));
    let (a, b, k) = scale(lo, hi);
    let at = |v: f64| L + (v - a) / (b - a) * W;
    let mut y = 8.0;
    for (i, (name, v)) in all.iter().enumerate() {
        let Some(q) = sum(v) else { continue };
        let (f0, f1) = (q.q1 - 1.5 * (q.q3 - q.q1), q.q3 + 1.5 * (q.q3 - q.q1));
        let ends = v.iter().filter(|x| **x >= f0 && **x <= f1).fold((f64::MAX, f64::MIN), |a, x| (a.0.min(*x), a.1.max(*x)));
        if all.len() > 1 { let _ = write!(s, "<text x=\"{L}\" y=\"{:.1}\" fill=\"var(--text)\" font-weight=\"600\">{name}</text>", y + 9.0); y += 16.0 }
        let c = ["var(--s0)", "var(--s1)"][i % 2];
        let m = y + 14.0;
        let _ = write!(s, "<g stroke=\"{c}\" stroke-width=\"2\" fill=\"none\"><path d=\"M{:.1} {m}H{:.1}M{:.1} {m}H{:.1}M{:.1} {:.1}v12M{:.1} {:.1}v12M{:.1} {y}v28\"/><rect x=\"{:.1}\" y=\"{y}\" width=\"{:.1}\" height=\"28\" fill=\"{c}\" fill-opacity=\".14\"/></g>", at(ends.0), at(q.q1), at(q.q3), at(ends.1), at(ends.0), m - 6.0, at(ends.1), m - 6.0, at(q.q2), at(q.q1), (at(q.q3) - at(q.q1)).max(1.0));
        let mut far: Vec<f64> = v.iter().filter(|x| **x < f0 || **x > f1).copied().collect();
        far.sort_by(f64::total_cmp);
        far.dedup();
        for x in far { let _ = write!(s, "<path d=\"M{:.1} {:.1}l6 6m0 -6l-6 6\" stroke=\"{c}\" stroke-width=\"1.6\"/>", at(x) - 3.0, m - 3.0); }
        y += 40.0;
    }
    let mut ax = String::new();
    axis(&mut ax, (a, b, k), true);
    let _ = write!(s, "<g transform=\"translate(0 {:.1})\">{ax}</g>", y - T - H + 2.0);
    (s, y + 24.0)
}
fn facts(v: &[f64], k: usize) -> Value {
    let Some(q) = sum(v) else { return json!([]) };
    let (u, d) = (unit(k), VARS[k].4 + 1);
    let f = |x: f64| format!("{}{u}", show(x, d));
    let r = q.q3 - q.q1;
    let far = v.iter().filter(|x| **x < q.q1 - 1.5 * r || **x > q.q3 + 1.5 * r).count();
    json!([["Days", q.n.to_string()], ["Mean", f(q.mean)], ["Standard deviation", f(q.sd)], ["Median", f(q.q2)], ["Quartiles", format!("{} and {u}", show(q.q1, d)).replace(&u, "") + &format!("{}{u}", show(q.q3, d))], ["Interquartile range", f(r)], ["Lowest and highest", format!("{} and {}{u}", show(q.min, d), show(q.max, d))], ["Outliers", far.to_string()]])
}
fn pick<'a>(d: &'a [Set], r: &Value, key: &str) -> Option<&'a Set> { d.get(r[key].as_u64()? as usize) }

pub fn look(r: &Value) -> Value {
    DATA.with(|d| {
        let d = d.borrow();
        let (Some(a), v, m) = (pick(&d, r, "set"), r["v"].as_u64().unwrap_or(0).min(8) as usize, r["month"].as_u64().unwrap_or(0) as u32) else { return json!({"error": "The data isn’t here yet"}) };
        let name = |s: &Set| format!("{} {}", s.place, s.year);
        let gone = |s: &Set, v: usize| json!({"error": format!("{} wasn’t recorded in {}. Overseas stations have only temperature, rainfall, pressure and windspeed.", VARS[v].0, s.place)});
        let x: Vec<f64> = values(a, v, m).iter().map(|d| d.1).collect();
        if col(a, v) == 0 { return gone(a, v) }
        if x.is_empty() { return json!({"error": format!("Every value here is n/a. {} has no {} readings for this time.", name(a), VARS[v].0.to_lowercase())}) }
        let days = a.days.iter().filter(|d| m == 0 || d.0.month() == m);
        let (mut trace, mut missing) = (0, 0);
        for d in days { match d.1[col(a, v)] { Cell::Trace => trace += 1, Cell::Gone => missing += 1, _ => {} } }
        let mut notes = vec![];
        if trace > 0 { notes.push(format!("{trace} day{} had a trace of rain (tr), counted here as 0.", if trace == 1 { "" } else { "s" })) }
        if missing > 0 { notes.push(format!("{missing} day{} were n/a, so they’re left out.", if missing == 1 { "" } else { "s" }).replace("day were", "day was").replace("so they’re", if missing == 1 { "so it’s" } else { "so they’re" })) }
        let axis_name = format!("{} ({})", VARS[v].0, VARS[v].1);
        match r["kind"].as_str().unwrap_or("one") {
            "two" => {
                let w = r["w"].as_u64().unwrap_or(0).min(8) as usize;
                if col(a, w) == 0 { return gone(a, w) }
                let other: std::collections::BTreeMap<_, _> = values(a, w, m).into_iter().collect();
                let p: Vec<(f64, f64)> = values(a, v, m).iter().filter_map(|d| Some((d.1, *other.get(&d.0)?))).collect();
                if p.len() < 3 { return json!({"error": "There aren’t enough days with both values"}) }
                let n = p.len() as f64;
                let (mx, my) = (p.iter().map(|p| p.0).sum::<f64>() / n, p.iter().map(|p| p.1).sum::<f64>() / n);
                let (sxx, syy, sxy) = p.iter().fold((0.0, 0.0, 0.0), |s, p| (s.0 + (p.0 - mx).powi(2), s.1 + (p.1 - my).powi(2), s.2 + (p.0 - mx) * (p.1 - my)));
                if sxx < 1e-9 || syy < 1e-9 { return json!({"error": "One of these doesn’t change, so there’s no correlation to find"}) }
                let (c, g) = (sxy / (sxx * syy).sqrt(), sxy / sxx);
                let i = my - g * mx;
                let ends = |f: fn(&(f64, f64)) -> f64| p.iter().map(f).fold((f64::MAX, f64::MIN), |a, x| (a.0.min(x), a.1.max(x)));
                let (x0, x1) = ends(|p| p.0);
                let (y0, y1) = ends(|p| p.1);
                let (sx, sy) = (scale(x0, x1), scale(y0, y1));
                let at = |x: f64, y: f64| (L + (x - sx.0) / (sx.1 - sx.0) * W, T + H - (y - sy.0) / (sy.1 - sy.0) * H);
                let mut s = String::new();
                axis(&mut s, sy, false);
                axis(&mut s, sx, true);
                for q in &p { let (x, y) = at(q.0, q.1); let _ = write!(s, "<circle cx=\"{x:.1}\" cy=\"{y:.1}\" r=\"2.8\" fill=\"var(--s0)\" fill-opacity=\".6\"/>"); }
                // keep the line inside the graph
                let (mut a0, mut a1) = (x0, x1);
                if g.abs() > 1e-12 { let (q, r) = ((sy.0 - i) / g, (sy.1 - i) / g); a0 = a0.max(q.min(r)); a1 = a1.min(q.max(r)); }
                let (q, e) = (at(a0, i + g * a0), at(a1, i + g * a1));
                if a1 > a0 { let _ = write!(s, "<path d=\"M{:.1} {:.1}L{:.1} {:.1}\" stroke=\"var(--s1)\" stroke-width=\"2.4\"/>", q.0, q.1, e.0, e.1); }
                let word = format!("{} {} correlation", match c.abs() { x if x > 0.8 => "strong", x if x > 0.5 => "moderate", x if x > 0.2 => "weak", _ => "almost no" }, if c.abs() <= 0.2 { "" } else if c > 0.0 { "positive" } else { "negative" }).replace("  ", " ");
                return json!({"title": name(a), "svg": s, "h": 200, "x": axis_name, "y": format!("{} ({})", VARS[w].0, VARS[w].1), "facts": [["Days", p.len().to_string()], ["r", show(c, 3)], ["Regression line", format!("y = {} {} {}x", crate::lab::num(i), if g < 0.0 { "−" } else { "+" }, crate::lab::num(g.abs()))]],
                    "say": format!("There’s {word}. The line should only be used for {} from {} to {}{}, which is where the data is.", VARS[v].0.to_lowercase(), show(x0, 1), show(x1, 1), unit(v))});
            }
            "both" => {
                let Some(b) = pick(&d, r, "other") else { return Value::Null };
                if col(b, v) == 0 { return gone(b, v) }
                let y: Vec<f64> = values(b, v, m).iter().map(|d| d.1).collect();
                let (Some(p), Some(q)) = (sum(&x), sum(&y)) else { return json!({"error": format!("Every value for {} here is n/a.", name(b))}) };
                let (na, nb) = (name(a), name(b));
                let (s, h) = boxes(&[(na.clone(), x.clone()), (nb.clone(), y.clone())]);
                let dp = VARS[v].4 + 1;
                let line = |what: &str, a1: f64, b1: f64, up: &str| if (a1 - b1).abs() < 1e-9 { format!("They have the same {what}, {}{}.", show(a1, dp), unit(v)) } else { let (hi, lo, n) = if a1 > b1 { (a1, b1, &na) } else { (b1, a1, &nb) }; format!("{n} {up} ({what} {}{u} against {}{u}).", show(hi, dp), show(lo, dp), u = unit(v)) };
                return json!({"title": format!("{na} and {nb}"), "svg": s, "h": h, "x": axis_name, "pair": [{"name": na, "facts": facts(&x, v)}, {"name": nb, "facts": facts(&y, v)}],
                    "say": format!("{} {}", line("median", p.q2, q.q2, "was higher on average"), line("interquartile range", p.q3 - p.q1, q.q3 - q.q1, "varied more"))});
            }
            "sample" => {
                let n = (r["n"].as_u64().unwrap_or(10) as usize).clamp(2, x.len());
                let mut rng = Rng::new(r["seed"].as_u64().unwrap_or(1));
                let all = values(a, v, m);
                let how = r["how"].as_str().unwrap_or("simple");
                let mut got: Vec<usize> = match how {
                    "systematic" => { let k = all.len() / n; let s = rng.int(0, k as i64 - 1) as usize; (0..n).map(|i| s + i * k).collect() }
                    "opportunity" => (0..n).collect(),
                    "stratified" => {
                        // the same share of each month, and any left over to the biggest remainders
                        let months: Vec<Vec<usize>> = (5..=10).map(|m| (0..all.len()).filter(|i| all[*i].0.month() == m).collect()).collect();
                        let share: Vec<f64> = months.iter().map(|m: &Vec<usize>| m.len() as f64 * n as f64 / all.len() as f64).collect();
                        let mut take: Vec<usize> = share.iter().map(|s| *s as usize).collect();
                        let mut order: Vec<usize> = (0..6).collect();
                        order.sort_by(|a, b| share[*b].fract().total_cmp(&share[*a].fract()));
                        for i in order.into_iter().cycle().take(n - take.iter().sum::<usize>()) { take[i] += 1 }
                        months.into_iter().zip(take).flat_map(|(mut m, t)| { rng.shuffle(&mut m); m.truncate(t); m }).collect()
                    }
                    _ => { let mut o: Vec<usize> = (0..all.len()).collect(); rng.shuffle(&mut o); o.truncate(n); o }
                };
                got.sort();
                let s: Vec<f64> = got.iter().map(|i| all[*i].1).collect();
                let (Some(p), Some(q)) = (sum(&s), sum(&x)) else { return Value::Null };
                let dp = VARS[v].4 + 1;
                let why = match how {
                    "systematic" => format!("There are {} days, so this takes every {}{} day from a random start.", all.len(), all.len() / n, match all.len() / n { k if k % 100 / 10 == 1 => "th", k if k % 10 == 1 => "st", k if k % 10 == 2 => "nd", k if k % 10 == 3 => "rd", _ => "th" }),
                    "opportunity" => format!("This takes the first {n} days, as they’re easiest to get. They’re all from the same time of year, so they may not be typical."),
                    "stratified" => "Each month has the same share of the sample as it has of the whole, chosen at random within the month.".into(),
                    _ => format!("Every day is numbered from 1 to {}, and random numbers choose {n} different ones.", all.len()),
                };
                return json!({"title": name(a), "say": why, "days": got.iter().map(|i| json!([all[*i].0.format("%-d %b").to_string(), show(all[*i].1, VARS[v].4)])).collect::<Vec<_>>(),
                    "facts": [["Sample mean", format!("{}{}", show(p.mean, dp), unit(v))], ["Mean of all the days", format!("{}{}", show(q.mean, dp), unit(v))], ["Sample standard deviation", format!("{}{}", show(p.sd, dp), unit(v))], ["For all the days", format!("{}{}", show(q.sd, dp), unit(v))]]});
            }
            "days" => {
                let c = col(a, v);
                return json!({"title": name(a), "say": notes.join(" "), "days": a.days.iter().filter(|d| m == 0 || d.0.month() == m).map(|d| json!([d.0.format("%-d %b").to_string(), match d.1[c] { Cell::Num(x) => show(x, VARS[v].4), Cell::Trace => "tr".into(), Cell::Gone => "n/a".into() }])).collect::<Vec<_>>()});
            }
            _ => {}
        }
        let (b, h) = boxes(&[(name(a), x.clone())]);
        json!({"title": name(a), "svg": bars(&x, v), "h": 200, "x": axis_name, "y": "Number of days", "box": b, "boxh": h, "facts": facts(&x, v), "say": notes.join(" ")})
    })
}

/// A question on the real data, with one number to find.
pub fn ask(seed: u64) -> Value {
    DATA.with(|d| {
        let d = d.borrow();
        if d.is_empty() { return json!({"error": "The data isn’t here yet"}) }
        let mut r = Rng::new(seed);
        for _ in 0..300 {
            let s = &d[r.int(0, d.len() as i64 - 1) as usize];
            let v = r.int(0, 8) as usize;
            let month = r.int(5, 10) as u32;
            let (days, dp, u) = (values(s, v, month), VARS[v].4, unit(v));
            if days.len() < 20 { continue }
            let x: Vec<f64> = days.iter().map(|d| (d.1 * 10f64.powi(dp as i32)).round() / 10f64.powi(dp as i32)).collect();
            let m = days[0].0.format("%B").to_string();
            let what = VARS[v].0.to_lowercase();
            let head = format!("For {} in {m} {}, the {what} ", s.place, s.year);
            let Some(q) = sum(&x) else { continue };
            let n = x.len() as f64;
            let (sx, sxx) = (x.iter().sum::<f64>(), x.iter().map(|x| x * x).sum::<f64>());
            let out = |say: String, key: f64, tol: f64, unit: &str, why: String| json!({"say": say, "key": key, "tol": tol, "unit": unit.trim(), "why": why});
            match r.int(0, 5) {
                0 => {
                    let got = sx / n;
                    return out(format!("{head}was recorded on {} days, with $\\sum x = {}$. Find the mean, to 1 decimal place.", x.len(), show(sx, dp).replace('−', "-")), got, 0.051, &u, format!("$\\bar{{x}} = \\frac{{{}}}{{{}}} = {}$", show(sx, dp).replace('−', "-"), x.len(), show(got, 2).replace('−', "-")));
                }
                1 if v != 8 && v != 7 => {
                    let (a, b) = (format!("{sx:.dp$}").parse::<f64>().unwrap_or(sx), format!("{:.1}", sxx).parse::<f64>().unwrap_or(sxx));
                    let got = (b / n - (a / n).powi(2)).max(0.0).sqrt();
                    if got < 0.5 { continue }
                    return out(format!("{head}was recorded on {} days, with $\\sum x = {a}$ and $\\sum x^2 = {b}$. Find the standard deviation, to 3 significant figures.", x.len()), got, got * 0.006, &u, format!("$\\sigma = \\sqrt{{\\frac{{{b}}}{{{0}}} - \\left(\\frac{{{a}}}{{{0}}}\\right)^2}} = {1}$", x.len(), crate::lab::num(got)));
                }
                2 => {
                    let (f, up) = (1.5 * (q.q3 - q.q1), r.int(0, 1) == 1);
                    if f < 1e-9 { continue }
                    let got = if up { q.q3 + f } else { q.q1 - f };
                    return out(format!("{head}had a lower quartile of {}{u} and an upper quartile of {}{u}. Outliers are more than 1.5 × IQR beyond the quartiles. Find the {} limit for outliers.", short(q.q1), short(q.q3), if up { "upper" } else { "lower" }), got, 0.011 + got.abs() * 1e-4, &u, format!("The IQR is {}, so the limit is {} {} 1.5 × {} = {}.", short(q.q3 - q.q1), short(if up { q.q3 } else { q.q1 }), if up { "+" } else { "−" }, short(q.q3 - q.q1), short(got)));
                }
                3 if v == 1 => {
                    let c = col(s, 1);
                    let t = s.days.iter().filter(|d| d.0.month() == month && d.1[c] == Cell::Trace).count();
                    if t == 0 { continue }
                    let got = sx / n;
                    return out(format!("In {m} {}, {} had {t} day{} recorded as tr. The rainfall on the other {} days added up to {} mm. Find the mean daily rainfall for the {} days, to 2 decimal places.", s.year, s.place, if t == 1 { "" } else { "s" }, x.len() - t, show(sx, 1), x.len()), got, 0.0051, "mm", format!("Count tr as 0, but still count the day{}: {} ÷ {} = {}.", if t == 1 { "" } else { "s" }, show(sx, 1), x.len(), show(got, 3)));
                }
                4 => {
                    let cut = q.q3.round();
                    let k = x.iter().filter(|x| **x > cut).count();
                    if k == 0 || v == 8 { continue }
                    let got = k as f64 / n;
                    return out(format!("{head}was above {}{u} on {k} of the {} days with a value. Two different days are chosen at random. Find the probability that both were above {}{u}, to 3 significant figures.", show(cut, 0), x.len(), show(cut, 0)), got * (k as f64 - 1.0) / (n - 1.0), 0.0006, "", format!("The days are different, so don’t put the first one back: $\\frac{{{k}}}{{{}}} \\times \\frac{{{}}}{{{}}} = {}$", x.len(), k - 1, x.len() - 1, show(got * (k as f64 - 1.0) / (n - 1.0), 4)));
                }
                5 if v == 0 => {
                    let (y, z) = (q.mean, q.sd);
                    let to = (y + z * [0.5, 1.0, 1.5][r.int(0, 2) as usize]).round();
                    let (y, z) = ((y * 10.0).round() / 10.0, (z * 100.0).round() / 100.0);
                    if z < 0.5 { continue }
                    let got = 1.0 - crate::calc::dist::normal((to - y) / z);
                    if !(0.005..0.6).contains(&got) { continue }
                    return out(format!("{head}had a mean of {y} °C and a standard deviation of {z} °C. Using a normal distribution as a model, find the probability that a day is warmer than {to} °C, to 3 significant figures."), got, 0.0011, "", format!("With $T \\sim N({y}, {z}^2)$, $P(T > {to}) = {}$", show(got, 4)));
                }
                _ => {}
            }
        }
        json!({"error": "No question could be made"})
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ready() -> bool {
        let Ok(b) = std::fs::read("../booklets/lds.xls") else { return false };
        let d = read(&b).expect("the real file reads");
        DATA.with(|x| *x.borrow_mut() = d);
        true
    }
    #[test]
    fn nonsense_files_are_refused() {
        assert_eq!(decode("SGVsbG8="), b"Hello");
        assert_eq!(decode("SGVsbG8h"), b"Hello!");
        for b in [vec![], vec![0xd0, 0xcf, 0x11, 0xe0], vec![0xd0; 5000], b"%PDF".to_vec()] { assert!(read(&b).is_none()) }
        assert!(load("abcd")["error"].is_string() && ask(1)["error"].is_string() && look(&json!({}))["error"].is_string());
        if let Ok(b) = std::fs::read("../booklets/lds.xls") { for n in (0..b.len()).step_by(b.len() / 40) { let _ = read(&b[..n]); let mut c = b.clone(); for i in (n..c.len()).step_by(997) { c[i] ^= 0x5a } let _ = read(&c); } }
    }
    #[test]
    fn quartiles_are_edexcels() {
        let q = sum(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]).unwrap();
        assert_eq!((q.q1, q.q2, q.q3), (2.5, 4.5, 6.5));
        let q = sum(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0]).unwrap();
        assert_eq!((q.q1, q.q2, q.q3), (2.0, 4.0, 6.0));
    }
    /// Only where the real file is: it isn't ours to include.
    #[test]
    fn the_real_data_can_be_explored() {
        if !ready() { return }
        DATA.with(|d| {
            let d = d.borrow();
            assert!(d.iter().all(|s| s.days.len() == if s.year == 1987 && !HOME.contains(&s.place.as_str()) { 183 } else { 184 }));
            for s in d.iter() { let t: Vec<String> = (0..9).map(|v| sum(&values(s, v, 0).iter().map(|x| x.1).collect::<Vec<_>>()).map_or("-".into(), |q| format!("{} n{} {:.1}/{:.1}/{:.1} [{:.1},{:.1}]", VARS[v].0.split(' ').next_back().unwrap(), q.n, q.mean, q.q2, q.sd, q.min, q.max))).collect(); println!("{} {}: {}", s.place, s.year, t.join("  ")); }
        });
        for set in 0..16 { for v in 0..9 { for (month, kind) in [(0, "one"), (6, "one"), (0, "both"), (7, "two"), (0, "two"), (0, "sample"), (9, "days")] { for how in ["simple", "stratified", "systematic", "opportunity"] {
            let g = look(&json!({"set": set, "v": v, "w": (v + 1) % 9, "other": (set + 5) % 16, "month": month, "kind": kind, "how": how, "n": 12, "seed": 9}));
            let t = g.to_string();
            let clean = t.to_lowercase().replace("rainfall", "");
            assert!(!clean.contains("nan") && !clean.contains("inf") && (g["error"].is_string() || g["title"].is_string()), "{set} {v} {kind} {t}");
            if kind == "sample" && g["error"].is_null() { assert_eq!(g["days"].as_array().unwrap().len(), 12) }
        } } } }
        for seed in 0..300 { let q = ask(seed); assert!(q["key"].as_f64().is_some_and(f64::is_finite) && crate::tex::problems(q["say"].as_str().unwrap()).is_empty() && crate::tex::problems(q["why"].as_str().unwrap()).is_empty(), "{q}"); if seed < 14 { println!("{q}") } }
    }
}