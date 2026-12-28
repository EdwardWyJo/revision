//! The formula booklets, written out as pages of the program: what the boards give in
//! the exam for these courses, in our own layout, with the tables worked out here.

use crate::calc::dist;

pub enum Block {
    /// A label, which may be empty, and LaTeX.
    Formula(&'static str, &'static str),
    Note(&'static str),
    /// A title, headings and rows. The first column names the row.
    Table(String, Vec<String>, Vec<Vec<String>>),
    /// A name and a structural formula for `mol::draw`.
    Molecule(&'static str, &'static str),
    Periodic,
}

pub struct Page {
    pub name: &'static str,
    pub topics: Vec<&'static str>,
    pub blocks: Vec<Block>,
}

const TEXT: &str = include_str!("../content/reference.txt");

/// The booklet for a subject: 0 Maths, 1 Further Maths, 2 the science being studied.
/// Computer Science has none.
pub fn booklet(subject: usize) -> Vec<Page> {
    let parts: &[&str] = match subject {
        0 => &["m"],
        1 => &["f", "m"],
        2 if crate::syllabus::alfie() => &["c"],
        2 => &["p"],
        _ => return vec![],
    };
    let mut pages = vec![];
    for part in parts {
        let mut on = false;
        for l in TEXT.lines().filter(|l| !l.trim().is_empty()) {
            if let Some(h) = l.strip_prefix("# ") {
                let mut f = h.split(" | ");
                on = f.next() == Some(part);
                if on {
                    pages.push(Page { name: f.next().unwrap_or(""), topics: f.next().unwrap_or("").split(' ').collect(), blocks: vec![] });
                }
            } else if on && let Some(page) = pages.last_mut() {
                if let Some(row) = l.strip_prefix("| ") {
                    let row: Vec<String> = row.split(" | ").map(String::from).collect();
                    match page.blocks.last_mut() {
                        // a table goes on until the number of columns or the heading changes
                        Some(Block::Table(_, head, rows)) if head.len() == row.len() && !HEADS.contains(&row[0].as_str()) => rows.push(row),
                        _ => page.blocks.push(Block::Table(String::new(), row, vec![])),
                    }
                } else if let Some(n) = l.strip_prefix("> ") {
                    page.blocks.push(Block::Note(n));
                } else if l == "PERIODIC" {
                    page.blocks.push(Block::Periodic);
                } else if let Some((a, b)) = l.strip_prefix("MOL ").and_then(|m| m.split_once(" :: ")) {
                    page.blocks.push(Block::Molecule(a, b));
                } else if let Some((a, b)) = l.split_once(" :: ") {
                    page.blocks.push(Block::Formula(a.trim(), b));
                }
            }
        }
        if *part == "m" {
            pages.extend(tables(subject == 1));
        }
    }
    pages
}
const HEADS: &[&str] = &["$f(x)$", "Body", "Quark", "Leptons", "Class", "Distribution", "Unit", "Quantity", "Bond", "Type of proton", "Type of carbon", "Amino acid"];

/// Where the real booklet prints a last digit that differs from the exact value.
/// Mark schemes use the printed one.
const PRINTED: &[(usize, f64, &str)] = &[
    (1, 0.1, "2.705"),
    (5, 0.025, "12.832"),
    (11, 0.9, "5.580"),
    (22, 0.9, "14.042"),
    (24, 0.005, "45.558"),
    (27, 0.025, "43.194"),
    (29, 0.1, "39.088"),
];

fn tables(further: bool) -> Vec<Page> {
    // a value ending in exactly 5 goes to the even digit, as printed
    let d4 = |v: f64| format!("{:.4}", v - 1e-9);
    let mut out = vec![];
    let ps: Vec<f64> = (1..=10).map(|i| i as f64 * 0.05).collect();
    let mut b = vec![Block::Note("These are $P(X \\leq x)$ where $X \\sim B(n, p)$.")];
    for n in [5, 6, 7, 8, 9, 10, 12, 15, 20, 25, 30, 40, 50] {
        let head = std::iter::once("$x$".to_string()).chain(ps.iter().map(|p| format!("{p:.2}"))).collect();
        let mut sums = vec![0.0; ps.len()];
        let mut rows = vec![];
        for x in 0..n {
            let mut row = vec![x.to_string()];
            for (s, p) in sums.iter_mut().zip(&ps) {
                *s += dist::binomial(n as f64, *p, x as f64);
                row.push(d4(*s));
            }
            let done = sums.iter().all(|s| *s > 0.99995);
            rows.push(row);
            if done {
                break;
            }
        }
        b.push(Block::Table(format!("$n = {n}$, with $p$ along the top"), head, rows));
    }
    out.push(Page { name: "Table: binomial", topics: vec!["s.hyp"], blocks: b });
    let rows = [0.5, 0.4, 0.3, 0.2, 0.15, 0.1, 0.05, 0.025, 0.01, 0.005, 0.001, 0.0005];
    out.push(Page {
        name: "Table: normal",
        topics: vec![],
        blocks: vec![
            Block::Note("$P(Z > z) = p$ where $Z \\sim N(0, 1)$."),
            Block::Table(String::new(), vec!["$p$".into(), "$z$".into()], rows.iter().map(|p| vec![format!("{p:.4}"), d4(dist::inv_normal(1.0 - p).abs())]).collect()),
        ],
    });
    if further {
        let mut b = vec![Block::Note("These are $P(X \\leq x)$ where $X \\sim Po(\\lambda)$.")];
        for from in [1, 11] {
            let ls: Vec<f64> = (from..from + 10).map(|i| i as f64 / 2.0).collect();
            let mut sums = vec![0.0; 10];
            let mut rows = vec![];
            for x in 0..40 {
                let mut row = vec![x.to_string()];
                for (s, l) in sums.iter_mut().zip(&ls) {
                    *s += dist::poisson(*l, x as f64);
                    row.push(d4(*s));
                }
                rows.push(row);
                if sums.iter().all(|s| *s > 0.99995) {
                    break;
                }
            }
            b.push(Block::Table("$\\lambda$ along the top".into(), std::iter::once("$x$".to_string()).chain(ls.iter().map(|l| format!("{l:.1}"))).collect(), rows));
        }
        out.push(Page { name: "Table: Poisson", topics: vec!["fs.hyp", "fs.qual"], blocks: b });
        let ps = [0.995, 0.99, 0.975, 0.95, 0.9, 0.1, 0.05, 0.025, 0.01, 0.005];
        let rows = (1..=30).map(|v: usize| {
            std::iter::once(v.to_string()).chain(ps.iter().map(|p| {
                let c = chi(*p, v as f64);
                PRINTED.iter().find(|x| x.0 == v && x.1 == *p).map_or_else(|| format!("{c:.3}"), |x| x.2.into())
            })).collect()
        });
        out.push(Page {
            name: "Table: chi-squared",
            topics: vec!["fs.chi"],
            blocks: vec![
                Block::Note("The value a $\\chi^2_{\\nu}$ variable goes above with probability $p$."),
                Block::Table("$p$ along the top".into(), std::iter::once("$\\nu$".to_string()).chain(ps.iter().map(|p| format!("{p:.3}"))).collect(), rows.collect()),
            ],
        });
    }
    let ps = [0.1, 0.05, 0.025, 0.01, 0.005];
    let rows = (4..=30).chain([40, 50, 60, 70, 80, 90, 100]).map(|n| std::iter::once(n.to_string()).chain(ps.iter().map(|p| d4(if (*p, n) == (0.025, 23) { 0.4133 } else { pmcc(*p, n) }))).collect());
    out.push(Page {
        name: "Table: correlation",
        topics: vec![],
        blocks: vec![
            Block::Note("Critical values of the product moment correlation coefficient, for a one-tailed test with a sample of $n$ pairs."),
            Block::Table("Significance level along the top".into(), std::iter::once("$n$".to_string()).chain(ps.iter().map(|p| p.to_string())).collect(), rows.collect()),
        ],
    });
    out
}

/// The value halfway between those where `above` stops being true.
fn halve(mut lo: f64, mut hi: f64, above: impl Fn(f64) -> bool) -> f64 {
    for _ in 0..60 {
        let m = (lo + hi) / 2.0;
        if above(m) { lo = m } else { hi = m }
    }
    (lo + hi) / 2.0
}
fn chi(p: f64, v: f64) -> f64 {
    halve(0.0, 300.0, |x| dist::chi_upper(x, v) > p)
}
/// With no correlation, r has density proportional to (1 - r^2)^((n - 4) / 2).
fn pmcc(p: f64, n: usize) -> f64 {
    let k = (n as f64 - 4.0) / 2.0;
    let area = |a: f64| {
        let h = (1.0 - a) / 400.0;
        (0..=400).map(|i| (1.0 - (a + i as f64 * h).powi(2)).max(0.0).powf(k) * if i == 0 || i == 400 { 1.0 } else if i % 2 == 1 { 4.0 } else { 2.0 }).sum::<f64>() * h / 3.0
    };
    let half = area(0.0);
    halve(0.0, 1.0, |r| area(r) / half / 2.0 > p)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cells(name: &str) -> Vec<Vec<String>> {
        booklet(1).into_iter().find(|p| p.name == name).unwrap().blocks.into_iter().filter_map(|b| if let Block::Table(_, _, r) = b { Some(r) } else { None }).flatten().collect()
    }

    #[test]
    fn everything_can_be_drawn() {
        for (s, alfie) in [(0, false), (1, false), (2, false), (2, true)] {
            crate::syllabus::set_alfie(alfie);
            for p in booklet(s) {
                for t in p.topics.iter().filter(|t| !t.is_empty()) {
                    assert!(crate::syllabus::TOPICS.iter().any(|x| x.id == *t), "{} {t}", p.name);
                }
                assert!(!p.blocks.is_empty(), "{}", p.name);
                for b in &p.blocks {
                    match b {
                        Block::Formula(n, m) => {
                            assert!(crate::tex::problems(&format!("${m}$")).is_empty(), "{m}: {:?}", crate::tex::problems(&format!("${m}$")));
                            assert!(!n.contains("  "));
                        }
                        Block::Table(_, h, rows) => {
                            for c in h.iter().chain(rows.iter().flatten()) {
                                for m in c.split('$').skip(1).step_by(2) {
                                    assert!(crate::tex::problems(&format!("${m}$")).is_empty(), "{m}: {:?}", crate::tex::problems(&format!("${m}$")));
                                }
                            }
                        }
                        Block::Molecule(n, m) => assert!(crate::mol::draw(m).is_ok(), "{n}: {:?}", crate::mol::draw(m)),
                        Block::Note(_) | Block::Periodic => {}
                    }
                }
            }
        }
        assert!(booklet(3).is_empty());
    }

    #[test]
    fn tables_have_known_values() {
        let find = |t: &str, row: &str, col: usize| cells(t).iter().find(|r| r[0] == row).unwrap()[col].clone();
        assert_eq!(find("Table: normal", "0.0500", 1), "1.6449");
        assert_eq!(find("Table: normal", "0.0250", 1), "1.9600");
        assert_eq!(find("Table: chi-squared", "1", 7), "3.841");
        assert_eq!(find("Table: chi-squared", "10", 9), "23.209");
        assert_eq!(find("Table: correlation", "10", 2), "0.5494");
        assert_eq!(find("Table: Poisson", "2", 2), "0.9197");
    }

    /// Prints the tables, to compare with a booklet on this computer.
    #[test]
    #[ignore]
    fn print_tables() {
        for t in ["binomial", "normal", "Poisson", "chi-squared", "correlation"] {
            for r in cells(&format!("Table: {t}")) {
                println!("T {t} {}", r.join(" "));
            }
        }
    }
}
