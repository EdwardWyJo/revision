//! The question bank. Every skill builds a fresh question from a seed.

mod chemistry;
mod computing;
mod core_pure;
mod decision;
mod further_stats;
mod physics;
mod pure;
mod spec;
mod stats_mech;

use crate::model::Question;
use crate::rng::Rng;
use std::collections::HashMap;
use std::sync::LazyLock;

pub struct Skill {
    pub id: &'static str,
    pub topic: &'static str,
    pub name: &'static str,
    make: fn(&mut Rng) -> Question,
}

const fn s(id: &'static str, topic: &'static str, name: &'static str, make: fn(&mut Rng) -> Question) -> Skill {
    Skill { id, topic, name, make }
}

impl Skill {
    pub fn question(&self, seed: u64) -> Question {
        (self.make)(&mut Rng::new(seed))
    }
}

static ALL: LazyLock<Vec<&'static Skill>> = LazyLock::new(|| {
    [pure::SKILLS, stats_mech::SKILLS, core_pure::SKILLS, further_stats::SKILLS, decision::SKILLS, physics::SKILLS, chemistry::SKILLS, computing::SKILLS, spec::SKILLS]
        .into_iter()
        .flatten()
        .collect()
});
static BY_ID: LazyLock<HashMap<&'static str, &'static Skill>> = LazyLock::new(|| ALL.iter().map(|s| (s.id, *s)).collect());

pub fn all() -> &'static [&'static Skill] {
    &ALL
}
pub fn skill(id: &str) -> Option<&'static Skill> {
    BY_ID.get(id).copied()
}

/// Used in debug builds and tests to check an answer a second way.
fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-5 * (1.0 + a.abs() + b.abs())
}

/// Checks that `d` is the derivative of `g` across a range.
#[cfg(debug_assertions)]
fn is_derivative(d: &str, g: &str, lo: f64, hi: f64) -> bool {
    use crate::expr::parse;
    let (d, g) = (parse(d).unwrap(), parse(g).unwrap());
    (1..6).all(|i| {
        let x = lo + (hi - lo) * i as f64 / 6.0;
        let h = 1e-5;
        let num = (g.eval(&[('x', x + h)]) - g.eval(&[('x', x - h)])) / (2.0 * h);
        (num - d.eval(&[('x', x)])).abs() < 1e-4 * (1.0 + num.abs())
    })
}
#[cfg(not(debug_assertions))]
fn is_derivative(_: &str, _: &str, _: f64, _: f64) -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Answer, Verdict};
    use crate::tex::problems;

    /// Builds hundreds of versions of every question: checks that nothing
    /// panics, the model answer is marked right, and the maths can be drawn.
    #[test]
    fn every_skill_makes_sound_questions() {
        let mut bad = vec![];
        for s in all() {
            assert!(crate::syllabus::topic(s.topic).is_some(), "{} has an unknown topic", s.id);
            for seed in 0..400 {
                let at = format!("{} seed {seed}", s.id);
                let Ok(q) = std::panic::catch_unwind(|| s.question(seed)) else {
                    bad.push(format!("{at}: panicked"));
                    break;
                };
                if q.fields.is_empty() || q.steps.is_empty() || q.marks == 0 {
                    bad.push(format!("{at}: incomplete"));
                }
                for f in &q.fields {
                    if f.check(&f.model_answer()) != Verdict::Right {
                        bad.push(format!("{at}: “{}” rejects its own answer {}", f.label, f.model_answer()));
                    }
                    match &f.answer {
                        Answer::Num { v, .. } if !v.is_finite() => bad.push(format!("{at}: answer is {v}")),
                        Answer::Choice { options, .. } => {
                            let mut o = options.clone();
                            o.sort();
                            o.dedup();
                            if o.len() != options.len() {
                                bad.push(format!("{at}: repeated options {options:?}"));
                            }
                        }
                        _ => {}
                    }
                }
                let mut texts = vec![q.text.clone()];
                texts.extend(q.steps.iter().cloned());
                for f in &q.fields {
                    texts.extend([f.label.clone(), f.shown.clone(), f.unit.clone()]);
                    if let Answer::Choice { options, .. } = &f.answer {
                        texts.extend(options.iter().cloned());
                    }
                }
                for t in &texts {
                    // "1x" and "1 sin x" should be written without the 1
                    for w in ["sin", "cos", "tan", "sec", "cosec", "ln", "sqrt", "pi", "theta", "lambda", "mathbf"] {
                        let w = format!("1\\{w}");
                        if t.match_indices(&w).any(|(i, _)| !t[..i].ends_with(|c: char| c.is_ascii_digit() || c == '.') && !t[i + w.len()..].starts_with(|c: char| c.is_ascii_alphabetic())) {
                            bad.push(format!("{at}: a stray 1 in “{t}”"));
                        }
                    }
                    for p in problems(t) {
                        bad.push(format!("{at}: {p}"));
                    }
                    if t.contains("NaN") || t.contains("inf") && t.contains("$inf") {
                        bad.push(format!("{at}: not a number in “{t}”"));
                    }
                }
            }
        }
        bad.dedup_by(|a, b| a.split(" seed").next() == b.split(" seed").next());
        assert!(bad.is_empty(), "{} problems:\n{}", bad.len(), bad[..bad.len().min(80)].join("\n"));
    }

    /// Prints one of each question for reading through: `cargo test dump -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn dump() {
        let seed = std::env::var("SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(7);
        for s in all() {
            let q = s.question(seed);
            println!("## {} [{}] {}", s.id, q.marks, q.text);
            for f in &q.figures {
                match f {
                    crate::model::Figure::Table { rows, .. } => rows.iter().for_each(|r| println!("  | {}", r.join(" | "))),
                    crate::model::Figure::Network { edges, nodes, .. } => println!("  net {}", edges.iter().map(|e| format!("{}{}{}", nodes[e.0].0, nodes[e.1].0, e.2)).collect::<Vec<_>>().join(" ")),
                }
            }
            for t in &q.steps {
                println!("  > {t}");
            }
            for f in &q.fields {
                let o = if let Answer::Choice { options, .. } = &f.answer { format!(" of {options:?}") } else { String::new() };
                println!("  = {}: {} {}{o}", f.label, f.shown, f.unit);
            }
        }
    }

    #[test]
    fn skills_vary_and_ids_are_unique() {
        assert_eq!(BY_ID.len(), ALL.len());
        for s in all() {
            let texts: std::collections::HashSet<String> =
                (0..40).map(|i| { let q = s.question(i); format!("{}{:?}", q.text, q.figures) }).collect();
            assert!(texts.len() >= 4, "{} only has {} versions", s.id, texts.len());
        }
    }
}
