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
mod html;
#[path = "../../src/model.rs"]
mod model;
#[path = "../../src/questions/mod.rs"]
mod questions;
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

use calc::edit::{Editor, Kind};
use chrono::NaiveDate;
use fsrs::Grade;
use html::{inline, math, rich};
use model::{Answer, Verdict};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use session::{Attempt, CardRun, GRADES};
use state::{Level, State};
use std::cell::RefCell;
use std::collections::BTreeMap;
use syllabus::{PAPERS, Subject, TOPICS};

const SUBJECTS: [Subject; 4] = [Subject::Maths, Subject::Further, Subject::Physics, Subject::Computing];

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
    r["subject"].as_u64().and_then(|i| SUBJECTS.get(i as usize)).copied()
}

impl App {
    fn next_seed(&mut self) -> u64 {
        self.seed += 7919;
        self.seed
    }

    fn handle(&mut self, r: &Value) -> Value {
        match text(r, "op") {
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
                self.cards = Some(CardRun::new(self.st.card_queue(subject(r), self.today)));
                self.card()
            }
            "card" => self.card(),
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
                self.entries.insert(format!("f{i}"), Editor::of(t));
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
            "subject": topic.subject as usize, "calculator": topic.subject.calculator(),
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
        let Some(c) = r.queue.get(r.at) else { return json!({"finished": true, "good": r.good, "total": r.total}) };
        json!({
            "at": r.at, "of": r.queue.len(), "topic": c.topic.name, "subject": c.topic.subject as usize,
            "front": rich(&c.front), "back": if r.shown { rich(&c.back) } else { String::new() }, "shown": r.shown,
            "grades": GRADES.iter().map(|(g, n)| json!({"name": n, "when": CardRun::next_review(&self.st, c, *g, self.today)})).collect::<Vec<_>>(),
        })
    }

    fn today_page(&self) -> Value {
        let p = session::plan(&self.st, self.today);
        let mut exams: Vec<_> = PAPERS
            .iter()
            .map(|p| (self.st.exam(p.id), p))
            .filter(|(d, _)| *d >= self.today)
            .collect();
        exams.sort_by_key(|(d, p)| (*d, !p.am));
        json!({
            "cards": p.cards.len(), "due": p.due, "cardMinutes": p.card_minutes, "questions": p.questions,
            "questionMinutes": p.questions as u32 * session::MIN_PER_QUESTION,
            "didQuestions": p.did_questions, "minutes": self.st.minutes_on(self.today), "goal": self.st.settings.minutes, "streak": self.st.streak(self.today),
            "written": p.written.map(|w| json!({"topic": w.topic.name, "subject": w.topic.subject as usize, "marks": w.marks, "done": p.did_written})),
            "exams": exams.iter().take(4).map(|(d, p)| json!({"name": p.name, "subject": p.subject as usize, "days": (*d - self.today).num_days(), "date": d.format("%-d %B").to_string(), "am": p.am})).collect::<Vec<_>>(),
            "weak": session::weakest(&self.st).iter().take(4).map(|(t, a)| json!({"id": t.id, "name": t.name, "subject": t.subject as usize, "accuracy": a})).collect::<Vec<_>>(),
            "levelsSet": self.st.levels.len(),
        })
    }

    fn topics_page(&self) -> Value {
        json!(SUBJECTS.iter().map(|s| json!({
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
