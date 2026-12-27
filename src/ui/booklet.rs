//! The exam formula booklet, open beside whatever you are working on.

use super::widgets::*;
use super::{App, Page};
use crate::content;
use crate::pdf::{Reader, Reply};
use crate::rich::Rich;
use crate::syllabus::{Subject, Topic};
use eframe::egui::{self, ComboBox, Key, Rect, ScrollArea, Stroke, TextureHandle, TextureOptions, Ui, Vec2, pos2, vec2};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Book {
    Maths,
    Physics,
    Computing,
}

/// A heading in a booklet: its name, its page (from 1) and the topics it helps with.
type Section = (&'static str, usize, &'static [&'static str]);

impl Book {
    fn of(s: Subject) -> Book {
        match s {
            Subject::Maths | Subject::Further => Book::Maths,
            Subject::Physics => Book::Physics,
            Subject::Computing => Book::Computing,
        }
    }
    pub fn file(self) -> Option<&'static str> {
        match self {
            Book::Maths => Some("maths.pdf"),
            Book::Physics => Some("physics.pdf"),
            Book::Computing => None,
        }
    }
    /// How much blank edge to hide: left, top, right and bottom, as fractions of the page.
    pub fn trim(self) -> [f32; 4] {
        match self {
            Book::Maths => [0.1, 0.06, 0.095, 0.04],
            _ => [0.05, 0.0, 0.05, 0.02],
        }
    }
    /// Whose site it comes from, the file, and a page to look on if that has moved.
    pub fn source(self) -> Option<(&'static str, &'static str, &'static str)> {
        match self {
            Book::Maths => Some((
                "Pearson",
                "https://qualifications.pearson.com/content/dam/pdf/A%20Level/Mathematics/2017/specification-and-sample-assesment/pearson-edexcel-a-level-gce-in-mathematics-formulae-book.pdf",
                "https://qualifications.pearson.com/en/qualifications/edexcel-a-levels/mathematics-2017.html",
            )),
            Book::Physics => Some((
                "AQA",
                "https://www.aqa.org.uk/files/fHDU1dLPgDwvQhfFoKkMzz/ed28d77381e7a4fb02c252226c5fd628639400d8.pdf",
                "https://www.aqa.org.uk/subjects/physics/a-level/physics-7408/assessment-resources",
            )),
            Book::Computing => None,
        }
    }
    fn sections(self) -> &'static [Section] {
        match self {
            Book::Maths => MATHS,
            Book::Physics => PHYSICS,
            Book::Computing => &[],
        }
    }
}

const MATHS: &[Section] = &[
    ("AS Maths", 7, &[]),
    ("Maths: series, logs", 9, &["m.seq", "m.exp"]),
    ("Maths: trig, differentiation", 10, &["m.trig", "m.diff"]),
    ("Maths: integration, numerical, probability", 11, &["m.int", "m.num", "s.prob"]),
    ("Maths: statistics, kinematics", 12, &["s.data", "s.dist", "k.kin", "k.proj"]),
    ("AS Further Maths", 13, &[]),
    ("Further: sums, matrices, polar, complex", 21, &["f.alg", "f.matrix", "f.polar", "f.complex"]),
    ("Further: Maclaurin, vectors", 22, &["f.vec"]),
    ("Further: hyperbolics, conics", 23, &["f.hyp"]),
    ("Further: differentiation", 24, &[]),
    ("Further: integration", 25, &["f.calc"]),
    ("Further stats: distributions, PGFs", 27, &["fs.disc", "fs.pois", "fs.geo", "fs.pgf"]),
    ("Further stats: correlation, regression", 28, &[]),
    ("Further stats: sampling", 29, &["fs.clt"]),
    ("Further stats: chi-squared", 30, &["fs.chi"]),
    ("Further mechanics", 31, &[]),
    ("Table: binomial", 33, &["s.hyp"]),
    ("Table: normal", 38, &[]),
    ("Table: Poisson", 39, &["fs.hyp", "fs.qual"]),
    ("Table: chi-squared", 40, &[]),
    ("Table: correlation", 41, &[]),
    ("Random numbers", 42, &[]),
    ("Table: t", 43, &[]),
    ("Table: F", 44, &[]),
];
const PHYSICS: &[Section] = &[
    ("Constants and geometry", 1, &["p.meas"]),
    ("Particles, quantum, waves, mechanics, materials", 2, &["p.part", "p.quant", "p.wave", "p.mech", "p.mat"]),
    ("Electricity, circular, thermal, fields", 3, &["p.elec", "p.circ", "p.therm", "p.grav", "p.efield", "p.cap"]),
    ("Magnetic, nuclear, astrophysics", 4, &["p.mag", "p.nuc", "a.tel", "a.star", "a.cos"]),
    ("Other options", 5, &[]),
];

const GAP: f32 = 10.0;

enum Doc {
    Fetching,
    Opening,
    Ready(Vec<Vec2>),
    Failed(String),
    NoFetch(String),
}

pub struct Booklet {
    pub open: bool,
    book: Book,
    /// The subject last being worked on, so a change of subject changes booklet.
    seen: Option<Subject>,
    zoom: f32,
    page: HashMap<Book, usize>,
    jump: Option<usize>,
    dir: PathBuf,
    reader: Option<Reader>,
    docs: HashMap<PathBuf, Doc>,
    pics: HashMap<(PathBuf, usize), (u32, TextureHandle)>,
    asked: HashSet<(PathBuf, usize)>,
}

impl Booklet {
    pub fn new(dir: PathBuf) -> Booklet {
        Booklet {
            open: false,
            book: Book::Maths,
            seen: None,
            zoom: 1.0,
            page: HashMap::new(),
            jump: None,
            dir,
            reader: None,
            docs: HashMap::new(),
            pics: HashMap::new(),
            asked: HashSet::new(),
        }
    }

    fn show_book(&mut self, b: Book) {
        self.book = b;
        self.jump = Some(self.page.get(&b).copied().unwrap_or(0));
    }

    pub fn toggle(&mut self) {
        self.open = !self.open;
        // the scroll position is not kept while closed
        self.show_book(self.book);
    }

    fn collect(&mut self, ctx: &egui::Context) {
        let Some(r) = &self.reader else { return };
        for m in r.replies.try_iter() {
            match m {
                // forgotten, so the next frame opens it
                Reply::Fetched(p, Ok(())) => {
                    self.docs.remove(&p);
                }
                Reply::Fetched(p, Err(e)) => {
                    self.docs.insert(p, Doc::NoFetch(e));
                }
                Reply::Opened(p, Ok(s)) => {
                    self.docs.insert(p, Doc::Ready(s));
                }
                Reply::Opened(p, Err(e)) => {
                    self.docs.insert(p, Doc::Failed(e));
                }
                Reply::Page { path, page, width, image } => {
                    self.asked.remove(&(path.clone(), page));
                    if let Some(i) = image {
                        let t = ctx.load_texture(format!("booklet-{page}"), i, TextureOptions::LINEAR);
                        self.pics.insert((path, page), (width, t));
                    }
                }
            }
        }
    }

    #[cfg(debug_assertions)]
    pub fn settled(&self) -> bool {
        !self.open || self.book.file().is_none() || (self.asked.is_empty() && !self.docs.values().any(|d| matches!(d, Doc::Opening | Doc::Fetching)))
    }

    #[cfg(debug_assertions)]
    pub fn go(&mut self, page: usize) {
        self.jump = Some(page);
    }
}

impl App {
    /// What is being worked on, if anything.
    fn current_topic(&self) -> Option<&'static Topic> {
        match self.page {
            Page::Practice => self.practice.as_ref().and_then(|s| s.items.get(s.at)).map(|a| a.topic()),
            Page::Cards => self.cards.as_ref().and_then(|c| c.run.queue.get(c.run.at)).map(|c| c.topic),
            Page::Written => self.writing.id.as_ref().and_then(|id| content::written().iter().find(|w| w.id == *id)).map(|w| w.topic),
            _ => None,
        }
    }

    pub fn booklet_panel(&mut self, ui: &mut Ui) {
        let topic = self.current_topic();
        let subject = topic.map(|t| t.subject).or(self.subject);
        if subject.is_some() && subject != self.booklet.seen {
            self.booklet.seen = subject;
            let b = Book::of(subject.unwrap());
            if b != self.booklet.book {
                self.booklet.show_book(b);
            }
        }
        // naming the topic during a test would give a clue the exam doesn't
        let testing = self.practice.as_ref().is_some_and(|s| s.test.as_ref().is_some_and(|t| !t.finished));
        let topic = topic.filter(|_| !testing);

        let b = &mut self.booklet;
        split(ui, 60.0, |ui| {
            ui.label(egui::RichText::new("Formula booklet").font(egui::FontId::new(18.0, crate::rich::semibold())));
        }, |ui| {
            if small(ui, "Close").clicked() {
                b.open = false;
            }
        });
        let mut book = b.book;
        if chips(ui, &mut book, &[(Book::Maths, "Maths"), (Book::Physics, "Physics"), (Book::Computing, "Computing")]) {
            b.show_book(book);
        }
        ui.add_space(4.0);
        let (Some(file), Some((board, url, site))) = (b.book.file(), b.book.source()) else { return no_booklet(ui) };
        let path = b.dir.join(file);
        b.collect(ui.ctx());
        if !b.docs.contains_key(&path) {
            if !path.is_file() {
                ui.label(format!("This is {board}’s own booklet, so it comes from their website. You only need to do this once."));
                if primary(ui, &format!("Get it from {board}")).clicked() {
                    b.reader.get_or_insert_with(|| Reader::new(ui.ctx().clone())).fetch(url, &path);
                    b.docs.insert(path, Doc::Fetching);
                }
                return;
            }
            b.reader.get_or_insert_with(|| Reader::new(ui.ctx().clone())).open(&path);
            b.docs.insert(path.clone(), Doc::Opening);
        }
        let sizes = match &b.docs[&path] {
            Doc::Ready(s) => s.clone(),
            Doc::Fetching => {
                ui.label(format!("Getting it from {board}…"));
                return;
            }
            Doc::NoFetch(e) => {
                ui.label(format!("That didn’t work: {e}. Check you’re online, or save the booklet yourself as {file} in this folder:"));
                muted(ui, &b.dir.display().to_string());
                ui.hyperlink_to(format!("Open {board}’s website"), site);
                if small(ui, "Try again").clicked() {
                    b.docs.remove(&path);
                }
                return;
            }
            Doc::Opening => {
                ui.label("Opening…");
                return;
            }
            Doc::Failed(e) => {
                ui.label(format!("{file} couldn’t be opened: {e}"));
                if small(ui, "Try again").clicked() {
                    b.docs.remove(&path);
                }
                return;
            }
        };
        if !b.page.contains_key(&b.book)
            && b.jump.is_none_or(|j| j == 0)
            && let Some(s) = topic.and_then(|t| b.book.sections().iter().find(|s| s.2.contains(&t.id)))
        {
            b.jump = Some(s.1 - 1);
        }
        b.controls(ui, sizes.len(), topic);
        ui.add_space(4.0);
        b.pages(ui, &path, &sizes);
    }
}

impl Booklet {
    fn controls(&mut self, ui: &mut Ui, n: usize, topic: Option<&Topic>) {
        let at = self.page.get(&self.book).copied().unwrap_or(0);
        ui.horizontal_wrapped(|ui| {
            let (up, down) = ui.input(|i| (i.key_pressed(Key::PageUp), i.key_pressed(Key::PageDown)));
            if small(ui, "‹").on_hover_text("Previous page (Page Up)").clicked() || up {
                self.jump = Some(at.saturating_sub(1));
            }
            ui.label(format!("{} of {n}", at + 1));
            if small(ui, "›").on_hover_text("Next page (Page Down)").clicked() || down {
                self.jump = Some((at + 1).min(n - 1));
            }
            ui.add_space(6.0);
            if small(ui, "−").on_hover_text("Smaller").clicked() {
                self.zoom = (self.zoom / 1.2).max(1.0);
                self.jump = Some(at);
            }
            if small(ui, "+").on_hover_text("Larger").clicked() {
                self.zoom = (self.zoom * 1.2).min(3.0);
                self.jump = Some(at);
            }
        });
        let sections = self.book.sections();
        if sections.is_empty() {
            return;
        }
        ui.horizontal_wrapped(|ui| {
            let here = sections.iter().rev().find(|s| s.1 <= at + 1).map_or("Contents", |s| s.0);
            ComboBox::from_id_salt("booklet-contents").selected_text(here).width(230.0_f32.min(ui.available_width())).height(420.0).show_ui(ui, |ui| {
                for s in sections {
                    if ui.selectable_label(s.0 == here, format!("{}  ({})", s.0, s.1)).clicked() {
                        self.jump = Some(s.1 - 1);
                    }
                }
            });
            if let Some(s) = topic.and_then(|t| sections.iter().find(|s| s.2.contains(&t.id)))
                && small(ui, "This topic").on_hover_text(s.0).clicked()
            {
                self.jump = Some(s.1 - 1);
            }
        });
    }

    fn pages(&mut self, ui: &mut Ui, path: &PathBuf, sizes: &[Vec2]) {
        let w = ((ui.available_width() - 14.0) * self.zoom).max(80.0);
        let [l, t, r, b] = self.book.trim();
        let (across, down) = (1.0 - l - r, 1.0 - t - b);
        let mut tops = vec![0.0];
        for s in sizes {
            tops.push(tops.last().unwrap() + w * (s.y * down) / (s.x * across) + GAP);
        }
        let mut area = ScrollArea::both().id_salt(("booklet", self.book)).auto_shrink([false, false]);
        if let Some(j) = self.jump.take() {
            area = area.vertical_scroll_offset(tops[j.min(sizes.len() - 1)]);
        }
        let part = Rect::from_min_max(pos2(l, t), pos2(1.0 - r, 1.0 - b));
        let line = pal(ui).line;
        let px = ((w / across * ui.ctx().pixels_per_point()).round() as u32).min(3000);
        let dragging = ui.input(|i| i.pointer.any_down());
        let out = area.show_viewport(ui, |ui, view| {
            let (all, _) = ui.allocate_exact_size(vec2(w, *tops.last().unwrap()), egui::Sense::hover());
            for i in 0..sizes.len() {
                let near = tops[i + 1] > view.top() - view.height() && tops[i] < view.bottom() + view.height();
                let key = (path.clone(), i);
                if !near {
                    self.pics.remove(&key);
                    continue;
                }
                let page = Rect::from_min_max(pos2(all.left(), all.top() + tops[i]), pos2(all.left() + w, all.top() + tops[i + 1] - GAP));
                ui.painter().rect_filled(page, 2.0, egui::Color32::WHITE);
                let pic = self.pics.get(&key);
                if let Some((_, t)) = pic {
                    ui.painter().image(t.id(), page, part, egui::Color32::WHITE);
                }
                ui.painter().rect_stroke(page, 2.0, Stroke::new(1.0, line), egui::StrokeKind::Inside);
                let stale = match pic {
                    None => true,
                    // wait for the end of a resize before drawing again
                    Some((had, _)) => *had != px && !dragging,
                };
                if stale
                    && !self.asked.contains(&key)
                    && let Some(reader) = &self.reader
                {
                    reader.page(path, i, px);
                    self.asked.insert(key);
                }
            }
        });
        // the page that fills the middle of the view
        let mid = out.state.clamped_offset().y + out.inner_rect.height() * 0.4;
        let at = tops.iter().skip(1).position(|t| *t > mid).unwrap_or(sizes.len() - 1);
        self.page.insert(self.book, at);
    }
}

fn no_booklet(ui: &mut Ui) {
    ui.label("OCR doesn’t give you a formula booklet for Computer Science. These are the ones to learn.");
    ui.add_space(4.0);
    ScrollArea::vertical().id_salt("booklet-cs").auto_shrink([false, false]).show(ui, |ui| {
        for f in content::formulae().iter().filter(|f| f.topic.subject == Subject::Computing) {
            rule(ui);
            Rich::new(f.name).size(15.0).show(ui);
            let wide = Rich::new(&f.maths).measure(ui.ctx(), 4000.0).x > ui.available_width();
            Rich::new(&if wide { content::split_wide(&f.maths) } else { f.maths.clone() }).show(ui);
            if !f.note.is_empty() {
                let col = pal(ui).muted;
                Rich::new(f.note).size(14.0).color(col).show(ui);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn contents_point_at_real_topics_in_page_order() {
        for b in [Book::Maths, Book::Physics] {
            let s = b.sections();
            assert!(s.windows(2).all(|w| w[0].1 < w[1].1));
            for t in s.iter().flat_map(|s| s.2) {
                assert!(crate::syllabus::topic(t).is_some_and(|t| Book::of(t.subject) == b), "{t}");
            }
        }
    }
}
