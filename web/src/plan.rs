//! The revision plan, and why marks are being lost.
//!
//! Today's list is made once and kept, so it doesn't move about while it's being
//! worked through. The days after it are worked out each time they're looked at,
//! from what has been done by then, which is how the plan catches up after a missed
//! day or a bad paper.

use crate::content;
use crate::html::rich;
use crate::papers::{self, Past};
use crate::questions;
use crate::session::{self, Next};
use crate::state::{self, Planned, REASONS, State, Task};
use crate::syllabus::{self, PAPERS, Subject, TOPICS};
use crate::textbook;
use chrono::{Datelike, Days, NaiveDate};
use serde_json::{Value, json};
use std::collections::BTreeMap;

const AHEAD: usize = 7;

/// What the page knows about past papers: which can be opened, and roughly how
/// many minutes are left on any that have been started.
#[derive(Default)]
pub struct Shelf {
    pub have: Vec<String>,
    pub open: BTreeMap<String, u32>,
}

fn fives(m: f32) -> u32 {
    ((m / 5.0).round() as u32).max(1) * 5
}

/// Sitting a paper, and then marking it.
fn length(p: &Past) -> u32 {
    fives(p.minutes() as f32 * 1.2)
}

fn asks(topic: &str) -> bool {
    questions::all().iter().any(|q| q.topic == topic)
}

/// Exams still to come for a subject, as days from `now`.
fn next_exam(st: &State, s: Subject, now: NaiveDate) -> Option<i64> {
    PAPERS.iter().filter(|p| p.subject == s).map(|p| (st.exam(p.id) - now).num_days()).filter(|d| *d > 0).min()
}

fn subject_of(key: &str, cards: &BTreeMap<String, Subject>) -> Option<Subject> {
    let topic = |id: &str| syllabus::topic(id).map(|t| t.subject);
    if let Some(k) = key.strip_prefix("s:") {
        return questions::skill(k).and_then(|s| topic(s.topic));
    }
    if let Some(k) = key.strip_prefix("w:") {
        return content::written().iter().find(|w| w.id == k).map(|w| w.topic.subject);
    }
    cards.get(key).copied()
}

/// How much of the time each subject should get. More for exams that are close and
/// for subjects losing marks, but nothing with an exam left is ever dropped.
fn shares(st: &State, now: NaiveDate) -> [f32; 4] {
    let mut w = [0.0; 4];
    for s in Subject::all() {
        let Some(days) = next_exam(st, s, now) else { continue };
        if !TOPICS.iter().any(|t| t.subject == s && st.taught(t.id)) { continue }
        let (got, of) = st.evidence(s).values().fold((0.0, 0.0), |a, e| (a.0 + e.questions.0 + e.papers.0, a.1 + e.questions.1 + e.papers.1));
        w[s.slot()] = (1.0 + 40.0 / (days as f32 + 8.0)) * (0.6 + (of - got + 6.0) / (of + 20.0));
    }
    let total: f32 = w.iter().sum();
    let floor = total * 0.15;
    for x in w.iter_mut().filter(|x| **x > 0.0) {
        *x = x.max(floor);
    }
    let total: f32 = w.iter().sum::<f32>().max(0.001);
    w.map(|x| x / total)
}

/// How long until a subject's next past paper is due.
fn gap(days: i64) -> i64 {
    match days {
        101.. => 28,
        51.. => 14,
        22.. => 7,
        _ => 4,
    }
}

struct Maker<'a> {
    st: &'a State,
    shelf: &'a Shelf,
    /// Minutes each subject has had, in the last week and so far in this plan.
    had: [f32; 4],
    /// When each topic was last practised or planned.
    seen: BTreeMap<String, NaiveDate>,
    /// Left undone when the last plan was made.
    late: Vec<String>,
    tests: Vec<usize>,
    papers: Vec<Vec<Task>>,
}

impl Maker<'_> {
    fn new<'a>(st: &'a State, shelf: &'a Shelf, today: NaiveDate) -> Maker<'a> {
        let cards: BTreeMap<String, Subject> = st.all_cards().iter().map(|c| (state::card_key(&c.id), c.topic.subject)).collect();
        let (mut had, mut seen) = ([0.0; 4], BTreeMap::new());
        for e in st.log.iter().filter(|e| (0..14).contains(&(today - e.day).num_days())) {
            if let Some(s) = subject_of(&e.key, &cards).filter(|s| s.studied() && (today - e.day).num_days() < 7) {
                had[s.slot()] += e.secs as f32 / 60.0;
            }
            if let Some(s) = e.key.strip_prefix("s:").and_then(questions::skill) {
                seen.insert(s.topic.to_string(), e.day);
            }
        }
        for s in st.scores.iter().filter(|s| (0..7).contains(&(today - s.day).num_days())) {
            if let Some(p) = s.sat().filter(|p| p.subject().studied()) {
                had[p.subject().slot()] += length(p) as f32;
            }
        }
        let late = st.plan.iter().filter(|p| p.day < today && (today - p.day).num_days() <= 3).flat_map(|p| p.tasks.iter().filter(|t| t.kind == "topic" && !done(st, t, p.day).0).map(|t| t.of.clone())).collect();
        Maker { st, shelf, had, seen, late, tests: vec![], papers: vec![vec![]; AHEAD] }
    }

    /// The best past paper to do next in a subject.
    fn pick(&self, s: Subject, day: NaiveDate) -> Option<(&'static Past, u32)> {
        let st = self.st;
        let ahead = |p: &Past| (st.exam(p.exam()) - day).num_days() > 0;
        let of = |p: &&'static Past| p.subject() == s && ahead(p);
        if let Some(p) = papers::all().iter().filter(of).find(|p| self.shelf.open.contains_key(&p.id())) {
            return Some((p, self.shelf.open[&p.id()].clamp(15, length(p))));
        }
        let sat = |p: &Past| st.scores.iter().filter(|x| x.sat().is_some_and(|q| q.id() == p.id())).count();
        let known = |p: &Past| {
            let (mut no, mut all) = (0.0, 0.0f32);
            for q in &p.parts {
                let t = p.topics(q.label);
                no += q.marks as f32 * t.iter().filter(|t| !st.taught(t)).count() as f32 / t.len().max(1) as f32;
                all += q.marks as f32;
            }
            no <= 0.2 * all
        };
        let near = next_exam(st, s, day).unwrap_or(999);
        papers::all().iter().filter(of).filter(|p| self.shelf.have.contains(&p.id()) && !p.parts.is_empty() && known(p)).min_by_key(|p| {
            let left = (st.exam(p.exam()) - day).num_days();
            let exam = st.scores.iter().filter(|x| x.paper == p.exam()).count();
            let year: i32 = p.series[..2].parse().unwrap_or(0);
            // the newest papers are the most like the real thing, so they're kept for the last weeks
            (sat(p), if near <= 14 { left } else { 0 }, exam, if near <= 45 { -year } else { year }, left)
        }).map(|p| (p, length(p)))
    }

    /// Finds room for past papers before anything else, as they take the longest.
    fn place_papers(&mut self, today: NaiveDate, free: &mut [u32], first: usize, waiting: usize) {
        let st = self.st;
        let recent = st.scores.iter().filter(|s| (today - s.day).num_days() < 7 && s.sat().is_some_and(|p| p.subject().studied())).count();
        let mut due: Vec<(i64, Subject)> = vec![];
        for s in Subject::all() {
            let Some(days) = next_exam(st, s, today) else { continue };
            let open = papers::all().iter().any(|p| p.subject() == s && self.shelf.open.contains_key(&p.id()));
            let last = st.scores.iter().filter(|x| x.sat().is_some_and(|p| p.subject() == s)).map(|x| (today - x.day).num_days()).min().unwrap_or(365);
            let over = last * 100 / gap(days);
            if open || over >= 80 {
                due.push((if open { 100_000 } else { over * 200 / (days + 60) }, s));
            }
        }
        due.sort_by_key(|d| -d.0);
        let soonest = Subject::all().iter().filter_map(|s| next_exam(st, *s, today)).min().unwrap_or(999);
        let cap = match soonest { 101.. => 1, 51.. => 2, 22.. => 3, _ => 4 };
        let budget: u32 = free.iter().sum::<u32>() / 2;
        let mut used = 0;
        for (_, s) in due.into_iter().take((cap as usize).saturating_sub(recent + waiting)) {
            let Some((p, need)) = self.pick(s, today) else { continue };
            if used > 0 && used + need > budget { continue }
            let before = (st.exam(p.exam()) - today).num_days().max(0) as usize;
            let started = self.shelf.open.contains_key(&p.id());
            // the day before an exam is only for that exam, and one paper a day is plenty until the last few weeks
            let ok = |d: usize| {
                let eve: Vec<Subject> = PAPERS.iter().filter(|x| x.subject.studied() && st.exam(x.id) == today + Days::new(d as u64 + 1)).map(|x| x.subject).collect();
                (eve.is_empty() || eve.contains(&s)) && (soonest <= 21 || self.papers[d].is_empty())
            };
            let days: Vec<usize> = (first..AHEAD.min(before)).filter(|d| ok(*d)).collect();
            // in one go on the day with the most time, or else over two or three days running.
            // One that's been started, or is for an exam that's close, goes in as soon as it fits
            let soon = started || soonest <= 21;
            let best = |v: Vec<Vec<(usize, u32)>>| v.into_iter().min_by_key(|x| (if soon { 0 } else { -(x.iter().map(|d| free[d.0] as i64).sum::<i64>()) }, x[0].0));
            let one = best(days.iter().filter(|d| free[**d] >= need).map(|d| vec![(*d, need)]).collect());
            let spread = || (2..=3).find_map(|n| best(days.windows(n).filter(|w| w[n - 1] - w[0] < n).filter_map(|w| {
                let (mut left, mut out) = (need, vec![]);
                for d in w {
                    let m = free[*d].min(left);
                    if m < 20 && left > m { return None }
                    if m > 0 { out.push((*d, m)) }
                    left -= m;
                }
                (left == 0).then_some(out)
            }).collect()));
            let Some(parts) = one.or_else(spread) else { continue };
            used += need;
            for (i, (d, m)) in parts.iter().enumerate() {
                free[*d] -= m;
                self.had[s.slot()] += *m as f32;
                let why = if parts.len() > 1 { if i + 1 < parts.len() { format!("Part {} of {}. Stop after about {m} minutes and tick it off", i + 1, parts.len()) } else { format!("Part {} of {}, with time to mark it", i + 1, parts.len()) } } else if started { "You’ve already started it, so finish and mark it".into() } else { "All in one go, with time to mark it".into() };
                self.papers[*d].push(Task { kind: "paper".into(), of: p.id(), subject: s.slot(), minutes: *m, why, ..Default::default() });
            }
        }
    }

    /// One day's list. `keep` is what's already been finished today.
    fn day(&mut self, day: NaiveDate, first: bool, minutes: u32, keep: &[Task]) -> Vec<Task> {
        let st = self.st;
        let mut out: Vec<Task> = std::mem::take(&mut self.papers[0]);
        self.papers.rotate_left(1);
        out.retain(|t| !keep.iter().any(|k| (&k.kind, &k.of) == (&t.kind, &t.of)));
        let mut left = minutes;
        if left < 10 { return out }
        let share = shares(st, day);
        let tomorrow: Vec<Subject> = PAPERS.iter().filter(|p| p.subject.studied() && st.exam(p.id) == day + Days::new(1)).map(|p| p.subject).collect();
        let most = match left { ..45 => 1, 45..100 => 2, 100..240 => 3, _ => 4 };
        let total: f32 = self.had.iter().sum::<f32>() + left as f32;
        let mut order: Vec<Subject> = Subject::all().into_iter().filter(|s| share[s.slot()] > 0.0).collect();
        order.sort_by(|a, b| {
            let short = |s: &Subject| share[s.slot()] * total - self.had[s.slot()] - if out.iter().chain(keep).any(|t| t.subject == s.slot()) { 45.0 } else { 0.0 };
            short(b).total_cmp(&short(a))
        });
        if !tomorrow.is_empty() {
            order.retain(|s| tomorrow.contains(s));
        }
        order.truncate(most);
        let n = order.len();
        for (i, s) in order.into_iter().enumerate() {
            let slot = s.slot();
            let mut mine = fives(left as f32 / (n - i) as f32).min(left);
            left -= mine;
            self.had[slot] += mine as f32;
            let has = |kind: &str| keep.iter().any(|k| k.kind == kind && k.subject == slot);
            let cards = if first { !st.card_queue(Some(s), day).is_empty() } else { content::cards().iter().any(|c| c.topic.subject == s && st.taught(c.topic.id)) };
            if mine >= 15 && cards && !has("cards") {
                out.push(Task { kind: "cards".into(), subject: slot, minutes: 5, ..Default::default() });
                mine -= 5;
            }
            let wrong = session::come_back(st, Some(s), day).len();
            if mine >= 20 && wrong > 0 && !has("wrong") && (first || wrong >= 3) {
                out.push(Task { kind: "wrong".into(), subject: slot, minutes: 10, ..Default::default() });
                mine -= 10;
            }
            let next = session::next_up(st, s, day, 99);
            if mine >= 20 && !self.tests.contains(&slot) && !has("test") && self.rushed(s, day) {
                let exam = PAPERS.iter().filter(|p| p.subject == s && st.exam(p.id) > day).min_by_key(|p| st.exam(p.id));
                if let Some(p) = exam.filter(|p| next.iter().any(|n| n.topic.papers.contains(&p.id) && asks(n.topic.id))) {
                    out.push(Task { kind: "test".into(), of: p.id.into(), subject: slot, minutes: 20, why: "You’ve been running out of time in this subject".into(), ..Default::default() });
                    self.tests.push(slot);
                    mine -= 20;
                }
            }
            if mine < 10 {
                // a few minutes on their own go to whatever was put in last
                match out.last_mut() { Some(t) => t.minutes += mine, None => {} }
                continue;
            }
            let blocks = ((mine as f32 / 30.0).round() as u32).max(1);
            for b in 0..blocks {
                let m = fives(mine as f32 / (blocks - b) as f32).min(mine);
                let Some(n) = self.topic(&next, day, keep) else { break };
                mine -= m;
                let id = n.topic.id;
                let why = if self.late.iter().any(|t| t == id) { "Carried over, as it didn’t get done".into() } else { n.why.clone() };
                self.late.retain(|t| t != id);
                self.seen.insert(id.into(), day);
                let kind = if asks(id) { "topic" } else { "read" };
                out.push(Task { kind: kind.into(), of: id.into(), subject: slot, minutes: m, want: if kind == "topic" { (m / 6).clamp(2, 8).min(session::topic_set(id).len() as u32) } else { 0 }, why, done: false });
            }
        }
        out
    }

    /// The topic most worth doing, leaving a few days before coming back to one.
    fn topic<'n>(&self, next: &'n [Next], day: NaiveDate, keep: &[Task]) -> Option<&'n Next> {
        let worth = |n: &Next| {
            let id = n.topic.id;
            let rest = match self.seen.get(id).map(|d| (day - *d).num_days()) { Some(..=2) => 0.1, Some(3..=6) => 0.4, Some(_) => 0.7, _ => 1.0 };
            // everything should be tried at least once, or there's no telling what's weak
            let rest = if n.new { rest * 1.8 } else { rest };
            let soon = if self.st.days_to_exam(n.topic, day).is_some_and(|d| d <= 4) { 3.0 } else { 1.0 };
            n.worth * rest * soon * if self.late.iter().any(|t| t == id) { 2.0 } else { 1.0 }
        };
        next.iter().filter(|n| (asks(n.topic.id) || textbook::chapter(n.topic.id).is_some()) && !keep.iter().any(|k| k.of == n.topic.id) && self.seen.get(n.topic.id) != Some(&day)).max_by(|a, b| worth(a).total_cmp(&worth(b)))
    }

    /// Whether a good part of the marks lost in a subject went by running out of time.
    fn rushed(&self, s: Subject, day: NaiveDate) -> bool {
        let (mut time, mut all) = (0.0, 0.0);
        for w in self.st.why.values().filter(|w| w.subject() == Some(s) && (day - w.day).num_days() <= 45) {
            all += w.lost;
            if w.reason == "time" { time += w.lost }
        }
        time >= 4.0 && time >= 0.2 * all
    }
}

/// Whether a task is finished, and how many questions have been done towards it.
pub fn done(st: &State, t: &Task, day: NaiveDate) -> (bool, u32) {
    let subject = Subject::all()[t.subject.min(3)];
    let n = if t.kind == "topic" { st.log.iter().rev().take_while(|e| e.day >= day).filter(|e| e.day == day && e.key.strip_prefix("s:").and_then(questions::skill).is_some_and(|s| s.topic == t.of)).count() as u32 } else { 0 };
    let auto = match t.kind.as_str() {
        "cards" => st.card_queue(Some(subject), day).is_empty(),
        "wrong" => session::come_back(st, Some(subject), day).is_empty(),
        "topic" => n >= t.want.max(1),
        "paper" => st.scores.iter().any(|s| s.day >= day && s.sat().is_some_and(|p| p.id() == t.of)),
        _ => false,
    };
    (t.done || auto, n)
}

fn valid(p: &Planned) -> bool {
    p.tasks.iter().all(|t| match t.kind.as_str() {
        "topic" | "read" => syllabus::topic(&t.of).is_some_and(|x| x.subject.studied()),
        "paper" => papers::find(&t.of).is_some_and(|x| x.subject().studied()),
        "test" => syllabus::paper(&t.of).is_some_and(|x| x.subject.studied()),
        _ => true,
    })
}

fn minutes_for(st: &State, day: NaiveDate) -> u32 {
    let m = st.settings.week.get(day.weekday().num_days_from_monday() as usize).copied().unwrap_or(0);
    let exams = |d: NaiveDate| PAPERS.iter().any(|p| p.subject.studied() && st.exam(p.id) == d);
    // the day of an exam is only for getting ready for one the day after
    match (exams(day), exams(day + Days::new(1))) { (true, true) => m / 2, (true, false) => 0, _ => m }
}

/// Makes today's list if there isn't one, and works out the days after it.
/// `again` makes today's afresh, keeping what's already finished.
pub fn make(st: &mut State, shelf: &Shelf, today: NaiveDate, again: bool) -> Vec<(NaiveDate, Vec<Task>)> {
    let kept = st.plan.clone().filter(|p| p.day == today && valid(p));
    let fixed = kept.clone().filter(|_| !again);
    let keep: Vec<Task> = kept.iter().flat_map(|p| &p.tasks).filter(|t| done(st, t, today).0).cloned().collect();
    let dates: Vec<NaiveDate> = (0..AHEAD as u64).map(|n| today + Days::new(n)).collect();
    let mut free: Vec<u32> = dates.iter().map(|d| minutes_for(st, *d)).collect();
    free[0] = free[0].saturating_sub(keep.iter().map(|t| t.minutes).sum());
    let out = {
        let s: &State = st;
        let mut mk = Maker::new(s, shelf, today);
        if let Some(p) = &fixed {
            // what's still to do today counts towards the balance of the days after
            for t in p.tasks.iter().filter(|t| !done(s, t, today).0) {
                mk.had[t.subject.min(3)] += t.minutes as f32;
                mk.seen.insert(t.of.clone(), today);
            }
            mk.late.clear();
        }
        let first = fixed.is_some() as usize;
        // a paper on today's list is already spoken for
        let mut shelf2 = Shelf { have: shelf.have.clone(), open: shelf.open.clone() };
        let today_papers: Vec<String> = fixed.iter().flat_map(|p| &p.tasks).chain(&keep).filter(|t| t.kind == "paper").map(|t| t.of.clone()).collect();
        let part = fixed.iter().flat_map(|p| &p.tasks).find(|t| t.kind == "paper" && t.why.starts_with("Part"));
        if let Some(p) = part.and_then(|t| papers::find(&t.of).map(|p| (t, p))) {
            let left = shelf2.open.get(&p.0.of).copied().unwrap_or(length(p.1)).saturating_sub(if done(s, p.0, today).0 { 0 } else { p.0.minutes });
            if left >= 15 && !s.scores.iter().any(|x| x.day >= today && x.sat().is_some_and(|q| q.id() == p.0.of)) { shelf2.open.insert(p.0.of.clone(), left); } else { shelf2.open.remove(&p.0.of); }
        } else {
            shelf2.have.retain(|h| !today_papers.contains(h));
            shelf2.open.retain(|h, _| !today_papers.contains(h));
        }
        let waiting = today_papers.iter().filter(|t| !s.scores.iter().any(|x| x.day >= today && x.sat().is_some_and(|q| q.id() == **t))).count() - part.is_some_and(|t| !done(s, t, today).0) as usize;
        mk.shelf = &shelf2;
        mk.place_papers(today, &mut free, first, waiting);
        let mut out = vec![];
        for (i, d) in dates.iter().enumerate() {
            if i == 0 && fixed.is_some() {
                mk.papers.rotate_left(1);
                out.push((*d, fixed.as_ref().map(|p| p.tasks.clone()).unwrap_or_default()));
                continue;
            }
            let keep: &[Task] = if i == 0 { &keep } else { &[] };
            let mut v = keep.to_vec();
            v.extend(mk.day(*d, i == 0, free[i], keep));
            out.push((*d, v));
        }
        out
    };
    st.plan = Some(Planned { day: today, tasks: out[0].1.clone() });
    out
}

pub fn title(t: &Task) -> String {
    let topic = || syllabus::topic(&t.of).map_or("", |x| x.name).to_string();
    match t.kind.as_str() {
        "cards" => "Flashcards".into(),
        "wrong" => "Questions you got wrong".into(),
        "paper" => papers::find(&t.of).map_or(String::new(), |p| format!("{}, {}", p.name(), p.when())),
        "test" => format!("Timed test: {}", syllabus::paper(&t.of).map_or("", |p| p.name)),
        _ => topic(),
    }
}

/// Everything the plan page shows.
pub fn page(st: &mut State, shelf: &Shelf, today: NaiveDate, again: bool) -> Value {
    if st.settings.week.is_empty() {
        return json!({"setup": true});
    }
    let days = make(st, shelf, today, again);
    let st: &State = st;
    let exams = |d: NaiveDate| PAPERS.iter().filter(|p| p.subject.studied() && st.exam(p.id) == d).map(|p| json!({"name": p.name, "subject": p.subject.slot(), "am": p.am})).collect::<Vec<_>>();
    let row = |t: &Task, d: NaiveDate| {
        let (done, n) = if d == today { done(st, t, d) } else { (false, 0) };
        json!({"kind": t.kind, "of": t.of, "subject": t.subject, "minutes": t.minutes, "want": t.want, "n": n, "why": t.why, "done": done, "ticked": t.done, "title": title(t), "chapter": textbook::chapter(&t.of).is_some()})
    };
    // how long until every topic has been tried, at the rate this week is going
    let mut tried: Vec<&str> = vec![];
    for s in Subject::all() {
        tried.extend(st.evidence(s).keys());
    }
    let all: Vec<&str> = TOPICS.iter().filter(|t| t.subject.studied() && st.taught(t.id) && asks(t.id)).map(|t| t.id).collect();
    let left = all.iter().filter(|t| !tried.contains(t)).count();
    let mut new: Vec<&str> = days.iter().flat_map(|d| &d.1).filter(|t| t.kind == "topic" && !tried.contains(&t.of.as_str())).map(|t| t.of.as_str()).collect();
    new.sort_unstable();
    new.dedup();
    let by = (left > 0 && !new.is_empty()).then(|| today + Days::new((left as f32 / new.len() as f32 * AHEAD as f32).ceil() as u64));
    let exam = PAPERS.iter().filter(|p| p.subject.studied()).map(|p| st.exam(p.id)).filter(|d| *d >= today).min();
    json!({
        "days": days.iter().enumerate().map(|(i, (d, v))| json!({
            "name": match i { 0 => "Today".into(), 1 => "Tomorrow".into(), _ => d.format("%A").to_string() }, "date": d.format("%-d %B").to_string(),
            "minutes": v.iter().map(|t| t.minutes).sum::<u32>(), "exams": exams(*d), "tasks": v.iter().map(|t| row(t, *d)).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
        "tried": all.len() - left, "topics": all.len(), "by": by.map(|d| d.format("%-d %B").to_string()), "late": by.zip(exam).is_some_and(|(b, e)| b >= e),
        "over": exam.is_none(),
    })
}

/// One line for the Exams page. It never makes a plan, so opening the app stays quick.
pub fn brief(st: &State, today: NaiveDate) -> Value {
    let Some(p) = st.plan.as_ref().filter(|p| p.day == today && valid(p) && !st.settings.week.is_empty()) else { return json!({"setup": st.settings.week.is_empty(), "made": false}) };
    let left: Vec<&Task> = p.tasks.iter().filter(|t| !done(st, t, today).0).collect();
    json!({"setup": false, "made": true, "of": p.tasks.len(), "left": left.len(), "minutes": left.iter().map(|t| t.minutes).sum::<u32>(), "next": left.first().map(|t| title(t))})
}

/// Marks something off by hand, or takes that back.
pub fn tick(st: &mut State, kind: &str, of: &str, subject: usize, on: bool) {
    if let Some(t) = st.plan.iter_mut().flat_map(|p| &mut p.tasks).find(|t| t.kind == kind && t.of == of && t.subject == subject) {
        t.done = on;
    }
}

/// Why marks went in one subject, and what to do about it.
pub fn reasons(st: &State, s: Subject, today: NaiveDate) -> Value {
    let mine: Vec<&state::Why> = st.why.values().filter(|w| w.subject() == Some(s)).collect();
    let total: f32 = mine.iter().map(|w| w.lost).sum();
    let sum = |v: &[&state::Why], r: &str| v.iter().filter(|w| w.reason == r).map(|w| w.lost).sum::<f32>();
    let mut list: Vec<(f32, Value)> = REASONS.iter().map(|(id, name)| {
        let n = sum(&mine, id);
        let mut by: BTreeMap<&str, f32> = BTreeMap::new();
        for w in mine.iter().filter(|w| w.reason == *id) {
            for t in &w.topics { *by.entry(t).or_default() += w.lost / w.topics.len() as f32 }
        }
        let mut by: Vec<_> = by.into_iter().filter(|(_, v)| *v >= 0.5).collect();
        by.sort_by(|a, b| b.1.total_cmp(&a.1));
        (n, json!({"id": id, "name": name, "lost": n.round(), "share": if total > 0.0 { (n / total * 100.0).round() } else { 0.0 },
            "topics": by.iter().take(4).filter_map(|(t, v)| syllabus::topic(t).map(|x| json!({"id": t, "name": x.name, "lost": v.round().max(1.0), "questions": asks(t), "cards": content::cards().iter().any(|c| c.topic.id == *t)}))).collect::<Vec<_>>()}))
    }).filter(|x| x.0 > 0.0).collect();
    list.sort_by(|a, b| b.0.total_cmp(&a.0));
    let top = list.first().filter(|_| total >= 5.0).map(|x| x.1["id"].as_str().unwrap_or("").to_string());
    let say = top.map(|t| match t.as_str() {
        "know" => "Most of these marks need revision, not exam practice. Your plan puts these topics first.",
        "slip" => "You know more than your marks show. Leave a few minutes at the end to check signs, units and copied numbers.",
        "read" => "Underline what the question asks for and the form it wants, then reread it before moving on.",
        "detail" => "Look at the number of marks: you usually need a separate point or line of working for each one.",
        _ => "Move on when a question takes much longer than a minute a mark. Your plan adds timed tests to help.",
    });
    // is the biggest thing getting better? Compares the last three weeks with the three before
    let span = |a: i64, b: i64| -> Vec<&state::Why> { mine.iter().filter(|w| (a..b).contains(&(today - w.day).num_days())).copied().collect() };
    let (now, was) = (span(0, 21), span(21, 42));
    let all = |v: &[&state::Why]| v.iter().map(|w| w.lost).sum::<f32>();
    let change = list.first().and_then(|x| {
        let id = x.1["id"].as_str()?;
        (all(&now) >= 8.0 && all(&was) >= 8.0).then(|| ((sum(&now, id) / all(&now) - sum(&was, id) / all(&was)) * 100.0).round())
    });
    json!({"total": total.round(), "list": list.into_iter().map(|x| x.1).collect::<Vec<_>>(), "say": say.map(rich), "change": change})
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fsrs::Grade;
    use crate::state::{Score, Why};

    fn d(s: &str) -> NaiveDate {
        s.parse().unwrap()
    }
    fn all() -> Shelf {
        Shelf { have: papers::all().iter().map(|p| p.id()).collect(), ..Default::default() }
    }
    fn student(week: [u32; 7]) -> State {
        let mut st = State::default();
        st.settings.week = week.to_vec();
        st
    }
    /// Does a task properly, getting this share of the marks.
    fn act(st: &mut State, shelf: &mut Shelf, t: &Task, day: NaiveDate, share: f32) {
        match t.kind.as_str() {
            "topic" => for id in session::topic_set(&t.of).into_iter().take(t.want as usize) {
                let g = if share > 0.7 { Grade::Good } else { Grade::Again };
                st.record(&state::skill_key(id), syllabus::topic(&t.of).unwrap(), g, 4.0 * share, 4.0, t.minutes * 60 / t.want, day);
            },
            "cards" => for c in st.card_queue(Some(Subject::all()[t.subject]), day) {
                st.record(&state::card_key(&c.id), c.topic, Grade::Good, 1.0, 1.0, 12, day);
            },
            "paper" if t.why.contains("Stop after") => {
                let left = shelf.open.get(&t.of).copied().unwrap_or(length(papers::find(&t.of).unwrap()));
                shelf.open.insert(t.of.clone(), left - t.minutes);
                tick(st, &t.kind, &t.of, t.subject, true);
            }
            "paper" => {
                shelf.open.remove(&t.of);
                let p = papers::find(&t.of).unwrap();
                let parts: Vec<_> = p.parts.iter().map(|q| (q.label.to_string(), (q.marks as f32 * share) as u32, q.marks)).collect();
                st.scores.push(Score { paper: p.exam().into(), series: p.when(), day, marks: parts.iter().map(|x| x.1).sum(), out_of: p.marks(), id: p.id(), parts, ..Default::default() });
            }
            _ => tick(st, &t.kind, &t.of, t.subject, true),
        }
    }
    fn sound(st: &State, days: &[(NaiveDate, Vec<Task>)]) {
        for (day, v) in days {
            let total: u32 = v.iter().map(|t| t.minutes).sum();
            assert!(total <= minutes_for(st, *day), "{day}: {total} of {}: {v:?}", minutes_for(st, *day));
            for (i, t) in v.iter().enumerate() {
                assert!(t.minutes >= 5 && !title(t).is_empty(), "{day}: {t:?}");
                assert!(!v[..i].iter().any(|x| (&x.kind, &x.of, x.subject) == (&t.kind, &t.of, t.subject)), "{day} twice: {t:?}");
                if t.kind == "topic" || t.kind == "read" {
                    let x = syllabus::topic(&t.of).unwrap();
                    assert!(st.taught(x.id) && st.days_to_exam(x, *day).is_some_and(|n| n > 0), "{day}: {t:?}");
                }
                if t.kind == "paper" { assert!(st.exam(papers::find(&t.of).unwrap().exam()) > *day, "{day}: {t:?}") }
            }
        }
    }

    /// Follows the plan from January to the last exam, missing some days.
    fn year(week: [u32; 7], miss: u64) -> (State, BTreeMap<String, usize>, [u32; 4], usize) {
        let (mut st, mut kinds, mut mins) = (student(week), BTreeMap::new(), [0; 4]);
        let mut shelf = all();
        let mut day = d(if week[0] > 300 { "2027-03-15" } else { "2027-01-04" });
        let mut n = 0;
        while day <= d("2027-06-17") {
            let days = make(&mut st, &shelf, day, false);
            sound(&st, &days);
            if miss == 0 || n % miss != 0 {
                for t in days[0].1.clone() {
                    act(&mut st, &mut shelf, &t, day, if t.subject == 1 { 0.5 } else { 0.8 });
                    *kinds.entry(t.kind.clone()).or_default() += 1;
                    mins[t.subject] += t.minutes;
                    let now = st.plan.as_ref().unwrap().tasks.iter().find(|x| (&x.kind, &x.of, x.subject) == (&t.kind, &t.of, t.subject)).unwrap();
                    assert!(done(&st, now, day).0 || t.kind == "test" || t.kind == "read", "{day}: {t:?}");
                }
                if n % 5 == 0 { assert_eq!(make(&mut st, &shelf, day, false)[0].1.len(), days[0].1.len(), "today's list moved") }
            }
            n += 1;
            day = day + Days::new(1);
        }
        let tried = Subject::all().iter().map(|s| st.evidence(*s).len()).sum();
        (st, kinds, mins, tried)
    }

    fn full_year(week: [u32; 7], miss: u64) {
        let topics = TOPICS.iter().filter(|t| t.subject.studied() && asks(t.id)).count();
        {
            let (st, kinds, mins, tried) = year(week, miss);
            let total: u32 = mins.iter().sum();
            if total > 4000 { assert!(tried * 100 >= topics * 70, "only {tried} of {topics}") }
            println!("{week:?} miss {miss}: {kinds:?} {mins:?} tried {tried}/{topics} papers {}", st.scores.len());
            assert!(mins.iter().all(|m| *m * 100 > total * 14), "{mins:?}");
            if week.iter().sum::<u32>() >= 540 && miss == 0 { assert!(tried * 100 >= topics * 95, "only {tried} of {topics}") }
            let mut ids: Vec<_> = st.scores.iter().map(|s| &s.id).collect();
            let n = ids.len();
            ids.sort();
            ids.dedup();
            assert!(ids.len() == n || n > 60, "a paper came up twice");
        }
    }

    #[test]
    fn a_year_of_an_hour_a_day() {
        full_year([60, 60, 60, 60, 60, 120, 120], 0);
    }
    #[test]
    fn a_year_with_missed_days() {
        full_year([60, 60, 60, 60, 60, 120, 120], 4);
        full_year([15; 7], 3);
    }
    #[test]
    fn a_year_of_half_hours_or_weekends() {
        full_year([30; 7], 0);
        full_year([0, 0, 0, 0, 0, 240, 240], 0);
    }
    #[test]
    fn a_year_of_six_hours_a_day() {
        full_year([360; 7], 0);
    }

    #[test]
    fn the_day_before_an_exam_is_for_that_exam() {
        let mut st = student([120; 7]);
        for (day, s) in [("2027-05-11", 1), ("2027-05-20", 2), ("2027-06-06", 3)] {
            let v = make(&mut st, &all(), d(day), false);
            assert!(!v[0].1.is_empty() && v[0].1.iter().all(|t| t.subject == s), "{day}: {:?}", v[0].1);
        }
        assert!(make(&mut st, &all(), d("2027-05-12"), false)[0].1.is_empty());
        assert!(make(&mut st, &all(), d("2027-07-01"), false).iter().all(|x| x.1.is_empty()));
    }

    #[test]
    fn missed_work_and_bad_papers_change_the_plan() {
        let mut st = student([90; 7]);
        let first = make(&mut st, &Shelf::default(), d("2027-02-01"), false)[0].1.clone();
        let missed: Vec<_> = first.iter().filter(|t| t.kind == "topic").map(|t| t.of.clone()).collect();
        assert!(!missed.is_empty());
        let week = make(&mut st, &Shelf::default(), d("2027-02-02"), false);
        assert!(week.iter().flat_map(|x| &x.1).any(|t| missed.contains(&t.of) && t.why.starts_with("Carried over")), "{week:?}");
        // losing marks through not knowing it puts a topic further up
        let place = |st: &State| session::next_up(st, Subject::Maths, d("2027-02-02"), 99).iter().find(|n| n.topic.id == "m.vec").map(|n| n.worth).unwrap();
        for id in session::topic_set("m.vec") {
            st.record(&state::skill_key(id), syllabus::topic("m.vec").unwrap(), Grade::Again, 1.0, 4.0, 60, d("2027-02-01"));
        }
        let mut give = |reason: &str| {
            st.why.insert("x".into(), Why { day: d("2027-02-01"), reason: reason.into(), lost: 12.0, exam: String::new(), topics: vec!["m.vec".into()] });
            place(&st)
        };
        assert!(give("know") > give("detail") && give("detail") > give("slip"));
    }

    #[test]
    fn running_out_of_time_adds_a_timed_test() {
        let mut st = student([120; 7]);
        st.why.insert("p".into(), Why { day: d("2027-02-01"), reason: "time".into(), lost: 9.0, exam: "ph1".into(), topics: vec![] });
        let v = make(&mut st, &all(), d("2027-02-02"), false);
        assert_eq!(v.iter().flat_map(|x| &x.1).filter(|t| t.kind == "test" && t.subject == 2).count(), 1, "{v:?}");
    }

    #[test]
    fn a_started_paper_is_finished_first_and_made_again_keeps_whats_done() {
        let mut st = student([60; 7]);
        let p = papers::all().iter().find(|p| p.exam() == "ma1").unwrap().id();
        let mut shelf = all();
        shelf.open.insert(p.clone(), 40);
        let v = make(&mut st, &shelf, d("2027-02-01"), false);
        assert!(v[0].1.iter().any(|t| t.of == p && t.minutes == 40), "{v:?}");
        let t = v[0].1[0].clone();
        tick(&mut st, &t.kind, &t.of, t.subject, true);
        let v = make(&mut st, &shelf, d("2027-02-01"), true);
        assert!(v[0].1.iter().any(|x| (&x.kind, &x.of) == (&t.kind, &t.of) && x.done));
        sound(&st, &v);
        // with no papers to hand there are none in the plan
        let mut st = student([200; 7]);
        assert!(make(&mut st, &Shelf::default(), d("2027-02-01"), false).iter().flat_map(|x| &x.1).all(|t| t.kind != "paper"));
    }

    #[test]
    fn an_example_to_read() {
        for (day, s) in [("2026-12-28", all()), ("2027-05-14", all())] {
            let mut st = student([60, 60, 60, 60, 60, 120, 120]);
            for (day, v) in make(&mut st, &s, d(day), false) {
                println!("EX {}", day.format("%a %-d %b"));
                for t in &v { println!("EX    {} {} {}m x{} - {}", t.subject, title(t), t.minutes, t.want, t.why) }
            }
        }
    }

    #[test]
    fn chemistry_can_take_its_place() {
        let mut st = student([120; 7]);
        make(&mut st, &all(), d("2027-02-01"), false);
        syllabus::set_alfie(true);
        let v = make(&mut st, &all(), d("2027-02-01"), false);
        let name = |t: &Task| title(t);
        let ok = v.iter().flat_map(|x| &x.1).all(|t| !t.of.starts_with("p.") && !t.of.starts_with("ph")) && v.iter().flat_map(|x| &x.1).any(|t| t.subject == 2);
        sound(&st, &v);
        syllabus::set_alfie(false);
        assert!(ok, "{:?}", v.iter().flat_map(|x| x.1.iter().map(name)).collect::<Vec<_>>());
    }

    #[test]
    fn reasons_are_added_up() {
        let mut st = State::default();
        for (i, (r, n)) in [("slip", 6.0), ("know", 3.0), ("slip", 2.0)].into_iter().enumerate() {
            st.why.insert(format!("{i}"), Why { day: d("2027-02-01"), reason: r.into(), lost: n, exam: "ma1".into(), topics: vec!["m.alg".into()] });
        }
        let v = reasons(&st, Subject::Maths, d("2027-02-02"));
        assert_eq!((&v["total"], &v["list"][0]["id"], &v["list"][0]["lost"]), (&json!(11.0), &json!("slip"), &json!(8.0)));
        assert!(v["say"].as_str().unwrap().contains("check signs"));
        assert_eq!(reasons(&st, Subject::Computing, d("2027-02-02"))["total"], json!(0.0));
    }
}
