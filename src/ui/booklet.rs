//! The formula booklet, open beside whatever you are working on.

use super::widgets::*;
use super::{App, Page};
use crate::content;
use crate::reference::{self, Block};
use crate::rich::Rich;
use crate::syllabus::{Subject, Topic};
use eframe::egui::{self, ComboBox, Key, ScrollArea, TextEdit, Ui, vec2};

const MATHS: usize = 1;
const PHYSICS: usize = 2;

/// Computer Science has none: its formulae have to be learned.
fn book_of(s: Subject) -> Option<usize> {
    match s {
        Subject::Maths | Subject::Further => Some(MATHS),
        Subject::Physics => Some(PHYSICS),
        Subject::Chemistry => Some(PHYSICS),
        Subject::Computing => None,
    }
}

pub struct Booklet {
    pub open: bool,
    book: usize,
    books: [Vec<reference::Page>; 2],
    /// The page each one is open at.
    at: [usize; 2],
    find: String,
    /// What was last being worked on, so a change of subject or topic turns the page.
    seen: Option<&'static str>,
    top: bool,
}

impl Booklet {
    pub fn new() -> Booklet {
        Booklet { open: false, book: MATHS, books: [reference::booklet(MATHS), reference::booklet(PHYSICS)], at: [0, 0], find: String::new(), seen: None, top: false }
    }

    pub fn toggle(&mut self) {
        self.open = !self.open;
    }

    /// Turns to a page by name.
    fn turn_to(&mut self, topic: &Topic) {
        let Some(b) = book_of(topic.subject) else { return };
        self.book = b;
        if let Some(i) = self.page_for(topic) {
            self.go(i);
        }
    }

    fn page_for(&self, topic: &Topic) -> Option<usize> {
        self.books[self.book - 1].iter().position(|p| p.topics.contains(&topic.id))
    }

    pub fn go(&mut self, page: usize) {
        self.at[self.book - 1] = page.min(self.books[self.book - 1].len() - 1);
        self.find.clear();
        self.top = true;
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
        // naming the topic during a test would give a clue the exam doesn't
        let testing = self.practice.as_ref().is_some_and(|s| s.test.as_ref().is_some_and(|t| !t.finished));
        let subject = topic.map(|t| t.subject);
        let b = &mut self.booklet;
        if let Some(t) = topic
            && b.seen != Some(t.id)
        {
            b.seen = Some(t.id);
            if testing {
                b.book = book_of(t.subject).unwrap_or(b.book);
            } else {
                b.turn_to(t);
            }
        }
        split(ui, 60.0, |ui| {
            ui.label(egui::RichText::new("Formula booklet").font(egui::FontId::new(18.0, crate::rich::semibold())));
        }, |ui| {
            if small(ui, "Close").clicked() {
                b.open = false;
            }
        });
        if subject == Some(Subject::Computing) {
            ui.label("You don’t get a formula booklet in Computer Science, so there isn’t one here. Use a hint if you’re stuck.");
            return;
        }
        chips(ui, &mut b.book, &[(MATHS, "Maths"), (PHYSICS, "Physics")]);
        ui.add_space(4.0);
        ui.add(TextEdit::singleline(&mut b.find).hint_text("Search the booklet").desired_width(f32::INFINITY).margin(vec2(10.0, 8.0)));
        ui.add_space(4.0);
        b.controls(ui, topic.filter(|_| !testing));
        b.pages(ui);
    }
}

impl Booklet {
    fn controls(&mut self, ui: &mut Ui, topic: Option<&Topic>) {
        let (at, n) = (self.at[self.book - 1], self.books[self.book - 1].len());
        let mut go = None;
        ui.horizontal_wrapped(|ui| {
            let (up, down) = ui.input(|i| (i.key_pressed(Key::PageUp), i.key_pressed(Key::PageDown)));
            if small(ui, "‹").on_hover_text("Previous page (Page Up)").clicked() || up {
                go = Some(at.saturating_sub(1));
            }
            let pages = &self.books[self.book - 1];
            ComboBox::from_id_salt("booklet-contents").selected_text(pages[at].name).width(250.0_f32.min(ui.available_width() - 50.0)).height(480.0).show_ui(ui, |ui| {
                for (i, p) in pages.iter().enumerate() {
                    if ui.selectable_label(i == at, p.name).clicked() {
                        go = Some(i);
                    }
                }
            });
            if small(ui, "›").on_hover_text("Next page (Page Down)").clicked() || down {
                go = Some((at + 1).min(n - 1));
            }
            if let Some(i) = topic.and_then(|t| self.page_for(t))
                && i != at
                && small(ui, "This topic").clicked()
            {
                go = Some(i);
            }
        });
        if let Some(i) = go {
            self.go(i);
        }
    }

    fn pages(&mut self, ui: &mut Ui) {
        let find = self.find.to_lowercase();
        let words: Vec<&str> = find.split_whitespace().collect();
        let pages = &self.books[self.book - 1];
        let mut area = ScrollArea::vertical().id_salt(("booklet", self.book)).auto_shrink([false, false]);
        if std::mem::take(&mut self.top) {
            area = area.vertical_scroll_offset(0.0);
        }
        area.show(ui, |ui| {
            if words.is_empty() {
                for (i, b) in pages[self.at[self.book - 1]].blocks.iter().enumerate() {
                    block(ui, b, i);
                }
                return;
            }
            let mut n = 0;
            for p in pages {
                let hits: Vec<_> = p.blocks.iter().filter(|b| words.iter().all(|w| p.name.to_lowercase().contains(w) || label(b).contains(w))).take(6).collect();
                if !hits.is_empty() {
                    ui.add_space(8.0);
                    strong(ui, p.name);
                }
                for b in hits {
                    n += 1;
                    block(ui, b, 1000 + n);
                }
            }
            if n == 0 {
                ui.label("Nothing matches that.");
            }
        });
    }
}

/// The words a block can be found by.
fn label(b: &Block) -> String {
    match b {
        Block::Periodic => "periodic table".into(),
        Block::Formula(n, _) | Block::Note(n) | Block::Molecule(n, _) => n.to_lowercase(),
        Block::Table(t, head, rows) => std::iter::once(t).chain(head).chain(rows.iter().filter_map(|r| r.first())).cloned().collect::<Vec<_>>().join(" ").to_lowercase(),
    }
}

fn block(ui: &mut Ui, b: &Block, id: usize) {
    match b {
        Block::Formula(name, m) => {
            if !name.is_empty() {
                rule(ui);
                Rich::new(name).size(15.0).show(ui);
            }
            let all = format!("$${m}$$");
            let wide = Rich::new(&all).measure(ui.ctx(), 4000.0).x > ui.available_width();
            Rich::new(&if wide { content::split_wide(&all) } else { all }).show(ui);
        }
        // the old screens can't draw these
        Block::Molecule(..) | Block::Periodic => {}
        Block::Note(n) => {
            let col = pal(ui).muted;
            Rich::new(n).size(14.5).color(col).show(ui);
        }
        Block::Table(title, head, rows) => {
            ui.add_space(6.0);
            if !title.is_empty() {
                Rich::new(title).size(15.0).show(ui);
            }
            ScrollArea::horizontal().id_salt(("booklet-table", id)).show(ui, |ui| {
                egui::Grid::new(("booklet-grid", id)).striped(true).spacing(vec2(16.0, 6.0)).show(ui, |ui| {
                    for (i, r) in std::iter::once(head).chain(rows).enumerate() {
                        for c in r {
                            if c.contains('$') {
                                let w = Rich::new(c).size(15.0).measure(ui.ctx(), 4000.0);
                                let (at, _) = ui.allocate_exact_size(w, egui::Sense::hover());
                                Rich::new(c).size(15.0).paint(ui, at.min, 4000.0);
                            } else if i == 0 {
                                strong(ui, c);
                            } else {
                                ui.label(c);
                            }
                        }
                        ui.end_row();
                    }
                });
            });
        }
    }
}
