//! Joins the progress from two devices. `base` is what they last agreed on, so
//! something only one of them changed is kept, and nothing is counted twice.

use crate::state::{Planned, State};
use serde::Serialize;
use serde::de::DeserializeOwned;
use std::collections::BTreeMap;

fn text<T: Serialize>(t: &T) -> String {
    serde_json::to_string(t).unwrap_or_default()
}

/// Things that can only be added or taken away. Repeats are kept.
fn list<T: Serialize + DeserializeOwned>(mine: &[T], theirs: &[T], base: Option<&[T]>) -> Vec<T> {
    let mut count: BTreeMap<String, [i32; 3]> = BTreeMap::new();
    let mut order = vec![];
    for (i, v) in [theirs, mine, base.unwrap_or(&[])].into_iter().enumerate() {
        for t in v {
            let k = text(t);
            let c = count.entry(k.clone()).or_insert_with(|| {
                order.push(k);
                [0; 3]
            });
            c[i] += 1;
        }
    }
    let mut out = vec![];
    for k in order {
        let [t, m, b] = count[&k];
        // added on both sides is the same thing arriving twice, such as when the
        // app was closed after sending but before noting that it had
        let n = match (m - b, t - b) {
            _ if base.is_none() => m.max(t),
            (x, y) if x >= 0 && y >= 0 => b + x.max(y),
            (x, y) if x <= 0 && y <= 0 => b + x.min(y),
            (x, y) => b + x + y,
        };
        out.extend((0..n).filter_map(|_| serde_json::from_str(&k).ok()));
    }
    out
}

/// Things with names. If both sides changed one, `pick` chooses.
fn map<T: Clone + Serialize>(mine: &BTreeMap<String, T>, theirs: &BTreeMap<String, T>, base: Option<&BTreeMap<String, T>>, pick: impl Fn(&T, &T) -> T) -> BTreeMap<String, T> {
    let same = |a: Option<&T>, b: Option<&T>| a.map(text) == b.map(text);
    let mut out = BTreeMap::new();
    for k in mine.keys().chain(theirs.keys()) {
        let (m, t, b) = (mine.get(k), theirs.get(k), base.and_then(|b| b.get(k)));
        let v = if same(m, t) || (base.is_some() && same(t, b)) {
            m.cloned()
        } else if base.is_some() && same(m, b) {
            t.cloned()
        } else {
            match (m, t) {
                (Some(m), Some(t)) => Some(pick(m, t)),
                (m, t) => m.or(t).cloned(),
            }
        };
        if let Some(v) = v {
            out.insert(k.clone(), v);
        }
    }
    out
}

/// Today's plan: the newer one, or if both are for the same day, whichever changed.
fn plan(mine: &State, theirs: &State, base: Option<&State>) -> Option<Planned> {
    let (Some(m), Some(t)) = (&mine.plan, &theirs.plan) else { return mine.plan.clone().or(theirs.plan.clone()) };
    let same = |a: &Planned, b: &Planned| a.day == b.day && a.tasks.len() == b.tasks.len() && a.tasks.iter().zip(&b.tasks).all(|(a, b)| (&a.kind, &a.of, a.subject) == (&b.kind, &b.of, b.subject));
    let old = base.and_then(|b| b.plan.as_ref());
    if m.day != t.day {
        return Some(if m.day > t.day { m } else { t }.clone());
    }
    if old == Some(m) { return Some(t.clone()) }
    if old == Some(t) { return Some(m.clone()) }
    let mut out = if text(m) >= text(t) { m } else { t }.clone();
    if same(m, t) {
        for (o, (a, b)) in out.tasks.iter_mut().zip(m.tasks.iter().zip(&t.tasks)) {
            o.done = a.done || b.done;
        }
    }
    Some(out)
}

pub fn merge(mine: &State, theirs: &State, base: Option<&State>) -> State {
    let named = |s: &State| -> BTreeMap<String, crate::state::Mistake> { s.mistakes.iter().map(|m| (format!("{}:{}", m.skill, m.seed), m.clone())).collect() };
    let own = |s: &State| -> BTreeMap<String, crate::state::OwnCard> { s.cards.iter().map(|c| (c.id.clone(), c.clone())).collect() };
    // where neither is newer, both devices have to choose the same one
    let either = |a: String, b: String| a >= b;
    let mut log = list(&mine.log, &theirs.log, base.map(|b| &b.log[..]));
    log.sort_by_key(|e| e.day);
    let mut scores = list(&mine.scores, &theirs.scores, base.map(|b| &b.scores[..]));
    scores.sort_by_key(|s| s.day);
    let mut mistakes: Vec<_> = map(&named(mine), &named(theirs), base.map(named).as_ref(), |m, t| {
        let mut v = if m.due != t.due { if m.due > t.due { m } else { t } } else if m.fixed != t.fixed { if m.fixed { m } else { t } } else if either(text(m), text(t)) { m } else { t }.clone();
        if v.note.is_empty() {
            v.note = if m.note.is_empty() { t.note.clone() } else { m.note.clone() };
        }
        v
    })
    .into_values()
    .collect();
    mistakes.sort_by_key(|m| m.day);
    let settings = match base {
        Some(b) if text(&mine.settings) != text(&b.settings) => mine.settings.clone(),
        _ => theirs.settings.clone(),
    };
    State {
        items: map(&mine.items, &theirs.items, base.map(|b| &b.items), |m, t| {
            if (m.last, m.reps, either(text(m), text(t))) >= (t.last, t.reps, false) && !((m.last, m.reps) == (t.last, t.reps) && !either(text(m), text(t))) { m.clone() } else { t.clone() }
        }),
        log,
        levels: map(&mine.levels, &theirs.levels, base.map(|b| &b.levels), |m, t| if base.is_some() { *m } else { *t }),
        mistakes,
        scores,
        cards: map(&own(mine), &own(theirs), base.map(own).as_ref(), |m, t| if base.is_some() { m.clone() } else { t.clone() }).into_values().collect(),
        dates: map(&mine.dates, &theirs.dates, base.map(|b| &b.dates), |m, t| if base.is_some() { *m } else { *t }),
        marks: map(&mine.marks, &theirs.marks, base.map(|b| &b.marks), |m, _| *m),
        tasks: mine.tasks.union(&theirs.tasks).cloned().collect(),
        why: map(&mine.why, &theirs.why, base.map(|b| &b.why), |m, t| if (m.day, text(m)) >= (t.day, text(t)) { m.clone() } else { t.clone() }),
        plan: plan(mine, theirs, base),
        settings,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plans_and_reasons_join() {
        use crate::state::{Planned, Task, Why};
        let why = |r: &str| Why { day: d(1), reason: r.into(), lost: 2.0, exam: String::new(), topics: vec!["m.alg".into()] };
        let task = |of: &str, done| Task { kind: "topic".into(), of: of.into(), minutes: 30, done, ..Default::default() };
        let mut base = State { plan: Some(Planned { day: d(1), tasks: vec![task("m.alg", false), task("m.vec", false)] }), ..Default::default() };
        base.why.insert("a".into(), why("slip"));
        let (mut mine, mut theirs) = (base.clone(), base.clone());
        mine.plan.as_mut().unwrap().tasks[0].done = true;
        theirs.plan.as_mut().unwrap().tasks[1].done = true;
        mine.why.insert("b".into(), why("know"));
        theirs.why.remove("a");
        let out = merge(&mine, &theirs, Some(&base));
        assert!(out.plan.unwrap().tasks.iter().all(|t| t.done));
        assert_eq!(out.why.into_keys().collect::<Vec<_>>(), ["b"]);
        // a newer day wins, and something unticked on one side stays unticked
        theirs.plan = Some(Planned { day: d(2), tasks: vec![] });
        assert_eq!(merge(&mine, &theirs, Some(&base)).plan.unwrap().day, d(2));
        assert_eq!(merge(&base, &mine, Some(&mine)).plan, base.plan);
    }

    #[test]
    fn finished_tasks_join() {
        let with = |k: &str| State { tasks: [k.to_string()].into(), ..State::default() };
        assert_eq!(merge(&with("a"), &with("b"), None).tasks.len(), 2);
    }

    #[test]
    fn bookmarks_join() {
        let day = |s: &str| s.parse::<chrono::NaiveDate>().unwrap();
        let with = |k: &[&str]| State { marks: k.iter().map(|k| (k.to_string(), day("2027-01-01"))).collect(), ..State::default() };
        let names = |s: State| s.marks.into_keys().collect::<Vec<_>>();
        // one added here and one there, and one taken off there
        let base = with(&["b:a:1", "f:x"]);
        assert_eq!(names(merge(&with(&["b:a:1", "b:a:2", "f:x"]), &with(&["b:a:3", "f:x"]), Some(&base))), ["b:a:2", "b:a:3", "f:x"]);
        assert_eq!(names(merge(&with(&["f:x"]), &with(&["f:y"]), None)), ["f:x", "f:y"]);
    }
    use crate::fsrs::Grade;
    use crate::state::{Level, Mistake, Score};
    use chrono::{Days, NaiveDate};

    fn d(n: u64) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 9, 1).unwrap() + Days::new(n)
    }
    fn did(s: &mut State, skill: &str, marks: f32, n: u64) {
        let t = crate::syllabus::topic(crate::questions::skill(skill).unwrap().topic).unwrap();
        s.record(&format!("s:{skill}"), t, if marks > 0.0 { Grade::Good } else { Grade::Again }, marks, 4.0, 60, d(n));
    }
    fn wrong(skill: &str, n: u64) -> Mistake {
        Mistake { skill: skill.into(), seed: 3, day: d(n), due: Some(d(n + 3)), ..Default::default() }
    }

    #[test]
    fn both_devices_end_the_same() {
        let mut base = State::default();
        did(&mut base, "m.alg.surds", 4.0, 0);
        base.levels.insert("m.alg".into(), Level::Weak);
        base.mistakes.push(wrong("m.alg.surds", 0));
        let (mut phone, mut pc) = (base.clone(), base.clone());
        did(&mut phone, "m.alg.surds", 0.0, 4);
        did(&mut phone, "m.alg.surds", 4.0, 5);
        phone.levels.insert("m.seq".into(), Level::Strong);
        phone.mistakes[0].fixed = true;
        did(&mut pc, "m.alg.surds", 4.0, 3);
        did(&mut pc, "m.alg.surds", 4.0, 3);
        pc.levels.remove("m.alg");
        pc.scores.push(Score { paper: "ma1".into(), series: "June 2023".into(), day: d(3), marks: 70, out_of: 100, ..Default::default() });
        pc.settings.new_cards = 25;
        let a = merge(&phone, &pc, Some(&base));
        let b = merge(&pc, &phone, Some(&base));
        assert_eq!(text(&a), text(&b));
        assert_eq!((a.log.len(), a.scores.len(), a.settings.new_cards), (5, 1, 25));
        assert_eq!(a.items["s:m.alg.surds"].last, d(5));
        assert!(!a.levels.contains_key("m.alg") && a.levels.contains_key("m.seq") && a.mistakes[0].fixed);
        // joining again changes nothing
        assert_eq!(text(&merge(&a, &a, Some(&a))), text(&a));
        // nor does a device that sent its progress but was closed before noting it
        assert_eq!(text(&merge(&phone, &a, Some(&base))), text(&a));
        assert_eq!(text(&merge(&pc, &a, Some(&base))), text(&a));
    }

    #[test]
    fn saving_and_loading_changes_nothing() {
        let mut s = State::default();
        for (i, q) in crate::questions::all().iter().enumerate() {
            for n in 0..4 {
                did(&mut s, q.id, if (i + n) % 3 == 0 { 0.0 } else { 4.0 }, (n * n * 3 + i % 5) as u64);
            }
        }
        let t = text(&s);
        assert_eq!(text(&serde_json::from_str::<State>(&t).unwrap()), t);
    }

    #[test]
    fn the_first_time_keeps_everything() {
        let (mut old, new) = (State::default(), State::default());
        did(&mut old, "m.alg.surds", 4.0, 1);
        old.settings.new_cards = 4;
        old.dates.insert("ma1".into(), d(200));
        // a new device takes what's stored, and a full one keeps its own as well
        assert_eq!(text(&merge(&new, &old, None)), text(&old));
        let mut other = State::default();
        did(&mut other, "m.alg.surds", 4.0, 2);
        let m = merge(&other, &old, None);
        assert_eq!((m.log.len(), m.settings.new_cards), (2, 4));
        // the same progress on both isn't doubled
        assert_eq!(merge(&old, &old, None).log.len(), 1);
    }

    #[test]
    fn marks_taken_back_stay_taken_back() {
        let mut base = State::default();
        did(&mut base, "m.alg.surds", 0.0, 1);
        base.scores.push(Score { paper: "ma1".into(), series: "June 2023".into(), day: d(1), marks: 50, out_of: 100, ..Default::default() });
        let (mut phone, mut pc) = (base.clone(), base.clone());
        phone.scores[0].marks = 60;
        phone.log.clear();
        did(&mut pc, "m.alg.surds", 4.0, 6);
        let m = merge(&pc, &phone, Some(&base));
        assert_eq!((m.log.len(), m.scores.len(), m.scores[0].marks), (1, 1, 60));
    }
}
