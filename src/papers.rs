//! The list of past papers on the exam boards' own websites. Only links and
//! question numbers are kept: the papers themselves belong to the boards.

use crate::syllabus::Subject;
use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub label: &'static str,
    pub marks: u32,
    /// Counted from 1.
    pub page: usize,
    /// How far down that page the question starts, from 0 to 1, if another ends above it.
    pub top: f32,
    /// The question itself, if its introduction has a page to itself.
    pub last: usize,
    /// Where the answer book has diagrams and grids for it, or 0.
    pub book: usize,
    /// Answered by choosing A, B, C or D.
    pub choice: bool,
    /// The right one of them.
    /// Now and then the board accepts either of two, such as "BC".
    pub answer: String,
    /// Its parts, such as (a) and (b)(i). Those marked together share a row.
    pub boxes: Vec<(Vec<&'static str>, u32)>,
    /// How each of its answers is given: q on the question itself, d a drawing, w words, m maths.
    pub ways: &'static str,
    /// The page of the mark scheme it starts on, or 0 if that isn't known.
    pub scheme: usize,
}

#[derive(Clone, Debug)]
pub struct Past {
    pub paper: &'static str,
    /// Year and month, such as 2306.
    pub series: &'static str,
    pub question: Option<String>,
    pub scheme: Option<String>,
    /// Empty if the question numbers aren't known.
    pub parts: Vec<Part>,
}

/// The separate booklets papers come in: id, exam it belongs to, name, marks, minutes.
pub const BOOKLETS: &[(&str, &str, &str, u32, u32)] = &[
    ("ma1", "ma1", "Pure Mathematics 1", 100, 120),
    ("ma2", "ma2", "Pure Mathematics 2", 100, 120),
    ("ma3", "ma3", "Statistics and Mechanics", 100, 120),
    ("ma31", "ma3", "Statistics", 50, 60),
    ("ma32", "ma3", "Mechanics", 50, 60),
    ("fm1", "fm1", "Core Pure 1", 75, 90),
    ("fm2", "fm2", "Core Pure 2", 75, 90),
    ("fs1", "fs1", "Further Statistics 1", 75, 90),
    ("d1", "d1", "Decision Mathematics 1", 75, 90),
    ("ph1", "ph1", "Paper 1", 85, 120),
    ("ph2", "ph2", "Paper 2", 85, 120),
    ("ph3a", "ph3", "Paper 3A: practical skills", 45, 70),
    ("ph3b", "ph3", "Paper 3B: astrophysics", 35, 50),
    ("ch1", "ch1", "Paper 1: inorganic and physical", 105, 120),
    ("ch2", "ch2", "Paper 2: organic and physical", 105, 120),
    ("ch3", "ch3", "Paper 3: any topic and practical skills", 90, 120),
    ("cs1", "cs1", "Computer Systems", 140, 150),
    ("cs2", "cs2", "Algorithms and Programming", 140, 150),
];

fn link(s: &str) -> Option<String> {
    let s = s.trim();
    Some(match s.split_once(':')? {
        ("P", f) => format!("https://qualifications.pearson.com/content/dam/pdf/A-Level/Mathematics/2017/Exam-materials/{f}"),
        ("A", f) => format!("https://filestore.aqa.org.uk/sample-papers-and-mark-schemes/{f}"),
        ("O", f) => format!("https://www.ocr.org.uk/Images/{f}"),
        _ => s.into(),
    })
}

pub fn all() -> &'static [Past] {
    static ALL: OnceLock<Vec<Past>> = OnceLock::new();
    ALL.get_or_init(|| {
        include_str!("../content/papers.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
            .filter_map(|l| {
                let mut f = l.split('|');
                let (paper, series) = f.next()?.trim().split_once(' ')?;
                let (question, scheme) = (link(f.next()?), link(f.next()?));
                let mut parts: Vec<Part> = f
                    .next()?
                    .split_whitespace()
                    .filter_map(|p| {
                        let (label, rest) = p.split_once(':')?;
                        let (marks, page) = rest.split_once('@')?;
                        let (page, book) = page.split_once('+').unwrap_or((page, "0"));
                        let (page, last) = page.split_once('-').unwrap_or((page, page.split('~').next()?));
                        let (page, top) = page.split_once('~').unwrap_or((page, "0"));
                        Some(Part { label, marks: marks.parse().ok()?, page: page.parse().ok()?, top: top.parse::<f32>().ok()? / 100.0, last: last.parse().ok()?, book: book.parse().ok()?, choice: false, answer: String::new(), boxes: vec![], ways: "", scheme: 0 })
                    })
                    .collect();
                if let Some(many) = match paper { "ph1" | "ph2" => Some(25), "ch3" => Some(30), _ => None } {
                    // the last section is all multiple choice
                    let n = parts.len().saturating_sub(many);
                    let key = include_str!("../content/choices.txt").lines().filter_map(|l| l.split_once(" | ")).find(|l| l.0.split_once(' ') == Some((paper, series)));
                    let mut key = key.map_or("", |k| k.1.trim()).split_whitespace();
                    for p in &mut parts[n..] {
                        (p.choice, p.answer) = (true, key.next().unwrap_or("").to_string());
                    }
                }
                if let Some(l) = include_str!("../content/parts.txt").lines().find(|l| l.split('|').next().is_some_and(|i| i.trim().split_once(' ') == Some((paper, series)))) {
                    for q in l.split('|').skip(1) {
                        let mut w = q.split_whitespace();
                        let label = w.next()?;
                        let part = parts.iter_mut().find(|p| p.label == label)?;
                        part.boxes = w.filter_map(|b| b.split_once(':')).filter_map(|(l, m)| Some((l.split('+').collect(), m.parse().ok()?))).collect();
                    }
                }
                if let Some(l) = include_str!("../content/ways.txt").lines().find(|l| l.split('|').next().is_some_and(|i| i.trim().split_once(' ') == Some((paper, series)))) {
                    for (label, ways) in l.split('|').nth(1).unwrap_or("").split_whitespace().filter_map(|q| q.split_once('=')) {
                        if let Some(p) = parts.iter_mut().find(|p| p.label == label) { p.ways = ways }
                    }
                }
                if let Some(l) = include_str!("../content/schemes.txt").lines().find(|l| l.split('|').next().is_some_and(|i| i.trim().split_once(' ') == Some((paper, series)))) {
                    for (label, page) in l.split('|').nth(1).unwrap_or("").split_whitespace().filter_map(|q| q.split_once('@')) {
                        if let Some(p) = parts.iter_mut().find(|p| p.label == label) { p.scheme = page.parse().unwrap_or(0) }
                    }
                }
                Some(Past { paper, series, question, scheme, parts })
            })
            .collect()
    })
}

impl Past {
    pub fn id(&self) -> String {
        format!("{}-{}", self.paper, self.series)
    }
    fn booklet(&self) -> &'static (&'static str, &'static str, &'static str, u32, u32) {
        BOOKLETS.iter().find(|b| b.0 == self.paper).unwrap_or(&BOOKLETS[0])
    }
    pub fn exam(&self) -> &'static str {
        self.booklet().1
    }
    pub fn subject(&self) -> Subject {
        crate::syllabus::paper(self.exam()).map_or(Subject::Maths, |p| p.subject)
    }
    pub fn name(&self) -> &'static str {
        self.booklet().2
    }
    /// The page after the last question: the answer book's cover, or the end.
    pub fn end(&self, pages: usize) -> usize {
        self.parts.iter().map(|p| p.book).find(|b| *b > 0).map_or(pages + 1, |b| b - 1)
    }
    /// The pages question `i` is on: the first, and the one after the last.
    pub fn span(&self, i: usize, pages: usize) -> (usize, usize) {
        let p = &self.parts[i];
        let next = self.parts[i + 1..].iter().map(|q| q.page).find(|n| *n > p.page).unwrap_or(self.end(pages));
        (p.page, next.min(p.page + 5).max(p.last + 1))
    }
    /// How far down its last page question `i` goes, if the next one starts there.
    /// The parts of one question are kept together, as they share an introduction.
    pub fn bottom(&self, i: usize, pages: usize) -> f32 {
        let whole = |p: &Part| p.label.split('.').next();
        let end = self.span(i, pages).1 - 1;
        self.parts[i + 1..].iter().find(|q| whole(q) != whole(&self.parts[i])).filter(|q| q.page == end && q.top > 0.0).map_or(1.0, |q| q.top)
    }
    /// What a question is about.
    pub fn topics(&self, label: &str) -> Vec<&'static str> {
        static BY: OnceLock<HashMap<&'static str, HashMap<&'static str, Vec<&'static str>>>> = OnceLock::new();
        let by = BY.get_or_init(|| {
            include_str!("../content/topics.txt").lines().filter(|l| !l.starts_with('#')).filter_map(|l| l.split_once(' ')).map(|(id, q)| {
                (id, q.split(' ').filter_map(|x| x.split_once('=')).map(|(l, t)| (l, t.split(',').collect())).collect())
            }).collect()
        });
        by.get(self.id().as_str()).and_then(|q| q.get(label)).cloned().unwrap_or_default()
    }
    pub fn marks(&self) -> u32 {
        self.booklet().3
    }
    pub fn minutes(&self) -> u32 {
        self.booklet().4
    }
    pub fn when(&self) -> String {
        format!("{} 20{}", if self.series.ends_with("06") { "June" } else { "Autumn" }, &self.series[..2])
    }
}

pub fn find(id: &str) -> Option<&'static Past> {
    all().iter().find(|p| p.id() == id)
}

/// Which paper a file is, from the name it has on the board's site. Gives the
/// paper's id with -q for the questions or -m for the mark scheme.
pub fn recognise(file: &str) -> Option<String> {
    let bare = |s: &str| {
        let s = s.rsplit(['/', '\\']).next().unwrap_or(s).to_lowercase();
        let s = s.strip_suffix(".pdf").unwrap_or(&s).to_string();
        // a second download is saved as "name (1)" or "name 2"
        s.split([' ', '(']).next().unwrap_or("").to_string()
    };
    let f = bare(file);
    for p in all() {
        for (link, end) in [(&p.question, "q"), (&p.scheme, "m")] {
            let key = format!("{}-{end}", p.id());
            if f == key || link.as_ref().is_some_and(|l| bare(l) == f) {
                return Some(key);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn mark_scheme_pages_go_in_order() {
        for p in all().iter().filter(|p| p.scheme.is_some() && !p.parts.is_empty()) {
            assert!(p.parts.iter().all(|q| q.scheme > 0), "{} has a question with no mark scheme page", p.id());
            assert!(p.parts.windows(2).all(|w| w[0].scheme <= w[1].scheme && w[1].scheme - w[0].scheme < 9), "{}", p.id());
        }
    }

    #[test]
    fn every_paper_adds_up() {
        assert!(all().len() > 100);
        for p in all() {
            for q in &p.parts {
                let t = p.topics(q.label);
                assert!(!t.is_empty() && t.iter().all(|t| crate::syllabus::topic(t).is_some_and(|t| t.papers.contains(&p.exam()) || ["cs2", "ch1", "ch2", "ch3"].contains(&p.exam()))), "{} {}: {t:?}", p.id(), q.label);
            }
        }
        let mut seen = HashSet::new();
        for p in all() {
            assert!(seen.insert(p.id()), "{} is listed twice", p.id());
            assert!(BOOKLETS.iter().any(|b| b.0 == p.paper) && (p.subject() == Subject::Computing || p.question.is_some() | p.scheme.is_some()));
            assert_eq!(p.parts.iter().map(|q| q.marks).sum::<u32>(), p.marks(), "{}", p.id());
            assert!(p.parts.iter().all(|q| q.marks > 0 && q.page > (p.subject() != Subject::Computing) as usize), "{}", p.id());
            assert!(p.parts.windows(2).all(|w| w[0].page <= w[1].page), "{} pages", p.id());
        }
    }
    #[test]
    fn every_answer_has_a_way_to_give_it() {
        for p in all() {
            for q in p.parts.iter().filter(|q| !q.choice) {
                assert_eq!(q.ways.len(), q.boxes.len().max(1), "{} {}", p.id(), q.label);
                assert!(q.ways.chars().all(|c| "qdwm".contains(c)), "{} {}", p.id(), q.label);
            }
        }
        // filling in a decay equation is done on the question
        assert_eq!(find("ph1-1706").unwrap().parts[0].ways, "q");
        assert_eq!(find("ph1-1706").unwrap().parts[1].ways, "w");
    }
    #[test]
    fn boxes_add_up() {
        let mut n = 0;
        for p in all() {
            for q in p.parts.iter().filter(|q| !q.boxes.is_empty()) {
                assert_eq!(q.boxes.iter().map(|b| b.1).sum::<u32>(), q.marks, "{} {}", p.id(), q.label);
                let names: Vec<_> = q.boxes.iter().flat_map(|b| b.0.iter()).collect();
                assert_eq!(names.iter().collect::<HashSet<_>>().len(), names.len(), "{} {}", p.id(), q.label);
                assert!(names.iter().all(|n| n.starts_with('(') && n.ends_with(')')) && names.len() > 1, "{} {} {names:?}", p.id(), q.label);
                n += 1;
            }
        }
        assert!(n > 600, "{n}");
    }
    #[test]
    fn choices_have_answers() {
        let c: Vec<_> = all().iter().flat_map(|p| p.parts.iter().map(move |q| (p, q))).filter(|(_, q)| q.choice).collect();
        assert_eq!(c.len(), 18 * 25 + 9 * 30);
        assert!(c.iter().all(|(_, q)| q.marks == 1 && !q.answer.is_empty() && q.answer.chars().all(|c| matches!(c, 'A'..='D'))));
    }
    #[test]
    fn files_are_recognised() {
        assert_eq!(recognise("AQA-74083BA-QP-JUN23.PDF").as_deref(), Some("ph3b-2306-q"));
        assert_eq!(recognise("9ma0-01-rms-20230817 (1).pdf").as_deref(), Some("ma1-2306-m"));
        assert_eq!(recognise("703953-mark-scheme-computer-systems.pdf").as_deref(), Some("cs1-2306-m"));
        assert_eq!(recognise("fs1-2406-q.pdf").as_deref(), Some("fs1-2406-q"));
        assert_eq!(recognise("holiday.pdf"), None);
        // no two papers share a file name
        let mut names = HashSet::new();
        for p in all() {
            for l in [&p.question, &p.scheme].into_iter().flatten() {
                assert!(names.insert(l.rsplit('/').next().unwrap().to_lowercase()), "{l}");
            }
        }
    }
}
