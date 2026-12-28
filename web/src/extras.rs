//! Search, quick sessions, the weekly summary, and things marked to come back to.

use crate::content;
use crate::html::rich;
use crate::questions;
use crate::reference;
use crate::session::{self, Attempt};
use crate::state::{self, Card, State};
use crate::syllabus::{self, Subject, TOPICS};
use crate::textbook::{self, plain};
use chrono::{Days, NaiveDate};
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// The name a formula is pinned under. It changes only if the formula does.
pub fn formula_key(page: &str, b: &reference::Block) -> Option<String> {
    let source = match b {
        reference::Block::Formula(n, m) | reference::Block::Molecule(n, m) => format!("{n}|{m}"),
        reference::Block::Table(t, h, r) => format!("{t}|{h:?}|{r:?}"),
        reference::Block::Note(_) | reference::Block::Periodic => return None,
    };
    let hash = source.bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3));
    Some(format!("f:{page}:{hash:016x}"))
}

/// Sections of the books that were bookmarked, in the order of the course.
pub fn bookmarks(st: &State) -> Value {
    let mut out: Vec<(usize, usize, Value)> = st.marks.keys().filter_map(|k| {
        let (id, name) = k.strip_prefix("b:")?.split_once(':')?;
        if let Some((n, g)) = textbook::guides().into_iter().enumerate().find(|g| g.1.id == id) {
            let at = g.sections.iter().position(|s| s.name == name)?;
            return Some((TOPICS.len() + n, at, json!({"id": id, "at": at, "name": name, "chapter": if g.number() > 0 { format!("{}: {}", g.place(), g.name) } else { g.name.into() }, "subject": g.slot(), "guide": true})));
        }
        let order = TOPICS.iter().position(|t| t.id == id && t.subject.studied())?;
        let at = textbook::chapter(id)?.sections.iter().position(|s| s.name == name)?;
        Some((order, at, json!({"id": id, "at": at, "name": name, "chapter": TOPICS[order].name, "subject": TOPICS[order].subject.slot()})))
    }).collect();
    out.sort_by_key(|x| (x.0, x.1));
    json!(out.into_iter().map(|x| x.2).collect::<Vec<_>>())
}

/// Everything holding a word that starts with each word typed.
/// Computer Science formulas have to be learned, so they're only ever found in the book.
pub fn search(st: &State, typed: &str) -> Value {
    let words: Vec<String> = plain(typed).split_whitespace().map(|w| format!(" {w}")).collect();
    if words.is_empty() || typed.trim().chars().count() < 2 {
        return json!({"labs": [], "books": [], "formulas": [], "cards": [], "topics": [], "more": {}});
    }
    let has = |t: &str| words.iter().all(|w| t.contains(w.as_str()));

    let books: Vec<Value> = textbook::find(typed).iter().filter_map(|(id, n, line)| {
        let (c, t) = (textbook::chapter(id)?, syllabus::topic(id)?);
        Some(json!({"id": id, "at": n, "chapter": t.name, "subject": t.subject.slot(), "name": c.sections[*n].name, "line": line}))
    }).collect();

    let mut formulas: Vec<(bool, Value)> = vec![];
    for subject in [1, 2] {
        for p in reference::booklet(subject) {
            for b in &p.blocks {
                let (name, body) = match b {
                    reference::Block::Formula(n, m) => (plain(n), plain(m)),
                    reference::Block::Molecule(n, _) => (plain(n), String::new()),
                    reference::Block::Table(t, h, r) => (plain(t), plain(&format!("{} {}", h.join(" "), r.iter().map(|r| r.join(" ")).collect::<Vec<_>>().join(" ")))),
                    _ => continue,
                };
                if has(&format!("{name}{}{body}", plain(p.name))) {
                    let slot = p.topics.first().and_then(|t| syllabus::topic(t)).map_or(subject, |t| t.subject.slot());
                    formulas.push((!has(&name), json!({"book": subject, "page": p.name, "subject": slot, "html": crate::block_html(b)})));
                }
            }
        }
    }
    formulas.sort_by_key(|f| f.0);

    let mut cards: Vec<(bool, Value)> = st.all_cards().iter()
        .filter(|c| c.topic.subject.studied() && !(c.topic.subject.slot() == 3 && !c.own && (c.front.contains('$') || c.back.contains('$'))))
        .filter_map(|c| {
            let front = plain(&c.front);
            has(&format!("{front}{}", plain(&c.back))).then(|| (!has(&front), json!({"front": rich(&c.front), "back": rich(&c.back), "topic": c.topic.name, "subject": c.topic.subject.slot()})))
        }).collect();
    cards.sort_by_key(|c| c.0);

    let mut topics: Vec<(bool, Value)> = TOPICS.iter().filter(|t| t.subject.studied()).filter_map(|t| {
        let kinds: Vec<&str> = questions::all().iter().filter(|s| s.topic == t.id && has(&plain(s.name))).map(|s| s.name).collect();
        let named = has(&plain(t.name));
        (named || !kinds.is_empty() || has(&plain(&format!("{} {}", t.name, t.covers)))).then(|| (!named, json!({
            "id": t.id, "name": t.name, "subject": t.subject.slot(), "line": if kinds.is_empty() { t.covers.to_string() } else { kinds.join(", ") },
            "questions": questions::all().iter().any(|q| q.topic == t.id), "cards": content::cards().iter().any(|c| c.topic.id == t.id),
        })))
    }).collect();
    topics.sort_by_key(|t| t.0);

    let mut labs: Vec<(bool, Value)> = crate::lab::mine().filter(|l| has(&plain(&format!("{} {} simulation experiment{}", l.name, l.about, if l.rp > 0 { " required practical" } else { "" })))).map(|l| (!has(&plain(l.name)), json!({"id": l.id, "name": l.name, "about": crate::html::inline(l.about)}))).collect();
    labs.sort_by_key(|l| l.0);

    let n = json!({"books": books.len(), "labs": labs.len(), "formulas": formulas.len(), "cards": cards.len(), "topics": topics.len()});
    let first = |v: Vec<(bool, Value)>, n: usize| v.into_iter().take(n).map(|x| x.1).collect::<Vec<_>>();
    json!({"labs": first(labs, 8), "books": books.into_iter().take(12).collect::<Vec<_>>(), "formulas": first(formulas, 8), "cards": first(cards, 10), "topics": first(topics, 6), "all": n})
}

/// Something useful for a few spare minutes: cards for up to 40% of the time, then
/// questions got wrong before and questions on weak topics.
pub fn quick(st: &State, subject: Subject, minutes: u32, seed: u64, now: NaiveDate) -> (Vec<Card>, Vec<Attempt>) {
    let mut cards = st.card_queue(Some(subject), now);
    cards.truncate((minutes as f32 * 0.4 * 4.0) as usize);
    let total = minutes as f32 - cards.len() as f32 / 4.0;
    let mut left = total;
    let mut out: Vec<Attempt> = vec![];
    let mut add = |a: Option<Attempt>, keep: f32| {
        let Some(a) = a else { return };
        // about 1.2 minutes for each mark, as in the exams
        let cost = a.q.marks as f32 * 1.2;
        if !out.iter().any(|o| o.skill == a.skill) && (out.is_empty() || left - cost >= keep) {
            left -= cost;
            out.push(a);
        }
    };
    // old mistakes leave room for something else
    for (s, n) in session::come_back(st, Some(subject), now) {
        add(Attempt::new(s, n), total * 0.4);
    }
    let weak: Vec<Vec<&'static str>> = session::next_up(st, subject, now, 4).iter().map(|n| {
        let mut v: Vec<&'static str> = questions::all().iter().filter(|s| s.topic == n.topic.id).map(|s| s.id).collect();
        crate::rng::Rng::new(seed).shuffle(&mut v);
        v
    }).collect();
    let mut n = seed;
    for round in 0..3 {
        for s in weak.iter().filter_map(|v| v.get(round)) {
            n += 31;
            add(Attempt::new(s, n), 0.0);
        }
    }
    for s in session::mixed(st, 12, Some(subject), seed, now) {
        n += 31;
        add(Attempt::new(s, n), 0.0);
    }
    (cards, out)
}

/// What was done in the last seven days, and the topics that went better than before.
pub fn week(st: &State, now: NaiveDate) -> Value {
    let from = now - Days::new(6);
    let before = from - Days::new(7);
    let cards: BTreeMap<String, usize> = st.all_cards().iter().map(|c| (state::card_key(&c.id), c.topic.subject.slot())).collect();
    let topic = |k: &str| k.strip_prefix("s:").and_then(questions::skill).and_then(|s| syllabus::topic(s.topic)).or_else(|| k.strip_prefix("w:").and_then(|k| content::written().iter().find(|w| w.id == k)).map(|w| w.topic));
    // questions, cards, papers and seconds, for this week and the one before
    let mut n = [[[0u32; 4]; 4]; 2];
    let mut marks: BTreeMap<&str, [Vec<(f32, f32)>; 2]> = BTreeMap::new();
    for e in &st.log {
        if e.day > now { continue }
        let t = topic(&e.key).filter(|t| t.subject.studied());
        if let Some(t) = t.filter(|_| e.key.starts_with("s:")) {
            marks.entry(t.id).or_default()[(e.day < from) as usize].push((e.marks, e.out_of));
        }
        if e.day < before { continue }
        let Some((slot, kind)) = t.map(|t| (t.subject.slot(), 0)).or_else(|| cards.get(&e.key).map(|s| (*s, 1))) else { continue };
        let w = &mut n[(e.day < from) as usize][slot];
        w[kind] += 1;
        w[3] += e.secs;
    }
    for s in st.scores.iter().filter(|s| s.day >= before && s.day <= now) {
        if let Some(p) = s.sat().filter(|p| p.subject().studied()) {
            n[(s.day < from) as usize][p.subject().slot()][2] += 1;
        }
    }
    let rate = |v: &[(f32, f32)]| {
        let of: f32 = v.iter().map(|x| x.1).sum();
        (v.len() >= 3 && of > 0.0).then(|| v.iter().map(|x| x.0).sum::<f32>() / of)
    };
    let mut better: Vec<(f32, Value)> = marks.iter().filter_map(|(id, [new, old])| {
        let (a, b) = (rate(&old[old.len().saturating_sub(12)..])?, rate(new)?);
        let t = syllabus::topic(id)?;
        (b - a >= 0.1).then(|| (b - a, json!({"id": id, "name": t.name, "subject": t.subject.slot(), "from": (a * 100.0).round(), "to": (b * 100.0).round()})))
    }).collect();
    better.sort_by(|a, b| b.0.total_cmp(&a.0));
    let row = |w: &[u32; 4]| json!({"questions": w[0], "cards": w[1], "papers": w[2], "minutes": w[3].div_ceil(60)});
    json!({
        "from": from.format("%-d %B").to_string(), "to": now.format("%-d %B").to_string(),
        "now": n[0].iter().map(row).collect::<Vec<_>>(), "before": n[1].iter().map(row).collect::<Vec<_>>(),
        "better": better.into_iter().take(6).map(|x| x.1).collect::<Vec<_>>(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fsrs::Grade;
    use crate::session::CardRun;

    fn now() -> NaiveDate {
        "2027-01-10".parse().unwrap()
    }

    #[test]
    fn everything_can_be_searched() {
        let st = State::default();
        let r = search(&st, "poisson");
        for k in ["books", "formulas", "cards", "topics"] {
            assert!(!r[k].as_array().unwrap().is_empty(), "{k}");
        }
        assert!(search(&st, "p")["books"].as_array().unwrap().is_empty());
        assert!(search(&st, "zzzz")["all"]["cards"] == 0);
        // Computer Science formulas stay in the book
        for w in ["logarithm", "mantissa", "binary search", "de morgan", "distributive", "big o", "complexity"] {
            let r = search(&st, w);
            assert!(r["formulas"].as_array().unwrap().iter().all(|f| f["subject"] != 3), "{w}");
            assert!(r["cards"].as_array().unwrap().iter().all(|c| c["subject"] != 3 || !format!("{}{}", c["front"], c["back"]).contains("<math")), "{w}");
        }
    }

    #[test]
    fn a_quick_session_fits_its_time() {
        let st = State::default();
        for s in Subject::all() {
            for m in [5, 10, 20] {
                for seed in 1..6 {
                    let (c, q) = quick(&st, s, m, seed, now());
                    let time = c.len() as f32 / 4.0 + q.iter().map(|a| a.q.marks as f32 * 1.2).sum::<f32>();
                    assert!(!q.is_empty() && c.iter().all(|c| c.topic.subject == s) && q.iter().all(|a| a.topic().subject == s));
                    assert!(time <= m as f32 + 0.1 || q.len() == 1, "{m} minutes took {time}");
                }
            }
        }
        // an old mistake comes first
        let mut st = State::default();
        st.mistakes.push(state::Mistake { skill: "m.alg.surds".into(), seed: 4, day: "2027-01-01".parse().unwrap(), ..Default::default() });
        let (_, q) = quick(&st, Subject::Maths, 10, 1, now());
        assert!(q[0].skill == "m.alg.surds" && q.len() > 1);
    }

    #[test]
    fn the_week_adds_up() {
        let mut st = State::default();
        let mut log = |day: &str, key: &str, marks: f32| st.log.push(state::Entry { day: day.parse().unwrap(), key: key.into(), marks, out_of: 4.0, secs: 90 });
        for _ in 0..3 { log("2026-12-20", "s:m.alg.surds", 1.0) }
        for _ in 0..3 { log("2027-01-04", "s:m.alg.surds", 4.0) }
        log("2027-01-03", "s:m.alg.surds", 1.0);
        let w = week(&st, now());
        assert_eq!((w["now"][0]["questions"].as_u64(), w["before"][0]["questions"].as_u64(), w["now"][0]["minutes"].as_u64()), (Some(3), Some(1), Some(5)));
        assert_eq!((w["better"][0]["from"].as_f64(), w["better"][0]["to"].as_f64()), (Some(25.0), Some(100.0)));
    }

    #[test]
    fn a_card_can_be_undone() {
        let mut st = State::default();
        let mut r = CardRun::new(st.card_queue(Some(Subject::Maths), now()).into_iter().take(3).collect());
        let blank = serde_json::to_string(&st).unwrap();
        assert!(!r.undo(&mut st));
        r.grade(&mut st, Grade::Good, 5, now());
        let one = serde_json::to_string(&st).unwrap();
        r.grade(&mut st, Grade::Again, 5, now());
        assert_eq!(r.queue.len(), 4);
        assert!(r.undo(&mut st) && r.queue.len() == 3 && r.at == 1 && r.shown && serde_json::to_string(&st).unwrap() == one);
        assert!(r.undo(&mut st) && r.good == 0 && serde_json::to_string(&st).unwrap() == blank);
        // a forgotten card shown again at the end is only practice, and undoing it changes no progress
        for g in [Grade::Again, Grade::Good, Grade::Good] { r.grade(&mut st, g, 5, now()); }
        let before = serde_json::to_string(&st).unwrap();
        r.grade(&mut st, Grade::Good, 5, now());
        assert!(r.undo(&mut st) && r.at == 3 && serde_json::to_string(&st).unwrap() == before);
    }

    #[test]
    fn pins_and_bookmarks() {
        let mut st = State::default();
        let c = &textbook::chapters()[0];
        st.marks.insert(format!("b:{}:{}", c.topic, c.sections[1].name), now());
        st.marks.insert("b:gone:Nothing".into(), now());
        let b = bookmarks(&st);
        assert!(b.as_array().unwrap().len() == 1 && b[0]["at"] == 1);
        for alfie in [false, true] {
            syllabus::set_alfie(alfie);
            for s in [1, 2] {
                let keys: Vec<String> = reference::booklet(s).iter().flat_map(|p| p.blocks.iter().filter_map(|b| formula_key(p.name, b)).collect::<Vec<_>>()).collect();
                let mut one = keys.clone();
                one.sort();
                one.dedup();
                assert_eq!(one.len(), keys.len(), "two formulas share a name in booklet {s}");
            }
        }
        syllabus::set_alfie(false);
    }
}
