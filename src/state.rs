//! What is remembered about the student, and what they should do next.
//! Shared by the desktop program and the phone app, so it never touches files.

use crate::content;
use crate::fsrs::{self, Grade, Memory};
use crate::papers::{self, Past};
use crate::questions;
use crate::rng::Rng;
use crate::syllabus::{self, Subject, Topic};
use chrono::{Days, NaiveDate};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Level {
    NotTaught,
    Weak,
    Okay,
    Strong,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Item {
    pub mem: Memory,
    pub last: NaiveDate,
    pub due: NaiveDate,
    pub reps: u32,
    pub lapses: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Entry {
    pub day: NaiveDate,
    pub key: String,
    pub marks: f32,
    pub out_of: f32,
    pub secs: u32,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Mistake {
    pub skill: String,
    pub seed: u64,
    pub day: NaiveDate,
    pub typed: Vec<String>,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub fixed: bool,
    /// When to try it again.
    #[serde(default)]
    pub due: Option<NaiveDate>,
}

/// How many days until a question that was got wrong comes back.
pub const COMES_BACK: u64 = 3;

impl Mistake {
    pub fn due(&self) -> NaiveDate {
        self.due.unwrap_or(self.day + Days::new(COMES_BACK))
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Score {
    pub paper: String,
    pub series: String,
    pub day: NaiveDate,
    pub marks: u32,
    pub out_of: u32,
    #[serde(default)]
    pub lost_on: String,
    /// The past paper, and the marks for each question: its number, what it got and what it's out of.
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub parts: Vec<(String, u32, u32)>,
    #[serde(default)]
    pub mock: bool,
}

impl Score {
    /// Scores from before 0.9 only have a name and a list of lost marks to go on.
    pub fn sat(&self) -> Option<&'static Past> {
        if !self.id.is_empty() {
            return papers::find(&self.id);
        }
        papers::all().iter().find(|p| p.exam() == self.paper && (self.series == p.when() && p.exam() == p.paper || self.series == format!("{} ({})", p.when(), p.name())))
    }
    pub fn by_question(&self) -> Vec<(String, u32, u32)> {
        let Some(p) = self.sat().filter(|_| self.parts.is_empty()) else { return self.parts.clone() };
        let lost: BTreeMap<&str, u32> = self.lost_on.split('Q').skip(1).filter_map(|q| {
            let (label, rest) = q.split_once(" (−")?;
            Some((label, rest.split(')').next()?.parse().ok()?))
        }).collect();
        // the list stopped at eight, so if it doesn't add up it can only be trusted for what's on it
        let whole = lost.values().sum::<u32>() + self.marks == self.out_of;
        p.parts.iter().filter(|q| whole || lost.contains_key(q.label)).map(|q| (q.label.to_string(), q.marks.saturating_sub(lost.get(q.label).copied().unwrap_or(0)), q.marks)).collect()
    }
}

/// Marks from recent questions and past papers on one topic.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Evidence {
    pub questions: (f32, f32),
    pub papers: (f32, f32),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OwnCard {
    pub id: String,
    pub topic: String,
    pub front: String,
    pub back: String,
}

/// Why marks were lost on one question or one part of it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Why {
    pub day: NaiveDate,
    /// One of `REASONS`.
    pub reason: String,
    pub lost: f32,
    /// The exam it was for, if it was a past paper.
    #[serde(default)]
    pub exam: String,
    pub topics: Vec<String>,
}

pub const REASONS: [(&str, &str); 5] = [("know", "Didn’t know it"), ("slip", "Silly mistake"), ("read", "Misread it"), ("detail", "Not enough detail"), ("time", "Ran out of time")];

impl Why {
    pub fn subject(&self) -> Option<Subject> {
        syllabus::paper(&self.exam).map(|p| p.subject).or_else(|| self.topics.first().and_then(|t| syllabus::topic(t)).map(|t| t.subject))
    }
}

/// One thing to do in the plan.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Task {
    /// cards, wrong, topic, read, paper or test
    pub kind: String,
    /// The topic, past paper or exam it's about.
    #[serde(default)]
    pub of: String,
    pub subject: usize,
    pub minutes: u32,
    /// How many questions finish it, for a topic.
    #[serde(default)]
    pub want: u32,
    #[serde(default)]
    pub why: String,
    /// Ticked off by hand. Most tasks are noticed without this.
    #[serde(default)]
    pub done: bool,
}

/// What was planned for the day it was made. It stays the same all that day.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Planned {
    pub day: NaiveDate,
    pub tasks: Vec<Task>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub dark: bool,
    pub zoom: f32,
    pub minutes: u32,
    /// New cards a day in each subject. Saved under a new name, as it used to be shared between them.
    #[serde(rename = "new_cards_each")]
    pub new_cards: u32,
    pub target: f64,
    /// Minutes for revision each day from Monday. Empty until a plan is set up.
    pub week: Vec<u32>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { dark: false, zoom: 1.0, minutes: 45, new_cards: 10, target: 0.9, week: vec![] }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct State {
    pub items: BTreeMap<String, Item>,
    pub log: Vec<Entry>,
    pub levels: BTreeMap<String, Level>,
    pub mistakes: Vec<Mistake>,
    pub scores: Vec<Score>,
    pub cards: Vec<OwnCard>,
    pub dates: BTreeMap<String, NaiveDate>,
    /// Sections of the books that are bookmarked (b:) and formulas that are pinned (f:).
    pub marks: BTreeMap<String, NaiveDate>,
    /// Programming tasks whose tests have been passed.
    #[serde(default)]
    pub tasks: std::collections::BTreeSet<String>,
    /// Why marks were lost, by question.
    pub why: BTreeMap<String, Why>,
    pub plan: Option<Planned>,
    pub settings: Settings,
}

pub fn skill_key(id: &str) -> String {
    format!("s:{id}")
}
pub fn card_key(id: &str) -> String {
    format!("c:{id}")
}
pub fn written_key(id: &str) -> String {
    format!("w:{id}")
}

/// A flashcard from either source.
#[derive(Clone)]
pub struct Card {
    pub id: String,
    pub topic: &'static Topic,
    pub front: String,
    pub back: String,
    pub own: bool,
}

impl State {
    pub fn exam(&self, paper: &str) -> NaiveDate {
        self.dates.get(paper).copied().unwrap_or_else(|| {
            syllabus::paper(paper).and_then(|p| p.date.parse().ok()).unwrap_or(NaiveDate::MAX)
        })
    }

    /// Days until the next paper this topic can appear on.
    pub fn days_to_exam(&self, t: &Topic, now: NaiveDate) -> Option<i64> {
        t.papers.iter().map(|p| (self.exam(p) - now).num_days()).filter(|d| *d >= 0).min()
    }

    /// How each topic has gone lately: the last 12 questions on it, and the last 12 papers.
    pub fn evidence(&self, subject: Subject) -> BTreeMap<&'static str, Evidence> {
        let mut out: BTreeMap<&'static str, Evidence> = BTreeMap::new();
        let mut seen: BTreeMap<&str, u32> = BTreeMap::new();
        for e in self.log.iter().rev() {
            let Some(s) = e.key.strip_prefix("s:").and_then(questions::skill) else { continue };
            if syllabus::topic(s.topic).is_none_or(|t| t.subject != subject) { continue }
            let n = seen.entry(s.topic).or_default();
            *n += 1;
            if *n <= 12 {
                let v = &mut out.entry(s.topic).or_default().questions;
                *v = (v.0 + e.marks, v.1 + e.out_of);
            }
        }
        for (p, s) in self.scores.iter().rev().filter_map(|s| s.sat().map(|p| (p, s))).filter(|(p, _)| p.subject() == subject).take(12) {
            for (label, got, of) in s.by_question() {
                let topics = p.topics(&label);
                for t in &topics {
                    let share = 1.0 / topics.len() as f32;
                    let v = &mut out.entry(t).or_default().papers;
                    *v = (v.0 + got as f32 * share, v.1 + of as f32 * share);
                }
            }
        }
        out
    }

    /// Marks lost on each topic lately, by reason, in the order of `REASONS`.
    pub fn reasons(&self, now: NaiveDate) -> BTreeMap<&str, [f32; 5]> {
        let mut out: BTreeMap<&str, [f32; 5]> = BTreeMap::new();
        for w in self.why.values().filter(|w| (now - w.day).num_days() <= 60) {
            let Some(i) = REASONS.iter().position(|r| r.0 == w.reason) else { continue };
            for t in &w.topics {
                out.entry(t).or_default()[i] += w.lost / w.topics.len() as f32;
            }
        }
        out
    }

    pub fn taught(&self, topic: &str) -> bool {
        self.levels.get(topic) != Some(&Level::NotTaught) && syllabus::topic(topic).is_none_or(|t| t.subject.studied())
    }

    pub fn record(&mut self, key: &str, topic: &Topic, grade: Grade, marks: f32, out_of: f32, secs: u32, now: NaiveDate) {
        let old = self.items.get(key).cloned();
        let gap = old.as_ref().map_or(0, |i| (now - i.last).num_days());
        let mem = fsrs::review(old.as_ref().map(|i| i.mem), gap as f64, grade);
        let wait = fsrs::interval(&mem, self.settings.target, self.days_to_exam(topic, now));
        self.items.insert(key.to_owned(), Item {
            mem,
            last: now,
            due: now + chrono::Days::new(wait as u64),
            reps: old.as_ref().map_or(0, |i| i.reps) + 1,
            lapses: old.as_ref().map_or(0, |i| i.lapses) + (grade == Grade::Again) as u32,
        });
        self.log.push(Entry { day: now, key: key.to_owned(), marks, out_of, secs: secs.min(900) });
    }

    pub fn all_cards(&self) -> Vec<Card> {
        let own = self.cards.iter().filter_map(|c| {
            Some(Card { id: c.id.clone(), topic: syllabus::topic(&c.topic)?, front: c.front.clone(), back: c.back.clone(), own: true })
        });
        content::cards().iter().cloned().chain(own).collect()
    }

    pub fn due(&self, key: &str, now: NaiveDate) -> bool {
        self.items.get(key).is_some_and(|i| i.due <= now)
    }

    /// Cards to review now: those due, then new ones up to the daily limit.
    /// Subjects are never mixed: with none chosen, each one's cards follow the last's.
    pub fn card_queue(&self, subject: Option<Subject>, now: NaiveDate) -> Vec<Card> {
        self.queue(subject, now, 0)
    }

    /// The same, with this many new ones on top of the daily limit.
    pub fn queue(&self, subject: Option<Subject>, now: NaiveDate, extra: usize) -> Vec<Card> {
        let Some(subject) = subject else {
            return Subject::all().iter().flat_map(|s| self.queue(Some(*s), now, extra)).collect();
        };
        let cards: Vec<Card> = self
            .all_cards()
            .into_iter()
            .filter(|c| self.taught(c.topic.id) && c.topic.subject == subject)
            .collect();
        let mut due: Vec<Card> = cards.iter().filter(|c| self.due(&card_key(&c.id), now)).cloned().collect();
        due.sort_by_key(|c| self.items[&card_key(&c.id)].due);
        let before: std::collections::HashSet<&str> = self.log.iter().filter(|e| e.day < now).map(|e| e.key.as_str()).collect();
        let first_seen_today = cards.iter().map(|c| card_key(&c.id)).filter(|k| self.items.get(k).is_some_and(|i| i.last == now) && !before.contains(k.as_str())).count();
        let room = (self.settings.new_cards as usize).saturating_sub(first_seen_today) + extra;
        let mut new: Vec<Card> = cards.iter().filter(|c| !self.items.contains_key(&card_key(&c.id))).cloned().collect();
        // mix the topics, the same way all day, weakest first
        Rng::new(now.to_epoch_days() as u64 * 7 + subject as u64).shuffle(&mut new);
        new.sort_by_key(|c| match self.levels.get(c.topic.id) {
            Some(Level::Weak) => 0,
            Some(Level::Strong) => 2,
            _ => 1,
        });
        due.extend(new.into_iter().take(room));
        due
    }

    /// Every card on a topic, or in a subject: due ones first, then unseen, then the rest.
    pub fn deck(&self, topic: Option<&str>, subject: Option<Subject>, now: NaiveDate) -> Vec<Card> {
        let mut v: Vec<Card> = self
            .all_cards()
            .into_iter()
            .filter(|c| topic.is_none_or(|t| t == c.topic.id) && subject.is_none_or(|s| s == c.topic.subject))
            .collect();
        Rng::new(now.to_epoch_days() as u64).shuffle(&mut v);
        v.sort_by_key(|c| match self.items.get(&card_key(&c.id)) {
            Some(i) if i.due <= now => (0, i.due),
            None => (1, now),
            Some(i) => (2, i.due),
        });
        v
    }

    /// How much practising this skill would help today. Zero or less: not needed.
    fn need(&self, s: &questions::Skill, now: NaiveDate) -> f64 {
        let Some(t) = syllabus::topic(s.topic) else { return 0.0 };
        if !self.taught(t.id) {
            return 0.0;
        }
        let Some(days) = self.days_to_exam(t, now) else { return 0.0 };
        let soon = 1.0 + 30.0 / (days as f64 + 20.0);
        let level = match self.levels.get(t.id) {
            Some(Level::Weak) => 1.5,
            Some(Level::Strong) => 0.7,
            _ => 1.0,
        };
        let base = match self.items.get(&skill_key(s.id)) {
            Some(i) if i.last == now => return 0.0,
            Some(i) => {
                let r = fsrs::recall(&i.mem, (now - i.last).num_days() as f64);
                if i.due <= now { 1.0 + 2.0 * (1.0 - r) + 0.2 * i.lapses.min(4) as f64 } else { return 0.0 }
            }
            None => 0.8,
        };
        base * soon * level
    }

    /// A mixed set of skills for today, most useful first, with no topic
    /// taking over the set and neighbours from different topics.
    pub fn practice_set(&self, n: usize, subject: Option<Subject>, now: NaiveDate) -> Vec<&'static str> {
        let mut r = Rng::new(now.to_epoch_days() as u64 + self.log.len() as u64);
        let mut pool: Vec<(f64, &questions::Skill)> = questions::all()
            .iter()
            .filter(|s| subject.is_none_or(|x| syllabus::topic(s.topic).is_some_and(|t| t.subject == x)))
            .map(|s| (self.need(s, now) * (0.85 + 0.3 * r.int(0, 1000) as f64 / 1000.0), *s))
            .filter(|(v, _)| *v > 0.0)
            .collect();
        pool.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut out: Vec<&questions::Skill> = vec![];
        let cap = if subject.is_some() { 3 } else { 2 };
        let subject_cap = if subject.is_some() { n } else { n.div_ceil(3) };
        let subj = |s: &questions::Skill| syllabus::topic(s.topic).map(|t| t.subject);
        for (_, s) in &pool {
            if out.len() < n
                && out.iter().filter(|o| o.topic == s.topic).count() < cap
                && out.iter().filter(|o| subj(o) == subj(s)).count() < subject_cap
            {
                out.push(s);
            }
        }
        for (_, s) in &pool {
            if out.len() < n && !out.iter().any(|o| o.id == s.id) {
                out.push(s);
            }
        }
        r.shuffle(&mut out);
        for i in 1..out.len() {
            if out[i].topic == out[i - 1].topic {
                if let Some(j) = (i + 1..out.len()).find(|j| out[*j].topic != out[i - 1].topic) {
                    out.swap(i, j);
                }
            }
        }
        out.iter().map(|s| s.id).collect()
    }

    /// From 0 to 1: how firmly this is known now.
    pub fn strength(&self, key: &str, now: NaiveDate) -> f32 {
        self.items.get(key).map_or(0.0, |i| {
            let r = fsrs::recall(&i.mem, (now - i.last).num_days() as f64);
            (r * (1.0 - (-i.mem.stability / 15.0).exp())) as f32
        })
    }

    pub fn topic_strength(&self, t: &Topic, now: NaiveDate) -> f32 {
        let keys: Vec<String> = questions::all()
            .iter()
            .filter(|s| s.topic == t.id)
            .map(|s| skill_key(s.id))
            .chain(content::cards().iter().filter(|c| c.topic.id == t.id).map(|c| card_key(&c.id)))
            .collect();
        if keys.is_empty() { 0.0 } else { keys.iter().map(|k| self.strength(k, now)).sum::<f32>() / keys.len() as f32 }
    }

    /// Marks won out of marks available on the last few attempts at a topic.
    pub fn accuracy(&self, topic: &str) -> Option<f32> {
        let of = |k: &str| k.strip_prefix("s:").and_then(questions::skill).is_some_and(|s| s.topic == topic);
        let last: Vec<&Entry> = self.log.iter().rev().filter(|e| of(&e.key)).take(12).collect();
        let out: f32 = last.iter().map(|e| e.out_of).sum();
        (out > 0.0).then(|| last.iter().map(|e| e.marks).sum::<f32>() / out)
    }

    pub fn minutes_on(&self, day: NaiveDate) -> u32 {
        self.log.iter().rev().take_while(|e| e.day >= day).filter(|e| e.day == day).map(|e| e.secs).sum::<u32>().div_ceil(60)
    }

    pub fn streak(&self, now: NaiveDate) -> u32 {
        let days: HashSet<NaiveDate> = self.log.iter().map(|e| e.day).collect();
        let mut d = if days.contains(&now) { now } else { now.pred_opt().unwrap_or(now) };
        let mut n = 0;
        while days.contains(&d) {
            n += 1;
            d = d.pred_opt().unwrap_or(NaiveDate::MIN);
        }
        n
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(s: &str) -> NaiveDate {
        s.parse().unwrap()
    }

    #[test]
    fn older_files_still_load() {
        let s: State = serde_json::from_str(r#"{"levels":{"m.alg":"Weak"},"settings":{"dark":true}}"#).unwrap();
        assert!(s.settings.dark && s.settings.minutes == 45);
    }

    #[test]
    fn queues_are_sensible() {
        let now = day("2027-01-10");
        let mut s = State::default();
        let q = s.card_queue(None, now);
        assert_eq!(q.len(), 40);
        for sub in Subject::all() {
            assert_eq!(q.iter().filter(|c| c.topic.subject == sub).count(), 10);
        }
        let set = s.practice_set(12, None, now);
        assert_eq!(set.len(), 12);
        assert_eq!(set.iter().collect::<HashSet<_>>().len(), 12);
        // a failed skill comes back the next day, ahead of most new ones
        let t = syllabus::topic("p.mat").unwrap();
        s.record("s:p.mat.young", t, Grade::Again, 0.0, 3.0, 60, now);
        assert!(!s.practice_set(200, None, now).contains(&"p.mat.young"));
        let next = now + chrono::Days::new(1);
        assert!(s.practice_set(40, None, next).contains(&"p.mat.young"));
        // untaught topics never appear
        for t in syllabus::TOPICS {
            s.levels.insert(t.id.into(), Level::NotTaught);
        }
        assert!(s.practice_set(12, None, next).is_empty() && s.card_queue(None, next).is_empty());
        assert_eq!(s.streak(next), 1);
        assert_eq!(s.minutes_on(now), 1);
    }

    #[test]
    fn a_new_card_seen_twice_still_counts_once() {
        let (mut s, now) = (State::default(), day("2027-01-10"));
        let q = s.card_queue(Some(Subject::Maths), now);
        for c in q.iter().chain(&q) {
            s.record(&card_key(&c.id), c.topic, Grade::Good, 1.0, 1.0, 5, now);
        }
        assert!(s.card_queue(Some(Subject::Maths), now).is_empty());
    }

    #[test]
    fn each_subject_has_its_own_cards() {
        let mut s = State::default();
        let now = "2027-01-10".parse().unwrap();
        for sub in Subject::all() {
            let q = s.card_queue(Some(sub), now);
            assert!(q.len() == 10 && q.iter().all(|c| c.topic.subject == sub));
        }
        // finishing one subject leaves the others alone
        for c in s.card_queue(Some(Subject::Maths), now) {
            s.record(&card_key(&c.id), c.topic, Grade::Good, 1.0, 1.0, 5, now);
        }
        assert!(s.card_queue(Some(Subject::Maths), now).is_empty());
        assert_eq!(s.card_queue(Some(Subject::Physics), now).len(), 10);
        assert_eq!(s.queue(Some(Subject::Maths), now, 20).len(), 20);
    }

    #[test]
    fn learned_cards_leave_the_queue() {
        let now = day("2027-01-10");
        let mut s = State::default();
        for c in s.card_queue(None, now) {
            s.record(&card_key(&c.id), c.topic, Grade::Good, 1.0, 1.0, 5, now);
        }
        assert!(s.card_queue(None, now).is_empty());
        let later = now + chrono::Days::new(3);
        assert_eq!(s.card_queue(None, later).len(), 80);
    }
}
