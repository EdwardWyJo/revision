//! Today, topics, formulae, mistakes, past papers and settings.

use super::practice::{Attempt, tidy, worked};
use super::widgets::*;
use super::{App, Page};
use crate::content;
use crate::questions;
use crate::rich::Rich;
use crate::store::{Level, Score, card_key, today};
use crate::syllabus::{self, PAPERS, Subject, TOPICS};
use chrono::{Datelike, Days, NaiveDate};
use eframe::egui::{self, Align2, ComboBox, DragValue, FontId, RichText, Sense, Stroke, TextEdit, Ui, pos2, vec2};

pub fn days(n: i64) -> String {
    match n {
        0 => "today".into(),
        1 => "tomorrow".into(),
        n => format!("{n} days"),
    }
}

/// Room for typing and thinking: about a minute a mark, plus reading the solution.
const MIN_PER_QUESTION: u32 = 4;

impl App {
    pub fn today_page(&mut self, ui: &mut Ui) {
        self.subject = None;
        let now = today();
        title(ui, "Today");
        let st = &self.store.state;
        let spent = st.minutes_on(now);
        let streak = st.streak(now);
        let mut line = now.format("%A %-d %B").to_string();
        if spent > 0 {
            line += &format!(". {spent} of {} minutes done", st.settings.minutes);
        }
        if streak > 1 {
            line += &format!(". {streak} days in a row");
        }
        muted(ui, &line);
        ui.add_space(8.0);
        if st.levels.is_empty() {
            let mut go = false;
            panel(ui, |ui| {
                strong(ui, "Start here");
                ui.label("Mark which topics you’ve been taught and how sure you are of each. Until then, everything on the specification is included, even topics your class hasn’t reached.");
                ui.add_space(4.0);
                go = primary(ui, "Set up topics").clicked();
            });
            if go {
                self.page = Page::Topics;
                return;
            }
        }

        let st = &self.store.state;
        let queue = st.card_queue(None, now);
        let due = queue.iter().filter(|c| st.items.contains_key(&card_key(&c.id))).count();
        let left = st.settings.minutes.saturating_sub(spent);
        let card_min = (queue.len() as u32).div_ceil(5);
        let questions = (left.saturating_sub(card_min + 6) / MIN_PER_QUESTION).clamp(3, 25) as usize;
        let written = self.next_written();
        let did = |p: &str| st.log.iter().rev().take_while(|e| e.day == now).any(|e| e.key.starts_with(p));
        let (did_q, did_w) = (did("s:"), did("w:"));
        heading(ui, "Plan");
        let mut act = 0;
        panel(ui, |ui| {
            let row = |ui: &mut Ui, name: &str, detail: &str, button_text: &str, main: bool| -> bool {
                let mut hit = false;
                split(ui, 170.0, |ui| {
                    strong(ui, name);
                    muted(ui, detail);
                }, |ui| {
                    if !button_text.is_empty() {
                        hit = if main { primary(ui, button_text) } else { button(ui, button_text) }.clicked();
                    }
                });
                hit
            };
            let none = queue.is_empty();
            let d = if none { "All reviewed for today".to_owned() } else { format!("{due} due, {} new. About {card_min} min", queue.len() - due) };
            if row(ui, "1. Flashcards", &d, if none { "" } else { "Review" }, !none) {
                act = 1;
            }
            rule(ui);
            let d = format!("{questions} questions from across your subjects. About {} min", questions as u32 * MIN_PER_QUESTION);
            if row(ui, "2. Mixed practice", &d, if did_q { "Do more" } else { "Practise" }, none && !did_q) {
                act = 2;
            }
            if let Some(w) = written {
                rule(ui);
                let d = format!("{}: {}, {} marks", w.topic.subject.name(), w.topic.name, w.marks);
                if row(ui, "3. One written question", &d, if did_w { "Do another" } else { "Answer" }, none && did_q && !did_w) {
                    act = 3;
                }
            }
        });
        match act {
            1 => return self.start_cards(queue, Page::Today),
            2 => {
                let v = self.mixed(questions, now);
                return self.start("Mixed practice", &v, Page::Today);
            }
            3 => {
                if let Some(w) = written {
                    return self.open_written(&w.id);
                }
            }
            _ => {}
        }

        // exams, soonest first, with clashes pointed out
        let st = &self.store.state;
        let mut exams: Vec<_> = PAPERS.iter().map(|p| (st.exam(p.id), !p.am, p)).filter(|e| e.0 >= now).collect();
        exams.sort_by_key(|e| (e.0, e.1));
        heading(ui, "Exams");
        if exams.is_empty() {
            muted(ui, "No exams ahead. Change the dates in Settings.");
        } else {
            panel(ui, |ui| {
                let shown = if self.all_exams { exams.len() } else { 4 };
                for (i, (d, _, p)) in exams.iter().take(shown).enumerate() {
                    if i > 0 {
                        rule(ui);
                    }
                    let same = exams.iter().filter(|e| e.0 == *d).count() > 1;
                    split(ui, 110.0, |ui| {
                        row(ui, |ui| {
                            dot(ui, p.subject);
                            strong(ui, &format!("{}: {}", p.subject.name(), p.name));
                        });
                        let extra = if same { ". Two papers on this day" } else { "" };
                        muted(ui, &format!("{}, {}, {}{extra}", p.code, d.format("%a %-d %b %Y"), if p.am { "morning" } else { "afternoon" }));
                    }, |ui| {
                        strong(ui, &days((*d - now).num_days()));
                    });
                }
                if exams.len() > 4 {
                    ui.add_space(8.0);
                    if small(ui, if self.all_exams { "Show fewer" } else { "Show all papers" }).clicked() {
                        self.all_exams = !self.all_exams;
                    }
                }
            });
        }

        let st = &self.store.state;
        let mut weak: Vec<_> = TOPICS
            .iter()
            .filter(|t| st.taught(t.id) && questions::all().iter().any(|s| s.topic == t.id))
            .filter_map(|t| {
                let acc = st.accuracy(t.id);
                let level = st.levels.get(t.id) == Some(&Level::Weak);
                (level || acc.is_some_and(|a| a < 0.6)).then(|| (acc.unwrap_or(0.55), t, acc))
            })
            .collect();
        weak.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut go = None;
        if !weak.is_empty() {
            heading(ui, "Weakest topics");
            panel(ui, |ui| {
                for (i, (_, t, acc)) in weak.iter().take(4).enumerate() {
                    if i > 0 {
                        rule(ui);
                    }
                    split(ui, 130.0, |ui| {
                        row(ui, |ui| {
                            dot(ui, t.subject);
                            strong(ui, t.name);
                        });
                        muted(ui, &acc.map_or("You marked this as weak".into(), |a| format!("{:.0}% of recent marks", a * 100.0)));
                    }, |ui| {
                        if small(ui, "Practise").clicked() {
                            go = Some(*t);
                        }
                    });
                }
            });
        }
        if let Some(t) = go {
            return self.start_topic(t.id, Page::Today);
        }
        if !self.store.state.log.is_empty() {
            heading(ui, "Minutes a day, last four weeks");
            self.activity(ui, now);
        }
    }

    pub fn start_topic(&mut self, id: &str, back: Page) {
        let Some(t) = syllabus::topic(id) else { return };
        let mut v: Vec<&'static str> = questions::all().iter().filter(|s| s.topic == id).map(|s| s.id).collect();
        let n = v.len();
        while n > 0 && v.len() < 5 {
            v.push(v[v.len() % n]);
        }
        self.start(t.name, &v, back);
    }

    fn activity(&self, ui: &mut Ui, now: NaiveDate) {
        let st = &self.store.state;
        let goal = st.settings.minutes as f32;
        let data: Vec<(NaiveDate, u32)> = (0..28).rev().map(|i| now - Days::new(i)).map(|d| (d, st.minutes_on(d))).collect();
        let top = data.iter().map(|d| d.1 as f32).fold(goal, f32::max) * 1.12;
        panel(ui, |ui| {
            let p = pal(ui);
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 150.0), Sense::hover());
            let plot = egui::Rect::from_min_max(r.min + vec2(4.0, 6.0), r.max - vec2(64.0, 22.0));
            let y = |v: f32| plot.bottom() - v / top * plot.height();
            let step = plot.width() / 28.0;
            ui.painter().hline(plot.x_range(), y(0.0), Stroke::new(1.0, p.line));
            ui.painter().hline(plot.x_range(), y(goal), Stroke::new(1.0, p.line));
            ui.painter().text(pos2(plot.right() + 8.0, y(goal)), Align2::LEFT_CENTER, format!("Goal {goal}"), FontId::proportional(13.0), p.muted);
            for (i, (d, m)) in data.iter().enumerate() {
                let x = plot.left() + step * i as f32;
                let slot = egui::Rect::from_min_max(pos2(x, plot.top()), pos2(x + step, plot.bottom()));
                if *m > 0 {
                    let w = (step - 4.0).min(22.0);
                    let bar = egui::Rect::from_min_max(pos2(slot.center().x - w / 2.0, y(*m as f32)), pos2(slot.center().x + w / 2.0, y(0.0)));
                    let round = egui::CornerRadius { nw: 4, ne: 4, sw: 0, se: 0 };
                    ui.painter().rect_filled(bar, round, p.accent);
                }
                if (27 - i) % 7 == 0 {
                    ui.painter().text(pos2(slot.center().x, plot.bottom() + 6.0), Align2::CENTER_TOP, d.format("%-d %b"), FontId::proportional(13.0), p.muted);
                }
                ui.interact(slot, ui.scope_id().with(("day", i)), Sense::hover()).on_hover_text(format!("{}: {m} min", d.format("%a %-d %b")));
            }
        });
    }

    pub fn topics_page(&mut self, ui: &mut Ui) {
        let now = today();
        title(ui, "Topics");
        ui.label("Set each topic once, then update it as you go. Topics not taught yet stay out of your plan, and weak ones come up more.");
        ui.add_space(8.0);
        subject_chips(ui, &mut self.subject);
        let mut go = None;
        let mut changed = false;
        for s in Subject::ALL.into_iter().filter(|s| self.subject.is_none_or(|x| x == *s)) {
            heading(ui, s.name());
            muted(ui, s.spec());
            ui.add_space(2.0);
            panel(ui, |ui| {
                for (i, t) in TOPICS.iter().filter(|t| t.subject == s).enumerate() {
                    if i > 0 {
                        rule(ui);
                    }
                    let v = self.store.state.topic_strength(t, now);
                    let acc = self.store.state.accuracy(t.id).map_or(String::new(), |a| format!(". {:.0}% of recent marks", a * 100.0));
                    split(ui, 370.0, |ui| {
                        strong(ui, t.name);
                        muted(ui, t.covers);
                        meter(ui, v, 180.0, subject_color(ui, s), &format!("Memory strength {:.0}%{acc}", v * 100.0));
                    }, |ui| {
                        if small(ui, "Practise").clicked() {
                            go = Some(t.id);
                        }
                        ui.spacing_mut().item_spacing.x = 3.0;
                        let mut level = self.store.state.levels.get(t.id).copied();
                        // laid out right to left
                        for (l, name) in [(Level::Strong, "Strong"), (Level::Okay, "OK"), (Level::Weak, "Weak"), (Level::NotTaught, "Not yet")] {
                            if chip(ui, level == Some(l), name).clicked() {
                                level = if level == Some(l) { None } else { Some(l) };
                                match level {
                                    Some(l) => self.store.state.levels.insert(t.id.into(), l),
                                    None => self.store.state.levels.remove(t.id),
                                };
                                changed = true;
                            }
                        }
                    });
                }
            });
        }
        if changed {
            self.store.save();
        }
        if let Some(id) = go {
            self.start_topic(id, Page::Topics);
        }
    }

    pub fn formulae_page(&mut self, ui: &mut Ui) {
        title(ui, "Formulae");
        ui.label("“Learn” means it isn’t in the exam’s formula booklet, so it’s a flashcard too. Check anything you’re unsure of against the current booklet.");
        ui.add_space(8.0);
        subject_chips(ui, &mut self.subject);
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.add(TextEdit::singleline(&mut self.search).hint_text("Search formulae").desired_width(300.0).margin(vec2(10.0, 8.0)));
            if chip(ui, self.learn_only, "Only ones to learn").clicked() {
                self.learn_only = !self.learn_only;
            }
        });
        let find = self.search.to_lowercase();
        let mut any = false;
        for t in TOPICS.iter().filter(|t| self.subject.is_none_or(|s| s == t.subject)) {
            let fs: Vec<_> = content::formulae()
                .iter()
                .filter(|f| f.topic.id == t.id && (f.learn || !self.learn_only))
                .filter(|f| f.name.to_lowercase().contains(&find) || t.name.to_lowercase().contains(&find))
                .collect();
            if fs.is_empty() {
                continue;
            }
            any = true;
            ui.add_space(6.0);
            panel(ui, |ui| {
                row(ui, |ui| {
                    dot(ui, t.subject);
                    strong(ui, t.name);
                });
                for f in fs {
                    rule(ui);
                    split(ui, 110.0, |ui| {
                        Rich::new(f.name).size(15.0).show(ui);
                        let wide = Rich::new(&f.maths).measure(ui.ctx(), 4000.0).x > ui.available_width();
                        Rich::new(&if wide { content::split_wide(&f.maths) } else { f.maths.clone() }).show(ui);
                        if !f.note.is_empty() {
                            let col = pal(ui).muted;
                            Rich::new(f.note).size(14.0).color(col).show(ui);
                        }
                    }, |ui| {
                        let p = pal(ui);
                        let (text, col) = if f.learn { ("Learn", p.warn) } else { ("In booklet", p.muted) };
                        ui.label(RichText::new(text).size(14.0).color(col));
                    });
                }
            });
        }
        if !any {
            ui.label("Nothing matches that.");
        }
    }

    pub fn mistakes_page(&mut self, ui: &mut Ui) {
        title(ui, "Mistakes");
        ui.label("Questions you got wrong, saved exactly as they were. Try them again a day or more later. A right answer clears them.");
        ui.add_space(8.0);
        subject_chips(ui, &mut self.subject);
        ui.add_space(8.0);
        let mut retry = None;
        let mut save = false;
        let mut remove = None;
        let subject = self.subject;
        let list: Vec<usize> = (0..self.store.state.mistakes.len())
            .rev()
            .filter(|i| {
                let m = &self.store.state.mistakes[*i];
                let s = questions::skill(&m.skill).and_then(|s| syllabus::topic(s.topic));
                !m.fixed && s.is_some_and(|t| subject.is_none_or(|x| x == t.subject))
            })
            .collect();
        if list.is_empty() {
            ui.label("None waiting.");
        }
        let total = list.len();
        for i in list.into_iter().take(40) {
            let m = &mut self.store.state.mistakes[i];
            let Some(s) = questions::skill(&m.skill) else { continue };
            let Some(t) = syllabus::topic(s.topic) else { continue };
            let q = s.question(m.seed);
            let open = self.open_mistake == Some((m.seed, s.id));
            panel(ui, |ui| {
                split(ui, 260.0, |ui| {
                    subject_line(ui, t.subject, s.name);
                    muted(ui, &m.day.format("%-d %B").to_string());
                }, |ui| {
                    if primary(ui, "Try again").clicked() {
                        retry = Some((s.id, m.seed));
                    }
                    if button(ui, if open { "Hide" } else { "Solution" }).clicked() {
                        self.open_mistake = if open { None } else { Some((m.seed, s.id)) };
                    }
                });
                Rich::new(&q.text).show(ui);
                if open {
                    for f in &q.figures {
                        figure(ui, f);
                    }
                }
                let w = ui.available_width();
                let r = ui.add(TextEdit::singleline(&mut m.note).hint_text("What went wrong? What will you do next time?").desired_width(w).margin(vec2(10.0, 7.0)));
                save |= r.lost_focus();
            });
            if open {
                worked(ui, &q, false);
                if small(ui, "Remove from mistakes").clicked() {
                    remove = Some(i);
                }
                ui.add_space(10.0);
            }
        }
        if total > 40 {
            muted(ui, &format!("Showing the latest 40 of {total}."));
        }
        if let Some(i) = remove {
            self.store.state.mistakes[i].fixed = true;
            save = true;
        }
        if save {
            self.store.save();
        }
        if let Some((id, seed)) = retry {
            self.start("Try again", &[id], Page::Mistakes);
            if let (Some(s), Some(a)) = (&mut self.practice, Attempt::new(id, seed)) {
                s.items = vec![a];
            }
        }
    }

    pub fn papers_page(&mut self, ui: &mut Ui) {
        title(ui, "Past papers");
        ui.label("Nothing prepares you better in the last months. Do them timed, mark them with the official scheme, and log the score here.");
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            for (name, url) in [
                ("Pearson papers", "https://qualifications.pearson.com/en/support/support-topics/exams/past-papers.html"),
                ("AQA physics papers", "https://www.aqa.org.uk/subjects/physics/a-level/physics-7408/assessment-resources"),
                ("OCR papers", "https://www.ocr.org.uk/qualifications/past-paper-finder/"),
                ("Physics & Maths Tutor", "https://www.physicsandmathstutor.com/"),
            ] {
                ui.hyperlink_to(name, url);
                ui.add_space(10.0);
            }
        });
        heading(ui, "Log a paper");
        let mut add = false;
        panel(ui, |ui| {
            let f = &mut self.score;
            ui.horizontal_wrapped(|ui| {
                let name = |id: &str| syllabus::paper(id).map_or(String::new(), |p| format!("{}: {}", p.subject.name(), p.name));
                let before = f.paper.clone();
                ComboBox::from_id_salt("paper").width(330.0).height(420.0).selected_text(name(&f.paper)).show_ui(ui, |ui| {
                    for p in PAPERS {
                        ui.selectable_value(&mut f.paper, p.id.to_owned(), name(p.id));
                    }
                });
                if f.paper != before {
                    f.out_of = syllabus::paper(&f.paper).map_or(100, |p| p.marks);
                }
                ui.add(TextEdit::singleline(&mut f.series).hint_text("Series, e.g. June 2023").desired_width(180.0).margin(vec2(10.0, 7.0)));
                ui.add(DragValue::new(&mut f.marks).range(0..=f.out_of).speed(0.3));
                ui.label("out of");
                ui.add(DragValue::new(&mut f.out_of).range(1..=300).speed(0.3));
            });
            let w = ui.available_width();
            ui.add(TextEdit::singleline(&mut f.lost_on).hint_text("Where did the marks go? Topics, careless slips, timing…").desired_width(w).margin(vec2(10.0, 7.0)));
            ui.add_space(4.0);
            add = primary(ui, "Save score").clicked();
        });
        if add {
            let mut s = self.score.clone();
            s.day = today();
            s.marks = s.marks.min(s.out_of);
            self.store.state.scores.push(s);
            self.score.series.clear();
            self.score.lost_on.clear();
            self.score.marks = 0;
            self.store.save();
        }
        if self.store.state.scores.is_empty() {
            return;
        }
        heading(ui, "Scores");
        for s in Subject::ALL {
            let v: Vec<&Score> = self.store.state.scores.iter().filter(|x| syllabus::paper(&x.paper).is_some_and(|p| p.subject == s)).collect();
            if v.len() > 1 {
                panel(ui, |ui| {
                    subject_line(ui, s, "percentage by paper, oldest to newest");
                    score_chart(ui, s, &v);
                });
            }
        }
        let mut remove = None;
        panel(ui, |ui| {
            for (n, (i, s)) in self.store.state.scores.iter().enumerate().rev().enumerate() {
                if n > 0 {
                    rule(ui);
                }
                let Some(p) = syllabus::paper(&s.paper) else { continue };
                split(ui, 230.0, |ui| {
                    row(ui, |ui| {
                        dot(ui, p.subject);
                        strong(ui, &format!("{} {}", p.name, s.series));
                    });
                    muted(ui, &format!("{}{}{}", s.day.format("%-d %b %Y"), if s.lost_on.is_empty() { "" } else { ". " }, s.lost_on));
                }, |ui| {
                    if small(ui, "Delete").clicked() {
                        remove = Some(i);
                    }
                    ui.label(format!("{} / {}  ({:.0}%)", s.marks, s.out_of, s.marks as f32 * 100.0 / s.out_of as f32));
                });
            }
        });
        if let Some(i) = remove {
            self.store.state.scores.remove(i);
            self.store.save();
        }
    }

    pub fn settings_page(&mut self, ui: &mut Ui) {
        title(ui, "Settings");
        let mut changed = false;
        heading(ui, "Your day");
        panel(ui, |ui| {
            let s = &mut self.store.state.settings;
            ui.label("Minutes a day");
            changed |= chips(ui, &mut s.minutes, &[(20, "20"), (30, "30"), (45, "45"), (60, "60"), (90, "90"), (120, "120")]);
            ui.add_space(6.0);
            ui.label("New flashcards a day");
            changed |= chips(ui, &mut s.new_cards, &[(0, "None"), (4, "4"), (8, "8"), (12, "12"), (20, "20"), (30, "30")]);
            ui.add_space(6.0);
            ui.label("How much to remember");
            changed |= chips(ui, &mut s.target, &[(0.85, "85%: fewer reviews"), (0.9, "90%: balanced"), (0.94, "94%: more reviews")]);
        });
        heading(ui, "Appearance");
        panel(ui, |ui| {
            let s = &mut self.store.state.settings;
            changed |= chips(ui, &mut s.dark, &[(false, "Light"), (true, "Dark")]);
            ui.add_space(6.0);
            ui.label("Size");
            changed |= chips(ui, &mut s.zoom, &[(0.9, "Small"), (1.0, "Normal"), (1.15, "Large"), (1.3, "Largest")]);
        });
        heading(ui, "Exam dates");
        ui.label("Pearson dates are from its final summer 2027 timetable. AQA and OCR dates come from school timetables, so check them against your own.");
        ui.add_space(4.0);
        panel(ui, |ui| {
            for (i, p) in PAPERS.iter().enumerate() {
                if i > 0 {
                    rule(ui);
                }
                let d = self.store.state.exam(p.id);
                split(ui, 270.0, |ui| {
                    row(ui, |ui| {
                        dot(ui, p.subject);
                        ui.label(format!("{}: {}", p.subject.name(), p.name));
                    });
                }, |ui| {
                    let (mut y, mut m, mut n) = (d.year(), d.month(), d.day());
                    let a = ui.add(DragValue::new(&mut y).range(2025..=2035).speed(0.05).custom_formatter(|v, _| format!("{v:.0}"))).changed();
                    let mut b = false;
                    const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
                    ComboBox::from_id_salt(("month", i)).width(70.0).selected_text(MONTHS[m as usize - 1]).show_ui(ui, |ui| {
                        for (k, name) in MONTHS.iter().enumerate() {
                            b |= ui.selectable_value(&mut m, k as u32 + 1, *name).changed();
                        }
                    });
                    let c = ui.add(DragValue::new(&mut n).range(1..=31).speed(0.1)).changed();
                    if a || b || c {
                        let last = (28..=31).rev().find_map(|x| NaiveDate::from_ymd_opt(y, m, n.min(x)));
                        if let Some(x) = last {
                            self.store.state.dates.insert(p.id.into(), x);
                            changed = true;
                        }
                    }
                });
            }
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if small(ui, "Move all to the next year").on_hover_text("If you sit your exams a year later").clicked() {
                    for p in PAPERS {
                        let d = self.store.state.exam(p.id);
                        self.store.state.dates.insert(p.id.into(), d + Days::new(364));
                    }
                    changed = true;
                }
                if !self.store.state.dates.is_empty() && small(ui, "Reset dates").clicked() {
                    self.store.state.dates.clear();
                    changed = true;
                }
            });
        });
        heading(ui, "Your progress");
        muted(ui, &format!("Saved in {}, with a backup for each day you use it.", self.store.dir.display()));
        if changed {
            self.apply_settings(ui.ctx());
            self.store.save();
        }
    }
}

fn score_chart(ui: &mut Ui, s: Subject, v: &[&Score]) {
    let p = pal(ui);
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 170.0), Sense::hover());
    let plot = egui::Rect::from_min_max(r.min + vec2(44.0, 12.0), r.max - vec2(24.0, 12.0));
    let y = |pc: f32| plot.bottom() - pc / 100.0 * plot.height();
    for g in [0.0, 50.0, 100.0] {
        ui.painter().hline(plot.x_range(), y(g), Stroke::new(1.0, p.line));
        ui.painter().text(pos2(plot.left() - 8.0, y(g)), Align2::RIGHT_CENTER, format!("{g}%"), FontId::proportional(13.0), p.muted);
    }
    let step = plot.width() / (v.len() - 1) as f32;
    let col = subject_color(ui, s);
    let pts: Vec<_> = v.iter().enumerate().map(|(i, x)| pos2(plot.left() + step * i as f32, y(x.marks as f32 * 100.0 / x.out_of as f32))).collect();
    ui.painter().add(egui::Shape::line(pts.clone(), Stroke::new(2.0, col)));
    for (i, (at, x)) in pts.iter().zip(v).enumerate() {
        ui.painter().circle(*at, 5.0, col, Stroke::new(2.0, p.surface));
        let name = syllabus::paper(&x.paper).map_or("", |p| p.name);
        let hit = egui::Rect::from_center_size(*at, vec2(step.clamp(14.0, 40.0), 40.0));
        ui.interact(hit, ui.scope_id().with(("score", i)), Sense::hover())
            .on_hover_text(format!("{name} {}: {}%", x.series, tidy(x.marks as f32 * 100.0 / x.out_of as f32)));
    }
    if let (Some(at), Some(x)) = (pts.last(), v.last()) {
        ui.painter().text(*at - vec2(0.0, 9.0), Align2::CENTER_BOTTOM, format!("{:.0}%", x.marks as f32 * 100.0 / x.out_of as f32), FontId::proportional(14.0), p.text);
    }
}
