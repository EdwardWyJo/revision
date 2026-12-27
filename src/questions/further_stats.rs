use super::{Skill, near, s};
use crate::f;
use crate::fmt::*;
use crate::model::*;
use crate::rng::Rng;

pub const SKILLS: &[Skill] = &[
    s("fs.disc.ev", "fs.disc", "Expectation and variance", ev),
    s("fs.disc.find", "fs.disc", "Finding unknown probabilities", find_probs),
    s("fs.pois.prob", "fs.pois", "Poisson probabilities", pois),
    s("fs.pois.add", "fs.pois", "Adding and scaling Poissons", pois_add),
    s("fs.pois.approx", "fs.pois", "Poisson approximation to the binomial", pois_approx),
    s("fs.geo.prob", "fs.geo", "Geometric probabilities", geo),
    s("fs.geo.nb", "fs.geo", "Negative binomial", negbin),
    s("fs.hyp.pois", "fs.hyp", "Testing a Poisson mean", pois_test),
    s("fs.hyp.geo", "fs.hyp", "Critical regions for a geometric", geo_test),
    s("fs.clt.mean", "fs.clt", "Central limit theorem", clt),
    s("fs.chi.table", "fs.chi", "Contingency tables", contingency),
    s("fs.chi.fit", "fs.chi", "Goodness of fit", fit),
    s("fs.chi.df", "fs.chi", "Degrees of freedom", dof),
    s("fs.pgf.table", "fs.pgf", "Mean and variance from a PGF", pgf_poly),
    s("fs.pgf.known", "fs.pgf", "Recognising PGFs", pgf_known),
    s("fs.qual.errors", "fs.qual", "Type I error, Type II error and power", errors),
];

fn ev(r: &mut Rng) -> Question {
    let xs = { let mut v = r.distinct(4, -2, 6); v.sort(); v };
    let mut p = [r.int(1, 4), r.int(1, 4), r.int(1, 3), 0];
    p[3] = 10 - p[0] - p[1] - p[2];
    if p[3] <= 0 {
        return ev(r);
    }
    let m: i64 = xs.iter().zip(p).map(|(x, p)| x * p).sum();
    let m2: i64 = xs.iter().zip(p).map(|(x, p)| x * x * p).sum();
    let var100 = 10 * m2 - m * m;
    let (a, b) = (r.int(2, 5), r.nz(-6, 6));
    let rows = vec![
        std::iter::once("$x$".to_string()).chain(xs.iter().map(|x| format!("${x}$"))).collect(),
        std::iter::once("$P(X = x)$".to_string()).chain(p.iter().map(|x| format!("{:.1}", *x as f64 / 10.0))).collect(),
    ];
    q(5, f!(r"The table shows the distribution of $X$. Find $E(X)$, $\Var(X)$ and $\Var(@e)$.", e = f!("@{a}X + @b", a, b)))
        .fig(Figure::Table { rows, header: true })
        .frac("$E(X)$", m, 10)
        .shown(format!("${}$", plain(m as f64 / 10.0)))
        .frac(r"$\Var(X)$", var100, 100)
        .shown(format!("${}$", plain(var100 as f64 / 100.0)))
        .frac(&f!(r"$\Var(@{a}X + @b)$", a, b), a * a * var100, 100)
        .shown(format!("${}$", plain((a * a * var100) as f64 / 100.0)))
        .step(f!(r"$E(X) = \sum xP(X = x) = @v$ and $E(X^2) = \sum x^2P(X = x) = @w$.", v = plain(m as f64 / 10.0), w = plain(m2 as f64 / 10.0)))
        .step(f!(r"$\Var(X) = @w - (@v)^2 = @u$.", v = plain(m as f64 / 10.0), w = plain(m2 as f64 / 10.0), u = plain(var100 as f64 / 100.0)))
        .step(f!(r"$\Var(aX + b) = a^2\Var(X) = @a^2 \times @u = @t$. The $@b$ makes no difference.", a, b, u = plain(var100 as f64 / 100.0), t = plain((a * a * var100) as f64 / 100.0)))
}

fn find_probs(r: &mut Rng) -> Question {
    let xs = [0, 1, 2, 3];
    let (a, b) = (r.int(1, 4), r.int(1, 3));
    let c = r.int(1, 3);
    let d = 10 - a - b - c;
    if d <= 0 {
        return find_probs(r);
    }
    let m: i64 = b + 2 * c + 3 * d;
    let rows = vec![
        std::iter::once("$x$".to_string()).chain(xs.iter().map(|x| format!("${x}$"))).collect(),
        vec!["$P(X = x)$".into(), format!("{:.1}", a as f64 / 10.0), "$p$".into(), "$q$".into(), format!("{:.1}", d as f64 / 10.0)],
    ];
    q(4, f!(r"$E(X) = @m$. Find $p$ and $q$.", m = plain(m as f64 / 10.0)))
        .fig(Figure::Table { rows, header: true })
        .frac("$p$", b, 10)
        .shown(format!("${}$", plain(b as f64 / 10.0)))
        .frac("$q$", c, 10)
        .shown(format!("${}$", plain(c as f64 / 10.0)))
        .step(f!(r"Probabilities add to 1: $p + q = @s$.", s = plain((b + c) as f64 / 10.0)))
        .step(f!(r"$E(X)$: $p + 2q + @t = @m$, so $p + 2q = @u$.", t = plain(3.0 * d as f64 / 10.0), m = plain(m as f64 / 10.0), u = plain((b + 2 * c) as f64 / 10.0)))
        .step(f!(r"Subtract: $q = @q$ and $p = @p$.", q = plain(c as f64 / 10.0), p = plain(b as f64 / 10.0)))
}

fn pois(r: &mut Rng) -> Question {
    let l = r.step(1.5, 8.0, 0.5);
    let k = (l.round() as i64 + r.int(-1, 3)).max(1);
    let (e, g) = (pois_pmf(l, k as u64), 1.0 - pois_cdf(l, k - 1));
    q(3, f!(r"$X \sim \Po(@l)$. Find $P(X = @k)$ and $P(X \ge @k)$. Give 4 decimal places.", l = plain(l), k))
        .prob(&f!("$P(X = @k)$", k), e)
        .prob(&f!(r"$P(X \ge @k)$", k), g)
        .step(f!(r"$P(X = @k) = \frac{e^{-@l}@l^{@k}}{@k!} = @v$.", k, l = plain(l), v = format!("{e:.4}")))
        .step(f!(r"$P(X \ge @k) = 1 - P(X \le @m) = @v$. Stop at $@m$, not $@k$.", k, m = k - 1, v = format!("{g:.4}")))
}

fn pois_add(r: &mut Rng) -> Question {
    let (a, b) = (r.step(0.4, 2.0, 0.2), r.step(0.4, 2.0, 0.2));
    let t = r.int(2, 5);
    let l = (a + b) * t as f64;
    let k = l.round() as i64 + r.int(1, 4);
    let v = 1.0 - pois_cdf(l, k);
    q(4, f!(r"Cars pass a point at a mean rate of $@a$ per minute and lorries, independently, at $@b$ per minute. Both follow Poisson distributions. Find the mean number of vehicles in $@t$ minutes and the probability that more than $@k$ vehicles pass in that time.", a = plain(a), b = plain(b), t, k))
        .num("Mean", "", l)
        .prob("Probability", v)
        .step(f!(r"Independent Poissons add, and the mean scales with time: $(@a + @b) \times @t = @l$.", a = plain(a), b = plain(b), t, l = plain(l)))
        .step(f!(r"$P(X > @k) = 1 - P(X \le @k) = @v$ with $X \sim \Po(@l)$.", k, v = format!("{v:.4}"), l = plain(l)))
        .step("Conditions to quote: events happen singly, independently, and at a constant average rate.")
}

fn pois_approx(r: &mut Rng) -> Question {
    let n = r.int(8, 40) * 10;
    let p = r.pick(&[0.005, 0.01, 0.015, 0.02, 0.025]);
    let l = n as f64 * p;
    if !(1.0..=9.0).contains(&l) {
        return pois_approx(r);
    }
    let k = l.round() as i64 + r.int(0, 2);
    let v = pois_cdf(l, k);
    q(3, f!(r"$X \sim B(@n, @p)$. Use a Poisson approximation to estimate $P(X \le @k)$. Give 4 decimal places.", n, p, k))
        .prob(&f!(r"$P(X \le @k)$", k), v)
        .step(f!(r"$n$ is large and $p$ is small, so $X \approx \Po(np) = \Po(@l)$.", l = plain(l)))
        .step(f!(r"$P(X \le @k) = @v$. No continuity correction: both distributions are discrete.", k, v = format!("{v:.4}")))
        .step(f!(r"It works because the mean $np$ and variance $np(1-p) = @v$ are nearly equal.", v = s3(l * (1.0 - p))))
}

fn geo(r: &mut Rng) -> Question {
    let p = r.step(0.1, 0.45, 0.05);
    let k = r.int(2, 7);
    let (e, g) = (p * (1.0 - p).powi(k as i32 - 1), (1.0 - p).powi(k as i32));
    q(5, f!(r"A player wins a prize with probability $@p$ on each independent attempt. $X$ is the number of attempts up to and including the first win. Find $P(X = @k)$, $P(X > @k)$ and $\Var(X)$.", p = plain(p), k))
        .prob(&f!("$P(X = @k)$", k), e)
        .prob(&f!("$P(X > @k)$", k), g)
        .num(r"$\Var(X)$", "", (1.0 - p) / p / p)
        .step(f!(r"$X \sim \Geo(@p)$. $P(X = @k) = @w^{@m} \times @p = @v$.", p = plain(p), k, w = plain(1.0 - p), m = k - 1, v = format!("{e:.4}")))
        .step(f!(r"$X > @k$ means the first $@k$ attempts all fail: $@w^{@k} = @v$.", k, w = plain(1.0 - p), v = format!("{g:.4}")))
        .step(f!(r"$\Var(X) = \frac{1 - p}{p^2} = @v$.", v = s3((1.0 - p) / p / p)))
}

fn negbin(r: &mut Rng) -> Question {
    let p = r.step(0.2, 0.6, 0.05);
    let n = r.int(2, 4);
    let k = n + r.int(2, 6);
    let v = choose(k as u64 - 1, n as u64 - 1) * p.powi(n as i32) * (1.0 - p).powi((k - n) as i32);
    q(5, f!(r"Each trial succeeds independently with probability $@p$. Find the probability that the $@n$@o success happens on trial $@k$, and the mean and variance of the number of trials needed for $@n$ successes.", p = plain(p), n, k, o = ["", "", "nd", "rd", "th"][n as usize]))
        .prob("Probability", v)
        .num("Mean", "", n as f64 / p)
        .num("Variance", "", n as f64 * (1.0 - p) / p / p)
        .step(f!(r"The last trial must be a success, with $@a$ successes somewhere in the first $@b$.", a = n - 1, b = k - 1))
        .step(f!(r"$\binom{@b}{@a} \times @p^{@n} \times @w^{@c} = @v$.", b = k - 1, a = n - 1, p = plain(p), n, w = plain(1.0 - p), c = k - n, v = format!("{v:.4}")))
        .step(f!(r"$\mu = \frac{r}{p} = @m$ and $\sigma^2 = \frac{r(1-p)}{p^2} = @s$.", m = s3(n as f64 / p), s = s3(n as f64 * (1.0 - p) / p / p)))
}

fn pois_test(r: &mut Rng) -> Question {
    let l0 = r.step(4.0, 12.0, 1.0);
    let x = l0 as i64 + r.int(3, 8);
    let p = 1.0 - pois_cdf(l0, x - 1);
    if (p - 0.05).abs() < 0.004 || p > 0.25 {
        return pois_test(r);
    }
    q(5, f!(r"Calls arrive at an office at a mean rate of $@l$ per hour. After an advertising campaign, $@x$ calls arrive in one hour. Test at the 5% level whether the mean rate has increased. Find the p-value and state the conclusion.", l = l0, x))
        .num_tol("p-value", "", p, Tol::Abs(0.0006), format!("${p:.4}$"))
        .choice("Conclusion", &["Reject $H_0$", "Do not reject $H_0$"], (p > 0.05) as usize)
        .step(f!(r"$H_0: \lambda = @l$, $H_1: \lambda > @l$.", l = l0))
        .step(f!(r"Under $H_0$: $P(X \ge @x) = 1 - P(X \le @m) = @p$. Use “at least as extreme”, not $P(X = @x)$.", x, m = x - 1, p = format!("{p:.4}")))
        .step(if p < 0.05 { "This is below 0.05: reject $H_0$. There is sufficient evidence that the mean rate of calls has increased." } else { "This is above 0.05: do not reject $H_0$. There is insufficient evidence that the mean rate of calls has increased." })
}

fn geo_test(r: &mut Rng) -> Question {
    let p = r.step(0.1, 0.4, 0.05);
    let al = r.pick(&[0.05, 0.05, 0.01, 0.1]);
    // H1: p < p0 → large X. P(X >= c) = q^(c-1) <= al
    let c = ((al as f64).ln() / (1.0 - p).ln() - 1e-9).ceil() as i64 + 1;
    let size = (1.0 - p).powi(c as i32 - 1);
    debug_assert!(size <= al && (1.0 - p).powi(c as i32 - 2) > al);
    q(5, f!(r"$X \sim \Geo(p)$. A test of $H_0: p = @p$ against $H_1: p < @p$ uses a @{al}% significance level. The critical region is $X \ge c$. Find $c$ and the size of the test.", p = plain(p), al = plain(al * 100.0)))
        .int("$c$", c)
        .prob("Size", size)
        .step("If $p$ is smaller, the first success takes longer, so **large** values of $X$ support $H_1$.")
        .step(f!(r"$P(X \ge c) = @w^{c-1} \le @al$.", w = plain(1.0 - p), al))
        .step(f!(r"$c - 1 \ge \frac{\ln @al}{\ln @w} = @v$, so $c = @c$. (The inequality flips because $\ln @w < 0$.)", al, w = plain(1.0 - p), v = s3((al as f64).ln() / (1.0 - p).ln()), c))
        .step(f!(r"Size $= P(X \ge @c \mid H_0) = @w^{@m} = @s$.", c, w = plain(1.0 - p), m = c - 1, s = format!("{size:.4}")))
}

fn clt(r: &mut Rng) -> Question {
    let n = r.pick(&[40, 50, 60, 80, 100]);
    let (desc, mu, var, dist) = match r.int(0, 2) {
        0 => { let l = r.step(2.0, 6.0, 0.5); (f!(r"\Po(@l)", l = plain(l)), l, l, "Poisson: mean and variance are both $\\lambda$".to_string()) }
        1 => { let p = r.step(0.2, 0.5, 0.05); (f!(r"\Geo(@p)", p = plain(p)), 1.0 / p, (1.0 - p) / p / p, r"geometric: $\mu = \frac{1}{p}$, $\sigma^2 = \frac{1-p}{p^2}$".to_string()) }
        _ => { let (m, p) = (r.int(8, 20), r.step(0.2, 0.5, 0.1)); (f!(r"B(@m, @p)", m, p = plain(p)), m as f64 * p, m as f64 * p * (1.0 - p), r"binomial: $\mu = np$, $\sigma^2 = np(1-p)$".to_string()) }
    };
    let se = (var / n as f64).sqrt();
    let x = ((mu + r.pick(&[0.6, 1.0, 1.4, 1.8]) * se) * 100.0).round() / 100.0;
    let v = 1.0 - phi((x - mu) / se);
    q(4, f!(r"A random sample of $@n$ observations is taken from $@desc$. Use the central limit theorem to estimate the probability that the sample mean is greater than $@x$.", n, desc, x = plain(x)))
        .num_tol("Probability", "", v, Tol::Abs(0.0025), format!("${v:.4}$"))
        .step(f!(r"For the @dist. Here $\mu = @m$ and $\sigma^2 = @v$.", dist, m = s3(mu), v = s3(var)))
        .step(f!(r"$n$ is large, so $\bar{X} \approx N\left(@m, \frac{@v}{@n}\right)$.", m = s3(mu), v = s3(var), n))
        .step(f!(r"$P(\bar{X} > @x) = @p$. The CLT is needed because the population is not normal.", x = plain(x), p = format!("{v:.4}")))
}

/// 5% critical values of chi-squared for 1 to 8 degrees of freedom.
const CHI5: [f64; 8] = [3.841, 5.991, 7.815, 9.488, 11.070, 12.592, 14.067, 15.507];

fn contingency(r: &mut Rng) -> Question {
    let c = r.int(2, 3) as usize;
    let o: Vec<Vec<i64>> = (0..2).map(|_| (0..c).map(|_| r.int(12, 45)).collect()).collect();
    let rt: Vec<i64> = o.iter().map(|x| x.iter().sum()).collect();
    let ct: Vec<i64> = (0..c).map(|j| o[0][j] + o[1][j]).collect();
    let n: i64 = rt.iter().sum();
    let e = |i: usize, j: usize| (rt[i] * ct[j]) as f64 / n as f64;
    let x2: f64 = (0..2).flat_map(|i| (0..c).map(move |j| (i, j))).map(|(i, j)| (o[i][j] as f64 - e(i, j)).powi(2) / e(i, j)).sum();
    let df = c - 1;
    let cv = CHI5[df - 1];
    if (x2 - cv).abs() < 0.3 || x2 < 0.3 {
        return contingency(r);
    }
    let mut rows = vec![std::iter::once(String::new()).chain((0..c).map(|j| format!("Type {}", ["A", "B", "C"][j]))).collect::<Vec<_>>()];
    for (i, name) in ["Group 1", "Group 2"].iter().enumerate() {
        rows.push(std::iter::once(name.to_string()).chain(o[i].iter().map(|x| x.to_string())).collect());
    }
    q(7, f!(r"Test at the 5% level whether type is independent of group. Find the expected frequency for Group 1, Type A, the degrees of freedom, and the test statistic. The critical value is $@cv$.", cv = format!("{cv:.3}")))
        .fig(Figure::Table { rows, header: true })
        .num("Expected (Group 1, Type A)", "", e(0, 0))
        .int("Degrees of freedom", df as i64)
        .num_tol(r"$X^2$", "", x2, Tol::Abs(0.02f64.max(x2 * 0.006)), format!("${}$", s3(x2)))
        .choice("Conclusion", &["Reject $H_0$: there is an association", "Do not reject $H_0$: no evidence of association"], (x2 < cv) as usize)
        .step("$H_0$: type and group are independent. $H_1$: they are not independent.")
        .step(f!(r"$E = \frac{\text{row total} \times \text{column total}}{\text{grand total}} = \frac{@a \times @b}{@n} = @e$.", a = rt[0], b = ct[0], n, e = s3(e(0, 0))))
        .step(f!(r"$\nu = (2 - 1)(@c - 1) = @df$.", c, df))
        .step(f!(r"$X^2 = \sum\frac{(O - E)^2}{E} = @x$, compared with $@cv$.", x = s3(x2), cv = format!("{cv:.3}")))
        .step(if x2 > cv { "The statistic is larger, so reject $H_0$: there is evidence of an association." } else { "The statistic is smaller, so do not reject $H_0$: there is insufficient evidence of an association." })
}

fn fit(r: &mut Rng) -> Question {
    let k = r.pick(&[4, 5, 6]);
    let base = r.int(12, 25);
    let mut o: Vec<i64> = (0..k).map(|_| base + r.int(-7, 7)).collect();
    let fix = o.iter().sum::<i64>() - base * k;
    o[0] -= fix;
    if o[0] < 4 {
        return fit(r);
    }
    let x2: f64 = o.iter().map(|x| ((x - base) as f64).powi(2)).sum::<f64>() / base as f64;
    let cv = CHI5[k as usize - 2];
    if (x2 - cv).abs() < 0.3 || x2 < 0.3 {
        return fit(r);
    }
    let rows = vec![
        std::iter::once("Outcome".to_string()).chain((1..=k).map(|i| i.to_string())).collect(),
        std::iter::once("Observed".to_string()).chain(o.iter().map(|x| x.to_string())).collect(),
    ];
    q(5, f!(r"A spinner has $@k$ sections. Use the data to test at the 5% level whether it is fair. The critical value is $@cv$. Find the degrees of freedom and the test statistic.", k, cv = format!("{cv:.3}")))
        .fig(Figure::Table { rows, header: true })
        .int("Degrees of freedom", k - 1)
        .num("$X^2$", "", x2)
        .choice("Conclusion", &["Reject $H_0$: not fair", "Do not reject $H_0$: could be fair"], (x2 < cv) as usize)
        .step(f!(r"$H_0$: a discrete uniform distribution is a suitable model. Expected frequency: $\frac{@n}{@k} = @e$ each.", n = base * k, k, e = base))
        .step(f!(r"$\nu = @k - 1 = @d$. The totals must agree, which is one restriction.", k, d = k - 1))
        .step(f!(r"$X^2 = @x$, compared with $@cv$: @w.", x = s3(x2), cv = format!("{cv:.3}"), w = if x2 > cv { "reject $H_0$, so there is evidence that the spinner is not fair" } else { "do not reject $H_0$, so there is no evidence against a fair spinner" }))
}

fn dof(r: &mut Rng) -> Question {
    let cells = r.int(5, 9);
    let (merge, m) = (r.int(0, 2), r.int(0, 3));
    let (what, lost, why) = match m {
        0 => ("a Poisson distribution, with the mean estimated from the data", 2, "one for the total and one for the estimated mean"),
        1 => ("a Poisson distribution with a mean given in the question", 1, "one for the total only, because the mean was not estimated"),
        2 => ("a binomial distribution, with $p$ estimated from the data", 2, "one for the total and one for the estimated $p$"),
        _ => ("a geometric distribution, with $p$ given in the question", 1, "one for the total only"),
    };
    let t = if merge == 0 { "All expected frequencies are above 5.".to_string() } else { f!("After finding the expected frequencies, @n small cells at the end have to be combined into the cell next to them.", n = ["", "one", "two"][merge as usize]) }
        .replace("one small cells at the end have", "one small cell at the end has").replace("combined into the cell next to them", if merge == 1 { "combined with the cell next to it" } else { "combined into the cell next to them" });
    q(2, f!("A chi-squared goodness of fit test has $@cells$ cells to begin with. The model is @what. @t How many degrees of freedom are there?", cells, what, t))
        .int("Degrees of freedom", cells - merge - lost)
        .step(f!(r"Cells after combining: $@c$. Combine whenever an expected frequency is less than 5.", c = cells - merge))
        .step(f!(r"Subtract $@lost$: @why.", lost, why))
        .step(f!(r"$\nu = @c - @lost = @v$.", c = cells - merge, lost, v = cells - merge - lost))
}

fn pgf_poly(r: &mut Rng) -> Question {
    let c = [r.int(1, 5), r.int(1, 5), r.int(1, 5), r.int(0, 3)];
    let k: i64 = c.iter().sum();
    let (g1, g2) = (c[1] + 2 * c[2] + 3 * c[3], 2 * c[2] + 6 * c[3]);
    let (vn, vd) = (g2 * k + g1 * k - g1 * g1, k * k);
    q(6, f!(r"$X$ has probability generating function $G_X(t) = k\left(@p\right)$. Find $k$, $E(X)$ and $\Var(X)$.", p = terms(&[(c[0], ""), (c[1], "t"), (c[2], "t^2"), (c[3], "t^3")])))
        .frac("$k$", 1, k)
        .frac("$E(X)$", g1, k)
        .frac(r"$\Var(X)$", vn, vd)
        .step(f!(r"$G_X(1) = 1$ because probabilities add to 1, so $k = @k$.", k = frac(1, k)))
        .step(f!(r"$E(X) = G_X'(1) = @m$.", m = frac(g1, k)))
        .step(f!(r"$G_X''(1) = @s$.", s = frac(g2, k)))
        .step(f!(r"$\Var(X) = G_X''(1) + G_X'(1) - \left[G_X'(1)\right]^2 = @v$.", v = frac(vn, vd)))
}

fn pgf_known(r: &mut Rng) -> Question {
    let (n, a) = (r.int(3, 12), r.int(1, 9));
    let p = a as f64 / 10.0;
    let w = plain((10 - a) as f64 / 10.0);
    let l = r.step(0.5, 6.0, 0.5);
    let k = r.int(2, 4);
    let ps = plain(p);
    let list = [
        (f!(r"\left(@w + @{p}t\right)^{@n}", w, p = ps, n), f!("$B(@n, @p)$", n, p = ps), n as f64 * p, "binomial, $(1 - p + pt)^n$"),
        (f!(r"e^{@l(t - 1)}", l = plain(l)), f!(r"$\Po(@l)$", l = plain(l)), l, r"Poisson, $e^{\lambda(t-1)}$"),
        (f!(r"\frac{@{p}t}{1 - @{w}t}", p = ps, w), f!(r"$\Geo(@p)$", p = ps), 1.0 / p, r"geometric, $\frac{pt}{1 - (1-p)t}$"),
        (f!(r"\left(\frac{@{p}t}{1 - @{w}t}\right)^{@k}", p = ps, w, k), f!("Negative binomial, $r = @k$, $p = @p$", k, p = ps), k as f64 / p, r"negative binomial, $\left(\frac{pt}{1 - (1-p)t}\right)^r$"),
    ];
    let i = r.int(0, 3) as usize;
    let o: Vec<&str> = list.iter().map(|x| x.1.as_str()).collect();
    q(3, f!(r"$X$ has probability generating function $G_X(t) = @g$. Name its distribution and find $E(X)$.", g = list[i].0))
        .choice("Distribution", &o, i)
        .num("$E(X)$", "", list[i].2)
        .step(f!("Compare with the standard forms in the formula booklet: @w.", w = list[i].3))
        .step(f!(r"$E(X) = @m$, from the standard mean or from $G_X'(1)$.", m = s3(list[i].2)))
        .step(r"For independent variables, $G_{X+Y}(t) = G_X(t) \times G_Y(t)$. That is why the negative binomial is a geometric PGF to the power $r$.")
}

fn errors(r: &mut Rng) -> Question {
    let l0 = r.int(4, 9) as f64;
    let mut c = l0 as i64;
    while 1.0 - pois_cdf(l0, c - 1) > 0.05 {
        c += 1;
    }
    let l1 = l0 + r.int(3, 6) as f64;
    let (size, beta) = (1.0 - pois_cdf(l0, c - 1), pois_cdf(l1, c - 1));
    debug_assert!(near(size + pois_cdf(l0, c - 1), 1.0));
    q(6, f!(r"$X \sim \Po(\lambda)$. A test of $H_0: \lambda = @a$ against $H_1: \lambda > @a$ has critical region $X \ge @c$. Find the probability of a Type I error. Given that in fact $\lambda = @b$, find the probability of a Type II error and the power of the test.", a = l0, b = l1, c))
        .prob("P(Type I error)", size)
        .prob("P(Type II error)", beta)
        .prob("Power", 1.0 - beta)
        .step(f!(r"Type I: rejecting $H_0$ when it is true. $P(X \ge @c \mid \lambda = @a) = @v$. This is also the size of the test.", c, a = l0, v = format!("{size:.4}")))
        .step(f!(r"Type II: not rejecting $H_0$ when it is false. $P(X \le @d \mid \lambda = @b) = @v$.", d = c - 1, b = l1, v = format!("{beta:.4}")))
        .step(f!(r"Power $= 1 - P(\text{Type II}) = @v$.", v = format!("{:.4}", 1.0 - beta)))
}
