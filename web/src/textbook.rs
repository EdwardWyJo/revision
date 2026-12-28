//! The textbooks: our own chapters, one for each topic, read from content/book.
//!
//! A chapter starts "# topic", and a section "## name". In a section, a line is a
//! paragraph, a "- " bullet or "$$maths$$", unless it starts with one of these:
//! KEY, EXAM or SLIP for a boxed note; EX for a worked example, followed by its
//! "> " steps; TRY for a question :: answer; "| " for a table; FIG for a diagram,
//! up to END. A "? sum = value" line isn't shown: the tests work it out.

use crate::expr;
use crate::html::{esc, math};

const TEXT: &[&str] = &[include_str!("../../content/book/further_stats.txt"), include_str!("../../content/book/decision.txt"), include_str!("../../content/book/core_pure.txt"), include_str!("../../content/book/pure.txt"), include_str!("../../content/book/applied.txt"), include_str!("../../content/book/physics1.txt"), include_str!("../../content/book/physics2.txt"), include_str!("../../content/book/chemistry1.txt"), include_str!("../../content/book/chemistry2.txt"), include_str!("../../content/book/chemistry3.txt"), include_str!("../../content/book/astro.txt"), include_str!("../../content/book/computing1.txt"), include_str!("../../content/book/computing2.txt")];

/// Long maths is cut before each "=" and after each "+", so that it can wrap.
fn breaks(line: &str) -> String {
    let mut out = String::new();
    for (i, part) in line.split('$').enumerate() {
        if i % 2 == 0 {
            out += part;
            continue;
        }
        let c: Vec<char> = part.chars().collect();
        let (mut depth, mut from) = (0, 0);
        let mut bits: Vec<String> = vec![];
        let word = |i: usize, w: &str| c[i..].iter().take(w.len()).collect::<String>() == w;
        for i in 0..c.len() {
            match c[i] {
                '{' | '(' | '[' => depth += 1,
                '}' | ')' | ']' => depth -= 1,
                _ => {}
            }
            if depth == 0 && i > from && i - from > 5 && c.len() > 22 {
                let before = [" = ", " > ", " < ", " \\leq ", " \\geq ", " \\approx "].iter().any(|w| word(i, w));
                let after = c.len() > 40 && i > 2 && (word(i - 2, " + ") || word(i - 2, " - "));
                if before || after {
                    bits.push(c[from..i].iter().collect());
                    from = i;
                }
            }
        }
        bits.push(c[from..].iter().collect());
        out += &bits.iter().map(|b| format!("${}$", b.trim())).collect::<Vec<_>>().join(" ");
    }
    out
}
fn inline(line: &str) -> String {
    // code may hold a $ of its own
    if line.contains('`') { crate::html::inline(line) } else { crate::html::inline(&breaks(line)) }
}
fn rich(text: &str) -> String {
    if text.contains('`') || text.contains("$$") { crate::html::rich(text) } else { crate::html::rich(&breaks(text)) }
}

pub struct Section {
    pub name: &'static str,
    pub lines: Vec<&'static str>,
}
pub struct Chapter {
    pub topic: &'static str,
    pub sections: Vec<Section>,
}

pub fn chapters() -> Vec<Chapter> {
    let mut out: Vec<Chapter> = vec![];
    for l in TEXT.iter().flat_map(|t| t.lines()) {
        if let Some(name) = l.strip_prefix("## ") {
            if let Some(c) = out.last_mut() {
                c.sections.push(Section { name, lines: vec![] });
            }
        } else if let Some(topic) = l.strip_prefix("# ").filter(|t| crate::syllabus::topic(t).is_some()) {
            out.push(Chapter { topic, sections: vec![] });
        } else if let Some(s) = out.last_mut().and_then(|c| c.sections.last_mut()) {
            s.lines.push(l);
        }
    }
    out
}
pub fn chapter(topic: &str) -> Option<Chapter> {
    chapters().into_iter().find(|c| c.topic == topic)
}

/// The parts below the chapters: a full guide to each required practical, the large
/// data set, and the things to practise in Computer Science. Written the same way,
/// but headed "# id | name | simulations".
pub struct Guide {
    pub id: &'static str,
    pub name: &'static str,
    pub labs: Vec<&'static str>,
    pub sections: Vec<Section>,
}
impl Guide {
    /// A required practical's number.
    pub fn number(&self) -> usize { self.id.get(4..).filter(|_| self.id.starts_with("rp.")).and_then(|n| n.parse().ok()).unwrap_or(0) }
    /// The subject it's in: 0 Maths, 2 the science studied, 3 Computer Science.
    pub fn slot(&self) -> usize { match self.id { "lds" => 0, "erl" | "lmc" | "logic" => 3, _ => 2 } }
    pub fn place(&self) -> String { match self.number() { 0 => ["Maths", "", "", "Computer Science"][self.slot()].into(), n => format!("Required practical {n}") } }
}
const GUIDES: &[&str] = &[include_str!("../../content/guides/physics_practicals.txt"), include_str!("../../content/guides/chemistry_practicals.txt"), include_str!("../../content/guides/lds.txt"), include_str!("../../content/guides/computing.txt")];
fn every_guide() -> Vec<Guide> {
    let mut out: Vec<Guide> = vec![];
    let mut code = false;
    for l in GUIDES.iter().flat_map(|t| t.lines()) {
        code ^= l.starts_with("```");
        if let Some(name) = l.strip_prefix("## ").filter(|_| !code) {
            if let Some(g) = out.last_mut() { g.sections.push(Section { name, lines: vec![] }) }
        } else if let Some(h) = l.strip_prefix("# ").filter(|_| !code) {
            let mut p = h.split('|').map(str::trim);
            let (id, name) = (p.next().unwrap_or(""), p.next().unwrap_or(""));
            out.push(Guide { id, name, labs: p.next().unwrap_or("").split_whitespace().collect(), sections: vec![] });
        } else if let Some(s) = out.last_mut().and_then(|g| g.sections.last_mut()) {
            s.lines.push(l);
        }
    }
    out
}
/// The ones for the subjects studied here.
pub fn guides() -> Vec<Guide> {
    let not = if crate::syllabus::alfie() { "rp.p" } else { "rp.c" };
    every_guide().into_iter().filter(|g| !g.id.starts_with(not)).collect()
}
pub fn guide(id: &str) -> Option<Guide> { guides().into_iter().find(|g| g.id == id) }

fn table(rows: &[&str]) -> String {
    let body: String = rows
        .iter()
        .enumerate()
        .map(|(i, r)| {
            let t = if i == 0 { "th" } else { "td" };
            // a leading empty cell is written "| | a | b"
            let r = r.trim_start_matches('|').trim_start_matches(' ');
            format!("<tr>{}</tr>", r.split(" | ").map(|c| format!("<{t}>{}</{t}>", inline(c.trim().trim_start_matches("| ")))).collect::<String>())
        })
        .collect();
    format!("<div class=\"scroll\"><table>{body}</table></div>")
}

pub fn html(s: &Section) -> String {
    let mut out = String::new();
    let mut i = 0;
    let l = &s.lines;
    let run = |from: usize, p: &str| l[from..].iter().take_while(|x| x.starts_with(p)).count();
    while i < l.len() {
        let line = l[i];
        if line.starts_with("```") {
            let n = l[i + 1..].iter().position(|x| x.starts_with("```")).map_or(l.len() - i, |n| n + 2);
            out += &rich(&l[i..i + n].join("\n"));
            i += n;
            continue;
        }
        if line.starts_with("| ") {
            let n = run(i, "| ");
            out += &table(&l[i..i + n]);
            i += n;
            continue;
        }
        if line.starts_with("- ") {
            let n = run(i, "- ");
            out += &rich(&l[i..i + n].join("\n"));
            i += n;
            continue;
        }
        if let Some(f) = line.strip_prefix("FIG ") {
            let n = l[i..].iter().position(|x| *x == "END").unwrap_or(l.len() - i - 1);
            out += &figure(f, &l[i + 1..i + n]);
            i += n + 1;
            continue;
        }
        if line.starts_with("MOL ") {
            let n = run(i, "MOL ");
            let one = |m: &&str| m[4..].split_once(" :: ").map(|(name, m)| format!("<figure>{}<figcaption>{}</figcaption></figure>", crate::mol::draw(m).unwrap_or_default(), inline(name)));
            out += &format!("<div class=\"mols\">{}</div>", l[i..i + n].iter().filter_map(one).collect::<String>());
            i += n;
            continue;
        }
        i += 1;
        if line.starts_with("? ") || line.is_empty() {
            continue;
        }
        let boxed = [("KEY ", "key", "Learn this"), ("EXAM ", "exam", "In the exam"), ("SLIP ", "slip", "Common mistake")];
        if let Some((p, class, name)) = boxed.iter().find(|b| line.starts_with(b.0)) {
            out += &format!("<div class=\"tb {class}\"><b>{name}</b><p>{}</p></div>", inline(&line[p.len()..]));
        } else if let Some(q) = line.strip_prefix("EX ") {
            out += &format!("<div class=\"tb ex\"><b>Worked example</b><p>{}</p>", inline(q));
            while i < l.len() && (l[i].starts_with("> ") || l[i].starts_with("? ")) {
                if l[i].starts_with("> | ") {
                    let n = run(i, "> | ");
                    let rows: Vec<&str> = l[i..i + n].iter().map(|r| &r[2..]).collect();
                    out += &table(&rows);
                    i += n;
                } else {
                    if let Some(s) = l[i].strip_prefix("> ") {
                        out += &match s.strip_prefix("$$").and_then(|m| m.strip_suffix("$$")) {
                            Some(m) => format!("<div class=\"step\"><div class=\"display\">{}</div></div>", math(m, true)),
                            None => format!("<div class=\"step\">{}</div>", inline(s)),
                        };
                    }
                    i += 1;
                }
            }
            out += "</div>";
        } else if let Some((q, a)) = line.strip_prefix("TRY ").and_then(|t| t.split_once(" :: ")) {
            out += &format!("<details class=\"tb try\"><summary><b>Try it</b><p>{}</p><span>Show answer</span></summary><p>{}</p></details>", inline(q), inline(a));
        } else {
            out += &rich(line);
        }
    }
    out
}

/// A graph on axes: "FIG x0 x1 y0 y1 | caption | x name | y name".
fn figure(head: &str, items: &[&str]) -> String {
    let part: Vec<&str> = head.split(" | ").map(|p| p.trim_matches([' ', '|'])).collect();
    let nums = |s: &str| -> Vec<f64> { s.split_whitespace().filter_map(|w| w.parse().ok()).collect() };
    let r = nums(head.split('|').next().unwrap_or(""));
    let [x0, x1, y0, y1] = r[..] else { return String::new() };
    let (left, top, w, h) = (40.0, 16.0, 290.0, 160.0);
    let sx = |x: f64| left + (x - x0) / (x1 - x0) * w;
    let sy = |y: f64| top + h - (y - y0) / (y1 - y0) * h;
    let base = sy(0f64.clamp(y0, y1));
    let points = |from: f64, to: f64, f: &str| -> Vec<String> {
        let Ok(e) = expr::parse(f) else { return vec![] };
        (0..=120)
            .map(|i| from + (to - from) * i as f64 / 120.0)
            .map(|x| (x, e.eval(&[('x', x)])))
            .filter(|p| p.1.is_finite())
            .map(|(x, y)| format!("{:.1},{:.1}", sx(x), sy(y.clamp(y0, y1))))
            .collect()
    };
    let (mut under, mut s) = (String::new(), String::new());
    let bare = items.contains(&"bare");
    let mut nodes: Vec<(char, f64, f64)> = vec![];
    for it in items {
        let (kind, rest) = it.split_once(' ').unwrap_or((it, ""));
        let n = nums(rest);
        match kind {
            "nodes" => nodes.extend(rest.split_whitespace().filter_map(|w| {
                let (name, at) = w.split_once(':')?;
                let (x, y) = at.split_once(',')?;
                Some((name.chars().next()?, sx(x.parse().ok()?), sy(y.parse().ok()?)))
            })),
            "edges" | "arcs" => {
                for w in rest.split_whitespace() {
                    let (ends, label) = w.split_once(':').unwrap_or((w, ""));
                    let mut p = ends.chars().filter_map(|c| nodes.iter().find(|n| n.0 == c));
                    let (Some(a), Some(b)) = (p.next(), p.next()) else { continue };
                    let len = (b.1 - a.1).hypot(b.2 - a.2).max(1.0);
                    let (ux, uy) = ((b.1 - a.1) / len, (b.2 - a.2) / len);
                    let stop = if kind == "arcs" { 13.0 } else { 0.0 };
                    let end = (b.1 - ux * stop, b.2 - uy * stop);
                    under += &format!("<line class=\"ln2\" x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\"/>", a.1, a.2, end.0, end.1);
                    if kind == "arcs" {
                        under += &head_at(end, (ux, uy));
                    }
                    if !label.is_empty() {
                        let (x, y, w) = ((a.1 + b.1) / 2.0, (a.2 + b.2) / 2.0, 7.0 + 7.0 * label.chars().count() as f64);
                        under += &format!("<rect class=\"gap\" x=\"{:.1}\" y=\"{:.1}\" width=\"{w:.1}\" height=\"16\"/><text class=\"lb\" x=\"{x:.1}\" y=\"{:.1}\" text-anchor=\"middle\">{}</text>", x - w / 2.0, y - 8.0, y + 4.0, esc(label));
                    }
                }
            }
            "arrow" => {
                let (a, b) = ((sx(n[0]), sy(n[1])), (sx(n[2]), sy(n[3])));
                let len = (b.0 - a.0).hypot(b.1 - a.1).max(1.0);
                s += &format!("<line class=\"ln2\" x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\"/>", a.0, a.1, b.0, b.1);
                s += &head_at(b, ((b.0 - a.0) / len, (b.1 - a.1) / len));
            }
            "circle" => under += &format!("<ellipse class=\"shape\" cx=\"{:.1}\" cy=\"{:.1}\" rx=\"{2:.1}\" ry=\"{2:.1}\"/>", sx(n[0]), sy(n[1]), n[2] / (x1 - x0) * w),
            "dot" => s += &format!("<circle class=\"dot2\" cx=\"{:.1}\" cy=\"{:.1}\" r=\"3.4\"/>", sx(n[0]), sy(n[1])),
            // x and y of the middle, width, height, then words
            "box" => {
                let words = rest.split_whitespace().skip(4).collect::<Vec<_>>().join(" ");
                under += &format!("<rect class=\"shape\" x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"4\"/>", sx(n[0] - n[2] / 2.0), sy(n[1] + n[3] / 2.0), n[2] / (x1 - x0) * w, n[3] / (y1 - y0) * h);
                s += &format!("<text class=\"lb\" x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\">{}</text>", sx(n[0]), sy(n[1]) + 4.0, esc(&words));
            }
            "xt" => {
                for x in n {
                    s += &format!("<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\">{x}</text>", sx(x), top + h + 14.0);
                }
            }
            "yt" => {
                for y in n {
                    under += &format!("<line class=\"gr\" x1=\"{left}\" x2=\"{}\" y1=\"{1:.1}\" y2=\"{1:.1}\"/>", left + w, sy(y));
                    s += &format!("<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\">{y}</text>", left - 5.0, sy(y) + 4.0);
                }
            }
            "bars" => {
                for b in rest.split_whitespace() {
                    if let Some((x, v)) = b.split_once(':').and_then(|(x, v)| Some((x.parse::<f64>().ok()?, v.parse::<f64>().ok()?))) {
                        let half = (w / (x1 - x0) * 0.36).min(22.0);
                        under += &format!("<rect class=\"bar\" x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\"/>", sx(x) - half, sy(v), half * 2.0, base - sy(v));
                    }
                }
            }
            "curve" | "area" | "area1" => {
                let w: Vec<&str> = rest.split_whitespace().collect();
                let (from, to) = (n[0], n[1]);
                if kind == "curve" {
                    s += &format!("<polyline class=\"cv c{}\" points=\"{}\"/>", w[2], points(from, to, &w[3..].concat()).join(" "));
                } else {
                    under += &format!("<polygon class=\"area {}\" points=\"{:.1},{base:.1} {} {:.1},{base:.1}\"/>", if kind == "area1" { "a1" } else { "" }, sx(from), points(from, to, &w[2..].concat()).join(" "), sx(to));
                }
            }
            // r in terms of the angle, called x
            "polar" => {
                let w: Vec<&str> = rest.split_whitespace().collect();
                let e = expr::parse(&w[3..].concat()).ok();
                let p: Vec<String> = (0..=160).filter_map(|i| {
                    let t = n[1] + (n[2] - n[1]) * i as f64 / 160.0;
                    let r = e.as_ref()?.eval(&[('x', t)]);
                    Some(format!("{:.1},{:.1}", sx(r * t.cos()), sy(r * t.sin())))
                }).collect();
                s += &format!("<polyline class=\"cv c{}\" points=\"{}\"/>", w[0], p.join(" "));
            }
            "line" => s += &format!("<line class=\"ln2{}\" x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\"/>", if rest.ends_with("dash") { " dash" } else { "" }, sx(n[0]), sy(n[1]), sx(n[2]), sy(n[3])),
            "text" => {
                let mut w = rest.splitn(3, ' ');
                w.next();
                w.next();
                s += &format!("<text class=\"lb\" x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\">{}</text>", sx(n[0]), sy(n[1]), esc(w.next().unwrap_or("")));
            }
            _ => {}
        }
    }
    for (c, x, y) in &nodes {
        s += &format!("<circle class=\"shape\" cx=\"{x:.1}\" cy=\"{y:.1}\" r=\"12\"/><text class=\"lb\" x=\"{x:.1}\" y=\"{:.1}\" text-anchor=\"middle\">{c}</text>", y + 4.2);
    }
    if bare {
        return format!("<figure><svg class=\"tfig\" viewBox=\"24 4 322 184\" role=\"img\">{under}{s}</svg><figcaption>{}</figcaption></figure>", inline(part.get(1).unwrap_or(&"")));
    }
    let name = |i: usize| esc(part.get(i).unwrap_or(&""));
    format!(
        "<figure><svg class=\"tfig\" viewBox=\"0 0 340 208\" role=\"img\">{under}<line class=\"axis\" x1=\"{left}\" x2=\"{}\" y1=\"{base:.1}\" y2=\"{base:.1}\"/>{}{s}<text x=\"{}\" y=\"{}\" text-anchor=\"end\">{}</text><text x=\"{}\" y=\"10\">{}</text></svg><figcaption>{}</figcaption></figure>",
        left + w,
        if name(3).is_empty() { String::new() } else { format!("<line class=\"axis\" x1=\"{left}\" x2=\"{left}\" y1=\"{top}\" y2=\"{}\"/>", top + h) },
        left + w,
        top + h + 28.0,
        name(2),
        left - 34.0,
        name(3),
        inline(part.get(1).unwrap_or(&""))
    )
}

/// An arrow head at a point, facing along a direction.
fn head_at((x, y): (f64, f64), (ux, uy): (f64, f64)) -> String {
    let (bx, by) = (x - ux * 9.0, y - uy * 9.0);
    format!("<polygon class=\"tip\" points=\"{x:.1},{y:.1} {:.1},{:.1} {:.1},{:.1}\"/>", bx - uy * 4.0, by + ux * 4.0, bx + uy * 4.0, by - ux * 4.0)
}

/// Letters and numbers only, so "chi squared" finds "Chi-squared".
pub fn plain(s: &str) -> String {
    let s = s.to_lowercase().replace("\\lambda", "λ").replace("\\mu", "μ").replace("\\sigma", "σ").replace("\\chi", "χ");
    s.chars().map(|c| if c.is_alphanumeric() { c } else { ' ' }).collect::<String>().split_whitespace().fold(String::new(), |a, w| a + " " + w)
}
/// Sections holding a word that starts with every word typed: (topic, section number, a line to show), best first.
pub fn find(typed: &str) -> Vec<(&'static str, usize, String)> {
    let typed = plain(typed);
    // each word keeps its leading space, so "red" isn't found inside "cleared"
    let words: Vec<String> = typed.split_whitespace().map(|w| format!(" {w}")).collect();
    if words.is_empty() || typed.trim().len() < 2 {
        return vec![];
    }
    let mut hits = vec![];
    let read = chapters().into_iter().filter_map(|c| crate::syllabus::topic(c.topic).filter(|t| t.subject.studied()).map(|t| (c.topic, t.name.to_string(), c.sections)));
    let extra = guides().into_iter().map(|g| (g.id, format!("{} {}", g.name, if g.number() > 0 { "required practical" } else { "" }), g.sections));
    for (id, topic, sections) in read.chain(extra) {
        let topic = plain(&topic);
        for (i, s) in sections.iter().enumerate() {
            let name = plain(s.name);
            let lines: Vec<(&str, String)> = s.lines.iter().filter(|l| !l.starts_with("? ") && !l.starts_with("MOL ") && !l.is_empty()).map(|l| (*l, plain(l))).collect();
            let all = lines.iter().fold(format!("{topic}{name}"), |a, l| a + &l.1);
            if !words.iter().all(|w| all.contains(w.as_str())) {
                continue;
            }
            let count = |t: &str| words.iter().filter(|w| t.contains(w.as_str())).count();
            let mut score = 40 * count(&name) + 10 * count(&topic) + all.matches(&typed).count().min(9) * 5;
            if name.contains(&typed) {
                score += 100;
            }
            // a term is bold where it's explained
            if s.lines.iter().any(|l| l.split("**").skip(1).step_by(2).any(|b| plain(b) == typed)) {
                score += 30;
            }
            // show the line with the most of the words, if it reads as a sentence
            let shown = lines.iter().filter(|l| !["| ", "FIG", "$$", "xt ", "yt ", "bars", "curv", "area", "line", "text", "END", "> |", "bare", "node", "edge", "arcs", "arro", "circ", "dot ", "box ", "pola", "```"].iter().any(|p| l.0.starts_with(p))).max_by_key(|l| (count(&l.1), l.1.contains(&typed), std::cmp::Reverse(l.0.len())));
            let line = shown.map_or("", |l| l.0);
            let line = ["KEY ", "EXAM ", "SLIP ", "EX ", "TRY ", "> ", "- "].iter().fold(line, |l, p| l.strip_prefix(p).unwrap_or(l));
            hits.push((score, id, i, inline(line.split(" :: ").next().unwrap_or(""))));
        }
    }
    hits.sort_by_key(|h| std::cmp::Reverse(h.0));
    hits.into_iter().take(30).map(|h| (h.1, h.2, h.3)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calc::dist;

    fn value(src: &str) -> f64 {
        const F: &[(&str, fn(&[f64]) -> f64)] = &[
            ("binpdf(", |a| dist::binomial(a[0], a[1], a[2])),
            ("bincdf(", |a| (0..=a[2] as u32).map(|x| dist::binomial(a[0], a[1], x as f64)).sum()),
            ("poispdf(", |a| dist::poisson(a[0], a[1])),
            ("poiscdf(", |a| (0..=a[1] as u32).map(|x| dist::poisson(a[0], x as f64)).sum()),
            ("normcdf(", |a| dist::normal(a[0])),
            ("chicrit(", |a| dist::inv_chi(a[0], a[1])),
        ];
        let mut s = src.to_string();
        while let Some((at, name, f)) = F.iter().filter_map(|(n, f)| s.rfind(n).map(|i| (i, *n, f))).max_by_key(|x| x.0) {
            let (mut depth, mut end) = (1, at + name.len());
            let mut args = vec![String::new()];
            for c in s[end..].chars() {
                end += 1;
                match c {
                    '(' => depth += 1,
                    ')' => depth -= 1,
                    _ => {}
                }
                if depth == 0 {
                    break;
                }
                if c == ',' && depth == 1 { args.push(String::new()) } else { args.last_mut().unwrap().push(c) }
            }
            let v = f(&args.iter().map(|a| value(a)).collect::<Vec<_>>());
            s = format!("{}({v:.12}){}", &s[..at], &s[end..]);
        }
        expr::parse(&s).unwrap_or_else(|e| panic!("{src}: {e}")).eval(&[])
    }

    /// Every sum in every worked example comes to the printed value.
    #[test]
    fn worked_examples_are_right() {
        let mut n = 0;
        let mut wrong = vec![];
        for c in chapters() {
            for l in c.sections.iter().flat_map(|s| &s.lines).filter_map(|l| l.strip_prefix("? ")) {
                let (sum, want) = l.rsplit_once(" = ").unwrap();
                let places = want.split_once('.').map_or(0, |w| w.1.len()) as i32;
                let (got, w) = (value(sum), want.parse::<f64>().unwrap());
                if (got - w).abs() > 0.5001 * 10f64.powi(-places) || got.is_nan() {
                    wrong.push(format!("{}: {sum} is {got}, not {want}", c.topic));
                }
                n += 1;
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
        assert!(n > 60, "{n}");
    }

    #[test]
    fn chapters_read_properly() {
        let mut wrong = vec![];
        for c in chapters() {
            assert!(c.sections.len() >= 4, "{}", c.topic);
            for s in &c.sections {
                for (name, m) in s.lines.iter().filter_map(|l| l.strip_prefix("MOL ")?.split_once(" :: ")) {
                    wrong.extend(crate::mol::draw(m).err().map(|e| format!("{} {name}: {e}", c.topic)));
                }
                let text: String = s.lines.iter().filter(|l| !l.starts_with("? ") && !l.starts_with("MOL ")).map(|l| format!("{l}\n")).collect();
                wrong.extend(crate::tex::problems(&text).into_iter().map(|p| format!("{} {}: {p}", c.topic, s.name)));
                let h = html(s);
                for bad in ["KEY ", "EXAM ", "SLIP ", "<p>FIG", "<p>END", "<p>MOL", "<p>&gt;", "<p>? ", "<p>TRY", "points=\"\""] {
                    if h.contains(bad) {
                        wrong.push(format!("{} {}: shows {bad}", c.topic, s.name));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    #[test]
    fn guides_read_properly() {
        let g = every_guide();
        for (p, n) in [("rp.p", 12), ("rp.c", 12)] { let l: Vec<usize> = g.iter().filter(|g| g.id.starts_with(p)).map(|g| g.number()).collect(); assert_eq!(l, (1..=n).collect::<Vec<_>>()) }
        assert_eq!(g.len(), 28);
        let mut wrong = vec![];
        for g in &g {
            assert!(g.sections.len() >= 6 && !g.name.is_empty(), "{}", g.id);
            for l in &g.labs { if crate::lab::find(l).is_none() { wrong.push(format!("{}: no simulation called {l}", g.id)) } }
            for s in &g.sections {
                let text: String = s.lines.iter().filter(|l| !l.starts_with("? ")).map(|l| format!("{l}\n")).collect();
                wrong.extend(crate::tex::problems(&text).into_iter().map(|p| format!("{} {}: {p}", g.id, s.name)));
                let h = html(s);
                for bad in ["KEY ", "EXAM ", "SLIP ", "<p>&gt;", "<p>? ", "<p>TRY", "**"] { if h.contains(bad) { wrong.push(format!("{} {}: shows {bad}", g.id, s.name)) } }
                for l in s.lines.iter().filter_map(|l| l.strip_prefix("? ")) {
                    let (sum, want) = l.rsplit_once(" = ").unwrap();
                    let (got, w) = (value(sum), want.parse::<f64>().unwrap());
                    if (got - w).abs() > w.abs() * 0.0051 { wrong.push(format!("{}: {sum} is {got}, not {want}", g.id)) }
                }
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
        assert!(find("karnaugh wrap edges").iter().any(|h| h.0 == "logic"));
        assert!(find("young modulus micrometer").iter().any(|h| h.0 == "rp.p4") && !find("titration burette").iter().any(|h| h.0.starts_with("rp.c")));
    }

    #[test]
    fn search_finds_the_right_place() {
        for (typed, topic, name) in [("type ii", "fs.qual", "Type II errors and power"), ("contingency", "fs.chi", "Contingency tables"), ("central limit", "fs.clt", "The central limit theorem"), ("negative binomial", "fs.geo", "The negative binomial distribution"), ("degrees of freedom", "fs.chi", "Degrees of freedom"), ("red shift", "a.cos", "The Doppler effect"), ("photoelectric", "p.quant", "The photoelectric effect"), ("by parts", "m.int", "By parts"), ("binary search", "c.algo", "Searching"), ("normalis", "c.db", "Normalisation")] {
            let f = find(typed);
            let c = chapter(f[0].0).unwrap();
            assert_eq!((c.topic, c.sections[f[0].1].name), (topic, name), "{typed}");
        }
        assert!(find("zzzz").is_empty());
    }
}
