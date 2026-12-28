//! Colours, buttons and the other small pieces every page is built from.

use crate::model::Figure;
use crate::rich::{Rich, semibold};
use crate::syllabus::Subject;
use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, CursorIcon, FontId, Frame, Layout, Margin, Response, RichText, Sense, Stroke, Ui, Vec2,
    pos2, vec2,
};

#[derive(Clone, Copy)]
pub struct Pal {
    pub bg: Color32,
    pub side: Color32,
    pub surface: Color32,
    pub line: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub accent: Color32,
    pub on_accent: Color32,
    pub good: Color32,
    pub bad: Color32,
    pub warn: Color32,
}

const fn c(h: u32) -> Color32 {
    Color32::from_rgb((h >> 16) as u8, (h >> 8) as u8, h as u8)
}

const LIGHT: Pal = Pal {
    bg: c(0xf4f6f8),
    side: c(0xe9edf1),
    surface: c(0xffffff),
    line: c(0xd8dee5),
    text: c(0x1a2027),
    muted: c(0x5a6572),
    accent: c(0x1f4e8c),
    on_accent: c(0xffffff),
    good: c(0x0b7a33),
    bad: c(0xc0322f),
    warn: c(0x9a5b00),
};
const DARK: Pal = Pal {
    bg: c(0x14181d),
    side: c(0x101317),
    surface: c(0x1d2229),
    line: c(0x343c47),
    text: c(0xe6eaef),
    muted: c(0x9ba7b4),
    accent: c(0x8ab8f2),
    on_accent: c(0x0f1a28),
    good: c(0x5ccb82),
    bad: c(0xf28b84),
    warn: c(0xe6b05c),
};

pub fn pal(ui: &Ui) -> Pal {
    palette(ui.visuals().dark_mode)
}
pub fn palette(dark: bool) -> Pal {
    if dark { DARK } else { LIGHT }
}

/// Each subject keeps one colour everywhere, always next to its name.
pub fn subject_color(ui: &Ui, s: Subject) -> Color32 {
    let (l, d) = match s {
        Subject::Maths => (0x257de0, 0x338ced),
        Subject::Further => (0xf47230, 0xe76624),
        Subject::Physics | Subject::Chemistry => (0x00b894, 0x00a888),
        Subject::Computing => (0x6a4ce2, 0x9887ef),
    };
    c(if ui.visuals().dark_mode { d } else { l })
}

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(f(a.r(), b.r()), f(a.g(), b.g()), f(a.b(), b.b()))
}

pub fn title(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).font(FontId::new(27.0, semibold())));
}
pub fn heading(ui: &mut Ui, text: &str) {
    ui.add_space(20.0);
    ui.label(RichText::new(text).font(FontId::new(18.0, semibold())));
    ui.add_space(4.0);
}
pub fn strong(ui: &mut Ui, text: &str) -> Response {
    ui.label(RichText::new(text).font(FontId::new(16.0, semibold())))
}
pub fn muted(ui: &mut Ui, text: &str) -> Response {
    let col = pal(ui).muted;
    ui.label(RichText::new(text).size(14.0).color(col))
}

pub fn panel<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    let p = pal(ui);
    let r = Frame::new()
        .fill(p.surface)
        .stroke(Stroke::new(1.0, p.line))
        .corner_radius(8.0)
        .inner_margin(Margin::symmetric(20, 16))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        });
    ui.add_space(10.0);
    r.inner
}

fn raw_button(ui: &mut Ui, text: &str, fill: Color32, ink: Color32, line: Color32, size: f32) -> Response {
    let g = ui.painter().layout_no_wrap(text.to_owned(), FontId::new(size, semibold()), ink);
    let want = g.size() + vec2(size * 1.9, size * 1.0);
    let (rect, r) = ui.allocate_exact_size(want, if ui.is_enabled() { Sense::click() } else { Sense::hover() });
    let label = text.to_owned();
    let on = ui.is_enabled();
    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, on, &label));
    if ui.is_rect_visible(rect) {
        let p = pal(ui);
        let mut fill = fill;
        if r.hovered() && on {
            fill = mix(fill, p.text, 0.10);
        }
        ui.painter().rect(rect, 6.0, fill, Stroke::new(1.0, line), egui::StrokeKind::Inside);
        if r.has_focus() {
            ui.painter().rect_stroke(rect.expand(2.0), 8.0, Stroke::new(2.0, p.accent), egui::StrokeKind::Outside);
        }
        ui.painter().galley(rect.center() - g.size() / 2.0, g, ink);
    }
    r.on_hover_cursor(CursorIcon::PointingHand)
}

/// The main action on a page.
pub fn primary(ui: &mut Ui, text: &str) -> Response {
    let p = pal(ui);
    raw_button(ui, text, p.accent, p.on_accent, p.accent, 15.0)
}
pub fn button(ui: &mut Ui, text: &str) -> Response {
    let p = pal(ui);
    raw_button(ui, text, p.surface, p.text, p.line, 15.0)
}
pub fn small(ui: &mut Ui, text: &str) -> Response {
    let p = pal(ui);
    raw_button(ui, text, p.surface, p.text, p.line, 13.5)
}

/// One of a row of choices.
pub fn chip(ui: &mut Ui, on: bool, text: &str) -> Response {
    let p = pal(ui);
    if on { raw_button(ui, text, mix(p.surface, p.accent, 0.16), p.text, p.accent, 14.0) } else { raw_button(ui, text, p.surface, p.muted, p.line, 14.0) }
}

pub fn chips<T: PartialEq + Copy>(ui: &mut Ui, value: &mut T, options: &[(T, &str)]) -> bool {
    let mut changed = false;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
        for (v, label) in options {
            if chip(ui, *value == *v, label).clicked() && *value != *v {
                *value = *v;
                changed = true;
            }
        }
    });
    changed
}

/// All subjects or one of them.
pub fn subject_chips(ui: &mut Ui, value: &mut Option<Subject>) -> bool {
    chips(ui, value, &[
        (None, "All"),
        (Some(Subject::Maths), "Maths"),
        (Some(Subject::Further), "Further Maths"),
        (Some(Subject::Physics), "Physics"),
        (Some(Subject::Computing), "Computer Science"),
    ])
}

/// Subject dot and name, with an optional detail.
pub fn subject_line(ui: &mut Ui, s: Subject, detail: &str) {
    row(ui, |ui| {
        dot(ui, s);
        let text = if detail.is_empty() { s.name().to_owned() } else { format!("{}: {detail}", s.name()) };
        ui.add(egui::Label::new(egui::RichText::new(text).size(14.0).color(pal(ui).muted)).truncate());
    });
}
/// A row only as tall as its contents.
pub fn row(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    ui.scope(|ui| {
        ui.spacing_mut().interact_size.y = 20.0;
        ui.horizontal(add);
    });
}

/// Rich text beside a box, centred on it.
pub fn beside(ui: &mut Ui, text: &str, size: f32, color: Color32, max: f32) {
    let s = Rich::new(text).size(size).measure(ui.ctx(), max);
    let (r, _) = ui.allocate_exact_size(vec2(s.x + 2.0, s.y.max(37.0)), Sense::hover());
    Rich::new(text).size(size).color(color).paint(ui, pos2(r.left(), r.center().y - s.y / 2.0 + 1.0), max);
}

pub fn dot(ui: &mut Ui, s: Subject) {
    let (r, _) = ui.allocate_exact_size(vec2(10.0, 14.0), Sense::hover());
    ui.painter().circle_filled(r.center(), 5.0, subject_color(ui, s));
}

/// How full a bar is, from 0 to 1.
pub fn meter(ui: &mut Ui, v: f32, width: f32, color: Color32, hover: &str) {
    let (r, resp) = ui.allocate_exact_size(vec2(width, 16.0), Sense::hover());
    let bar = egui::Rect::from_center_size(r.center(), vec2(width, 7.0));
    let p = pal(ui);
    ui.painter().rect_filled(bar, 3.5, mix(p.surface, p.muted, 0.22));
    if v > 0.0 {
        let w = (width * v.clamp(0.0, 1.0)).max(7.0);
        ui.painter().rect_filled(egui::Rect::from_min_size(bar.min, vec2(w, 7.0)), 3.5, color);
    }
    resp.on_hover_text(hover);
}

/// Lays out `left` in the space not needed by `right`, with `right` against the far edge.
pub fn split(ui: &mut Ui, right_w: f32, left: impl FnOnce(&mut Ui), right: impl FnOnce(&mut Ui)) {
    let w = ui.available_width();
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.allocate_ui_with_layout(vec2(w - right_w, 0.0), Layout::top_down(Align::Min), |ui| {
            ui.set_width(w - right_w);
            ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
            left(ui)
        });
        ui.allocate_ui_with_layout(vec2(right_w, 34.0), Layout::right_to_left(Align::Center), |ui| {
            ui.set_width(right_w);
            ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
            right(ui)
        });
    });
}

/// A thin line between rows in a panel.
pub fn rule(ui: &mut Ui) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 13.0), Sense::hover());
    ui.painter().hline(r.x_range(), r.center().y, Stroke::new(1.0, pal(ui).line));
}

pub fn note(ui: &mut Ui, color: Color32, text: &str) {
    let p = pal(ui);
    Frame::new()
        .fill(mix(p.surface, color, 0.10))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::symmetric(14, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            Rich::new(text).show(ui);
        });
}

pub fn figure(ui: &mut Ui, f: &Figure) {
    ui.add_space(4.0);
    match f {
        Figure::Table { rows, header } => table(ui, rows, *header),
        Figure::Network { nodes, edges, directed } => network(ui, nodes, edges, *directed),
    }
    ui.add_space(4.0);
}

fn table(ui: &mut Ui, rows: &[Vec<String>], header: bool) {
    let p = pal(ui);
    let cols = rows.iter().map(Vec::len).max().unwrap_or(0);
    let avail = ui.available_width();
    let mut size = 15.5;
    let pad = vec2(11.0, 6.0);
    let (mut ws, mut hs);
    loop {
        ws = vec![0.0f32; cols];
        hs = vec![0.0f32; rows.len()];
        for (i, r) in rows.iter().enumerate() {
            for (j, t) in r.iter().enumerate() {
                let s = Rich::new(t).size(size).measure(ui.ctx(), 320.0);
                ws[j] = ws[j].max(s.x + pad.x * 2.0);
                hs[i] = hs[i].max(s.y + pad.y * 2.0);
            }
        }
        if ws.iter().sum::<f32>() <= avail || size < 9.0 {
            break;
        }
        size -= 0.5;
    }
    let (rect, _) = ui.allocate_exact_size(vec2(ws.iter().sum(), hs.iter().sum()), Sense::hover());
    if header {
        let top = egui::Rect::from_min_size(rect.min, vec2(rect.width(), hs[0]));
        ui.painter().rect_filled(top, 0.0, mix(p.surface, p.muted, 0.13));
    }
    let mut y = rect.top();
    for (i, r) in rows.iter().enumerate() {
        let mut x = rect.left();
        for (j, t) in r.iter().enumerate() {
            let s = Rich::new(t).size(size).measure(ui.ctx(), 320.0);
            let at = pos2(x + (ws[j] - s.x) / 2.0, y + (hs[i] - s.y) / 2.0);
            Rich::new(t).size(size).paint(ui, at, 320.0);
            x += ws[j];
        }
        y += hs[i];
    }
    let line = Stroke::new(1.0, p.line);
    let mut y = rect.top();
    for h in hs.iter().chain([&0.0]) {
        ui.painter().hline(rect.x_range(), y, line);
        y += h;
    }
    let mut x = rect.left();
    for w in ws.iter().chain([&0.0]) {
        ui.painter().vline(x, rect.y_range(), line);
        x += w;
    }
}

fn network(ui: &mut Ui, nodes: &[(String, f32, f32)], edges: &[(usize, usize, String)], directed: bool) {
    let p = pal(ui);
    let w = ui.available_width().min(560.0);
    let (rect, _) = ui.allocate_exact_size(vec2(w, w * 0.56), Sense::hover());
    let inner = rect.shrink2(vec2(26.0, 24.0));
    let at = |i: usize| pos2(inner.left() + nodes[i].1 * inner.width(), inner.top() + nodes[i].2 * inner.height());
    let paint = ui.painter();
    let rad = 15.0;
    for (a, b, _) in edges {
        let (a, b) = (at(*a), at(*b));
        paint.line_segment([a, b], Stroke::new(1.6, p.muted));
        if directed {
            let d = (b - a).normalized();
            let tip = b - d * rad;
            let n = vec2(-d.y, d.x);
            paint.add(egui::Shape::convex_polygon(vec![tip, tip - d * 11.0 + n * 5.0, tip - d * 11.0 - n * 5.0], p.muted, Stroke::NONE));
        }
    }
    // labels go on after every line, sliding along their edge to avoid each other
    let mut used: Vec<egui::Rect> = (0..nodes.len()).map(|i| egui::Rect::from_center_size(at(i), Vec2::splat(rad * 2.0))).collect();
    for (a, b, label) in edges {
        if label.is_empty() {
            continue;
        }
        let (a, b) = (at(*a), at(*b));
        let g = paint.layout_no_wrap(label.clone(), FontId::proportional(15.0), p.text);
        let spot = [0.5, 0.42, 0.58, 0.34, 0.66, 0.27, 0.73]
            .map(|t| egui::Rect::from_center_size(a + (b - a) * t, g.size() + vec2(8.0, 0.0)))
            .into_iter()
            .min_by_key(|r| used.iter().filter(|u| u.intersects(*r)).count())
            .unwrap();
        paint.rect_filled(spot, 3.0, p.surface);
        paint.galley(spot.min + vec2(4.0, 0.0), g, p.text);
        used.push(spot);
    }
    for (i, n) in nodes.iter().enumerate() {
        paint.circle(at(i), rad, p.surface, Stroke::new(1.6, p.text));
        paint.text(at(i), Align2::CENTER_CENTER, &n.0, FontId::new(15.0, semibold()), p.text);
    }
}
