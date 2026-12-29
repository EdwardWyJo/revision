//! Working through questions, cards and tests. Shared by the desktop program
//! and the phone app, so both give the same marks and the same plan.

use crate::content::{self, Written};
use crate::fsrs::{self, Grade};
use crate::model::{Question, Verdict};
use crate::questions;
use crate::rng::Rng;
use crate::papers;
use crate::state::{COMES_BACK, Card, Item, Level, Mistake, State, card_key, skill_key, written_key};
use crate::syllabus::{self, Subject, TOPICS, Topic};
use chrono::{Days, NaiveDate};
use std::collections::BTreeMap;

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
    /// The same for its place in the list of mistakes.
    pub missed: Option<Mistake>,
    pub retry: bool,
}

impl Attempt {
    pub fn new(skill: &str, seed: u64) -> Option<Attempt> {
        let s = questions::skill(skill)?;
        let q = s.question(seed);
        let n = q.fields.len();
        Some(Attempt {
            skill: s.id, seed, q, typed: vec![String::new(); n], verdicts: vec![None; n], tries: 0, hints: 0, done: false, got: 0.0,
            grade: None, secs: 0.0, before: None, missed: None, retry: false,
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
            self.got = self.whole(self.got, all && self.tries == 1 && self.hints == 0);
            self.grade = Some(match (all, self.tries, self.hints) {
                (true, 1, 0) => Grade::Good,
                (true, _, _) => Grade::Hard,
                _ => Grade::Again,
            });
        }
    }

    /// Computer Science has none, as they would give away facts that have to be learned.
    pub fn more_hints(&self) -> bool {
        self.topic().subject != Subject::Computing && self.hints + 1 < self.q.steps.len()
    }

    /// Exams only give whole marks, and full marks only for getting everything right first time.
    /// The one mark of a 1 mark question still counts on a second try.
    fn whole(&self, got: f32, perfect: bool) -> f32 {
        let most = self.q.marks as f32;
        if perfect { most } else { got.round().min((most - 1.0).max(if self.all_right() { 1.0 } else { 0.0 })) }
    }

    /// Shows the solution, which counts as not known.
    pub fn give_up(&mut self) {
        self.mark();
        self.done = true;
        self.got = self.whole(self.got, false);
        self.grade = Some(Grade::Again);
    }

    pub fn finish_in_test(&mut self) {
        self.mark();
        self.done = true;
        self.got = self.whole(self.q.marks as f32 * self.right() as f32 / self.q.fields.len().max(1) as f32, self.all_right());
        self.grade = Some(if self.all_right() { Grade::Good } else { Grade::Again });
    }

    /// Records the result. Called again if the student changes the grade.
    pub fn log(&mut self, st: &mut State, now: NaiveDate) {
        let Some(g) = self.grade else { return };
        let key = skill_key(self.skill);
        let same = |m: &Mistake| m.skill == self.skill && m.seed == self.seed;
        if self.before.is_none() {
            self.missed = st.mistakes.iter().find(|m| same(m)).cloned();
        } else if let Some(i) = st.mistakes.iter().position(same) {
            // the grade was changed: put this back as well, but keep the note
            match self.missed.clone() {
                Some(old) => st.mistakes[i] = Mistake { note: std::mem::take(&mut st.mistakes[i].note), ..old },
                None => drop(st.mistakes.remove(i)),
            }
        }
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
        let due = Some(now + Days::new(COMES_BACK));
        match (!self.all_right(), known) {
            (true, Some(m)) => (m.fixed, m.due) = (false, due),
            (true, None) => st.mistakes.push(Mistake { skill: self.skill.into(), seed: self.seed, day: now, typed: self.typed.clone(), due, ..Default::default() }),
            // getting it right straight after seeing the answer doesn't count
            (false, Some(m)) => m.fixed |= m.due() <= now,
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
/// A topic worth revising next, and why.
pub struct Next {
    pub topic: &'static Topic,
    pub why: String,
    pub worth: f32,
    /// Nothing on it has been tried yet.
    pub new: bool,
}

/// Where the most marks are likely to be gained: topics that lose marks, that
/// come up often in the papers and that have an exam soon.
pub fn next_up(st: &State, subject: Subject, now: NaiveDate, n: usize) -> Vec<Next> {
    let seen = st.evidence(subject);
    let reasons = st.reasons(now);
    let mut share: BTreeMap<&str, f32> = BTreeMap::new();
    for p in papers::all().iter().filter(|p| p.subject() == subject) {
        for q in &p.parts {
            let t = p.topics(q.label);
            for x in &t {
                *share.entry(x).or_default() += q.marks as f32 / t.len() as f32;
            }
        }
    }
    let total: f32 = share.values().sum::<f32>().max(1.0);
    let mut out: Vec<(f32, Next)> = TOPICS
        .iter()
        .filter(|t| t.subject == subject && st.taught(t.id))
        .filter_map(|t| {
            let days = st.days_to_exam(t, now)?;
            let e = seen.get(t.id).copied().unwrap_or_default();
            let (got, of) = (e.questions.0 + e.papers.0, e.questions.1 + e.papers.1);
            let weak = st.levels.get(t.id) == Some(&Level::Weak);
            if of > 0.0 && of - got < 0.5 && !weak {
                return None;
            }
            // with few marks to go on, it counts for less
            // marks lost through not knowing it matter more here than slips do
            let [know, slip, read, detail, time] = reasons.get(t.id).copied().unwrap_or_default();
            let said = know + slip + read + detail + time;
            let tilt = if said > 0.0 { 1.0 + (0.5 * (know + 0.5 * detail) - 0.5 * (slip + read + 0.5 * time)) / said.max(of - got) } else { 1.0 };
            let lost = ((of - got) * tilt + if weak { 3.0 } else { 1.0 }) / (of + 5.0);
            let often = (share.get(t.id).copied().unwrap_or(0.0) / total * TOPICS.iter().filter(|x| x.subject == subject).count() as f32).clamp(0.2, 4.0).sqrt();
            let level = if st.levels.get(t.id) == Some(&Level::Strong) { 0.7 } else { 1.0 };
            let mut why = if e.papers.1 - e.papers.0 >= 0.5 {
                format!("You got {} of {} marks on this in past papers", e.papers.0.round(), e.papers.1.round())
            } else if e.questions.1 - e.questions.0 >= 0.5 {
                format!("You got {}% on your latest questions", (e.questions.0 / e.questions.1 * 100.0).round())
            } else if weak {
                "You marked this as shaky".into()
            } else {
                "You haven’t tried any questions on this yet".into()
            };
            if know >= 2.0 && know * 2.0 > said {
                why += ", mostly because you didn’t know it";
            }
            let worth = lost * often * level * (1.0 + 30.0 / (days as f32 + 20.0));
            Some((worth, Next { topic: t, why, worth, new: of == 0.0 }))
        })
        .collect();
    out.sort_by(|a, b| b.0.total_cmp(&a.0));
    out.into_iter().take(n).map(|x| x.1).collect()
}

/// Questions got wrong that are ready to try again, the longest waiting first.
pub fn come_back(st: &State, subject: Option<Subject>, now: NaiveDate) -> Vec<(&'static str, u64)> {
    let mut v: Vec<_> = st.mistakes.iter().filter(|m| !m.fixed && m.due() <= now).filter_map(|m| {
        let s = questions::skill(&m.skill)?;
        let t = syllabus::topic(s.topic)?;
        (st.taught(t.id) && subject.is_none_or(|x| x == t.subject)).then_some((m.due(), s.id, m.seed))
    }).collect();
    v.sort_by_key(|m| m.0);
    v.into_iter().map(|m| (m.1, m.2)).collect()
}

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
    /// Each card graded so far: its grade, and what was known about it before.
    past: Vec<(Grade, Option<crate::state::Item>)>,
}

pub const GRADES: [(Grade, &str); 4] = [(Grade::Again, "Forgot"), (Grade::Hard, "Hard"), (Grade::Good, "Good"), (Grade::Easy, "Easy")];

impl CardRun {
    pub fn new(queue: Vec<Card>) -> CardRun {
        CardRun { total: queue.len(), queue, at: 0, shown: false, good: 0, past: vec![] }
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
        self.past.push((g, st.items.get(&card_key(&card.id)).cloned()));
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

    pub fn can_undo(&self) -> bool {
        !self.past.is_empty()
    }

    /// Goes back to the last card as if it hadn't been graded, with its answer showing.
    pub fn undo(&mut self, st: &mut State) -> bool {
        let Some((g, old)) = self.past.pop() else { return false };
        self.at -= 1;
        self.shown = true;
        let repeat = self.at >= self.total;
        if g == Grade::Again {
            self.queue.pop();
        } else if !repeat {
            self.good -= 1;
        }
        if !repeat {
            let key = card_key(&self.queue[self.at].id);
            if let Some(i) = st.log.iter().rposition(|e| e.key == key) {
                st.log.remove(i);
            }
            match old {
                Some(i) => st.items.insert(key, i),
                None => st.items.remove(&key),
            };
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::Score;

    fn now() -> NaiveDate {
        "2027-01-10".parse().unwrap()
    }

    #[test]
    fn marks_are_whole() {
        for s in crate::questions::all() {
            for wrong in 0..4 {
                let mut a = Attempt::new(s.id, 3).unwrap();
                for i in 0..a.typed.len() {
                    a.typed[i] = if i < wrong { "123456".into() } else { a.q.fields[i].model_answer() };
                }
                let mut t = Attempt::new(s.id, 3).unwrap();
                t.typed = a.typed.clone();
                a.check();
                if a.done {
                    assert!(a.got == a.q.marks as f32 || !a.all_right(), "{}", s.id);
                }
                a.check();
                if !a.done {
                    a.give_up();
                }
                t.finish_in_test();
                for x in [&a, &t] {
                    let most = x.q.marks as f32;
                    assert!(x.got.fract() == 0.0 && x.got >= 0.0 && x.got <= most, "{} {}", s.id, x.got);
                    assert!(x.all_right() || x.got < most, "{} full marks for a wrong answer", s.id);
                }
            }
        }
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
        // straight away doesn't count, but three days later does
        c.log(&mut st, now());
        assert!(!st.mistakes[0].fixed && come_back(&st, None, now()).is_empty());
        let later = now() + Days::new(3);
        assert_eq!(come_back(&st, Some(Subject::Maths), later), [("m.alg.surds", 9)]);
        assert!(come_back(&st, Some(Subject::Physics), later).is_empty());
        let mut c = Attempt { before: None, ..c };
        c.log(&mut st, later);
        assert!(st.mistakes[0].fixed && come_back(&st, None, later).is_empty());

        // saying it was right after all takes a new mistake off again
        let mut e = Attempt::new("m.alg.surds", 11).unwrap();
        e.give_up();
        e.log(&mut st, now());
        assert_eq!(st.mistakes.len(), 2);
        e.verdicts.iter_mut().for_each(|v| *v = Some(Verdict::Right));
        e.log(&mut st, now());
        assert_eq!(st.mistakes.len(), 1);
    }

    #[test]
    fn what_to_revise_next() {
        let mut st = State::default();
        assert_eq!(next_up(&st, Subject::Maths, now(), 4).len(), 4);
        // Pure 1, June 2023: everything right except the circle and the vectors
        let p = papers::find("ma1-2306").unwrap();
        let bad = ["3", "10"];
        let parts: Vec<_> = p.parts.iter().map(|q| (q.label.to_string(), if bad.contains(&q.label) { 0 } else { q.marks }, q.marks)).collect();
        st.scores.push(Score { paper: "ma1".into(), series: "June 2023".into(), id: p.id(), day: now(), marks: 88, out_of: 100, parts, ..Default::default() });
        let v = next_up(&st, Subject::Maths, now(), 2);
        let mut ids: Vec<_> = v.iter().map(|n| n.topic.id).collect();
        ids.sort();
        assert_eq!(ids, ["m.coord", "m.vec"]);
        assert!(v[0].why.contains("past papers"), "{}", v[0].why);
        st.levels.insert("m.vec".into(), Level::NotTaught);
        assert!(next_up(&st, Subject::Maths, now(), 9).iter().all(|n| n.topic.id != "m.vec"));
        // a score from before 0.9 can still be read
        let old = Score { paper: "ma1".into(), series: "June 2023".into(), marks: 91, out_of: 100, lost_on: "Lost marks on Q3 (−3), Q10 (−6)".into(), ..Default::default() };
        let q = old.by_question();
        assert_eq!((q.len(), q.iter().map(|x| x.1).sum::<u32>()), (15, 91));
        assert_eq!(q[2], ("3".into(), 0, 3));
    }

    #[test]
    fn computing_has_no_hints() {
        for s in questions::all() {
            let a = Attempt::new(s.id, 4).unwrap();
            let c = a.topic().subject == Subject::Computing;
            assert!(!(c && a.more_hints()));
        }
    }

    #[test]
    fn sets_and_plan() {
        let mut st = State::default();
        for s in Subject::all() {
            assert_eq!(mixed(&st, 20, Some(s), 3, now()).len(), 20);
        }
        for p in syllabus::PAPERS {
            syllabus::set_alfie(p.subject == Subject::Chemistry);
            let v = test_set(&st, p.id, 30, 7).unwrap();
            assert!(v.iter().all(|s| syllabus::topic(questions::skill(s).unwrap().topic).unwrap().papers.contains(&p.id)));
        }
        syllabus::set_alfie(false);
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
