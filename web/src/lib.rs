//! The phone app's engine. The page sends JSON requests to `call` and draws the
//! JSON it gets back; everything about marking and progress happens here.

#![allow(dead_code)]

#[path = "../../src/calc/mod.rs"]
mod calc;
#[path = "../../src/content.rs"]
mod content;
#[path = "../../src/expr.rs"]
mod expr;
#[path = "../../src/fmt.rs"]
mod fmt;
#[path = "../../src/fsrs.rs"]
mod fsrs;
#[path = "../../src/grades.rs"]
mod grades;
mod html;
#[path = "../../src/merge.rs"]
mod merge;
#[path = "../../src/model.rs"]
mod model;
#[path = "../../src/mol.rs"]
mod mol;
#[path = "../../src/books.rs"]
mod books;
#[path = "../../src/papers.rs"]
mod papers;
#[path = "../../src/questions/mod.rs"]
mod questions;
#[path = "../../src/reference.rs"]
mod reference;
#[path = "../../src/rng.rs"]
mod rng;
#[path = "../../src/session.rs"]
mod session;
#[path = "../../src/state.rs"]
mod state;
#[path = "../../src/syllabus.rs"]
mod syllabus;
#[path = "../../src/tex.rs"]
mod tex;
mod textbook;

mod extras;
mod code;
mod data;
mod lab;
mod lines;
mod plan;
use calc::apps::{Calc, KEYS, Row};
use calc::edit::{Editor, Kind};
use chrono::NaiveDate;
use html::{inline, math, rich};
use model::{Answer, Verdict};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use session::{Attempt, CardRun, GRADES};
use state::{Level, State};
use std::cell::RefCell;
use std::collections::BTreeMap;
use syllabus::{PAPERS, Subject, TOPICS};

#[derive(Default)]
struct App {
    st: State,
    today: NaiveDate,
    seed: u64,
    run: Vec<Attempt>,
    at: usize,
    title: String,
    /// Every maths entry on the page, by name: answers are f0, f1… and working is w0, w1…
    entries: BTreeMap<String, Editor>,
    cards: Option<CardRun>,
    /// A quick session that's been planned: its cards, then its questions.
    quick: (Vec<state::Card>, Vec<Attempt>),
    calc: Calc,
}

/// Enough to rebuild a set of questions if the phone closes the app part-way.
#[derive(Serialize, Deserialize)]
struct Kept {
    skill: String,
    seed: u64,
    typed: Vec<String>,
    tries: u32,
    hints: usize,
    done: bool,
    got: f32,
    secs: f32,
}

thread_local! {
    static APP: RefCell<App> = RefCell::default();
    static OUT: RefCell<Vec<u8>> = const { RefCell::new(vec![]) };
}

#[unsafe(no_mangle)]
pub extern "C" fn alloc(len: usize) -> *mut u8 {
    let mut v = Vec::<u8>::with_capacity(len);
    let p = v.as_mut_ptr();
    std::mem::forget(v);
    p
}

/// # Safety
/// `ptr` must come from `alloc(len)`, filled with `len` bytes, and is freed here.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn call(ptr: *mut u8, len: usize) -> *const u8 {
    let req = unsafe { Vec::from_raw_parts(ptr, len, len) };
    let reply = handle(&req).to_string().into_bytes();
    OUT.with_borrow_mut(|o| {
        *o = reply;
        o.as_ptr()
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn reply_len() -> usize {
    OUT.with_borrow(Vec::len)
}

pub fn handle(req: &[u8]) -> Value {
    let Ok(r) = serde_json::from_slice::<Value>(req) else { return json!({"error": "bad request"}) };
    APP.with_borrow_mut(|a| a.handle(&r))
}

fn text<'a>(r: &'a Value, k: &str) -> &'a str {
    r[k].as_str().unwrap_or("")
}
fn index(r: &Value, k: &str) -> usize {
    r[k].as_u64().unwrap_or(0) as usize
}
fn subject(r: &Value) -> Option<Subject> {
    r["subject"].as_u64().and_then(|i| Subject::all().get(i as usize).copied())
}

impl App {
    fn next_seed(&mut self) -> u64 {
        self.seed += 7919;
        self.seed
    }

    fn handle(&mut self, r: &Value) -> Value {
        match text(r, "op") {
            "version" => json!(concat!(env!("CARGO_PKG_VERSION"), "a")),
            "start" => {
                self.today = text(r, "today").parse().unwrap_or_default();
                self.seed = r["seed"].as_u64().unwrap_or(1);
                if let Some(s) = r["state"].as_str() {
                    match serde_json::from_str(s) {
                        Ok(s) => self.st = s,
                        Err(e) => return json!({"error": format!("Your progress couldn’t be read: {e}")}),
                    }
                }
                if let Ok(kept) = serde_json::from_value::<Vec<Kept>>(r["run"].clone()) {
                    self.restore(kept, index(r, "at"), text(r, "title"));
                }
                json!({"running": !self.run.is_empty()})
            }
            "day" => {
                self.today = text(r, "today").parse().unwrap_or(self.today);
                json!({})
            }
            "state" => json!(serde_json::to_string(&self.st).unwrap_or_default()),
            "today" => self.today_page(),
            "topics" => self.topics_page(),
            "level" => {
                let l = match index(r, "level") {
                    1 => Some(Level::Weak),
                    2 => Some(Level::Okay),
                    3 => Some(Level::Strong),
                    4 => Some(Level::NotTaught),
                    _ => None,
                };
                match l {
                    Some(l) => self.st.levels.insert(text(r, "topic").into(), l),
                    None => self.st.levels.remove(text(r, "topic")),
                };
                json!({})
            }
            "begin" => {
                let seed = self.next_seed();
                let skills = match text(r, "topic") {
                    "" => session::mixed(&self.st, index(r, "n").clamp(1, 40), subject(r), seed, self.today),
                    t => session::topic_set(t),
                };
                self.title = syllabus::topic(text(r, "topic")).map_or("Mixed practice".into(), |t| t.name.into());
                self.run = session::attempts(&skills, seed);
                self.go(0);
                self.question()
            }
            "question" => self.question(),
            "restore" => {
                let kept = serde_json::from_value::<Vec<Kept>>(r["run"].clone()).unwrap_or_default();
                self.restore(kept, index(r, "at"), text(r, "title"));
                self.question()
            }
            "go" => {
                self.go(index(r, "at"));
                self.question()
            }
            "end" => {
                self.run.clear();
                self.entries.clear();
                json!({})
            }
            "type" => {
                // typed with the phone's own keyboard, or a choice tapped
                if let Some(a) = self.run.get_mut(self.at)
                    && let Some(t) = a.typed.get_mut(index(r, "field"))
                    && !a.done
                {
                    *t = text(r, "text").into();
                }
                json!({})
            }
            "key" => self.key(text(r, "entry"), text(r, "key")),
            "entries" => json!(self.entries.iter().filter(|e| e.0.starts_with('w')).collect::<BTreeMap<_, _>>()),
            "working" => {
                self.entries.retain(|k, _| !k.starts_with('w'));
                if let Ok(m) = serde_json::from_value::<BTreeMap<String, Editor>>(r["lines"].clone()) {
                    self.entries.extend(m);
                }
                json!(self.entries.iter().filter(|e| e.0.starts_with('w')).map(|(k, e)| json!({"id": k, "math": math(&e.latex(false), false)})).collect::<Vec<_>>())
            }
            "drop" => {
                self.entries.remove(text(r, "entry"));
                json!({})
            }
            "copy" => {
                if let Some(e) = self.entries.get(text(r, "from")).cloned() {
                    self.entries.insert(text(r, "entry").into(), e);
                }
                self.key(text(r, "entry"), "end")
            }
            "lines" => {
                let ids: Vec<&str> = r["ids"].as_array().into_iter().flatten().filter_map(|x| x.as_str()).collect();
                let src: Vec<String> = ids.iter().map(|id| self.entries.get(*id).map(|e| e.linear()).unwrap_or_default()).collect();
                let given: Vec<usize> = r["given"].as_array().into_iter().flatten().filter_map(|x| ids.iter().position(|id| Some(*id) == x.as_str())).collect();
                lines::check(&src, &given)
            }
            "check" | "show" | "hint" => {
                let now = self.today;
                let Some(a) = self.run.get_mut(self.at).filter(|a| !a.done) else { return self.question() };
                a.secs = r["secs"].as_f64().unwrap_or(0.0) as f32;
                match text(r, "op") {
                    "check" => a.check(),
                    "show" => a.give_up(),
                    _ if a.more_hints() => a.hints += 1,
                    _ => {}
                }
                if a.done {
                    a.log(&mut self.st, now);
                }
                self.question()
            }
            "cards" => {
                let s = subject(r);
                let set = match r["topic"].as_str() {
                    Some(t) => self.st.deck(Some(t), None, self.today),
                    None if r["all"] == true => self.st.deck(None, s, self.today),
                    None => self.st.queue(s, self.today, r["more"].as_u64().unwrap_or(0) as usize),
                };
                self.cards = Some(CardRun::new(set));
                self.card()
            }
            "card" => self.card(),
            "deck" => {
                let all = self.st.all_cards();
                let mut n: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
                for c in &all {
                    let e = n.entry(c.topic.id).or_default();
                    e.0 += 1;
                    e.1 += self.st.items.contains_key(&state::card_key(&c.id)) as usize;
                }
                json!({
                    "daily": Subject::all().iter().map(|s| {
                        let q = self.st.card_queue(Some(*s), self.today);
                        let due = q.iter().filter(|c| self.st.items.contains_key(&state::card_key(&c.id))).count();
                        json!({"due": due, "new": q.len() - due})
                    }).collect::<Vec<_>>(),
                    "topics": TOPICS.iter().filter(|t| t.subject.studied()).filter_map(|t| n.get(t.id).map(|(a, b)| json!({"id": t.id, "name": t.name, "subject": t.subject.slot(), "n": a, "seen": b}))).collect::<Vec<_>>(),
                })
            }
            "flip" => {
                if let Some(c) = &mut self.cards {
                    c.shown = true;
                }
                self.card()
            }
            "grade" => {
                let g = GRADES[index(r, "grade").min(3)].0;
                if let Some(c) = &mut self.cards {
                    c.grade(&mut self.st, g, index(r, "secs") as u32, self.today);
                }
                self.card()
            }
            "ungrade" => {
                if let Some(c) = &mut self.cards {
                    c.undo(&mut self.st);
                }
                self.card()
            }
            "quick" => {
                let seed = self.next_seed();
                self.quick = extras::quick(&self.st, subject(r).unwrap_or(Subject::Maths), index(r, "minutes").clamp(5, 60) as u32, seed, self.today);
                json!({"cards": self.quick.0.len(), "questions": self.quick.1.len()})
            }
            "quickcards" => {
                self.cards = Some(CardRun::new(std::mem::take(&mut self.quick.0)));
                self.card()
            }
            "quickgo" => {
                self.title = "Quick session".into();
                self.run = std::mem::take(&mut self.quick.1);
                self.go(0);
                self.question()
            }
            "plan" => {
                let shelf = plan::Shelf { have: serde_json::from_value(r["have"].clone()).unwrap_or_default(), open: serde_json::from_value(r["open"].clone()).unwrap_or_default() };
                plan::page(&mut self.st, &shelf, self.today, r["again"] == true)
            }
            "planbrief" => plan::brief(&self.st, self.today),
            "plantick" => {
                plan::tick(&mut self.st, text(r, "kind"), text(r, "of"), index(r, "subject"), r["on"] == true);
                json!({})
            }
            "labs" => lab::list(),
            "lab" => lab::open(text(r, "id")),
            "labframe" => lab::frame(text(r, "id"), &r["v"], r["t"].as_f64().unwrap_or(0.0)),
            "labread" => {
                let seed = self.next_seed();
                lab::reading(text(r, "id"), &r["v"], r["t"].as_f64().unwrap_or(0.0), seed)
            }
            "labgraph" => lab::graph(text(r, "id"), &r["v"], &r["rows"]),
            "whys" => plan::reasons(&self.st, subject(r).unwrap_or(Subject::Maths), self.today),
            // the reasons given so far for the parts of one question or paper
            "whyof" => json!(self.st.why.range(text(r, "key").to_string()..).take_while(|(k, _)| k.starts_with(text(r, "key"))).map(|(k, w)| (k.clone(), w.reason.clone())).collect::<BTreeMap<_, _>>()),
            "why" => {
                let (key, lost) = (text(r, "key").to_string(), r["lost"].as_f64().unwrap_or(0.0) as f32);
                let known = state::REASONS.iter().any(|x| x.0 == text(r, "reason"));
                if lost <= 0.0 || (r["reason"].is_string() && !known) {
                    self.st.why.remove(&key);
                } else if known {
                    let past = papers::find(text(r, "paper"));
                    let topics: Vec<String> = match past {
                        Some(p) => p.topics(text(r, "label")).into_iter().map(String::from).collect(),
                        None => syllabus::topic(text(r, "topic")).map(|t| t.id.to_string()).into_iter().collect(),
                    };
                    self.st.why.insert(key, state::Why { day: self.today, reason: text(r, "reason").into(), lost, exam: past.map_or(String::new(), |p| p.exam().into()), topics });
                } else if let Some(w) = self.st.why.get_mut(&key) {
                    w.lost = lost;
                }
                json!({})
            }
            "week" => extras::week(&self.st, self.today),
            "search" => extras::search(&self.st, text(r, "text")),
            "bookmarks" => extras::bookmarks(&self.st),
            "mark" => {
                let k = text(r, "key").to_string();
                if self.st.marks.remove(&k).is_none() && !k.is_empty() {
                    self.st.marks.insert(k, self.today);
                }
                json!({})
            }
            "marks" => json!(self.st.marks.keys().collect::<Vec<_>>()),
            "calc" => {
                if let Ok(c) = serde_json::from_value(r["saved"].clone()) {
                    self.calc = c;
                }
                if let Some(k) = r["press"].as_str() {
                    self.calc.press(k);
                }
                if let Some(t) = r["tap"].as_str() {
                    self.calc.tap(t);
                }
                let off = std::mem::take(&mut self.calc.off);
                let mut c = self.calculator();
                c["off"] = json!(off);
                c
            }
            "keys" => json!(KEYS.iter().map(|r| r.iter().map(|k| json!([k.id, k.label, k.shift_label, k.alpha])).collect::<Vec<_>>()).collect::<Vec<_>>()),
            "useAnswer" => {
                if let Some(e) = self.calc.answer() {
                    let to = self.entries.entry(text(r, "entry").into()).or_default();
                    to.paste(e.row);
                }
                self.key(text(r, "entry"), "")
            }
            // swaps Physics for Chemistry, or back
            "alfie" => {
                syllabus::set_alfie(r["on"] == true);
                json!({})
            }
            "papers" => self.papers_page(subject(r)),
            "paper" => paper(text(r, "id")),
            "official" => {
                let (key, sections) = match subject(r) {
                    Some(Subject::Physics) => (BOOKS[1].0, books::PHYSICS),
                    Some(Subject::Chemistry) => (BOOKS[2].0, books::CHEMISTRY),
                    _ => (BOOKS[0].0, books::MATHS),
                };
                json!({"key": key, "pages": books::pages(key), "sections": sections.iter().map(|s| json!({"name": s.0, "page": s.1, "topics": s.2})).collect::<Vec<_>>()})
            }
            "which" => json!(papers::recognise(text(r, "name")).or_else(|| book_file(text(r, "name")))),
            "score" => {
                if let Some(p) = papers::find(text(r, "id")) {
                    let new = state::Score {
                        paper: p.exam().into(),
                        series: if p.exam() == p.paper { p.when() } else { format!("{} ({})", p.when(), p.name()) },
                        day: self.today,
                        marks: index(r, "marks") as u32,
                        out_of: index(r, "outOf") as u32,
                        lost_on: text(r, "lost").into(),
                        id: p.id(),
                        parts: serde_json::from_value(r["parts"].clone()).unwrap_or_default(),
                        mock: r["mock"] == true,
                    };
                    // marking a finished paper again corrects its score instead of adding another
                    let old = self.st.scores.iter().rposition(|s| s.paper == new.paper && s.series == new.series);
                    match old.filter(|_| r["again"] == true) {
                        Some(i) => self.st.scores[i] = state::Score { day: self.st.scores[i].day, ..new },
                        None => self.st.scores.push(new),
                    }
                }
                json!({})
            }
            "scores" => self.scores(subject(r)),
            "result" => match self.st.scores.iter().rev().find(|s| s.sat().is_some_and(|p| p.id() == text(r, "id"))) {
                Some(s) => self.result(s),
                None => json!({"error": "That paper hasn’t been marked"}),
            },
            "mock" => {
                // a paper that hasn't been sat, from the exam sat least so far
                let done = |id: &str| self.st.scores.iter().filter(|s| s.sat().is_some_and(|p| p.id() == id)).count();
                let sat = |exam: &str| self.st.scores.iter().filter(|s| s.paper == exam).count();
                let have: Vec<String> = serde_json::from_value(r["have"].clone()).unwrap_or_default();
                let best = papers::all().iter().filter(|p| Some(p.subject()) == subject(r) && have.contains(&p.id())).min_by_key(|p| (done(&p.id()), sat(p.exam()), std::cmp::Reverse(p.series)));
                json!({"id": best.map(|p| p.id())})
            }
            "next" => json!(session::next_up(&self.st, subject(r).unwrap_or(Subject::Maths), self.today, 4).iter().map(|n| json!({
                "id": n.topic.id, "name": n.topic.name, "why": n.why,
                "questions": questions::all().iter().any(|q| q.topic == n.topic.id), "cards": content::cards().iter().any(|c| c.topic.id == n.topic.id),
            })).collect::<Vec<_>>()),
            "waiting" => json!({
                "due": session::come_back(&self.st, subject(r), self.today).len(),
                "all": self.st.mistakes.iter().filter(|m| !m.fixed && questions::skill(&m.skill).and_then(|s| syllabus::topic(s.topic)).is_some_and(|t| subject(r).map_or(t.subject.studied(), |s| s == t.subject))).count(),
            }),
            "pile" => {
                self.title = "Mistakes".into();
                self.run = session::come_back(&self.st, subject(r), self.today).into_iter().take(10).filter_map(|(s, seed)| Attempt::new(s, seed)).collect();
                self.go(0);
                self.question()
            }
            "merge" => {
                // unreadable progress must never replace good progress
                let Ok(theirs) = serde_json::from_str::<State>(text(r, "theirs")) else { return json!({"error": "The progress stored on GitHub couldn’t be read, so nothing was changed"}) };
                let base = r["base"].as_str().and_then(|b| serde_json::from_str::<State>(b).ok());
                let string = |s: &State| serde_json::to_string(s).unwrap_or_default();
                let new = merge::merge(&self.st, &theirs, base.as_ref());
                let state = string(&new);
                let out = json!({"changed": state != string(&self.st), "send": state != string(&theirs), "state": state});
                self.st = new;
                out
            }
            "tests" => json!(PAPERS.iter().filter(|p| p.subject.studied()).map(|p| json!({"id": p.id, "name": p.name, "subject": p.subject.slot(), "marks": p.marks, "minutes": p.minutes})).collect::<Vec<_>>()),
            "test" => {
                let seed = self.next_seed();
                let minutes = index(r, "minutes").clamp(10, 180) as u32;
                let Some(skills) = session::test_set(&self.st, text(r, "paper"), minutes, seed) else {
                    return json!({"error": "You’ve marked every topic in this paper as not taught"});
                };
                self.title = format!("{} test", syllabus::paper(text(r, "paper")).map_or("Timed", |p| p.name));
                self.run = session::attempts(&skills, seed);
                self.go(0);
                self.question()
            }
            "handin" => {
                let now = self.today;
                // the time is shared out, as only the whole test is timed
                let each = r["secs"].as_f64().unwrap_or(0.0) as f32 / self.run.len().max(1) as f32;
                for a in self.run.iter_mut().filter(|a| !a.done) {
                    a.secs = each;
                    a.finish_in_test();
                    a.log(&mut self.st, now);
                }
                self.go(0);
                self.question()
            }
            "written" => {
                let id = text(r, "id");
                let w = if id.is_empty() { session::next_written(&self.st, subject(r), self.today) } else { content::written().iter().find(|w| w.id == id) };
                let Some(w) = w else { return json!({"none": true}) };
                json!({"id": w.id, "topic": w.topic.name, "topicId": w.topic.id, "subject": w.topic.subject.slot(), "calculator": w.topic.subject.calculator(),
                    "marks": w.marks, "text": rich(&w.text), "points": w.points.iter().map(|p| rich(p)).collect::<Vec<_>>()})
            }
            "logWritten" => {
                if let Some(w) = content::written().iter().find(|w| w.id == text(r, "id")) {
                    session::log_written(&mut self.st, w, index(r, "got").min(w.marks as usize), index(r, "secs") as u32, self.today);
                }
                json!({})
            }
            "mistakes" => {
                let mut list: Vec<_> = self.st.mistakes.iter().filter(|m| !m.fixed).collect();
                list.sort_by_key(|m| m.due());
                json!(list.into_iter().filter_map(|m| {
                    let a = Attempt::new(&m.skill, m.seed)?;
                    let t = a.topic();
                    let when = match (m.due() - self.today).num_days() {
                        ..=0 => "Ready to try again".into(),
                        1 => "Back tomorrow".into(),
                        n => format!("Back in {n} days"),
                    };
                    subject(r).is_none_or(|s| s == t.subject).then(|| json!({"skill": a.skill, "seed": m.seed.to_string(), "name": a.name(), "subject": t.subject.slot(), "when": when, "day": m.day.format("%-d %B").to_string(), "note": m.note}))
                }).take(40).collect::<Vec<_>>())
            }
            "note" => {
                if let Some(m) = self.st.mistakes.iter_mut().find(|m| m.skill == text(r, "skill") && m.seed.to_string() == text(r, "seed")) {
                    m.note = text(r, "text").into();
                }
                json!({})
            }
            "retry" => {
                self.title = "Try again".into();
                self.run = Attempt::new(text(r, "skill"), text(r, "seed").parse().unwrap_or(1)).into_iter().collect();
                self.go(0);
                self.question()
            }
            "exams" => {
                if let Ok(d) = text(r, "date").parse() {
                    self.st.dates.insert(text(r, "id").into(), d);
                }
                json!(PAPERS.iter().filter(|p| p.subject.studied()).map(|p| json!({"id": p.id, "name": p.name, "subject": p.subject.slot(), "date": self.st.exam(p.id).to_string()})).collect::<Vec<_>>())
            }
            "addCard" => {
                let (front, back) = (text(r, "front").trim(), text(r, "back").trim());
                if front.is_empty() || back.is_empty() || syllabus::topic(text(r, "topic")).is_none() {
                    return json!({"error": "Fill in both sides"});
                }
                let id = format!("own{}", self.next_seed());
                self.st.cards.push(state::OwnCard { id, topic: text(r, "topic").into(), front: front.into(), back: back.into() });
                json!({})
            }
            "book" => book(index(r, "subject")),
            "chapters" => json!(textbook::chapters().iter().filter_map(|c| syllabus::topic(c.topic).filter(|t| t.subject.studied()).map(|t| json!({"id": t.id, "name": t.name, "covers": t.covers, "subject": t.subject.slot(), "paper": syllabus::paper(t.papers[0]).map(|p| p.name), "sections": c.sections.iter().map(|s| s.name).collect::<Vec<_>>()}))).collect::<Vec<_>>()),
            "chapter" => textbook::chapter(text(r, "id")).map_or(Value::Null, |c| json!({"id": c.topic, "name": syllabus::topic(c.topic).map(|t| t.name), "sections": c.sections.iter().map(|s| json!({"name": s.name, "html": textbook::html(s)})).collect::<Vec<_>>()})),
            "find" => json!(textbook::find(text(r, "text")).iter().filter_map(|(id, n, line)| {
                if let Some(g) = textbook::guide(id) { return Some(json!({"id": id, "at": n, "chapter": if g.number() > 0 { format!("{}: {}", g.place(), g.name) } else { g.name.into() }, "subject": g.slot(), "name": g.sections[*n].name, "line": line, "guide": true})) }
                let c = textbook::chapter(id)?; let t = syllabus::topic(id)?; Some(json!({"id": id, "at": n, "chapter": t.name, "subject": t.subject.slot(), "name": c.sections[*n].name, "line": line})) }).collect::<Vec<_>>()),
            "guides" => json!(textbook::guides().iter().map(|g| json!({"id": g.id, "name": g.name, "subject": g.slot(), "number": g.number(), "labs": g.labs})).collect::<Vec<_>>()),
            "guide" => textbook::guide(text(r, "id")).map_or(Value::Null, |g| json!({"id": g.id, "name": g.name, "subject": g.slot(), "number": g.number(), "place": g.place(), "labs": g.labs.iter().filter_map(|l| lab::find(l)).map(|l| json!({"id": l.id, "name": l.name})).collect::<Vec<_>>(), "sections": g.sections.iter().map(|s| json!({"name": s.name, "html": textbook::html(s)})).collect::<Vec<_>>()})),
            "ldsload" => data::load(text(r, "file")),
            "ldsabout" => data::about(),
            "ldslook" => data::look(r),
            "ldsask" => { let q = data::ask(self.next_seed()); if q["say"].is_string() { json!({"say": html::rich(q["say"].as_str().unwrap_or("")), "why": html::rich(q["why"].as_str().unwrap_or("")), "key": q["key"], "tol": q["tol"], "unit": q["unit"]}) } else { q } }
            "tasks" => code::tasks::list(text(r, "lang"), &|id| self.st.tasks.contains(id)),
            "task" => code::tasks::open(text(r, "id")),
            "taskcheck" => {
                let c = code::tasks::check(text(r, "id"), text(r, "src"));
                if c["ok"] == true { self.st.tasks.insert(text(r, "id").to_string()); }
                c
            }
            "erlrun" => {
                let i: Vec<String> = serde_json::from_value(r["in"].clone()).unwrap_or_default();
                let o = code::erl::run(text(r, "src"), &i, r["seed"].as_u64().unwrap_or(1));
                json!({"out": o.lines, "asks": o.asks, "bad": o.bad.map(|b| json!({"line": b.line, "say": b.say})), "files": o.files, "trace": o.trace.iter().map(|s| json!([s.line, s.set, s.out])).collect::<Vec<_>>()})
            }
            "lmcrun" => {
                let i: Vec<i64> = serde_json::from_value(r["in"].clone()).unwrap_or_default();
                let o = code::lmc::run(text(r, "src"), &i);
                json!({"lines": o.lines.iter().map(|l| json!({"at": l.at, "label": l.label, "code": l.code, "value": l.value, "to": l.to})).collect::<Vec<_>>(), "memory": o.memory, "names": o.names, "asks": o.asks, "bad": o.bad.map(|b| json!({"line": b.0, "say": b.1})),
                    "steps": o.steps.iter().map(|s| json!({"at": s.at, "acc": s.acc, "store": s.store, "out": s.out, "took": s.took, "next": s.next})).collect::<Vec<_>>()})
            }
            "logiclook" => code::logic::look(text(r, "text"), &serde_json::from_value::<Vec<bool>>(r["on"].clone()).unwrap_or_default()),
            "logicask" => { let s = self.next_seed(); code::logic::ask(text(r, "kind"), r["level"].as_u64().unwrap_or(0).min(2) as usize, s) }
            "logicmark" => code::logic::mark(text(r, "kind"), &serde_json::from_value::<Vec<bool>>(r["key"].clone()).unwrap_or_default(), &serde_json::from_value::<Vec<char>>(r["vars"].clone()).unwrap_or_default(), text(r, "answer")),
            "settings" => {
                let s = &mut self.st.settings;
                if let Some(m) = r["minutes"].as_u64() {
                    s.minutes = (m as u32).clamp(10, 300);
                }
                if let Some(n) = r["newCards"].as_u64() {
                    s.new_cards = (n as u32).min(100);
                }
                if let Ok(w) = serde_json::from_value::<Vec<u32>>(r["week"].clone()) {
                    if w.len() == 7 { s.week = w.iter().map(|m| (*m).min(600)).collect(); }
                }
                json!({"minutes": s.minutes, "newCards": s.new_cards, "week": s.week})
            }
            other => json!({"error": format!("unknown request {other}")}),
        }
    }

    fn restore(&mut self, kept: Vec<Kept>, at: usize, title: &str) {
        self.run = kept
            .into_iter()
            .filter_map(|k| {
                let mut a = Attempt::new(&k.skill, k.seed)?;
                if a.typed.len() != k.typed.len() {
                    return None;
                }
                a.typed = k.typed;
                if k.tries > 0 || k.done {
                    a.mark();
                }
                (a.tries, a.hints, a.done, a.got, a.secs) = (k.tries, k.hints, k.done, k.got, k.secs);
                Some(a)
            })
            .collect();
        self.title = title.into();
        self.go(at);
    }

    fn go(&mut self, at: usize) {
        self.at = at.min(self.run.len().saturating_sub(1));
        self.entries.clear();
        if let Some(a) = self.run.get(self.at) {
            for (i, t) in a.typed.iter().enumerate() {
                self.entries.insert(format!("f{i}"), Editor::saved(t));
            }
        }
    }

    fn key(&mut self, name: &str, key: &str) -> Value {
        let e = self.entries.entry(name.into()).or_default();
        match key {
            "del" => e.delete(),
            "clear" => e.clear(),
            "left" => {
                e.left();
            }
            "right" => {
                e.right();
            }
            "up" => {
                e.vertical(true);
            }
            "down" => {
                e.vertical(false);
            }
            "end" => e.end(),
            "frac" => e.open(Kind::Frac),
            "sqrt" => e.open(Kind::Sqrt),
            "root" => e.open(Kind::Root),
            "pow" => e.open(Kind::Pow),
            "sci" => e.open(Kind::Sci),
            "abs" => e.open(Kind::Abs),
            "close" => e.close(),
            "endroot" => e.close_root(),
            "|" => e.bar(),
            "exp" => {
                e.token("e");
                e.open(Kind::Pow);
            }
            "" => {}
            t => e.token(t),
        }
        let out = json!({"math": math(&e.latex(true), false), "plain": math(&e.latex(false), false), "empty": e.is_empty()});
        let typed = e.linear();
        if let Some(i) = name.strip_prefix('f').and_then(|i| i.parse::<usize>().ok())
            && let Some(a) = self.run.get_mut(self.at)
            && !a.done
            && let Some(t) = a.typed.get_mut(i)
        {
            *t = typed;
        }
        out
    }

    fn question(&self) -> Value {
        let Some(a) = self.run.get(self.at) else { return json!({"none": true}) };
        let topic = a.topic();
        let fields: Vec<Value> = a
            .q
            .fields
            .iter()
            .enumerate()
            .map(|(i, f)| {
                let (kind, options, algebra) = match &f.answer {
                    Answer::Num { .. } => ("maths", vec![], false),
                    Answer::List { .. } => ("maths", vec![], false),
                    Answer::Expr { .. } => ("maths", vec![], true),
                    Answer::Text { .. } => ("text", vec![], false),
                    Answer::Choice { options, .. } => ("choice", options.iter().map(|o| inline(o)).collect(), false),
                };
                let (mark, note) = match &a.verdicts[i] {
                    None => ("", String::new()),
                    Some(Verdict::Right) => ("right", String::new()),
                    Some(Verdict::Wrong(m)) => ("wrong", inline(m)),
                    Some(Verdict::Unread(m)) => ("unread", inline(m)),
                };
                let e = self.entries.get(&format!("f{i}"));
                json!({
                    "label": inline(&f.label), "unit": inline(&f.unit), "kind": kind, "options": options, "algebra": algebra,
                    "list": matches!(f.answer, Answer::List { .. }), "typed": a.typed[i], "mark": mark, "note": note,
                    "math": e.map_or(String::new(), |e| math(&e.latex(false), false)), "empty": e.is_none_or(Editor::is_empty),
                    "answer": if a.done { inline(&f.shown) } else { String::new() },
                })
            })
            .collect();
        let kept: Vec<Kept> = self
            .run
            .iter()
            .map(|a| Kept { skill: a.skill.into(), seed: a.seed, typed: a.typed.clone(), tries: a.tries, hints: a.hints, done: a.done, got: a.got, secs: a.secs })
            .collect();
        json!({
            "id": format!("{}:{}", a.skill, a.seed), "title": self.title, "name": a.name(), "topic": topic.name,
            "topicId": topic.id, "subject": topic.subject.slot(), "calculator": topic.subject.calculator(),
            "at": self.at, "of": self.run.len(), "marks": a.q.marks, "got": a.got, "tries": a.tries, "done": a.done, "allRight": a.all_right(),
            "text": rich(&a.q.text), "figures": a.q.figures.iter().map(html::figure).collect::<String>(),
            "fields": fields, "canHint": a.more_hints(), "secs": a.secs,
            "steps": a.q.steps.iter().take(if a.done { usize::MAX } else { a.hints }).map(|s| rich(s)).collect::<Vec<_>>(),
            "progress": self.run.iter().map(|a| if !a.done { 0 } else if a.all_right() { 1 } else { 2 }).collect::<Vec<_>>(),
            "total": {"got": self.run.iter().map(|a| a.got).sum::<f32>(), "outOf": self.run.iter().map(|a| a.q.marks).sum::<u32>()},
            "kept": kept,
        })
    }

    fn card(&self) -> Value {
        let Some(r) = &self.cards else { return json!({"none": true}) };
        let Some(c) = r.queue.get(r.at) else { return json!({"finished": true, "good": r.good, "total": r.total, "undo": r.can_undo()}) };
        json!({
            "at": r.at, "of": r.queue.len(), "topic": c.topic.name, "subject": c.topic.subject.slot(),
            "front": rich(&c.front), "back": if r.shown { rich(&c.back) } else { String::new() }, "shown": r.shown, "undo": r.can_undo(),
            "grades": GRADES.iter().map(|(g, n)| json!({"name": n, "when": CardRun::next_review(&self.st, c, *g, self.today)})).collect::<Vec<_>>(),
        })
    }

    fn today_page(&self) -> Value {
        let mut exams: Vec<_> = PAPERS
            .iter()
            .filter(|p| p.subject.studied())
            .map(|p| (self.st.exam(p.id), p))
            .filter(|(d, _)| *d >= self.today)
            .collect();
        exams.sort_by_key(|(d, p)| (*d, !p.am));
        json!({
            "exams": exams.iter().map(|(d, p)| json!({"name": p.name, "subject": p.subject.slot(), "days": (*d - self.today).num_days(), "date": d.format("%A %-d %B").to_string(), "am": p.am})).collect::<Vec<_>>(),
        })
    }

    fn calculator(&self) -> Value {
        let c = &self.calc;
        let m = |l: &str| if l.is_empty() { String::new() } else { html::lcd(l) };
        let inline = |l: &str| html::upright(&inline(l));
        let rows: Vec<Value> = c
            .screen()
            .into_iter()
            .map(|r| match r {
                Row::Title { text } => json!({"row": "title", "html": inline(&text)}),
                Row::Text { text } => json!({"row": "text", "html": rich(&text)}),
                Row::Error { text } => json!({"row": "error", "html": inline(&text)}),
                Row::Input { id, label, latex, focus, pick, off } => json!({"row": "input", "id": id, "label": inline(&label), "math": m(&latex), "focus": focus, "pick": pick, "off": off}),
                Row::Item { id, key, label, value, latex, focus, more } => json!({"row": "item", "id": id, "key": key, "label": inline(&label), "value": value, "math": m(&latex), "focus": focus, "more": more}),
                Row::Go { id, label, focus } => json!({"row": "go", "id": id, "label": label, "focus": focus}),
                Row::Grid { head, cells } => json!({"row": "grid", "head": head.iter().map(|h| inline(h)).collect::<Vec<_>>(),
                    "cells": cells.iter().map(|r| r.iter().map(|c| json!([c.id, m(&c.latex), c.focus])).collect::<Vec<_>>()).collect::<Vec<_>>()}),
                Row::Out { label, latex } => json!({"row": "out", "label": inline(&label), "math": m(&latex)}),
                Row::Past { id, latex, result, line, answer, editing } => json!({"row": "past", "id": id, "math": m(&latex), "result": m(&result), "line": line, "answer": answer, "editing": editing}),
                Row::Graph(g) => json!({"row": "graph", "graph": g}),
            })
            .collect();
        let (shift, alpha, deg, dec) = c.lights();
        let (tabs, tab) = c.tabs();
        json!({
            "title": c.title(), "rows": rows, "shift": shift, "alpha": alpha, "deg": deg, "decimal": dec, "display": c.display().0, "mixed": c.display().1, "mode": c.mode(), "complex": (["a+bi", "r∠θ", ""][c.complex() as usize]), "tabs": tabs, "tab": tab, "scroll": c.scroll(), "answer": c.answer().is_some(),
            "home": c.home().map(|h| json!({"at": h, "apps": calc::apps::APPS.iter().map(|a| json!([a.name, a.key])).collect::<Vec<_>>()})),
            "menu": c.menu().map(|x| json!({"title": x.title, "head": inline(&x.title), "at": x.at, "items": x.items.iter().map(|o| json!({"key": o.key, "label": inline(&o.label), "math": m(&o.latex), "value": inline(&o.value), "more": o.more})).collect::<Vec<_>>()})),
            "saved": c,
        })
    }

    fn papers_page(&self, s: Option<Subject>) -> Value {
        json!(papers::BOOKLETS
            .iter()
            .filter(|b| syllabus::paper(b.1).is_some_and(|p| Some(p.subject) == s))
            .map(|b| json!({
                "name": b.2, "marks": b.3, "minutes": b.4,
                "papers": papers::all().iter().filter(|p| p.paper == b.0).map(|p| json!({"id": p.id(), "when": p.when(), "hasQuestions": p.question.is_some(), "fetched": p.question.as_ref().is_some_and(|u| !u.contains("ocr.org.uk")), "hasScheme": p.scheme.is_some()})).collect::<Vec<_>>(),
            }))
            .filter(|b| b["papers"].as_array().is_some_and(|p| !p.is_empty()))
            .collect::<Vec<_>>())
    }

    /// One marked paper: what it would be worth, and which topics cost marks.
    fn result(&self, s: &state::Score) -> Value {
        let Some(p) = s.sat() else { return json!({}) };
        let e = grades::estimate(p.subject(), p.series, s.marks as f32, s.out_of as f32);
        let mut by: BTreeMap<&str, (f32, f32)> = BTreeMap::new();
        for (label, got, of) in s.by_question() {
            let t = p.topics(&label);
            for x in &t {
                let v = by.entry(x).or_default();
                *v = (v.0 + got as f32 / t.len() as f32, v.1 + of as f32 / t.len() as f32);
            }
        }
        let mut lost: Vec<_> = by.into_iter().filter(|(_, v)| v.1 - v.0 >= 0.5).collect();
        lost.sort_by(|a, b| (b.1.1 - b.1.0).total_cmp(&(a.1.1 - a.1.0)));
        json!({
            "marks": s.marks, "outOf": s.out_of, "mock": s.mock, "subject": p.subject().slot(),
            "grade": e.as_ref().map(|e| json!({"grade": e.grade, "from": e.from, "own": e.own, "next": e.next.map(|n| json!({"grade": n.0, "marks": n.1}))})),
            "topics": lost.iter().filter_map(|(id, v)| Some(json!({"id": id, "name": syllabus::topic(id)?.name, "got": v.0.round(), "of": v.1.round()}))).collect::<Vec<_>>(),
        })
    }

    /// The scores in one subject, and what they add up to.
    fn scores(&self, only: Option<Subject>) -> Value {
        let of = |s: &state::Score| syllabus::paper(&s.paper).map_or(Subject::Maths, |p| p.subject);
        let list: Vec<&state::Score> = self.st.scores.iter().rev().filter(|s| only.map_or(of(s).studied(), |x| x == of(s))).collect();
        let points: Vec<f32> = list.iter().filter_map(|s| s.sat().map(|p| grades::points(p.subject(), p.series, s.marks as f32, s.out_of as f32))).collect();
        let mean = |v: &[f32]| v.iter().sum::<f32>() / v.len().max(1) as f32;
        let now = points.len().min(3);
        // two papers on each side is the least that says anything
        let before = &points[now..points.len().min(now + 3)];
        let change = (now == 3 && before.len() >= 2).then(|| mean(&points[..now]) - mean(before));
        json!({
            "grade": (only.is_some() && now > 0).then(|| grades::grade_of(mean(&points[..now]))), "papers": now,
            "change": change.map(|c| match c {
                c if c >= 0.75 => format!("You’re improving: about {} better than the papers before", if c < 1.5 { "a grade".into() } else { format!("{} grades", c.round()) }),
                c if c >= 0.25 => "You’re improving: about half a grade better than the papers before".into(),
                c if c <= -0.25 => "These were lower than the papers before".into(),
                _ => "About the same as the papers before".into(),
            }),
            "list": list.iter().take(12).map(|s| json!({
                "name": s.sat().map_or(syllabus::paper(&s.paper).map_or("", |p| p.name), |p| p.name()), "series": s.sat().map_or(s.series.clone(), |p| p.when()), "id": s.sat().map(|p| p.id()),
                "marks": s.marks, "outOf": s.out_of, "lost": s.lost_on, "mock": s.mock, "day": s.day.format("%-d %B").to_string(),
                "subject": of(s).slot(), "grade": s.sat().and_then(|p| grades::estimate(p.subject(), p.series, s.marks as f32, s.out_of as f32)).map(|e| e.grade),
            })).collect::<Vec<_>>(),
        })
    }

    fn topics_page(&self) -> Value {
        json!(Subject::all().iter().map(|s| json!({
            "name": s.name(), "spec": s.spec(),
            "topics": TOPICS.iter().filter(|t| t.subject == *s).map(|t| json!({
                "id": t.id, "name": t.name, "covers": t.covers,
                "strength": self.st.topic_strength(t, self.today),
                "level": match self.st.levels.get(t.id) { None => 0, Some(Level::Weak) => 1, Some(Level::Okay) => 2, Some(Level::Strong) => 3, Some(Level::NotTaught) => 4 },
                "questions": questions::all().iter().filter(|q| q.topic == t.id).count(),
            })).collect::<Vec<_>>(),
        })).collect::<Vec<_>>())
    }
}

fn paper(id: &str) -> Value {
    let Some(p) = papers::find(id) else { return json!({"error": "That paper isn’t in the list"}) };
    let s = p.subject();
    json!({
        "id": p.id(), "name": p.name(), "when": p.when(), "marks": p.marks(), "minutes": p.minutes(), "subject": s.slot(), "calculator": s.calculator(),
        "board": match s { Subject::Physics | Subject::Chemistry => "AQA", Subject::Computing => "OCR", _ => "Pearson" },
        // none of the boards let a web app fetch its files, so they are saved by hand
        "fetches": false,
        "q": p.question, "m": p.scheme,
        "parts": p.parts.iter().enumerate().map(|(i, q)| json!({"to": p.span(i, 999).1, "top": q.top, "bottom": p.bottom(i, 999), "label": q.label, "marks": q.marks, "page": q.page, "last": q.last, "scheme": q.scheme, "book": q.book, "choice": q.choice, "answer": q.answer, "boxes": q.boxes, "ways": q.ways})).collect::<Vec<_>>(),
    })
}

use books::BOOKS;

fn book_file(name: &str) -> Option<String> {
    let n = name.to_lowercase();
    let n = n.strip_suffix(".pdf").unwrap_or(&n);
    BOOKS.iter().find(|b| b.2.to_lowercase().contains(&format!("/{n}.pdf")) || n == b.0.trim_end_matches("-book")).map(|b| b.0.into())
}

fn block_html(b: &reference::Block) -> String {
    match b {
        reference::Block::Formula(n, m) => format!("<div class=\"fm\">{}<div class=\"display\">{}</div></div>", if n.is_empty() { String::new() } else { format!("<b>{}</b>", inline(n)) }, content::split_wide(m).lines().map(|l| math(l.trim_matches('$'), true)).collect::<Vec<_>>().join("<br>")),
        reference::Block::Molecule(n, m) => format!("<div class=\"fm mols\"><b>{n}</b>{}</div>", mol::draw(m).unwrap_or_default()),
        reference::Block::Periodic => mol::periodic(),
        reference::Block::Note(n) => format!("<p class=\"muted\">{}</p>", inline(n)),
        reference::Block::Table(t, head, rows) => {
            let row = |r: &[String], c: &str| format!("<tr>{}</tr>", r.iter().map(|x| format!("<{c}>{}</{c}>", inline(x))).collect::<String>());
            let title = if t.is_empty() { String::new() } else { format!("<b>{}</b>", inline(t)) };
            format!("<div class=\"fm\">{title}<div class=\"scroll\"><table>{}{}</table></div></div>", row(head, "th"), rows.iter().map(|r| row(r, "td")).collect::<String>())
        }
    }
}

fn book(subject: usize) -> Value {
    // Computer Science has none: its formulae have to be learned
    let pages: Vec<Value> = reference::booklet(subject).iter().map(|p| json!({"name": p.name, "topics": p.topics, "blocks": p.blocks.iter().map(block_html).collect::<Vec<_>>(), "keys": p.blocks.iter().map(|b| extras::formula_key(p.name, b)).collect::<Vec<_>>()})).collect();
    json!({"pages": pages})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_version_number_agrees() {
        let v = env!("CARGO_PKG_VERSION");
        for (name, text) in [("root", include_str!("../../Cargo.toml")), ("pdf", include_str!("../pdf/Cargo.toml")), ("win", include_str!("../../win/Cargo.toml"))] {
            assert!(text.contains(&format!("version = \"{v}\"")), "{name} isn't {v}");
        }
        let guide = include_str!("../../README.md");
        assert_eq!(guide.matches("releases/tag/v").count(), guide.matches(&format!("releases/tag/v{v}a)")).count(), "the guide links to another version");
        let app = include_str!("../static/app.js");
        assert!(app.contains("Version ${ask('version')}") && !app.contains("Version 0."), "More has its own version number");
    }

    fn ask(v: Value) -> Value {
        handle(v.to_string().as_bytes())
    }

    /// Two buttons once shared a name, so clearing a drawing offered to delete the papers.
    #[test]
    fn every_button_has_one_action() {
        let js = include_str!("../static/app.js").replace('\r', "");
        let mut names: Vec<&str> = vec![];
        for block in js.split("const ACT = {").skip(1).chain(js.split("Object.assign(ACT, {").skip(1)) {
            let block = block.split("\n}").next().unwrap();
            for start in [": () =>", ": b =>", ": async "] {
                for (i, _) in block.match_indices(start) {
                    let before = block[..i].trim_end_matches(|c: char| c.is_ascii_alphanumeric());
                    if before.ends_with("\n  ") || before.ends_with(", ") {
                        names.push(&block[before.len()..i]);
                    }
                }
            }
        }
        names.sort();
        assert!(names.len() > 35, "only found {names:?}");
        for n in names.windows(2) {
            assert_ne!(n[0], n[1], "two buttons do different things under one name");
        }
        for used in js.split("data-act=\"").skip(1).map(|s| s.split('"').next().unwrap()).filter(|s| s.chars().all(|c| c.is_ascii_alphanumeric())) {
            assert!(names.contains(&used), "nothing happens for {used}");
        }
    }

    /// Every question type draws, can be answered and is marked right.
    #[test]
    fn every_question_works_on_the_phone() {
        ask(json!({"op": "start", "today": "2027-01-10", "seed": 5}));
        for t in TOPICS {
            let v = ask(json!({"op": "begin", "topic": t.id}));
            for at in 0..v["of"].as_u64().unwrap_or(0) {
                let q = ask(json!({"op": "go", "at": at}));
                assert_eq!(q["calculator"], json!(t.subject != Subject::Computing), "{}", t.id);
                let html = q.to_string();
                assert!(!html.contains("undefined") && !html.contains("NaN"), "{}", t.id);
                let done = ask(json!({"op": "show"}));
                assert!(done["done"] == true && !done["steps"].as_array().unwrap().is_empty(), "{}", t.id);
            }
        }
    }

    #[test]
    fn marking_a_paper_again_corrects_its_score() {
        ask(json!({"op": "start", "today": "2027-01-10", "seed": 5}));
        let id = papers::all()[0].id();
        for (marks, again) in [(50, false), (61, true)] {
            ask(json!({"op": "score", "id": id, "marks": marks, "outOf": 100, "lost": "", "again": again}));
        }
        let s = ask(json!({"op": "scores"}));
        assert_eq!((s["list"].as_array().unwrap().len(), &s["list"][0]["marks"]), (1, &json!(61)));
        ask(json!({"op": "score", "id": id, "marks": 70, "outOf": 100, "lost": ""}));
        assert_eq!(ask(json!({"op": "scores"}))["list"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn an_interrupted_set_comes_back() {
        ask(json!({"op": "start", "today": "2027-01-10", "seed": 77}));
        let q = ask(json!({"op": "begin", "topic": "m.alg"}));
        let state = ask(json!({"op": "state"}));
        ask(json!({"op": "key", "entry": "f0", "key": "7"}));
        let q2 = ask(json!({"op": "question"}));
        ask(json!({"op": "end"}));
        let r = ask(json!({"op": "start", "today": "2027-01-10", "seed": 99, "state": state, "run": q2["kept"], "at": 0, "title": "x"}));
        assert_eq!(r["running"], true);
        let back = ask(json!({"op": "question"}));
        assert_eq!(back["id"], q["id"]);
        assert_eq!(back["text"], q["text"]);
    }
}
