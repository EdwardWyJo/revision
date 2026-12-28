//! Estimated grades. Boards only set boundaries for the whole A-Level, so a grade
//! for one paper is what those marks would be worth if every paper went the same.

use crate::syllabus::Subject;

pub const GRADES: [&str; 6] = ["A*", "A", "B", "C", "D", "E"];

pub struct Boundary {
    pub subject: Subject,
    pub out_of: f32,
    /// Year and month, such as 2306.
    pub series: &'static str,
    pub marks: Vec<f32>,
}

pub fn all() -> impl Iterator<Item = Boundary> {
    include_str!("../content/grades.txt").lines().filter(|l| !l.starts_with('#')).filter_map(|l| {
        let w: Vec<&'static str> = l.split_whitespace().collect();
        let subject = match *w.first()? {
            "m" => Subject::Maths,
            "f" => Subject::Further,
            "p" => Subject::Physics,
            "h" => Subject::Chemistry,
            _ => Subject::Computing,
        };
        Some(Boundary { subject, out_of: w.get(1)?.parse().ok()?, series: w.get(2)?, marks: w[3..].iter().filter_map(|m| m.parse().ok()).collect() })
    })
}

pub fn when(series: &str) -> String {
    format!("{} 20{}", if series.ends_with("06") { "June" } else { "Autumn" }, series.get(..2).unwrap_or(""))
}

/// The boundaries for a series. If they aren't known, the first June after it, or else the latest.
pub fn boundary(s: Subject, series: &str) -> Option<Boundary> {
    let mut of: Vec<Boundary> = all().filter(|b| b.subject == s).collect();
    of.sort_by_key(|b| b.series);
    let i = of.iter().position(|b| b.series == series).or_else(|| of.iter().position(|b| b.series > series && b.series.ends_with("06"))).unwrap_or(of.len().checked_sub(1)?);
    Some(of.swap_remove(i))
}

/// Where marks fall between the boundaries: 1 is just an E, 5 just an A and 6 just an A*.
/// It lets papers from harder and easier years be compared.
pub fn points(s: Subject, series: &str, got: f32, out_of: f32) -> f32 {
    let Some(b) = boundary(s, series) else { return 0.0 };
    let m = (got + 1e-3) / out_of.max(1.0) * b.out_of;
    let mut at = vec![0.0];
    at.extend(b.marks.iter().rev());
    at.push(b.out_of);
    let i = at.iter().rposition(|x| m >= *x).unwrap_or(0);
    if i + 1 >= at.len() { 7.0 } else { i as f32 + (m - at[i]) / (at[i + 1] - at[i]) }
}

pub fn grade_of(points: f32) -> &'static str {
    match points as usize {
        0 => "U",
        n => GRADES[6 - n.min(6)],
    }
}

pub struct Estimate {
    pub grade: &'static str,
    /// Which boundaries were used, and whether they're this paper's own.
    pub from: String,
    pub own: bool,
    /// The next grade up and how many more marks out of `out_of` it needs.
    pub next: Option<(&'static str, u32)>,
}

pub fn estimate(s: Subject, series: &str, got: f32, out_of: f32) -> Option<Estimate> {
    let b = boundary(s, series)?;
    let need = |m: f32| (m / b.out_of * out_of - 1e-3).ceil();
    let i = b.marks.iter().position(|m| got >= need(*m)).unwrap_or(GRADES.len());
    Some(Estimate {
        grade: GRADES.get(i).copied().unwrap_or("U"),
        from: when(b.series),
        own: b.series == series,
        next: i.checked_sub(1).map(|j| (GRADES[j], (need(b.marks[j]) - got).ceil() as u32)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boundaries_make_sense() {
        assert_eq!(all().count(), 35);
        for b in all() {
            assert!(b.marks.len() == 6 && b.marks.windows(2).all(|w| w[0] > w[1]) && b.marks[0] < b.out_of, "{}", b.series);
        }
        for p in crate::papers::all() {
            assert!(boundary(p.subject(), p.series).is_some());
        }
    }

    #[test]
    fn points_agree_with_grades() {
        for b in all() {
            for m in 0..=b.out_of as u32 {
                let e = estimate(b.subject, b.series, m as f32, b.out_of).unwrap();
                assert_eq!(e.grade, grade_of(points(b.subject, b.series, m as f32, b.out_of)), "{m} {}", b.series);
            }
        }
    }

    #[test]
    fn estimates() {
        // June 2023 Maths: A* 244, A 196, B 158 of 300
        let e = estimate(Subject::Maths, "2306", 65.0, 100.0).unwrap();
        assert_eq!((e.grade, e.own, e.next), ("B", true, Some(("A", 1))));
        assert_eq!(estimate(Subject::Maths, "2306", 66.0, 100.0).unwrap().grade, "A");
        let top = estimate(Subject::Maths, "2306", 100.0, 100.0).unwrap();
        assert!(top.grade == "A*" && top.next.is_none());
        assert_eq!(estimate(Subject::Maths, "2306", 0.0, 100.0).unwrap().grade, "U");
        // no boundaries for these, so another series is used and named
        let f = estimate(Subject::Further, "2206", 50.0, 75.0).unwrap();
        assert!(!f.own && f.from == "June 2024");
        assert_eq!(estimate(Subject::Computing, "1806", 90.0, 140.0).unwrap().from, "June 2025");
        assert_eq!(estimate(Subject::Computing, "2706", 90.0, 140.0).unwrap().from, "June 2026");
    }
}
