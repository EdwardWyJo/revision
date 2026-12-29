//! Flashcards, formulae and written questions, read from the files in `content`.
//!
//! Cards:    `# topic`, then `front :: back`, with ` // ` for a new line.
//! Formulae: `# topic`, then `name :: maths :: learn|given`, and an optional note.
//! Written:  `? topic marks`, the question, then one `* ` line for each mark.

use crate::state::Card;
use crate::syllabus::{self, Topic};
use std::sync::LazyLock;

pub struct Formula {
    pub topic: &'static Topic,
    pub name: &'static str,
    pub maths: String,
    /// True if it is not in the exam's formula booklet.
    pub learn: bool,
    pub note: &'static str,
}

pub struct Written {
    pub id: String,
    pub topic: &'static Topic,
    pub marks: u32,
    pub text: String,
    pub points: Vec<&'static str>,
}

const CARDS: [&str; 7] = [
    include_str!("../content/cards_maths.txt"),
    include_str!("../content/cards_further.txt"),
    include_str!("../content/cards_physics.txt"),
    include_str!("../content/cards_chemistry.txt"),
    include_str!("../content/cards_computing.txt"),
    include_str!("../content/cards_more.txt"),
    include_str!("../content/cards_spec.txt"),
];

/// A stable name for a card, so its history survives reordering the files.
fn hash(topic: &str, text: &str) -> String {
    let h = topic.bytes().chain(text.bytes()).fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3));
    format!("{h:016x}")
}

fn lines(s: &str) -> String {
    s.split(" // ").map(str::trim).collect::<Vec<_>>().join("\n")
}

/// Walks lines under `# topic` headings.
fn sections(src: &'static str) -> impl Iterator<Item = (&'static Topic, &'static str)> {
    let mut topic = None;
    src.lines().filter_map(move |l| {
        if let Some(t) = l.strip_prefix("# ") {
            topic = Some(syllabus::topic(t.trim()).unwrap_or_else(|| panic!("unknown topic {t}")));
            return None;
        }
        if l.trim().is_empty() { None } else { Some((topic?, l)) }
    })
}

static FORMULAE: LazyLock<Vec<Formula>> = LazyLock::new(|| {
    sections(include_str!("../content/formulae.txt"))
        .filter_map(|(topic, l)| {
            let p: Vec<&str> = l.split(" :: ").collect();
            Some(Formula { topic, name: p[0], maths: format!("$${}$$", p.get(1)?), learn: *p.get(2)? == "learn", note: p.get(3).unwrap_or(&"") })
        })
        .collect()
});

static ALL_CARDS: LazyLock<Vec<Card>> = LazyLock::new(|| {
    let mut v: Vec<Card> = CARDS
        .iter()
        .flat_map(|src| sections(src))
        .filter_map(|(topic, l)| {
            let (front, back) = l.split_once(" :: ")?;
            Some(Card { id: hash(topic.id, front), topic, front: lines(front), back: lines(back), own: false })
        })
        .collect();
    // everything that isn't in the formula booklet is worth a card
    v.extend(formulae().iter().filter(|f| f.learn).map(|f| Card {
        id: hash(f.topic.id, &format!("formula {}", f.name)),
        topic: f.topic,
        front: format!("**Formula to know**\n{}", f.name),
        back: format!("{}\n{}", split_wide(&f.maths), f.note).trim().to_owned(),
        own: false,
    }));
    v
});

static WRITTEN: LazyLock<Vec<Written>> = LazyLock::new(|| {
    let mut v: Vec<Written> = vec![];
    for l in include_str!("../content/written.txt").lines() {
        if let Some(h) = l.strip_prefix("? ") {
            let (t, m) = h.split_once(' ').unwrap_or((h, "0"));
            let topic = syllabus::topic(t).unwrap_or_else(|| panic!("unknown topic {t}"));
            v.push(Written { id: String::new(), topic, marks: m.trim().parse().unwrap_or(0), text: String::new(), points: vec![] });
        } else if let Some(w) = v.last_mut() {
            if let Some(p) = l.strip_prefix("* ") {
                w.points.push(p);
            } else if !l.trim().is_empty() {
                if !w.text.is_empty() {
                    w.text.push('\n');
                }
                w.text.push_str(l);
            }
        }
    }
    for w in &mut v {
        w.id = hash(w.topic.id, &w.text);
    }
    v
});

/// Puts results separated by `\qquad` on their own lines.
pub fn split_wide(maths: &str) -> String {
    maths.trim_matches('$').split(r"\qquad").map(|p| format!("$${}$$", p.trim())).collect::<Vec<_>>().join("\n")
}

pub fn cards() -> &'static [Card] {
    &ALL_CARDS
}
pub fn formulae() -> &'static [Formula] {
    &FORMULAE
}
pub fn written() -> &'static [Written] {
    &WRITTEN
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tex::problems;
    use std::collections::HashSet;

    #[test]
    fn content_is_sound() {
        let mut bad = vec![];
        // every line of every file was understood
        let n: usize = CARDS.iter().flat_map(|c| c.lines()).filter(|l| !l.is_empty() && !l.starts_with("# ")).count();
        assert_eq!(n + formulae().iter().filter(|f| f.learn).count(), cards().len());
        for c in cards() {
            for t in [&c.front, &c.back] {
                bad.extend(problems(t).into_iter().map(|p| format!("{}: {p}", c.front)));
                if t.trim().is_empty() || t.contains("//") || t.contains("::") {
                    bad.push(format!("{}: badly split", c.front));
                }
            }
        }
        for f in formulae() {
            bad.extend([f.name, &f.maths, f.note].iter().flat_map(|t| problems(t)).map(|p| format!("{}: {p}", f.name)));
            bad.extend(problems(&split_wide(&f.maths)));
        }
        for l in include_str!("../content/formulae.txt").lines().filter(|l| !l.is_empty() && !l.starts_with("# ")) {
            let p: Vec<&str> = l.split(" :: ").collect();
            if p.len() < 3 || !["learn", "given"].contains(&p[2]) {
                bad.push(format!("bad formula line: {l}"));
            }
        }
        for w in written() {
            bad.extend(problems(&w.text).into_iter().chain(w.points.iter().flat_map(|p| problems(p))).map(|p| format!("{}: {p}", w.text)));
            if w.marks as usize != w.points.len() || w.text.is_empty() {
                bad.push(format!("{}: {} marks but {} points", w.text, w.marks, w.points.len()));
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
        assert_eq!(cards().iter().map(|c| &c.id).collect::<HashSet<_>>().len(), cards().len());
        assert_eq!(written().iter().map(|c| &c.id).collect::<HashSet<_>>().len(), written().len());
    }

    #[test]
    fn every_topic_is_covered() {
        for t in syllabus::TOPICS {
            let cards = cards().iter().filter(|c| c.topic.id == t.id).count();
            let skills = crate::questions::all().iter().filter(|s| s.topic == t.id).count();
            let written = written().iter().filter(|w| w.topic.id == t.id).count();
            assert!(cards >= 3, "{} has {cards} cards", t.id);
            assert!(skills + written > 0, "{} has no questions", t.id);
        }
    }
}
