//! Answering generated questions: one at a time with help, or as a timed test.

use super::keypad;
use super::widgets::*;
use super::{App, Page};
use crate::expr;
use crate::fsrs::Grade;
use crate::model::{Answer, Field, Question, Verdict};
use crate::questions;
use crate::rich::Rich;
use crate::store::{Item, Mistake, skill_key, today};
use crate::syllabus::{self, Subject, Topic};
use eframe::egui::{self, FontId, Key, RichText, TextEdit, Ui, vec2};
use std::time::Instant;

pub struct Attempt {
    pub skill: &'static str,
    pub seed: u64,
    pub q: Question,
    pub typed: Vec<String>,
    pub verdicts: Vec<Option<Verdict>>,
    tries: u32,
    hints: usize,
    pub done: bool,
    pub got: f32,
    grade: Option<Grade>,
    secs: f32,
    /// The scheduler's record before this attempt, so the grade can be changed.
    before: Option<Option<Item>>,
    retry: bool,
}

impl Attempt {
    pub fn new(skill: &'static str, seed: u64) -> Option<Attempt> {
        let q = questions::skill(skill)?.question(seed);
        let n = q.fields.len();
        Some(Attempt {
            skill, seed, q, typed: vec![String::new(); n], verdicts: vec![None; n], tries: 0, hints: 0, done: false, got: 0.0,
            grade: None, secs: 0.0, before: None, retry: false,
        })
    }
    pub fn topic(&self) -> &'static Topic {
        questions::skill(self.skill).and_then(|s| syllabus::topic(s.topic)).unwrap_or(&syllabus::TOPICS[0])
    }
    fn right(&self) -> usize {
        self.verdicts.iter().filter(|v| **v == Some(Verdict::Right)).count()
    }
}

pub struct Test {
    pub minutes: u32,
    pub finished: bool,
}

pub struct Session {
    pub title: String,
    pub items: Vec<Attempt>,
    pub at: usize,
    pub test: Option<Test>,
    pub back: Page,
    seen: Instant,
    used: f32,
    focus: bool,
    summary: bool,
}

fn fresh_seed() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64) >> 8
}

impl Session {
    pub fn new(title: &str, skills: &[&'static str], back: Page) -> Session {
        let seed = fresh_seed();
        let items = skills.iter().enumerate().filter_map(|(i, s)| Attempt::new(s, seed + i as u64 * 977)).collect();
        Session { title: title.into(), items, at: 0, test: None, back, seen: Instant::now(), used: 0.0, focus: true, summary: false }
    }
    pub fn marks(&self) -> (f32, u32) {
        (self.items.iter().map(|a| a.got).sum(), self.items.iter().map(|a| a.q.marks).sum())
    }
    #[cfg(debug_assertions)]
    pub fn check_current(&mut self) {
        let at = self.at;
        check(&mut self.items[at]);
    }
    pub fn finish_test(&mut self) {
        for a in &mut self.items {
            mark(a);
            a.done = true;
            a.got = a.q.marks as f32 * a.right() as f32 / a.q.fields.len().max(1) as f32;
            a.grade = Some(if a.right() == a.q.fields.len() { Grade::Good } else { Grade::Again });
        }
        if let Some(t) = &mut self.test {
            t.finished = true;
        }
        self.at = 0;
    }
}

fn mark(a: &mut Attempt) {
    for (i, f) in a.q.fields.iter().enumerate() {
        a.verdicts[i] = Some(f.check(&a.typed[i]));
    }
}

/// First try: full marks. Second try or with a hint: half marks for the parts that needed it.
fn check(a: &mut Attempt) {
    let first: Vec<bool> = a.verdicts.iter().map(|v| *v == Some(Verdict::Right)).collect();
    mark(a);
    if a.verdicts.iter().any(|v| matches!(v, Some(Verdict::Unread(_)))) {
        return;
    }
    a.tries += 1;
    let n = a.q.fields.len().max(1) as f32;
    let each = a.q.marks as f32 / n;
    for (i, v) in a.verdicts.iter().enumerate() {
        if *v == Some(Verdict::Right) && !first[i] {
            a.got += if a.tries == 1 && a.hints == 0 { each } else { each / 2.0 };
        }
    }
    let all = a.right() == a.q.fields.len();
    if all || a.tries >= 2 {
        a.done = true;
        a.grade = Some(match (all, a.tries, a.hints) {
            (true, 1, 0) => Grade::Good,
            (true, _, _) => Grade::Hard,
            _ => Grade::Again,
        });
    }
}

impl App {
    fn log_attempt(&mut self, i: usize) {
        let now = today();
        let Some(s) = &mut self.practice else { return };
        let a = &mut s.items[i];
        let Some(g) = a.grade else { return };
        let key = skill_key(a.skill);
        let st = &mut self.store.state;
        match a.before.take() {
            // the grade was changed: put things back first
            Some(old) => {
                match old.clone() {
                    Some(o) => st.items.insert(key.clone(), o),
                    None => st.items.remove(&key),
                };
                if let Some(p) = st.log.iter().rposition(|e| e.key == key) {
                    st.log.remove(p);
                }
                a.before = Some(old);
            }
            None => a.before = Some(st.items.get(&key).cloned()),
        }
        st.record(&key, a.topic(), g, a.got, a.q.marks as f32, a.secs as u32, now);
        let wrong = a.right() < a.q.fields.len();
        let known = st.mistakes.iter_mut().find(|m| m.skill == a.skill && m.seed == a.seed);
        match (wrong, known) {
            (true, Some(m)) => m.fixed = false,
            (true, None) => {
                st.mistakes.push(Mistake { skill: a.skill.into(), seed: a.seed, day: now, typed: a.typed.clone(), note: String::new(), fixed: false })
            }
            (false, Some(m)) => m.fixed = true,
            _ => {}
        }
        self.store.save();
    }

    pub fn session_page(&mut self, ui: &mut Ui) {
        let Some(s) = &mut self.practice else { return };
        // time on screen, ignoring long breaks
        let dt = s.seen.elapsed().as_secs_f32();
        s.seen = Instant::now();
        let running = s.test.as_ref().is_none_or(|t| !t.finished);
        if dt < 60.0 && running && !s.summary {
            s.used += dt;
            let at = s.at;
            if let Some(a) = s.items.get_mut(at).filter(|a| !a.done) {
                a.secs += dt;
            }
        }
        if s.items.is_empty() || s.summary {
            return self.summary(ui);
        }
        if s.test.is_some() { self.test_view(ui) } else { self.learn_view(ui) }
    }

    fn learn_view(&mut self, ui: &mut Ui) {
        let mut log = false;
        let mut leave = false;
        let s = self.practice.as_mut().unwrap();
        let enter = ui.input(|i| i.key_pressed(Key::Enter));
        let n = s.items.len();
        let was_done = s.items[s.at].done;
        split(ui, 110.0, |ui| {
            title(ui, &s.title);
            muted(ui, &format!("Question {} of {n}", s.at + 1));
        }, |ui| {
            if small(ui, "Finish").clicked() {
                leave = true;
            }
        });
        ui.add_space(2.0);
        meter(ui, (s.at as f32 + was_done as u8 as f32) / n as f32, ui.available_width(), pal(ui).accent, "");
        ui.add_space(6.0);

        let at = s.at;
        let focus = std::mem::take(&mut s.focus);
        let a = &mut s.items[at];
        let mut submit = enter && !was_done;
        panel(ui, |ui| {
            question(ui, a, (at as u64, "learn"), focus, false);
            if !a.done {
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if primary(ui, "Check").clicked() {
                        submit = true;
                    }
                    if a.hints + 1 < a.q.steps.len() && button(ui, if a.hints == 0 { "Hint" } else { "Another hint" }).clicked() {
                        a.hints += 1;
                    }
                    if button(ui, "Show solution").on_hover_text("Counts as not known, so it will come back soon").clicked() {
                        mark(a);
                        a.done = true;
                        a.grade = Some(Grade::Again);
                        log = true;
                    }
                });
            }
            if a.hints > 0 && !a.done {
                ui.add_space(6.0);
                note(ui, pal(ui).warn, &a.q.steps[..a.hints].join("\n"));
            }
        });
        if submit {
            check(a);
            log |= a.done;
        }
        if a.done {
            solution(ui, a);
            if a.right() == a.q.fields.len() {
                let mut g = a.grade.unwrap_or(Grade::Good);
                ui.horizontal(|ui| {
                    muted(ui, "How did that feel?");
                    if chips(ui, &mut g, &[(Grade::Again, "I guessed"), (Grade::Hard, "Hard"), (Grade::Good, "Fine"), (Grade::Easy, "Easy")]) {
                        a.grade = Some(g);
                        log = true;
                    }
                });
                ui.add_space(8.0);
            }
            let (skill, wrong, retry) = (a.skill, a.right() < a.q.fields.len(), a.retry);
            let last = at + 1 == n;
            ui.horizontal(|ui| {
                let label = if last && (!wrong || retry) { "See results" } else { "Next question" };
                if primary(ui, label).clicked() || enter && was_done {
                    // something missed comes round once more before the end
                    if wrong && !retry {
                        if let Some(mut again) = Attempt::new(skill, fresh_seed()) {
                            again.retry = true;
                            s.items.push(again);
                        }
                    }
                    if s.at + 1 < s.items.len() {
                        s.at += 1;
                        s.focus = true;
                    } else {
                        s.summary = true;
                    }
                }
                if button(ui, "Another like this").clicked() {
                    if let Some(x) = Attempt::new(skill, fresh_seed()) {
                        s.items.insert(at + 1, x);
                        s.at += 1;
                        s.focus = true;
                    }
                }
            });
        }
        if leave {
            s.summary = true;
        }
        if log {
            self.log_attempt(at);
        }
    }

    fn test_view(&mut self, ui: &mut Ui) {
        let s = self.practice.as_mut().unwrap();
        let t = s.test.as_ref().unwrap();
        let finished = t.finished;
        let left = t.minutes as f32 * 60.0 - s.used;
        let n = s.items.len();
        let mut end = false;
        let mut leave = false;
        let (got, out) = s.marks();
        split(ui, 200.0, |ui| {
            title(ui, &s.title);
            muted(ui, &if finished { format!("{} out of {out}", tidy(got)) } else { format!("{n} questions, {out} marks") });
        }, |ui| {
            if finished {
                if small(ui, "Close").clicked() {
                    leave = true;
                }
            } else {
                if small(ui, "Finish test").clicked() {
                    end = true;
                }
                let late = left < 0.0;
                let l = left.abs() as u32;
                let col = if late { pal(ui).bad } else { pal(ui).text };
                ui.label(RichText::new(format!("{}{}:{:02}", if late { "+" } else { "" }, l / 60, l % 60)).size(18.0).color(col));
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(500));
            }
        });
        if left < 0.0 && !finished {
            note(ui, pal(ui).warn, "Time is up. Finish the test, or carry on to see how long you need.");
        }
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
            for i in 0..n {
                let a = &s.items[i];
                let filled = a.typed.iter().all(|t| !t.is_empty());
                let mark = if finished { if a.right() == a.q.fields.len() { " ✔" } else { " ✖" } } else if filled { " •" } else { "" };
                if chip(ui, i == s.at, &format!("{}{mark}", i + 1)).clicked() {
                    s.at = i;
                    s.focus = true;
                }
            }
        });
        ui.add_space(4.0);
        let at = s.at;
        let focus = std::mem::take(&mut s.focus);
        let a = &mut s.items[at];
        panel(ui, |ui| question(ui, a, (at as u64, "test"), focus, !finished));
        if finished {
            solution(ui, a);
        }
        let enter = ui.input(|i| i.key_pressed(Key::Enter));
        ui.horizontal(|ui| {
            if at > 0 && button(ui, "Previous").clicked() {
                s.at -= 1;
                s.focus = true;
            }
            if at + 1 < n && (button(ui, "Next").clicked() || enter) {
                s.at += 1;
                s.focus = true;
            }
        });
        if end {
            s.finish_test();
            for i in 0..n {
                self.log_attempt(i);
            }
        }
        if leave {
            self.leave_session();
        }
    }

    fn leave_session(&mut self) {
        if let Some(s) = self.practice.take() {
            self.page = s.back;
        }
    }

    fn summary(&mut self, ui: &mut Ui) {
        let s = self.practice.as_mut().unwrap();
        let done: Vec<&Attempt> = s.items.iter().filter(|a| a.done).collect();
        title(ui, "Results");
        let mut again = None;
        let mut resume = false;
        let mut close = false;
        if done.is_empty() {
            ui.label("Nothing answered this time.");
        } else {
            let got: f32 = done.iter().map(|a| a.got).sum();
            let out: u32 = done.iter().map(|a| a.q.marks).sum();
            ui.label(format!("{} of {out} marks on {} questions, in {} min.", tidy(got), done.len(), (s.used / 60.0).ceil()));
            ui.add_space(8.0);
            panel(ui, |ui| {
                for (i, a) in done.iter().enumerate() {
                    if i > 0 {
                        rule(ui);
                    }
                    let full = a.right() == a.q.fields.len();
                    split(ui, 230.0, |ui| {
                        ui.label(questions::skill(a.skill).map_or("", |s| s.name));
                        subject_line(ui, a.topic().subject, a.topic().name);
                    }, |ui| {
                        if small(ui, "More of these").clicked() {
                            again = Some(a.skill);
                        }
                        let p = pal(ui);
                        ui.label(RichText::new(format!("{} / {}", tidy(a.got), a.q.marks)).color(if full { p.good } else { p.bad }));
                    });
                }
            });
        }
        ui.horizontal(|ui| {
            if primary(ui, "Done").clicked() {
                close = true;
            }
            if s.items.iter().any(|a| !a.done) && button(ui, "Carry on").clicked() {
                resume = true;
            }
        });
        if resume {
            s.summary = false;
            s.focus = true;
            s.at = s.items.iter().position(|a| !a.done).unwrap_or(0);
        }
        if let Some(k) = again {
            let back = s.back;
            self.start(questions::skill(k).map_or("Practice", |s| s.name), &[k; 5], back);
        } else if close {
            self.leave_session();
        }
    }

    pub fn start(&mut self, title: &str, skills: &[&'static str], back: Page) {
        self.practice = Some(Session::new(title, skills, back));
        self.page = Page::Practice;
    }

    pub fn practice_page(&mut self, ui: &mut Ui) {
        if self.practice.is_some() {
            return self.session_page(ui);
        }
        title(ui, "Practice");
        ui.label("Every question is new, with a full worked solution. Mixing topics feels harder but sticks better.");
        ui.add_space(8.0);
        subject_chips(ui, &mut self.subject);
        ui.add_space(6.0);
        let now = today();
        let mut go: Option<(String, Vec<&'static str>)> = None;
        ui.horizontal(|ui| {
            for n in [5, 10, 20] {
                let text = format!("{n} mixed questions");
                if if n == 10 { primary(ui, &text) } else { button(ui, &text) }.clicked() {
                    go = Some(("Mixed practice".into(), self.mixed(n, now)));
                }
            }
        });
        ui.add_space(4.0);
        ui.add(TextEdit::singleline(&mut self.search).hint_text("Find a topic or skill").desired_width(300.0).margin(vec2(10.0, 8.0)));
        let find = self.search.to_lowercase();
        for sub in Subject::ALL.into_iter().filter(|s| self.subject.is_none_or(|x| x == *s)) {
            let mut first = true;
            for t in syllabus::TOPICS.iter().filter(|t| t.subject == sub) {
                let hit = t.name.to_lowercase().contains(&find);
                let skills: Vec<_> = questions::all().iter().filter(|s| s.topic == t.id && (hit || s.name.to_lowercase().contains(&find))).collect();
                if skills.is_empty() {
                    continue;
                }
                if std::mem::take(&mut first) {
                    heading(ui, sub.name());
                }
                panel(ui, |ui| {
                    split(ui, 150.0, |ui| {
                        row(ui, |ui| {
                            dot(ui, sub);
                            strong(ui, t.name);
                        });
                    }, |ui| {
                        if small(ui, "Practise all").clicked() {
                            let mut v: Vec<_> = skills.iter().map(|s| s.id).collect();
                            while v.len() < 5 {
                                v.push(v[v.len() % skills.len()]);
                            }
                            go = Some((t.name.into(), v));
                        }
                    });
                    for s in &skills {
                        let v = self.store.state.strength(&skill_key(s.id), now);
                        split(ui, 200.0, |ui| {
                            ui.add_space(5.0);
                            ui.label(s.name);
                        }, |ui| {
                            if small(ui, "Practise").clicked() {
                                go = Some((s.name.into(), vec![s.id; 5]));
                            }
                            meter(ui, v, 80.0, subject_color(ui, sub), &format!("Memory strength {:.0}%", v * 100.0));
                        });
                    }
                });
            }
        }
        if let Some((name, skills)) = go {
            self.start(&name, &skills, Page::Practice);
        }
    }

    /// A mixed set, topped up with anything taught if little is due.
    pub fn mixed(&self, n: usize, now: chrono::NaiveDate) -> Vec<&'static str> {
        let mut v = self.store.state.practice_set(n, self.subject, now);
        if v.len() < n {
            let mut r = crate::rng::Rng::new(fresh_seed());
            let mut rest: Vec<&'static str> = questions::all()
                .iter()
                .filter(|s| self.store.state.taught(s.topic) && !v.contains(&s.id))
                .filter(|s| self.subject.is_none_or(|x| syllabus::topic(s.topic).is_some_and(|t| t.subject == x)))
                .map(|s| s.id)
                .collect();
            r.shuffle(&mut rest);
            v.extend(rest.into_iter().take(n - v.len()));
        }
        v
    }

    pub fn test_page(&mut self, ui: &mut Ui) {
        title(ui, "Timed test");
        ui.label("Exam pace, no hints, and marks only at the end. Each paper’s real marks-per-minute rate sets the clock.");
        heading(ui, "Paper");
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
            for p in syllabus::PAPERS {
                if chip(ui, self.test_paper == p.id, &format!("{} · {}", p.subject.name(), p.name)).clicked() {
                    self.test_paper = p.id;
                }
            }
        });
        heading(ui, "Length");
        chips(ui, &mut self.test_minutes, &[(15, "15 minutes"), (30, "30 minutes"), (45, "45 minutes"), (60, "1 hour")]);
        ui.add_space(14.0);
        if primary(ui, "Start test").clicked() {
            self.begin_test();
        }
        ui.add_space(14.0);
        muted(ui, "These are short calculation and reasoning questions, so use real past papers as well for long and essay questions.");
    }

    pub fn begin_test(&mut self) {
        let Some(p) = syllabus::paper(self.test_paper) else { return };
        let mut r = crate::rng::Rng::new(fresh_seed());
        let mut pool: Vec<&'static str> = questions::all()
            .iter()
            .filter(|s| self.store.state.taught(s.topic) && syllabus::topic(s.topic).is_some_and(|t| t.papers.contains(&p.id)))
            .map(|s| s.id)
            .collect();
        if pool.is_empty() {
            self.store.notice = Some("Every topic on that paper is set to “Not taught yet” on the Topics page.".into());
            return;
        }
        r.shuffle(&mut pool);
        let target = (self.test_minutes * p.marks) as f32 / p.minutes as f32;
        let mut chosen = vec![];
        let mut marks = 0.0;
        for i in 0..200 {
            let id = pool[i % pool.len()];
            marks += questions::skill(id).map_or(0, |s| s.question(1).marks) as f32;
            chosen.push(id);
            if marks >= target {
                break;
            }
        }
        let mut s = Session::new(p.name, &chosen, Page::Test);
        s.test = Some(Test { minutes: self.test_minutes, finished: false });
        self.practice = Some(s);
        self.page = Page::Practice;
    }
}

pub fn tidy(v: f32) -> String {
    let v = (v * 10.0).round() / 10.0;
    if v.fract() == 0.0 { format!("{v:.0}") } else { format!("{v:.1}") }
}

fn question(ui: &mut Ui, a: &mut Attempt, id: (u64, &str), focus: bool, quiet: bool) {
    let name = questions::skill(a.skill).map_or("", |s| s.name);
    // in a test, naming the skill would give the method away
    split(ui, 90.0, |ui| subject_line(ui, a.topic().subject, if quiet { "" } else { name }), |ui| {
        muted(ui, &format!("{} mark{}", a.q.marks, if a.q.marks == 1 { "" } else { "s" }));
    });
    ui.add_space(6.0);
    Rich::new(&a.q.text).size(18.0).show(ui);
    for f in &a.q.figures {
        figure(ui, f);
    }
    ui.add_space(6.0);
    let locked = a.done;
    let (skill, seed) = (a.skill, a.seed);
    let boxes = |i: usize| egui::Id::unique((skill, seed, id, i));
    for (i, f) in a.q.fields.iter().enumerate() {
        let right = a.verdicts[i] == Some(Verdict::Right);
        ui.add_space(6.0);
        if let Answer::Choice { options, correct } = &f.answer {
            if !f.label.is_empty() {
                Rich::new(&f.label).show(ui);
            }
            for (k, o) in options.iter().enumerate() {
                let on = a.typed[i] == k.to_string();
                let p = pal(ui);
                let color = if locked && k == *correct { p.good } else if a.verdicts[i].is_some() && on && !right { p.bad } else { p.accent };
                if option(ui, o, on || locked && k == *correct, color, !locked).clicked() && !locked {
                    a.typed[i] = k.to_string();
                    a.verdicts[i] = None;
                }
            }
        } else {
            let edited = field(ui, f, &mut a.typed[i], boxes(i), focus && i == 0, locked, right);
            if edited {
                a.verdicts[i] = None;
            }
        }
        match &a.verdicts[i] {
            Some(Verdict::Wrong(m)) => {
                let col = pal(ui).bad;
                let end = if locked { "" } else { " Try once more." };
                Rich::new(&format!("Not right. {m}{end}")).size(15.0).color(col).show(ui);
            }
            Some(Verdict::Unread(m)) if !locked => {
                let col = pal(ui).warn;
                Rich::new(m).size(15.0).color(col).show(ui);
            }
            Some(Verdict::Right) => {
                let col = pal(ui).good;
                Rich::new("Correct").size(15.0).color(col).show(ui);
            }
            _ => {}
        }
    }
    if !locked {
        keys(ui, a, boxes);
    }
}

/// Symbol keys for whichever maths box was used last.
fn keys(ui: &mut Ui, a: &mut Attempt, boxes: impl Fn(usize) -> egui::Id) {
    let maths = |i: &usize| matches!(a.q.fields[*i].answer, Answer::Num { .. } | Answer::List { .. } | Answer::Expr { .. });
    let all: Vec<usize> = (0..a.q.fields.len()).filter(maths).collect();
    let Some(first) = all.first() else { return };
    let note = boxes(usize::MAX);
    if let Some(i) = all.iter().find(|i| ui.memory(|m| m.has_focus(boxes(**i)))) {
        ui.data_mut(|d| d.insert_temp(note, *i));
    }
    let i = ui.data(|d| d.get_temp(note)).unwrap_or(*first);
    let set = if matches!(a.q.fields[i].answer, Answer::Expr { .. }) { keypad::ALGEBRA } else { keypad::NUMBER };
    ui.add_space(8.0);
    if keypad::show(ui, set, boxes(i), &mut a.typed[i]) {
        a.verdicts[i] = None;
    }
    muted(ui, "Or type sqrt, pi, x^2 and 3.2e-19.");
}

/// One line for typing an answer, showing how it has been understood.
fn field(ui: &mut Ui, f: &Field, typed: &mut String, id: egui::Id, focus: bool, locked: bool, right: bool) -> bool {
    let mut edited = false;
    let mut under = None;
    ui.horizontal(|ui| {
        let w = ui.available_width();
        if !f.label.is_empty() {
            beside(ui, &f.label, 16.0, pal(ui).text, w * 0.5);
        }
        let wide = !matches!(f.answer, Answer::Num { .. });
        let r = ui.add_enabled(
            !locked,
            TextEdit::singleline(typed)
                .id(id)
                .font(FontId::proportional(18.0))
                .desired_width(if wide { 300.0 } else { 180.0 })
                .margin(vec2(10.0, 7.0)),
        );
        edited = r.changed();
        if edited && matches!(f.answer, Answer::Num { .. } | Answer::List { .. } | Answer::Expr { .. }) {
            keypad::symbols(ui.ctx(), r.id, typed);
        }
        if focus && !locked {
            r.request_focus();
        }
        if !f.unit.is_empty() {
            beside(ui, &f.unit, 16.0, pal(ui).text, 200.0);
        }
        let plain = typed.chars().all(|c| c.is_ascii_digit() || ".- ".contains(c));
        if !plain && !right && matches!(f.answer, Answer::Num { .. } | Answer::List { .. } | Answer::Expr { .. }) {
            let parts = typed.split([',', ';']).filter(|t| !t.trim().is_empty()).map(|t| expr::parse(t.split_once('=').map_or(t, |(_, r)| r)));
            if let Ok(e) = parts.collect::<Result<Vec<_>, _>>() {
                let shown = format!("${}$", e.iter().map(|e| e.latex()).collect::<Vec<_>>().join(r",\; "));
                let col = pal(ui).muted;
                if ui.available_width() > 170.0 {
                    beside(ui, &shown, 20.0, col, ui.available_width());
                } else {
                    under = Some(shown);
                }
            }
        }
    });
    // no room beside the box
    if let Some(s) = under {
        let col = pal(ui).muted;
        Rich::new(&s).size(20.0).color(col).show(ui);
    }
    edited
}

fn option(ui: &mut Ui, text: &str, on: bool, color: egui::Color32, live: bool) -> egui::Response {
    let p = pal(ui);
    let w = ui.available_width().min(620.0);
    let s = Rich::new(text).measure(ui.ctx(), w - 52.0);
    let (rect, r) = ui.allocate_exact_size(vec2(w, s.y + 18.0), if live { egui::Sense::click() } else { egui::Sense::hover() });
    let label = text.to_owned();
    r.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, live, on, &label));
    let fill = if on { mix(p.surface, color, 0.13) } else if live && r.hovered() { mix(p.surface, p.muted, 0.08) } else { p.surface };
    let edge = if on || r.has_focus() { color } else { p.line };
    ui.painter().rect(rect, 6.0, fill, egui::Stroke::new(1.0, edge), egui::StrokeKind::Inside);
    let c = egui::pos2(rect.left() + 20.0, rect.center().y);
    ui.painter().circle_stroke(c, 7.0, egui::Stroke::new(1.5, if on { color } else { p.muted }));
    if on {
        ui.painter().circle_filled(c, 4.0, color);
    }
    Rich::new(text).paint(ui, egui::pos2(rect.left() + 38.0, rect.center().y - s.y / 2.0), w - 52.0);
    if live { r.on_hover_cursor(egui::CursorIcon::PointingHand) } else { r }
}

pub fn solution(ui: &mut Ui, a: &Attempt) {
    worked(ui, &a.q, a.right() == a.q.fields.len());
}

pub fn worked(ui: &mut Ui, q: &Question, all_right: bool) {
    panel(ui, |ui| {
        strong(ui, if all_right { "Correct. Worked solution" } else { "Worked solution" });
        ui.add_space(4.0);
        for s in &q.steps {
            Rich::new(s).show(ui);
            ui.add_space(3.0);
        }
        ui.add_space(6.0);
        let answers: Vec<String> = q
            .fields
            .iter()
            .map(|f| format!("{}{}{}{}", f.label, if f.label.is_empty() { "" } else { ": " }, f.shown, if f.unit.is_empty() { String::new() } else { format!(" {}", f.unit) }))
            .collect();
        let good = pal(ui).good;
        note(ui, good, &format!("**Answer**\n{}", answers.join("\n")));
    });
}
