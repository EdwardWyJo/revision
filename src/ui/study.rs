//! Flashcards and self-marked written questions.

use super::keypad;
use super::practice::tidy;
use super::widgets::*;
use super::{App, Page};
use crate::content;
use crate::fsrs::{self, Grade};
use crate::rich::Rich;
use crate::store::{Card, OwnCard, card_key, today, written_key};
use crate::syllabus::{self, Subject};
use eframe::egui::{ComboBox, Key, TextEdit, Ui, vec2};
use std::time::Instant;

pub struct CardRun {
    pub queue: Vec<Card>,
    pub at: usize,
    pub shown: bool,
    since: Instant,
    good: usize,
    total: usize,
    back: Page,
}

#[derive(Default)]
pub struct NewCard {
    pub open: bool,
    editing: Option<String>,
    topic: String,
    front: String,
    back: String,
}

#[derive(Default)]
pub struct Writing {
    pub id: Option<String>,
    pub text: String,
    pub marking: bool,
    pub ticks: Vec<bool>,
    since: Option<Instant>,
}

impl App {
    pub fn start_cards(&mut self, queue: Vec<Card>, back: Page) {
        self.page = Page::Cards;
        if !queue.is_empty() {
            let total = queue.len();
            self.cards = Some(CardRun { queue, at: 0, shown: false, since: Instant::now(), good: 0, total, back });
        }
    }

    pub fn cards_page(&mut self, ui: &mut Ui) {
        if self.cards.is_some() {
            return self.card_run(ui);
        }
        let now = today();
        title(ui, "Flashcards");
        ui.label("Say the answer aloud or write it down before you turn the card. Each card comes back just as you’re about to forget it.");
        ui.add_space(8.0);
        subject_chips(ui, &mut self.subject);
        ui.add_space(6.0);
        let queue = self.store.state.card_queue(self.subject, now);
        let due = queue.iter().filter(|c| self.store.state.items.contains_key(&card_key(&c.id))).count();
        ui.horizontal(|ui| {
            if queue.is_empty() {
                ui.label("Nothing to review until tomorrow.");
            } else if primary(ui, &format!("Review {} cards", queue.len())).clicked() {
                self.start_cards(queue.clone(), Page::Cards);
            }
            if button(ui, "Write a card").clicked() {
                self.new_card = NewCard { open: true, ..Default::default() };
            }
            if !queue.is_empty() {
                muted(ui, &format!("{due} due, {} new", queue.len() - due));
            }
        });
        if self.new_card.open {
            self.card_form(ui);
        }
        heading(ui, "All cards");
        ui.add(TextEdit::singleline(&mut self.search).hint_text("Search cards").desired_width(300.0).margin(vec2(10.0, 8.0)));
        ui.add_space(6.0);
        let find = self.search.to_lowercase();
        let all = self.store.state.all_cards();
        let mut study = None;
        let mut edit = None;
        for t in syllabus::TOPICS.iter().filter(|t| self.subject.is_none_or(|s| s == t.subject)) {
            let hit = t.name.to_lowercase().contains(&find);
            let cards: Vec<&Card> = all
                .iter()
                .filter(|c| c.topic.id == t.id && (hit || format!("{}{}", c.front, c.back).to_lowercase().contains(&find)))
                .collect();
            if cards.is_empty() {
                continue;
            }
            let open = self.open_topic == Some(t.id) || !find.is_empty() && !hit;
            panel(ui, |ui| {
                split(ui, 230.0, |ui| {
                    row(ui, |ui| {
                        dot(ui, t.subject);
                        strong(ui, t.name);
                        muted(ui, &format!("{}", cards.len()));
                    });
                }, |ui| {
                    if small(ui, "Study all").clicked() {
                        study = Some(cards.iter().map(|c| (*c).clone()).collect::<Vec<_>>());
                    }
                    if small(ui, if open { "Hide" } else { "Show" }).clicked() {
                        self.open_topic = if open { None } else { Some(t.id) };
                    }
                });
                if open {
                    for c in cards {
                        rule(ui);
                        split(ui, if c.own { 70.0 } else { 0.0 }, |ui| {
                            Rich::new(&c.front).strong().size(15.5).show(ui);
                            Rich::new(&c.back).size(15.5).show(ui);
                        }, |ui| {
                            if c.own && small(ui, "Edit").clicked() {
                                edit = Some(c.clone());
                            }
                        });
                    }
                }
            });
        }
        if let Some(v) = study {
            self.start_cards(v, Page::Cards);
        }
        if let Some(c) = edit {
            self.new_card = NewCard { open: true, editing: Some(c.id), topic: c.topic.id.into(), front: c.front, back: c.back };
        }
    }

    fn card_form(&mut self, ui: &mut Ui) {
        let f = &mut self.new_card;
        let mut save = false;
        let mut delete = false;
        ui.add_space(6.0);
        panel(ui, |ui| {
            strong(ui, if f.editing.is_some() { "Edit card" } else { "New card" });
            let name = |id: &str| syllabus::topic(id).map_or("Choose a topic".to_owned(), |t| format!("{}: {}", t.subject.name(), t.name));
            ComboBox::from_id_salt("card topic").width(360.0).height(420.0).selected_text(name(&f.topic)).show_ui(ui, |ui| {
                for t in syllabus::TOPICS {
                    ui.selectable_value(&mut f.topic, t.id.to_owned(), name(t.id));
                }
            });
            let w = ui.available_width();
            ui.add(TextEdit::multiline(&mut f.front).hint_text("Question").desired_rows(2).desired_width(w).margin(vec2(10.0, 8.0)));
            ui.add(TextEdit::multiline(&mut f.back).hint_text("Answer").desired_rows(3).desired_width(w).margin(vec2(10.0, 8.0)));
            muted(ui, "Put maths between dollar signs, such as $x^2$ or $\\frac{1}{2}$.");
            if f.front.contains('$') || f.back.contains('$') {
                Rich::new(&format!("{}\n{}", f.front, f.back)).show(ui);
            }
            ui.horizontal(|ui| {
                let ready = syllabus::topic(&f.topic).is_some() && !f.front.trim().is_empty() && !f.back.trim().is_empty();
                ui.add_enabled_ui(ready, |ui| save = primary(ui, "Save card").clicked());
                if button(ui, "Cancel").clicked() {
                    f.open = false;
                }
                if f.editing.is_some() && button(ui, "Delete card").clicked() {
                    delete = true;
                }
            });
        });
        if save {
            let id = f.editing.clone().unwrap_or_else(|| format!("own-{}", chrono::Local::now().timestamp_millis()));
            let card = OwnCard { id: id.clone(), topic: f.topic.clone(), front: f.front.trim().into(), back: f.back.trim().into() };
            let cards = &mut self.store.state.cards;
            match cards.iter_mut().find(|c| c.id == id) {
                Some(c) => *c = card,
                None => cards.push(card),
            }
            // keep the topic, ready for the next one
            *f = NewCard { open: f.editing.is_none(), topic: f.topic.clone(), ..Default::default() };
            self.store.save();
        } else if delete {
            let id = f.editing.take();
            self.store.state.cards.retain(|c| Some(&c.id) != id.as_ref());
            self.new_card = NewCard::default();
            self.store.save();
        }
    }

    fn card_run(&mut self, ui: &mut Ui) {
        let now = today();
        let run = self.cards.as_mut().unwrap();
        if run.at >= run.queue.len() {
            title(ui, "Done");
            ui.label(format!("{} cards reviewed, {} known first time.", run.total, run.good));
            ui.add_space(10.0);
            if primary(ui, "Back").clicked() || ui.input(|i| i.key_pressed(Key::Enter)) {
                self.page = run.back;
                self.cards = None;
            }
            return;
        }
        let card = run.queue[run.at].clone();
        let mut stop = false;
        split(ui, 100.0, |ui| {
            title(ui, "Flashcards");
            subject_line(ui, card.topic.subject, card.topic.name);
        }, |ui| stop = small(ui, "Stop").clicked());
        meter(ui, run.at as f32 / run.queue.len() as f32, ui.available_width(), pal(ui).accent, "");
        ui.add_space(6.0);
        panel(ui, |ui| {
            ui.set_min_height(300.0);
            ui.add_space(8.0);
            Rich::new(&card.front).size(21.0).show(ui);
            if run.shown {
                ui.add_space(6.0);
                rule(ui);
                ui.add_space(6.0);
                Rich::new(&card.back).size(19.0).show(ui);
            }
        });
        let mut grade = None;
        if !run.shown {
            if primary(ui, "Show answer").clicked() || ui.input(|i| i.key_pressed(Key::Space) || i.key_pressed(Key::Enter)) {
                run.shown = true;
            }
            ui.add_space(4.0);
            muted(ui, "Or press space");
        } else {
            let old = self.store.state.items.get(&card_key(&card.id));
            let exam = self.store.state.days_to_exam(card.topic, now);
            let target = self.store.state.settings.target;
            ui.horizontal(|ui| {
                for (i, (g, name)) in [(Grade::Again, "Forgot"), (Grade::Hard, "Hard"), (Grade::Good, "Good"), (Grade::Easy, "Easy")].into_iter().enumerate() {
                    let gap = old.map_or(0, |o| (now - o.last).num_days()) as f64;
                    let d = fsrs::interval(&fsrs::review(old.map(|o| o.mem), gap, g), target, exam);
                    let when = if g == Grade::Again { "again now".to_owned() } else if d == 1 { "1 day".into() } else { format!("{d} days") };
                    let r = if g == Grade::Good { primary(ui, name) } else { button(ui, name) };
                    let r = r.on_hover_text(format!("Next review: {when}"));
                    if r.clicked() || ui.input(|x| x.key_pressed([Key::Num1, Key::Num2, Key::Num3, Key::Num4][i])) {
                        grade = Some(g);
                    }
                }
            });
            ui.add_space(4.0);
            muted(ui, "Or press 1 to 4");
        }
        if let Some(g) = grade {
            let secs = run.since.elapsed().as_secs().min(120) as u32;
            // a card shown again after being forgotten is only practice
            let repeat = run.at >= run.total;
            run.at += 1;
            run.shown = false;
            run.since = Instant::now();
            if g == Grade::Again {
                run.queue.push(card.clone());
            } else if !repeat {
                run.good += 1;
            }
            if !repeat {
                let ok = (g != Grade::Again) as u8 as f32;
                self.store.state.record(&card_key(&card.id), card.topic, g, ok, 1.0, secs, now);
                self.store.save();
            }
        }
        if stop {
            self.page = self.cards.take().map_or(Page::Cards, |r| r.back);
        }
    }

    pub fn open_written(&mut self, id: &str) {
        self.page = Page::Written;
        let n = content::written().iter().find(|w| w.id == id).map_or(0, |w| w.points.len());
        self.writing = Writing { id: Some(id.to_owned()), ticks: vec![false; n], since: Some(Instant::now()), ..Default::default() };
    }

    /// The written question most worth doing: never tried, then due longest.
    pub fn next_written(&self) -> Option<&'static content::Written> {
        let st = &self.store.state;
        let now = today();
        content::written()
            .iter()
            .filter(|w| st.taught(w.topic.id) && self.subject.is_none_or(|s| s == w.topic.subject))
            .filter(|w| st.items.get(&written_key(&w.id)).is_none_or(|i| i.due <= now))
            .min_by_key(|w| {
                let i = st.items.get(&written_key(&w.id));
                let seen = st.log.iter().filter(|e| e.key.starts_with("w:")).count();
                // step through the subjects in turn
                let turn = (w.topic.subject as usize + 4 - seen % 4) % 4;
                (i.is_some(), turn, i.map(|i| i.due))
            })
    }

    pub fn written_page(&mut self, ui: &mut Ui) {
        if let Some(w) = self.writing.id.as_ref().and_then(|id| content::written().iter().find(|w| w.id == *id)) {
            return self.write_one(ui, w);
        }
        title(ui, "Written questions");
        ui.label("Explanations, proofs and discussions. Write your answer in full, then mark it honestly against the points an examiner would look for.");
        ui.add_space(8.0);
        subject_chips(ui, &mut self.subject);
        ui.add_space(6.0);
        let mut open = None;
        for s in Subject::ALL.into_iter().filter(|s| self.subject.is_none_or(|x| x == *s)) {
            heading(ui, s.name());
            panel(ui, |ui| {
                for (i, w) in content::written().iter().filter(|w| w.topic.subject == s).enumerate() {
                    if i > 0 {
                        rule(ui);
                    }
                    let last = self.store.state.log.iter().rev().find(|e| e.key == written_key(&w.id));
                    split(ui, 170.0, |ui| {
                        Rich::new(&w.text).size(15.5).show(ui);
                        muted(ui, &format!("{} · {} marks", w.topic.name, w.marks));
                    }, |ui| {
                        if small(ui, "Answer").clicked() {
                            open = Some(w.id.clone());
                        }
                        if let Some(e) = last {
                            muted(ui, &format!("{} / {}", tidy(e.marks), e.out_of));
                        }
                    });
                }
            });
        }
        if let Some(id) = open {
            self.open_written(&id);
        }
    }

    fn write_one(&mut self, ui: &mut Ui, w: &'static content::Written) {
        let mut close = false;
        let mut save = false;
        let x = &mut self.writing;
        split(ui, 100.0, |ui| {
            title(ui, "Written question");
            subject_line(ui, w.topic.subject, w.topic.name);
        }, |ui| close = small(ui, "Close").clicked());
        ui.add_space(6.0);
        panel(ui, |ui| {
            Rich::new(&w.text).size(18.0).show(ui);
            muted(ui, &format!("{} marks", w.marks));
            ui.add_space(6.0);
            let width = ui.available_width();
            let id = ui.make_persistent_id(("written", &w.id));
            if !x.marking {
                keypad::show(ui, keypad::WRITING, id, &mut x.text);
                ui.add_space(4.0);
            }
            ui.add(
                TextEdit::multiline(&mut x.text)
                    .id(id)
                    .hint_text("Write here, or on paper")
                    .desired_width(width)
                    .desired_rows(if x.marking { 4 } else { 9 })
                    .margin(vec2(12.0, 10.0)),
            );
        });
        if !x.marking {
            if primary(ui, "Mark my answer").clicked() {
                x.marking = true;
            }
        } else {
            panel(ui, |ui| {
                strong(ui, "Mark scheme");
                muted(ui, "Tick a point only if your answer clearly says it.");
                for (i, p) in w.points.iter().enumerate() {
                    ui.add_space(4.0);
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().interact_size.y = 22.0;
                        ui.checkbox(&mut x.ticks[i], "");
                        Rich::new(p).show(ui);
                    });
                }
                ui.add_space(8.0);
                let got = x.ticks.iter().filter(|t| **t).count();
                ui.horizontal(|ui| {
                    save = primary(ui, &format!("Save {got} out of {}", w.marks)).clicked();
                });
            });
        }
        if save {
            let got = x.ticks.iter().filter(|t| **t).count() as f32;
            let share = got / w.marks as f32;
            let g = if share < 0.4 { Grade::Again } else if share < 0.75 { Grade::Hard } else { Grade::Good };
            let secs = x.since.map_or(0, |s| s.elapsed().as_secs() as u32);
            self.store.state.record(&written_key(&w.id), w.topic, g, got, w.marks as f32, secs, today());
            self.store.save();
            close = true;
        }
        if close {
            self.writing = Writing::default();
        }
    }
}

