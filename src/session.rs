//! Working through questions, cards and tests. Shared by the desktop program
//! and the phone app, so both give the same marks and the same plan.

use crate::content::{self, Written};
use crate::fsrs::{self, Grade};
use crate::model::{Question, Verdict};
use crate::questions;
use crate::rng::Rng;
use crate::state::{Card, Item, Level, Mistake, State, card_key, skill_key, written_key};
use crate::syllabus::{self, Subject, TOPICS, Topic};
use chrono::NaiveDate;

/// Room for typing and thinking: about a minute a mark, plus reading the solution.
pub const MIN_PER_QUESTION: u32 = 4;

pub struct Attempt {
    pub skill: &'static str,
    pub seed: u64,
    pub q: Question,
    pub typed: Vec<String>,
    pub verdicts: Vec<Option<Verdict>>,
    pub tries: u32,
    pub hints: usize,
    pub done: bool,
    pub got: f32,
    pub grade: Option<Grade>,
    pub secs: f32,
    /// The scheduler's record before this attempt, so the grade can be changed.
    pub before: Option<Option<Item>>,
    pub retry: bool,
}

impl Attempt {
    pub fn new(skill: &str, seed: u64) -> Option<Attempt> {
        let s = questions::skill(skill)?;
        let q = s.question(seed);
        let n = q.fields.len();
        Some(Attempt {
            skill: s.id, seed, q, typed: vec![String::new(); n], verdicts: vec![None; n], tries: 0, hints: 0, done: false, got: 0.0,
            grade: None, secs: 0.0, before: None, retry: false,
        })
    }
    pub fn topic(&self) -> &'static Topic {
        questions::skill(self.skill).and_then(|s| syllabus::topic(s.topic)).unwrap_or(&TOPICS[0])
    }
    pub fn name(&self) -> &'static str {
        questions::skill(self.skill).map_or("", |s| s.name)
    }
    pub fn right(&self) -> usize {
        self.verdicts.iter().filter(|v| **v == Some(Verdict::Right)).count()
    }
    pub fn all_right(&self) -> bool {
        self.right() == self.q.fields.len()
    }

    pub fn mark(&mut self) {
        for (i, f) in self.q.fields.iter().enumerate() {
            self.verdicts[i] = Some(f.check(&self.typed[i]));
        }
    }

    /// First try: full marks. Second try or with a hint: half marks for the parts that needed it.
    pub fn check(&mut self) {
        let first: Vec<bool> = self.verdicts.iter().map(|v| *v == Some(Verdict::Right)).collect();
        self.mark();
        if self.verdicts.iter().any(|v| matches!(v, Some(Verdict::Unread(_)))) {
            return;
        }
        self.tries += 1;
        let n = self.q.fields.len().max(1) as f32;
        let each = self.q.marks as f32 / n;
        for (i, v) in self.verdicts.iter().enumerate() {
            if *v == Some(Verdict::Right) && !first[i] {
                self.got += if self.tries == 1 && self.hints == 0 { each } else { each / 2.0 };
            }
        }
        let all = self.all_right();
        if all || self.tries >= 2 {
            self.done = true;
            self.grade = Some(match (all, self.tries, self.hints) {
                (true, 1, 0) => Grade::Good,
                (true, _, _) => Grade::Hard,
                _ => Grade::Again,
            });
        }
    }

    pub fn more_hints(&self) -> bool {
        self.hints + 1 < self.q.steps.len()
    }

    /// Shows the solution, which counts as not known.
    pub fn give_up(&mut self) {
        self.mark();
        self.done = true;
        self.grade = Some(Grade::Again);
    }

    pub fn finish_in_test(&mut self) {
        self.mark();
        self.done = true;
        self.got = self.q.marks as f32 * self.right() as f32 / self.q.fields.len().max(1) as f32;
        self.grade = Some(if self.all_right() { Grade::Good } else { Grade::Again });
    }

    /// Records the result. Called again if the student changes the grade.
    pub fn log(&mut self, st: &mut State, now: NaiveDate) {
        let Some(g) = self.grade else { return };
        let key = skill_key(self.skill);
        match self.before.take() {
            // the grade was changed: put things back first
            Some(old) => {
                match old.clone() {
                    Some(o) => st.items.insert(key.clone(), o),
                    None => st.items.remove(&key),
                };
                if let Some(p) = st.log.iter().rposition(|e| e.key == key) {
                    st.log.remove(p);
                }
                self.before = Some(old);
            }
            None => self.before = Some(st.items.get(&key).cloned()),
        }
        st.record(&key, self.topic(), g, self.got, self.q.marks as f32, self.secs as u32, now);
        let known = st.mistakes.iter_mut().find(|m| m.skill == self.skill && m.seed == self.seed);
        match (!self.all_right(), known) {
            (true, Some(m)) => m.fixed = false,
            (true, None) => st.mistakes.push(Mistake {
                skill: self.skill.into(), seed: self.seed, day: now, typed: self.typed.clone(), note: String::new(), fixed: false,
            }),
            (false, Some(m)) => m.fixed = true,
            _ => {}
        }
    }
}

pub fn attempts(skills: &[&str], seed: u64) -> Vec<Attempt> {
    skills.iter().enumerate().filter_map(|(i, s)| Attempt::new(s, seed + i as u64 * 977)).collect()
}

/// A mixed set, topped up with anything taught if little is due.
pub fn mixed(st: &State, n: usize, subject: Option<Subject>, seed: u64, now: NaiveDate) -> Vec<&'static str> {
    let mut v = st.practice_set(n, subject, now);
    if v.len() < n {
        let mut rest: Vec<&'static str> = questions::all()
            .iter()
            .filter(|s| st.taught(s.topic) && !v.contains(&s.id))
            .filter(|s| subject.is_none_or(|x| syllabus::topic(s.topic).is_some_and(|t| t.subject == x)))
            .map(|s| s.id)
            .collect();
        Rng::new(seed).shuffle(&mut rest);
        v.extend(rest.into_iter().take(n - v.len()));
    }
    v
}

/// Every skill in a topic, repeated until there are at least five questions.
pub fn topic_set(id: &str) -> Vec<&'static str> {
    let mut v: Vec<&'static str> = questions::all().iter().filter(|s| s.topic == id).map(|s| s.id).collect();
    let n = v.len();
    while n > 0 && v.len() < 5 {
        v.push(v[v.len() % n]);
    }
    v
}

/// Questions for a timed test at the paper's own pace. None if nothing on it has been taught.
pub fn test_set(st: &State, paper: &str, minutes: u32, seed: u64) -> Option<Vec<&'static str>> {
    let p = syllabus::paper(paper)?;
    let mut pool: Vec<&'static str> = questions::all()
        .iter()
        .filter(|s| st.taught(s.topic) && syllabus::topic(s.topic).is_some_and(|t| t.papers.contains(&p.id)))
        .map(|s| s.id)
        .collect();
    if pool.is_empty() {
        return None;
    }
    Rng::new(seed).shuffle(&mut pool);
    let target = (minutes * p.marks) as f32 / p.minutes as f32;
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
    Some(chosen)
}

/// The written question most worth doing: never tried, then due longest.
pub fn next_written(st: &State, subject: Option<Subject>, now: NaiveDate) -> Option<&'static Written> {
    content::written()
        .iter()
        .filter(|w| st.taught(w.topic.id) && subject.is_none_or(|s| s == w.topic.subject))
        .filter(|w| st.items.get(&written_key(&w.id)).is_none_or(|i| i.due <= now))
        .min_by_key(|w| {
            let i = st.items.get(&written_key(&w.id));
            let seen = st.log.iter().filter(|e| e.key.starts_with("w:")).count();
            // step through the subjects in turn
            let turn = (w.topic.subject as usize + 4 - seen % 4) % 4;
            (i.is_some(), turn, i.map(|i| i.due))
        })
}

pub fn log_written(st: &mut State, w: &Written, got: usize, secs: u32, now: NaiveDate) {
    let share = got as f32 / w.marks as f32;
    let g = if share < 0.4 { Grade::Again } else if share < 0.75 { Grade::Hard } else { Grade::Good };
    st.record(&written_key(&w.id), w.topic, g, got as f32, w.marks as f32, secs, now);
}

/// What to do today.
pub struct Plan {
    pub cards: Vec<Card>,
    pub due: usize,
    pub card_minutes: u32,
    pub questions: usize,
    pub written: Option<&'static Written>,
    pub did_questions: bool,
    pub did_written: bool,
}

pub fn plan(st: &State, now: NaiveDate) -> Plan {
    let cards = st.card_queue(None, now);
    let due = cards.iter().filter(|c| st.items.contains_key(&card_key(&c.id))).count();
    let left = st.settings.minutes.saturating_sub(st.minutes_on(now));
    let card_minutes = (cards.len() as u32).div_ceil(5);
    let did = |p: &str| st.log.iter().rev().take_while(|e| e.day == now).any(|e| e.key.starts_with(p));
    Plan {
        due,
        card_minutes,
        questions: (left.saturating_sub(card_minutes + 6) / MIN_PER_QUESTION).clamp(3, 25) as usize,
        written: next_written(st, None, now),
        did_questions: did("s:"),
        did_written: did("w:"),
        cards,
    }
}

/// Topics going badly, worst first, with recent accuracy if there is any.
pub fn weakest(st: &State) -> Vec<(&'static Topic, Option<f32>)> {
    let mut weak: Vec<_> = TOPICS
        .iter()
        .filter(|t| st.taught(t.id) && questions::all().iter().any(|s| s.topic == t.id))
        .filter_map(|t| {
            let acc = st.accuracy(t.id);
            let level = st.levels.get(t.id) == Some(&Level::Weak);
            (level || acc.is_some_and(|a| a < 0.6)).then_some((t, acc))
        })
        .collect();
    weak.sort_by(|a, b| a.1.unwrap_or(0.55).total_cmp(&b.1.unwrap_or(0.55)));
    weak
}

/// A run through some flashcards. Forgotten cards come round again at the end.
pub struct CardRun {
    pub queue: Vec<Card>,
    pub at: usize,
    pub shown: bool,
    pub good: usize,
    pub total: usize,
}

pub const GRADES: [(Grade, &str); 4] = [(Grade::Again, "Forgot"), (Grade::Hard, "Hard"), (Grade::Good, "Good"), (Grade::Easy, "Easy")];

impl CardRun {
    pub fn new(queue: Vec<Card>) -> CardRun {
        CardRun { total: queue.len(), queue, at: 0, shown: false, good: 0 }
    }

    /// When the card would come back after this grade.
    pub fn next_review(st: &State, card: &Card, g: Grade, now: NaiveDate) -> String {
        if g == Grade::Again {
            return "again now".into();
        }
        let old = st.items.get(&card_key(&card.id));
        let gap = old.map_or(0, |o| (now - o.last).num_days()) as f64;
        let d = fsrs::interval(&fsrs::review(old.map(|o| o.mem), gap, g), st.settings.target, st.days_to_exam(card.topic, now));
        if d == 1 { "1 day".into() } else { format!("{d} days") }
    }

    /// Records the grade and moves on. True if progress changed.
    pub fn grade(&mut self, st: &mut State, g: Grade, secs: u32, now: NaiveDate) -> bool {
        let Some(card) = self.queue.get(self.at).cloned() else { return false };
        // a card shown again after being forgotten is only practice
        let repeat = self.at >= self.total;
        self.at += 1;
        self.shown = false;
        if g == Grade::Again {
            self.queue.push(card.clone());
        } else if !repeat {
            self.good += 1;
        }
        if !repeat {
            st.record(&card_key(&card.id), card.topic, g, (g != Grade::Again) as u8 as f32, 1.0, secs.min(120), now);
        }
        !repeat
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn now() -> NaiveDate {
        "2027-01-10".parse().unwrap()
    }

    #[test]
    fn marks_and_regrading() {
        let mut st = State::default();
        let mut a = Attempt::new("m.alg.surds", 5).unwrap();
        for i in 0..a.typed.len() {
            a.typed[i] = a.q.fields[i].model_answer();
        }
        a.check();
        assert!(a.done && a.all_right() && a.got == a.q.marks as f32);
        a.log(&mut st, now());
        let good = st.items["s:m.alg.surds"].due;
        a.grade = Some(Grade::Easy);
        a.log(&mut st, now());
        assert_eq!((st.log.len(), st.items["s:m.alg.surds"].reps), (1, 1));
        assert!(st.items["s:m.alg.surds"].due > good && st.mistakes.is_empty());

        // wrong twice: saved as a mistake, and cleared by getting it right later
        let mut b = Attempt::new("m.alg.surds", 9).unwrap();
        b.typed.iter_mut().for_each(|t| *t = "123456".into());
        b.check();
        assert!(!b.done);
        b.check();
        assert!(b.done && b.got == 0.0);
        b.log(&mut st, now());
        assert!(!st.mistakes[0].fixed);
        let mut c = Attempt::new("m.alg.surds", 9).unwrap();
        for i in 0..c.typed.len() {
            c.typed[i] = c.q.fields[i].model_answer();
        }
        c.check();
        c.log(&mut st, now());
        assert!(st.mistakes[0].fixed);
    }

    #[test]
    fn sets_and_plan() {
        let mut st = State::default();
        for s in Subject::ALL {
            assert_eq!(mixed(&st, 20, Some(s), 3, now()).len(), 20);
        }
        for p in syllabus::PAPERS {
            let v = test_set(&st, p.id, 30, 7).unwrap();
            assert!(v.iter().all(|s| syllabus::topic(questions::skill(s).unwrap().topic).unwrap().papers.contains(&p.id)));
        }
        let p = plan(&st, now());
        assert!(p.cards.len() == 40 && p.questions >= 3 && p.written.is_some() && !p.did_questions);
        for t in TOPICS {
            st.levels.insert(t.id.into(), Level::NotTaught);
        }
        assert!(test_set(&st, "ma1", 30, 7).is_none() && plan(&st, now()).written.is_none());
    }

    #[test]
    fn forgotten_cards_come_round() {
        let mut st = State::default();
        let mut r = CardRun::new(st.card_queue(None, now()));
        let n = r.total;
        assert!(r.grade(&mut st, Grade::Again, 5, now()));
        for _ in 1..n {
            r.grade(&mut st, Grade::Good, 5, now());
        }
        assert_eq!((r.queue.len(), r.good, st.log.len()), (n + 1, n - 1, n));
        assert!(!r.grade(&mut st, Grade::Good, 5, now()));
        assert_eq!(st.log.len(), n);
    }
}
