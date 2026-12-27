//! Rich text: words mixed with typeset maths, laid out and wrapped to a width.
//!
//! Markup: `$...$` inline maths, `$$...$$` maths on its own line, `**bold**`,
//! `` `code` ``, lines starting "- " as bullets, and ``` fences for code.

use crate::tex::{self, Accent, Class, Face, Node};
use eframe::egui::{self, Color32, FontFamily, FontId, Pos2, Rect, Sense, Shape, Stroke, Ui, Vec2, pos2, vec2};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

pub fn math_family() -> FontFamily {
    FontFamily::Name("math".into())
}
pub fn italic_family() -> FontFamily {
    FontFamily::Name("math-italic".into())
}
pub fn math_bold_family() -> FontFamily {
    FontFamily::Name("math-bold".into())
}
pub fn semibold() -> FontFamily {
    FontFamily::Name("semibold".into())
}

#[derive(Clone)]
enum Op {
    /// Text with its left end and baseline.
    Text(Pos2, String, FontId),
    Line(Vec<Pos2>, f32),
    /// Pale panel behind code.
    Panel(Rect),
}

#[derive(Clone, Default)]
struct Bx {
    w: f32,
    asc: f32,
    desc: f32,
    ops: Vec<Op>,
}

fn shift(ops: Vec<Op>, d: Vec2) -> impl Iterator<Item = Op> {
    ops.into_iter().map(move |o| match o {
        Op::Text(p, s, f) => Op::Text(p + d, s, f),
        Op::Line(v, w) => Op::Line(v.into_iter().map(|p| p + d).collect(), w),
        Op::Panel(r) => Op::Panel(r.translate(d)),
    })
}

impl Bx {
    fn put(&mut self, b: Bx, x: f32, y: f32) {
        self.w = self.w.max(x + b.w);
        self.asc = self.asc.max(b.asc - y);
        self.desc = self.desc.max(b.desc + y);
        self.ops.extend(shift(b.ops, vec2(x, y)));
    }
    fn append(&mut self, b: Bx) {
        let x = self.w;
        self.put(b, x, 0.0);
    }
}

fn width(ctx: &egui::Context, s: &str, font: &FontId) -> f32 {
    ctx.fonts_mut(|f| f.layout_no_wrap(s.to_owned(), font.clone(), Color32::WHITE).size().x)
}

struct Setter<'a> {
    ctx: &'a egui::Context,
}

impl Setter<'_> {
    fn glyphs(&self, s: &str, fam: FontFamily, size: f32) -> Bx {
        let font = FontId::new(size, fam);
        let w = width(self.ctx, s, &font);
        let low = |c: char| "acemnorsuvwxzαεικνοπστυω·−+=~".contains(c);
        let hang = |c: char| "gjpqy,;()[]{}|βγημρφχψ∫Q".contains(c);
        let asc = if s.chars().all(low) { 0.48 } else { 0.7 };
        let desc = if s.chars().any(hang) { 0.2 } else { 0.02 };
        Bx { w, asc: asc * size, desc: desc * size, ops: vec![Op::Text(pos2(0.0, 0.0), s.into(), font)] }
    }

    fn set(&self, n: &Node, size: f32, display: bool) -> Bx {
        let small = (size * 0.72).max(8.0);
        match n {
            Node::Sym(s, face, _) => {
                let fam = match face {
                    Face::Roman => math_family(),
                    Face::Italic => italic_family(),
                    Face::Bold => math_bold_family(),
                };
                let mut b = self.glyphs(s, fam, size);
                if *face == Face::Italic {
                    b.w += size * if s == "f" { 0.1 } else { 0.02 };
                }
                b
            }
            Node::Text(s) => self.glyphs(s, math_family(), size),
            Node::Space(k) => Bx { w: k * size, ..Default::default() },
            Node::Caret => {
                let mut b = Bx { w: size * 0.08, ..Default::default() };
                b.ops.push(Op::Line(vec![pos2(size * 0.04, -size * 0.82), pos2(size * 0.04, size * 0.2)], (size * 0.09).max(1.5)));
                b
            }
            Node::Big(c) => {
                let k = if display { 1.55 } else { 1.2 };
                let mut b = self.glyphs(&c.to_string(), math_family(), size * k);
                // centre on the maths axis
                let axis = 0.26 * size;
                let half = 0.52 * size * k;
                let lower = if *c == '∫' { 0.2 } else { 0.26 };
                let dy = -axis + (0.5 - lower) * size * k * 0.98 - 0.02 * size;
                b.ops = shift(b.ops, vec2(0.0, dy)).collect();
                b.asc = axis + half;
                b.desc = half - axis;
                b
            }
            Node::Row(v) => {
                let mut out = Bx::default();
                for piece in self.pieces(v, size, display) {
                    out.append(piece);
                }
                out
            }
            Node::Frac(a, b) | Node::Stack(a, b) => {
                let line = matches!(n, Node::Frac(..));
                let s = if display { size * 0.95 } else { (size * 0.8).max(9.0) };
                let (a, b) = (self.set(a, s, false), self.set(b, s, false));
                let w = a.w.max(b.w) + size * 0.24;
                let axis = 0.26 * size;
                let gap = size * 0.16;
                let mut out = Bx { w, ..Default::default() };
                let (ax, bx) = ((w - a.w) / 2.0, (w - b.w) / 2.0);
                let (ay, by) = (-axis - gap - a.desc, -axis + gap + b.asc);
                out.put(a, ax, ay);
                out.put(b, bx, by);
                if line {
                    out.ops.push(Op::Line(vec![pos2(size * 0.04, -axis), pos2(w - size * 0.04, -axis)], (size * 0.06).max(1.0)));
                }
                out.w = w + size * 0.04;
                out
            }
            Node::Sqrt(idx, body) => {
                let b = self.set(body, size, false);
                let pad = size * 0.14;
                let (top, bot) = (-(b.asc.max(size * 0.6) + pad), b.desc.max(size * 0.05));
                let mut x0 = 0.0;
                let mut out = Bx::default();
                if let Some(i) = idx {
                    let i = self.set(i, small * 0.85, false);
                    x0 = (i.w - size * 0.2).max(0.0);
                    out.put(i, 0.0, top * 0.55);
                }
                let hook = size * 0.55;
                let w = (size * 0.065).max(1.0);
                let r = x0 + hook + b.w + size * 0.1;
                out.ops.push(Op::Line(
                    vec![
                        pos2(x0 + 0.05 * size, bot * 0.5 - (bot - top) * 0.36),
                        pos2(x0 + 0.17 * size, bot * 0.5 - (bot - top) * 0.42),
                        pos2(x0 + 0.33 * size, bot),
                        pos2(x0 + 0.5 * size, top),
                        pos2(r, top),
                    ],
                    w,
                ));
                out.put(b, x0 + hook, 0.0);
                out.w = r + size * 0.06;
                out.asc = out.asc.max(-top + size * 0.05);
                out.desc = out.desc.max(bot);
                out
            }
            Node::Script { base, sub, sup } => {
                let limits = display && matches!(**base, Node::Big('∑' | '∏')) || matches!(&**base, Node::Sym(s, ..) if s == "lim");
                let is_int = matches!(**base, Node::Big('∫'));
                let mut b = self.set(base, size, display);
                let sub = sub.as_ref().map(|s| self.set(s, small, false));
                let sup = sup.as_ref().map(|s| self.set(s, small, false));
                if limits {
                    let w = b.w.max(sub.as_ref().map_or(0.0, |s| s.w)).max(sup.as_ref().map_or(0.0, |s| s.w));
                    let (asc, desc) = (b.asc, b.desc);
                    let mut out = Bx::default();
                    let bw = b.w;
                    out.put(b, (w - bw) / 2.0, 0.0);
                    if let Some(s) = sup {
                        let (x, y) = ((w - s.w) / 2.0, -asc - s.desc - size * 0.12);
                        out.put(s, x, y);
                    }
                    if let Some(s) = sub {
                        let (x, y) = ((w - s.w) / 2.0, desc + s.asc + size * 0.12);
                        out.put(s, x, y);
                    }
                    return out;
                }
                let x = b.w + size * 0.03;
                let (asc, desc) = (b.asc, b.desc);
                let both = sub.is_some() && sup.is_some();
                if let Some(s) = sup {
                    let y = -(asc - size * 0.28).max(size * if both { 0.42 } else { 0.36 }) - s.desc.min(size * 0.2) * 0.5;
                    b.put(s, x, if is_int { -asc + size * 0.3 } else { y });
                }
                if let Some(s) = sub {
                    let y = (desc + size * 0.02).max(size * if both { 0.24 } else { 0.18 });
                    b.put(s, if is_int { x - size * 0.22 } else { x }, if is_int { desc } else { y });
                }
                b.w += size * 0.04;
                b
            }
            Node::Delim(l, r, body) => {
                let b = self.set(body, size, display);
                let axis = 0.26 * size;
                let half = (b.asc - axis).max(b.desc + axis).max(size * 0.4) + size * 0.06;
                let tall = half > size * 0.56;
                let mut out = Bx::default();
                out.append(self.fence(*l, size, half, tall, true));
                out.append(b);
                out.append(self.fence(*r, size, half, tall, false));
                out.asc = out.asc.max(axis + half);
                out.desc = out.desc.max(half - axis);
                out
            }
            Node::Matrix(rows, left) => {
                let cells: Vec<Vec<Bx>> = rows
                    .iter()
                    .filter(|r| !(r.len() == 1 && matches!(&r[0], Node::Row(v) if v.is_empty())))
                    .map(|r| r.iter().map(|c| self.set(c, size, false)).collect())
                    .collect();
                let cols = cells.iter().map(|r| r.len()).max().unwrap_or(0);
                let cw: Vec<f32> = (0..cols).map(|c| cells.iter().filter_map(|r| r.get(c)).map(|b| b.w).fold(0.0, f32::max)).collect();
                let gap = size * 0.7;
                let lines: Vec<(f32, f32)> = cells
                    .iter()
                    .map(|r| (r.iter().map(|b| b.asc).fold(size * 0.6, f32::max), r.iter().map(|b| b.desc).fold(size * 0.15, f32::max)))
                    .collect();
                let lead = size * 0.28;
                let total: f32 = lines.iter().map(|(a, d)| a + d).sum::<f32>() + lead * (lines.len().max(1) - 1) as f32;
                let mut y = -0.26 * size - total / 2.0;
                let mut out = Bx::default();
                for (r, (a, d)) in cells.into_iter().zip(lines) {
                    let mut x = 0.0;
                    for (c, b) in r.into_iter().enumerate() {
                        let off = if *left { 0.0 } else { (cw[c] - b.w) / 2.0 };
                        out.put(b, x + off, y + a);
                        x += cw[c] + gap;
                    }
                    y += a + d + lead;
                }
                out.w = cw.iter().sum::<f32>() + gap * cols.saturating_sub(1) as f32;
                out
            }
            Node::Over(kind, body) => {
                let mut b = self.set(body, size, false);
                let y = -b.asc - size * 0.12;
                let (l, r) = (size * 0.06, b.w);
                let w = (size * 0.055).max(1.0);
                let mid = (l + r) / 2.0;
                match kind {
                    Accent::Bar => b.ops.push(Op::Line(vec![pos2(l, y), pos2(r, y)], w)),
                    Accent::Hat => b.ops.push(Op::Line(vec![pos2(mid - size * 0.17, y), pos2(mid, y - size * 0.13), pos2(mid + size * 0.17, y)], w)),
                    Accent::Vec => {
                        let a = size * 0.1;
                        b.ops.push(Op::Line(vec![pos2(l, y), pos2(r, y)], w));
                        b.ops.push(Op::Line(vec![pos2(r - a, y - a * 0.8), pos2(r, y), pos2(r - a, y + a * 0.8)], w));
                    }
                    Accent::Dot | Accent::Ddot => {
                        let xs: &[f32] = if *kind == Accent::Dot { &[0.0] } else { &[-0.12, 0.12] };
                        for d in xs {
                            let x = mid + d * size;
                            b.ops.push(Op::Line(vec![pos2(x - w, y), pos2(x + w, y)], w * 2.0));
                        }
                    }
                }
                b.asc += size * 0.26;
                b
            }
        }
    }

    fn fence(&self, c: char, size: f32, half: f32, tall: bool, open: bool) -> Bx {
        if c == '.' {
            return Bx { w: size * 0.05, ..Default::default() };
        }
        if !tall && c != '|' {
            return self.glyphs(&c.to_string(), math_family(), size);
        }
        let axis = -0.26 * size;
        let (t, b) = (axis - half, axis + half);
        let lw = (size * 0.07).max(1.0);
        let w = size * if c == '|' { 0.24 } else { 0.38 };
        let m = |x: f32| if open { x } else { w - x };
        let pts = match c {
            '|' => vec![pos2(w / 2.0, t), pos2(w / 2.0, b)],
            '[' | ']' => vec![pos2(m(w * 0.85), t), pos2(m(w * 0.3), t), pos2(m(w * 0.3), b), pos2(m(w * 0.85), b)],
            '{' | '}' => {
                let k = size * 0.16;
                let (x0, x1, x2) = (m(w * 0.1), m(w * 0.5), m(w * 0.9));
                vec![pos2(x2, t), pos2(x1, t + k), pos2(x1, axis - k), pos2(x0, axis), pos2(x1, axis + k), pos2(x1, b - k), pos2(x2, b)]
            }
            _ => (0..=16)
                .map(|i| {
                    let u = i as f32 / 8.0 - 1.0;
                    pos2(m(w * (0.25 + 0.6 * u.abs().powf(2.4))), axis + u * half)
                })
                .collect(),
        };
        Bx { w, asc: -t, desc: b, ops: vec![Op::Line(pts, lw)] }
    }

    /// Sets a row as pieces that may be separated at a line break: each piece
    /// ends before a relation or a binary operator.
    fn pieces(&self, v: &[Node], size: f32, display: bool) -> Vec<Bx> {
        let class = |n: &Node| -> Class {
            match n {
                Node::Sym(_, _, c) => *c,
                Node::Script { base, .. } => match &**base {
                    Node::Sym(_, _, c) => *c,
                    Node::Big(_) => Class::Op,
                    _ => Class::Ord,
                },
                Node::Big(_) => Class::Op,
                _ => Class::Ord,
            }
        };
        let opens = |n: &Node| matches!(n, Node::Sym(s, ..) if s == "(" || s == "[" || s == "{");
        let mut out: Vec<Bx> = vec![Bx::default()];
        let mut depth = 0i32;
        let mut prev: Option<Class> = None;
        let mut prev_open = true;
        for n in v {
            let mut c = class(n);
            // a minus sign at the start or after another operator is a sign
            if c == Class::Bin && (prev_open || matches!(prev, Some(Class::Bin | Class::Rel | Class::Punct) | None)) {
                c = Class::Ord;
            }
            let (before, after) = match c {
                Class::Bin => (0.2, 0.2),
                Class::Rel => (0.26, 0.26),
                Class::Punct => (0.0, 0.18),
                Class::Op => (if matches!(prev, Some(Class::Ord)) && !prev_open { 0.14 } else { 0.0 }, 0.0),
                Class::Ord => (if matches!(prev, Some(Class::Op)) && !opens(n) && !matches!(n, Node::Delim(..)) { 0.15 } else { 0.0 }, 0.0),
            };
            // 6.37 × 10⁶ stays on one line
            let times = matches!(n, Node::Sym(s, ..) if s == "×");
            if depth == 0 && !times && matches!(c, Class::Bin | Class::Rel) && out.last().unwrap().w > size * 1.5 {
                out.push(Bx::default());
            }
            let b = self.set(n, size, display);
            let cur = out.last_mut().unwrap();
            cur.w += before * size;
            cur.append(b);
            cur.w += after * size;
            if let Node::Sym(s, ..) = n {
                depth += match s.as_str() {
                    "(" | "[" => 1,
                    ")" | "]" => -1,
                    _ => 0,
                };
            }
            prev_open = opens(n);
            if !matches!(n, Node::Space(_)) {
                prev = Some(c);
            }
        }
        out
    }
}

pub struct Laid {
    size: Vec2,
    ops: Vec<Op>,
}

enum Item {
    Box(Bx),
    Space(f32),
}

struct Style {
    size: f32,
    strong: bool,
}

/// Turns straight quotes in prose into curly ones.
fn curl(w: &str, starts: bool) -> String {
    let mut open = starts;
    let mut out = String::with_capacity(w.len());
    for c in w.chars() {
        out.push(match c {
            '\'' => if open { '‘' } else { '’' },
            '"' => if open { '“' } else { '”' },
            _ => c,
        });
        open = matches!(c, '(' | '"' | '\'') && open || c == '(';
    }
    out
}

fn inline(ctx: &egui::Context, line: &str, st: &Style) -> Vec<Item> {
    let set = Setter { ctx };
    let mut items = Vec::new();
    let mut bold = st.strong;
    let mut rest = line;
    let words = |t: &str, bold: bool, items: &mut Vec<Item>| {
        let fam = if bold { semibold() } else { FontFamily::Proportional };
        let font = FontId::new(st.size, fam.clone());
        for (i, w) in t.split(' ').enumerate() {
            if i > 0 {
                items.push(Item::Space(width(ctx, " ", &font)));
            }
            if !w.is_empty() {
                let w = &curl(w, i > 0 || items.is_empty());
                items.push(Item::Box(Bx {
                    w: width(ctx, w, &font),
                    asc: st.size * 0.78,
                    desc: st.size * 0.24,
                    ops: vec![Op::Text(pos2(0.0, 0.0), w.into(), font.clone())],
                }));
            }
        }
    };
    while !rest.is_empty() {
        let next = rest.find(['$', '*', '`']).unwrap_or(rest.len());
        words(&rest[..next], bold, &mut items);
        rest = &rest[next..];
        if let Some(r) = rest.strip_prefix('$') {
            let end = r.find('$').unwrap_or(r.len());
            let mut errs = vec![];
            let node = tex::parse(&r[..end], &mut errs);
            let size = st.size * 1.08;
            let v = if let Node::Row(v) = node { v } else { vec![node] };
            for (i, b) in set.pieces(&v, size, false).into_iter().enumerate() {
                if i > 0 {
                    items.push(Item::Space(0.0));
                }
                items.push(Item::Box(b));
            }
            rest = r.get(end + 1..).unwrap_or("");
        } else if let Some(r) = rest.strip_prefix("**") {
            bold = !bold;
            rest = r;
        } else if let Some(r) = rest.strip_prefix('`') {
            let end = r.find('`').unwrap_or(r.len());
            let font = FontId::new(st.size * 0.94, FontFamily::Monospace);
            let w = width(ctx, &r[..end], &font);
            let s = st.size;
            items.push(Item::Box(Bx {
                w: w + 6.0,
                asc: s * 0.86,
                desc: s * 0.28,
                ops: vec![
                    Op::Panel(Rect::from_min_max(pos2(0.0, -s * 0.86), pos2(w + 6.0, s * 0.28))),
                    Op::Text(pos2(3.0, 0.0), r[..end].into(), font),
                ],
            }));
            rest = r.get(end + 1..).unwrap_or("");
        } else if !rest.is_empty() {
            words(&rest[..1], bold, &mut items);
            rest = &rest[1..];
        }
    }
    items
}

fn lay(ctx: &egui::Context, text: &str, max_w: f32, st: Style) -> Laid {
    let mut ops = Vec::new();
    let mut y = 0.0f32;
    let mut w_used = 0.0f32;
    let set = Setter { ctx };
    let gap = st.size * 0.34;
    let mut code: Option<Vec<&str>> = None;
    for line in text.split('\n') {
        if line.trim() == "```" {
            if let Some(lines) = code.take() {
                let font = FontId::new(st.size * 0.92, FontFamily::Monospace);
                let lh = st.size * 1.35;
                let h = lh * lines.len() as f32 + 12.0;
                let w = lines.iter().map(|l| width(ctx, l, &font)).fold(0.0, f32::max) + 24.0;
                ops.push(Op::Panel(Rect::from_min_size(pos2(0.0, y), vec2(w.min(max_w), h))));
                for (i, l) in lines.iter().enumerate() {
                    ops.push(Op::Text(pos2(12.0, y + 6.0 + lh * (i as f32 + 0.74)), l.to_string(), font.clone()));
                }
                y += h + gap;
                w_used = w_used.max(w);
            } else {
                code = Some(vec![]);
            }
            continue;
        }
        if let Some(c) = &mut code {
            c.push(line);
            continue;
        }
        if line.trim().is_empty() {
            y += st.size * 0.5;
            continue;
        }
        if let Some(m) = line.trim().strip_prefix("$$").and_then(|l| l.strip_suffix("$$")) {
            let node = tex::parse(m, &mut vec![]);
            let mut size = st.size * 1.16;
            let mut b = set.set(&node, size, true);
            if b.w > max_w - 16.0 {
                size = (size * (max_w - 16.0) / b.w).max(9.0);
                b = set.set(&node, size, true);
            }
            y += gap * 0.6 + b.asc;
            w_used = w_used.max(b.w + 16.0);
            ops.extend(shift(b.ops, vec2(16.0, y)));
            y += b.desc + gap * 1.6;
            continue;
        }
        let (indent, body) = match line.strip_prefix("- ") {
            Some(b) => (st.size * 1.1, b),
            None => (0.0, line),
        };
        let items = inline(ctx, body, &st);
        let mut row: Vec<(f32, Bx)> = vec![];
        let mut x = indent;
        let mut first = true;
        let flush = |row: &mut Vec<(f32, Bx)>, y: &mut f32, ops: &mut Vec<Op>, first: &mut bool| {
            let asc = row.iter().map(|r| r.1.asc).fold(st.size * 0.8, f32::max);
            let desc = row.iter().map(|r| r.1.desc).fold(st.size * 0.26, f32::max);
            *y += asc;
            if *first && indent > 0.0 {
                let c = pos2(st.size * 0.5, *y - st.size * 0.28);
                ops.push(Op::Line(vec![c - vec2(1.8, 0.0), c + vec2(1.8, 0.0)], 3.6));
            }
            *first = false;
            for (x, b) in row.drain(..) {
                ops.extend(shift(b.ops, vec2(x, *y)));
            }
            *y += desc + gap;
        };
        // glue boxes with no space between them into unbreakable groups
        let mut it = items.into_iter().peekable();
        let mut pending = 0.0;
        while let Some(i) = it.next() {
            match i {
                Item::Space(s) => pending += s,
                Item::Box(b) => {
                    let mut group = b;
                    while let Some(Item::Box(_)) = it.peek() {
                        if let Some(Item::Box(n)) = it.next() {
                            group.append(n);
                        }
                    }
                    if x + pending + group.w > max_w && !row.is_empty() {
                        flush(&mut row, &mut y, &mut ops, &mut first);
                        x = indent;
                        pending = 0.0;
                    }
                    x += pending;
                    pending = 0.0;
                    let w = group.w;
                    row.push((x, group));
                    x += w;
                    w_used = w_used.max(x);
                }
            }
        }
        flush(&mut row, &mut y, &mut ops, &mut first);
    }
    Laid { size: vec2(w_used, (y - gap * 0.8).max(st.size)), ops }
}

type Key = (String, u32, u32, bool, u32);
thread_local! {
    static CACHE: RefCell<HashMap<Key, Rc<Laid>>> = RefCell::new(HashMap::new());
}

fn cached(ctx: &egui::Context, text: &str, w: f32, size: f32, strong: bool) -> Rc<Laid> {
    let key = (text.to_owned(), w as u32, (size * 10.0) as u32, strong, (ctx.pixels_per_point() * 100.0) as u32);
    if let Some(l) = CACHE.with_borrow(|c| c.get(&key).cloned()) {
        return l;
    }
    let l = Rc::new(lay(ctx, text, w.floor(), Style { size, strong }));
    CACHE.with_borrow_mut(|c| {
        if c.len() > 3000 {
            c.clear();
        }
        c.insert(key, l.clone());
    });
    l
}

pub struct Rich<'a> {
    text: &'a str,
    size: f32,
    color: Option<Color32>,
    strong: bool,
}

impl<'a> Rich<'a> {
    pub fn new(text: &'a str) -> Self {
        Rich { text, size: 16.0, color: None, strong: false }
    }
    pub fn size(mut self, s: f32) -> Self {
        self.size = s;
        self
    }
    pub fn color(mut self, c: Color32) -> Self {
        self.color = Some(c);
        self
    }
    pub fn strong(mut self) -> Self {
        self.strong = true;
        self
    }

    pub fn measure(&self, ctx: &egui::Context, w: f32) -> Vec2 {
        cached(ctx, self.text, w, self.size, self.strong).size
    }

    pub fn paint(&self, ui: &Ui, at: Pos2, w: f32) {
        let laid = cached(ui.ctx(), self.text, w, self.size, self.strong);
        let color = self.color.unwrap_or(ui.visuals().text_color());
        let p = ui.painter();
        for op in &laid.ops {
            match op {
                Op::Panel(r) => {
                    p.rect_filled(r.translate(at.to_vec2()), 4.0, ui.visuals().faint_bg_color);
                }
                Op::Text(o, s, font) => {
                    let g = ui.ctx().fonts_mut(|f| f.layout_no_wrap(s.clone(), font.clone(), color));
                    let base = g.rows.first().map_or(0.0, |r| r.pos.y + r.glyphs.first().map_or(0.0, |g| g.pos.y));
                    p.galley(at + o.to_vec2() - vec2(0.0, base), g, color);
                }
                Op::Line(v, w) => {
                    let pts: Vec<Pos2> = v.iter().map(|q| at + q.to_vec2()).collect();
                    p.add(Shape::line(pts, Stroke::new(*w, color)));
                }
            }
        }
    }

    pub fn show(self, ui: &mut Ui) -> egui::Response {
        let w = ui.available_width();
        let size = self.measure(ui.ctx(), w);
        let (rect, resp) = ui.allocate_exact_size(size, Sense::hover());
        if ui.is_rect_visible(rect) {
            self.paint(ui, rect.min, w);
        }
        let label = self.text.to_owned();
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &label));
        resp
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
                tex::parse(p, &mut errs);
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
