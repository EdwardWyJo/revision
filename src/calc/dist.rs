//! Probability distributions, to full double precision.

pub fn ln_gamma(x: f64) -> f64 {
    if x < 0.5 {
        return (std::f64::consts::PI / (std::f64::consts::PI * x).sin()).ln() - ln_gamma(1.0 - x);
    }
    const G: [f64; 9] = [
        0.999_999_999_999_809_9, 676.520_368_121_885_1, -1_259.139_216_722_402_8, 771.323_428_777_653_1, -176.615_029_162_140_6,
        12.507_343_278_686_905, -0.138_571_095_265_720_12, 9.984_369_578_019_572e-6, 1.505_632_735_149_311_6e-7,
    ];
    let x = x - 1.0;
    let t = x + 7.5;
    let s = G.iter().enumerate().skip(1).fold(G[0], |a, (i, g)| a + g / (x + i as f64));
    0.5 * (2.0 * std::f64::consts::PI).ln() + (x + 0.5) * t.ln() - t + s.ln()
}

/// The regularised incomplete gamma functions: lower and upper.
fn gamma_pq(a: f64, x: f64) -> (f64, f64) {
    if x <= 0.0 {
        return (0.0, 1.0);
    }
    let front = (a * x.ln() - x - ln_gamma(a)).exp();
    if x < a + 1.0 {
        let (mut t, mut s, mut k) = (1.0 / a, 1.0 / a, a);
        while t > s * 1e-17 {
            k += 1.0;
            t *= x / k;
            s += t;
        }
        (front * s, 1.0 - front * s)
    } else {
        let mut b = x + 1.0 - a;
        let mut c = 1e300;
        let mut d = 1.0 / b;
        let mut h = d;
        for i in 1..10_000 {
            let an = -(i as f64) * (i as f64 - a);
            b += 2.0;
            d = 1.0 / (an * d + b);
            c = b + an / c;
            let m = d * c;
            h *= m;
            if (m - 1.0).abs() < 1e-16 {
                break;
            }
        }
        (1.0 - front * h, front * h)
    }
}

/// P(Z ≤ z)
pub fn normal(z: f64) -> f64 {
    if z.is_infinite() {
        return if z > 0.0 { 1.0 } else { 0.0 };
    }
    let (p, q) = gamma_pq(0.5, z * z / 2.0);
    if z >= 0.0 { 0.5 + p / 2.0 } else { q / 2.0 }
}

/// P(X > x) for chi-squared with v degrees of freedom.
pub fn chi_upper(x: f64, v: f64) -> f64 {
    gamma_pq(v / 2.0, x / 2.0).1
}

fn bisect(mut lo: f64, mut hi: f64, below: impl Fn(f64) -> bool) -> f64 {
    for _ in 0..200 {
        let m = (lo + hi) / 2.0;
        if below(m) { lo = m } else { hi = m }
    }
    (lo + hi) / 2.0
}

/// z with P(Z ≤ z) = p
pub fn inv_normal(p: f64) -> f64 {
    bisect(-40.0, 40.0, |z| normal(z) < p)
}

/// x with P(X > x) = p
pub fn inv_chi(p: f64, v: f64) -> f64 {
    bisect(0.0, 1e4 + 10.0 * v, |x| chi_upper(x, v) > p)
}

pub fn binomial(n: f64, p: f64, x: f64) -> f64 {
    if x < 0.0 || x > n {
        return 0.0;
    }
    if p == 0.0 || p == 1.0 {
        return (x == n * p) as u8 as f64;
    }
    (ln_gamma(n + 1.0) - ln_gamma(x + 1.0) - ln_gamma(n - x + 1.0) + x * p.ln() + (n - x) * (-p).ln_1p()).exp()
}
pub fn poisson(l: f64, x: f64) -> f64 {
    if x < 0.0 { 0.0 } else { (x * l.ln() - l - ln_gamma(x + 1.0)).exp() }
}
pub fn geometric(p: f64, x: f64) -> f64 {
    if x < 1.0 { 0.0 } else { p * (1.0 - p).powf(x - 1.0) }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn near(a: f64, b: f64) {
        assert!((a - b).abs() < 5.1e-5, "{a} is not {b}");
    }
    /// Values printed in the tables of the Pearson formula booklet.
    #[test]
    fn matches_the_exam_tables() {
        let bin = |n: f64, p, x: i32| (0..=x).map(|i| binomial(n, p, i as f64)).sum::<f64>();
        near(bin(10.0, 0.25, 2), 0.5256);
        near(bin(20.0, 0.3, 4), 0.2375);
        near(bin(50.0, 0.4, 15), 0.0955);
        let poi = |l, x: i32| (0..=x).map(|i| poisson(l, i as f64)).sum::<f64>();
        near(poi(8.0, 14), 0.9827);
        near(poi(4.5, 3), 0.3423);
        near(poi(10.0, 5), 0.0671);
        for (p, z) in [(0.95, 1.6449), (0.975, 1.9600), (0.99, 2.3263), (0.995, 2.5758), (0.999, 3.0902)] {
            near(inv_normal(p), z);
        }
        for (v, p, x) in [(1.0, 0.05, 3.841), (4.0, 0.05, 9.488), (10.0, 0.01, 23.209), (30.0, 0.1, 40.256), (2.0, 0.995, 0.010)] {
            assert!((inv_chi(p, v) - x).abs() < 6e-4, "chi {v} {p}");
        }
        assert!((normal(1.96) - 0.975_002_104_851_780_3).abs() < 1e-14);
        assert!((normal(-6.0) - 9.865_876_450_376_98e-10).abs() < 1e-20);
    }
}
