//! Spaced repetition: when to see something again.
//!
//! This is the published FSRS-5 memory model with its default weights. It
//! tracks how well each item is known (stability, in days) and how hard it
//! is, and picks the day when the chance of recalling it drops to the target.

use serde::{Deserialize, Serialize};

const W: [f64; 19] = [
    0.40255, 1.18385, 3.173, 15.69105, 7.1949, 0.5345, 1.4604, 0.0046, 1.54575, 0.1192, 1.01925, 1.9395, 0.11, 0.29605,
    2.2698, 0.2315, 2.9898, 0.51655, 0.6621,
];

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Grade {
    Again = 1,
    Hard = 2,
    Good = 3,
    Easy = 4,
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub struct Memory {
    /// Days until recall drops to 90%.
    pub stability: f64,
    /// From 1 (easy) to 10 (hard).
    pub difficulty: f64,
}

/// Chance of recalling something `days` after it was last seen.
pub fn recall(m: &Memory, days: f64) -> f64 {
    (1.0 + 19.0 / 81.0 * days.max(0.0) / m.stability).powf(-0.5)
}

fn d0(g: f64) -> f64 {
    (W[4] - (W[5] * (g - 1.0)).exp() + 1.0).clamp(1.0, 10.0)
}

pub fn review(m: Option<Memory>, days: f64, grade: Grade) -> Memory {
    let g = grade as i32 as f64;
    let Some(m) = m else {
        return Memory { stability: W[grade as usize - 1], difficulty: d0(g) };
    };
    let (s, d) = (m.stability, m.difficulty);
    let r = recall(&m, days);
    let stability = if days < 1.0 {
        s * (W[17] * (g - 3.0 + W[18])).exp()
    } else if grade == Grade::Again {
        (W[11] * d.powf(-W[12]) * ((s + 1.0).powf(W[13]) - 1.0) * (W[14] * (1.0 - r)).exp()).min(s)
    } else {
        let hard = if grade == Grade::Hard { W[15] } else { 1.0 };
        let easy = if grade == Grade::Easy { W[16] } else { 1.0 };
        s * (1.0 + W[8].exp() * (11.0 - d) * s.powf(-W[9]) * ((W[10] * (1.0 - r)).exp() - 1.0) * hard * easy)
    };
    let step = d - W[6] * (g - 3.0) * (10.0 - d) / 9.0;
    let difficulty = (W[7] * d0(4.0) + (1.0 - W[7]) * step).clamp(1.0, 10.0);
    Memory { stability: stability.clamp(0.1, 3650.0), difficulty }
}

/// Whole days to wait. `to_exam` is the number of days until the paper: a
/// long gap is shortened so there is always another look in the last week.
pub fn interval(m: &Memory, target: f64, to_exam: Option<i64>) -> i64 {
    let days = m.stability * 81.0 / 19.0 * (target.powi(-2) - 1.0);
    let days = (days.round() as i64).clamp(1, 365);
    match to_exam {
        Some(e) if e > 1 && days >= e => (e - 4).max(e / 2).clamp(1, days),
        _ => days,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Grade::*;

    #[test]
    fn behaves_like_memory() {
        let good = review(None, 0.0, Good);
        assert!((recall(&good, good.stability) - 0.9).abs() < 1e-9);
        assert_eq!(interval(&good, 0.9, None), 3);
        // spacing grows with success
        let mut m = good;
        let mut last = 3;
        for _ in 0..5 {
            m = review(Some(m), last as f64, Good);
            let next = interval(&m, 0.9, None);
            assert!(next > last, "{next} after {last}");
            last = next;
        }
        // grades are ordered, and forgetting shortens the gap
        let s = |g| review(Some(m), last as f64, g).stability;
        assert!(s(Again) < m.stability && m.stability < s(Hard) && s(Hard) < s(Good) && s(Good) < s(Easy));
        let d = |g| review(Some(good), 3.0, g).difficulty;
        assert!(d(Again) > d(Hard) && d(Hard) > d(Good) && d(Good) > d(Easy));
        // a higher target means sooner reviews
        assert!(interval(&m, 0.95, None) < interval(&m, 0.85, None));
    }

    #[test]
    fn seen_again_before_the_exam() {
        let m = Memory { stability: 60.0, difficulty: 5.0 };
        for e in 2..90 {
            let i = interval(&m, 0.9, Some(e));
            assert!(i >= 1 && i < e, "{i} with {e} days left");
        }
        assert_eq!(interval(&m, 0.9, Some(-3)), 60);
    }
}
