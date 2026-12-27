use super::{Skill, near, s};
use crate::f;
use crate::fmt::*;
use crate::model::*;
use crate::rng::Rng;

pub const SKILLS: &[Skill] = &[
    s("s.data.coding", "s.data", "Mean and standard deviation from summaries", coding),
    s("s.data.interp", "s.data", "Median by interpolation", interp),
    s("s.data.outlier", "s.data", "Outliers", outlier),
    s("s.prob.cond", "s.prob", "Conditional probability", cond),
    s("s.prob.tree", "s.prob", "Tree diagrams backwards", tree),
    s("s.prob.indep", "s.prob", "Independent events", indep),
    s("s.dist.binom", "s.dist", "Binomial probabilities", binom),
    s("s.dist.normal", "s.dist", "Normal probabilities", normal),
    s("s.dist.inverse", "s.dist", "Finding the mean or standard deviation", inv_normal),
    s("s.dist.approx", "s.dist", "Normal approximation to the binomial", approx),
    s("s.hyp.binom", "s.hyp", "Binomial critical regions", crit),
    s("s.hyp.mean", "s.hyp", "Testing a normal mean", mean_test),
    s("k.kin.suvat", "k.kin", "Constant acceleration", suvat),
    s("k.kin.var", "k.kin", "Variable acceleration", variable),
    s("k.kin.vec", "k.kin", "Vector motion", vec_motion),
    s("k.proj.level", "k.proj", "Projectile from the ground", proj_level),
    s("k.proj.cliff", "k.proj", "Projectile from a height", proj_cliff),
    s("k.force.slope", "k.force", "Rough inclined planes", slope),
    s("k.force.pulley", "k.force", "Connected particles", pulley),
    s("k.force.table", "k.force", "Particle on a rough table", table_pulley),
    s("k.mom.beam", "k.mom", "Beams on two supports", beam),
    s("k.mom.ladder", "k.mom", "Ladders", ladder),
];

const G: f64 = 9.8;

fn coding(r: &mut Rng) -> Question {
    let n = r.int(8, 40);
    let mean = r.step(5.0, 40.0, 0.5);
    let sd = r.step(1.0, 6.0, 0.5);
    let sx = (mean * n as f64).round();
    let sxx = ((sd * sd + (sx / n as f64).powi(2)) * n as f64).round();
    let m = sx / n as f64;
    let v = sxx / n as f64 - m * m;
    let (a, b) = (r.int(2, 5), r.int(5, 30));
    q(5, f!(r"For $@n$ values, $\sum x = @sx$ and $\sum x^2 = @sxx$. Find the mean and standard deviation of $x$. The values are then coded by $y = @{a}x + @b$. Find the standard deviation of $y$.", n, sx, sxx, a, b))
        .num(r"$\bar{x}$", "", m)
        .num(r"$\sigma_x$", "", v.sqrt())
        .num(r"$\sigma_y$", "", a as f64 * v.sqrt())
        .step(f!(r"$\bar{x} = \frac{@sx}{@n} = @m$.", sx, n, m = s3(m)))
        .step(f!(r"$\sigma^2 = \frac{\sum x^2}{n} - \bar{x}^2 = @v$, so $\sigma = @s$.", v = s3(v), s = s3(v.sqrt())))
        .step(f!(r"Adding $@b$ shifts every value equally, so it does not change the spread. Multiplying by $@a$ does: $\sigma_y = @a \sigma_x = @t$.", a, b, t = s3(a as f64 * v.sqrt())))
}

fn interp(r: &mut Rng) -> Question {
    let w = r.pick(&[5, 10, 20]);
    let st = r.pick(&[0, 10, 20]);
    let fr: Vec<i64> = [(4, 12), (12, 25), (15, 30), (8, 18), (3, 9)].iter().map(|(a, b)| r.int(*a, *b)).collect();
    let n: i64 = fr.iter().sum();
    let half = n as f64 / 2.0;
    let mut cum = 0;
    let mut i = 0;
    while (cum + fr[i]) as f64 <= half {
        cum += fr[i];
        i += 1;
    }
    let lo = st + i as i64 * w;
    let m = lo as f64 + (half - cum as f64) / fr[i] as f64 * w as f64;
    let rows = vec![
        std::iter::once("Class".to_string()).chain((0..5).map(|i| format!("${} \\le x < {}$", st + i * w, st + (i + 1) * w))).collect(),
        std::iter::once("Frequency".to_string()).chain(fr.iter().map(|x| x.to_string())).collect(),
    ];
    q(3, "Use linear interpolation to estimate the median of this grouped data.")
        .fig(Figure::Table { rows, header: true })
        .num("Median", "", m)
        .step(f!(r"$n = @n$, so the median is the $@h$th value.", n, h = plain(half)))
        .step(f!(r"There are $@cum$ values below $@lo$, so it is in the class starting at $@lo$, which holds $@g$ values.", cum, lo, g = fr[i]))
        .step(f!(r"$@lo + \frac{@h - @cum}{@g} \times @w = @m$.", lo, h = plain(half), cum, g = fr[i], w, m = s3(m)))
}

fn outlier(r: &mut Rng) -> Question {
    let (q1, iqr) = (r.int(20, 50), r.int(6, 20) * 2);
    let q3 = q1 + iqr;
    let (lo, hi) = (q1 - iqr * 3 / 2, q3 + iqr * 3 / 2);
    let max = hi + r.pick(&[-3, -1, 2, 5]);
    q(3, f!(r"A data set has $Q_1 = @q1$, $Q_3 = @q3$ and a largest value of $@max$. An outlier is more than $1.5 \times$ the interquartile range beyond a quartile. Find both boundaries and decide whether the largest value is an outlier.", q1, q3, max))
        .int("Lower boundary", lo)
        .int("Upper boundary", hi)
        .choice("Largest value", &["Outlier", "Not an outlier"], (max <= hi) as usize)
        .step(f!(r"IQR $= @iqr$ and $1.5 \times @iqr = @k$.", iqr, k = iqr * 3 / 2))
        .step(f!(r"Boundaries: $@q1 - @k = @lo$ and $@q3 + @k = @hi$.", q1, q3, k = iqr * 3 / 2, lo, hi))
        .step(f!(r"$@max @s @hi$, so it is @w outlier.", max, hi, s = if max > hi { ">" } else { r"\le" }, w = if max > hi { "an" } else { "not an" }))
}

fn cond(r: &mut Rng) -> Question {
    let both = r.int(5, 20);
    let (a, b) = (both + r.int(8, 30), both + r.int(8, 30));
    let union = a + b - both;
    if union > 95 {
        return cond(r);
    }
    let d = |x: i64| plain(x as f64 / 100.0);
    q(5, f!(r"$P(A) = @a$, $P(B) = @b$ and $P(A \cup B) = @u$. Find $P(A \cap B)$, $P(A \mid B)$ and $P(A' \mid B')$.", a = d(a), b = d(b), u = d(union)))
        .frac(r"$P(A \cap B)$", both, 100)
        .shown(format!("${}$", d(both)))
        .frac(r"$P(A \mid B)$", both, b)
        .frac(r"$P(A' \mid B')$", 100 - union, 100 - b)
        .step(f!(r"$P(A \cap B) = P(A) + P(B) - P(A \cup B) = @x$.", x = d(both)))
        .step(f!(r"$P(A \mid B) = \frac{P(A \cap B)}{P(B)} = \frac{@x}{@b} = @v$.", x = d(both), b = d(b), v = frac(both, b)))
        .step(f!(r"$P(A' \cap B') = 1 - @u = @n$, so $P(A' \mid B') = \frac{@n}{@m} = @v$. A Venn diagram makes this quick.", u = d(union), n = d(100 - union), m = d(100 - b), v = frac(100 - union, 100 - b)))
}

fn tree(r: &mut Rng) -> Question {
    let p = r.step(0.01, 0.2, 0.01);
    let sens = r.step(0.85, 0.99, 0.01);
    let fp = r.step(0.02, 0.12, 0.01);
    let pos = p * sens + (1.0 - p) * fp;
    q(4, f!(r"A fault affects a proportion $@p$ of components. A test detects the fault with probability $@s$ when it is present, and wrongly reports a fault with probability $@f$ when it is absent. Find the probability that the test reports a fault, and the probability that a component reported as faulty really is.", p = plain(p), s = plain(sens), f = plain(fp)))
        .prob("P(reported)", pos)
        .prob("P(faulty | reported)", p * sens / pos)
        .step(f!(r"Add the two branches: $@p \times @s + @n \times @f = @v$.", p = plain(p), s = plain(sens), n = plain(1.0 - p), f = plain(fp), v = format!("{pos:.4}")))
        .step(f!(r"$P(\text{faulty} \mid \text{reported}) = \frac{@p \times @s}{@v} = @w$.", p = plain(p), s = plain(sens), v = format!("{pos:.4}"), w = format!("{:.4}", p * sens / pos)))
        .step("Watch the direction of “given”: the event after it goes on the bottom.")
}

fn indep(r: &mut Rng) -> Question {
    let (a, b) = (r.int(2, 8), r.int(2, 8));
    if a == b {
        return indep(r);
    }
    let u = 10 * a + 10 * b - a * b;
    q(3, f!(r"Events $A$ and $B$ are independent. $P(A) = @a$ and $P(A \cup B) = @u$. Find $P(B)$.", a = plain(a as f64 / 10.0), u = plain(u as f64 / 100.0)))
        .frac("$P(B)$", b, 10)
        .shown(format!("${}$", plain(b as f64 / 10.0)))
        .step(r"Independent means $P(A \cap B) = P(A)P(B)$.")
        .step(f!(r"$@u = @a + p - @{a}p$ where $p = P(B)$.", u = plain(u as f64 / 100.0), a = plain(a as f64 / 10.0)))
        .step(f!(r"$@{c}p = @d$, so $p = @p$.", c = plain(1.0 - a as f64 / 10.0), d = plain((u - 10 * a) as f64 / 100.0), p = plain(b as f64 / 10.0)))
}

fn binom(r: &mut Rng) -> Question {
    let (n, p) = (r.int(12, 30), r.step(0.15, 0.6, 0.05));
    let k = (n as f64 * p).round() as i64 + r.int(-2, 2);
    let k = k.max(2);
    let e = binom_pmf(n as u64, p, k as u64);
    let g = 1.0 - binom_cdf(n as u64, p, k);
    q(3, f!(r"$X \sim B(@n, @p)$. Find $P(X = @k)$ and $P(X > @k)$. Give 4 decimal places.", n, p = plain(p), k))
        .prob(&f!("$P(X = @k)$", k), e)
        .prob(&f!("$P(X > @k)$", k), g)
        .step(f!(r"$P(X = @k) = \binom{@n}{@k} @p^{@k} \times @w^{@m} = @v$.", k, n, p = plain(p), w = plain(1.0 - p), m = n - k, v = format!("{e:.4}")))
        .step(f!(r"$P(X > @k) = 1 - P(X \le @k) = 1 - @c = @v$. Note $@k$ itself is not included.", k, c = format!("{:.4}", 1.0 - g), v = format!("{g:.4}")))
}

fn normal(r: &mut Rng) -> Question {
    let (m, sd) = (r.int(20, 120), r.int(2, 12));
    let a = m as f64 + (r.step(-1.6, -0.2, 0.1) * sd as f64 * 2.0).round() / 2.0;
    let b = m as f64 + (r.step(0.2, 1.9, 0.1) * sd as f64 * 2.0).round() / 2.0;
    let z = |x: f64| (x - m as f64) / sd as f64;
    let (p, t) = (phi(z(b)) - phi(z(a)), 1.0 - phi(z(b)));
    q(3, f!(r"$X \sim N(@m, @s^2)$. Find $P(@a < X < @b)$ and $P(X > @b)$. Give 4 decimal places.", m, s = sd, a = plain(a), b = plain(b)))
        .prob(&f!("$P(@a < X < @b)$", a = plain(a), b = plain(b)), p)
        .prob(&f!("$P(X > @b)$", b = plain(b)), t)
        .step(f!(r"Use normal CD with $\mu = @m$ and $\sigma = @s$. The second parameter in $N(\mu, \sigma^2)$ is the variance, so take care to enter $\sigma$.", m, s = sd))
        .step(f!(r"$P(@a < X < @b) = @p$ and $P(X > @b) = @t$.", a = plain(a), b = plain(b), p = format!("{p:.4}"), t = format!("{t:.4}")))
}

fn inv_normal(r: &mut Rng) -> Question {
    let p = r.pick(&[0.01, 0.025, 0.05, 0.1, 0.15, 0.2]);
    let z = inv_phi(1.0 - p);
    if r.coin() {
        let (sd, x) = (r.int(2, 9), r.int(40, 120));
        let mu = x as f64 - z * sd as f64;
        q(3, f!(r"$X \sim N(\mu, @s^2)$ and $P(X > @x) = @p$. Find $\mu$.", s = sd, x, p))
            .num(r"$\mu$", "", mu)
            .step(f!(r"$P(Z > z) = @p$ gives $z = @z$.", p, z = format!("{z:.4}")))
            .step(f!(r"$\frac{@x - \mu}{@s} = @z$, so $\mu = @x - @z \times @s = @m$.", x, s = sd, z = format!("{z:.4}"), m = s3(mu)))
    } else {
        let (mu, d) = (r.int(40, 120), r.int(3, 15));
        let sd = d as f64 / z;
        q(3, f!(r"$X \sim N(@mu, \sigma^2)$ and $P(X < @x) = @p$. Find $\sigma$.", mu, x = mu - d, p))
            .num(r"$\sigma$", "", sd)
            .step(f!(r"This is the lower tail, so $z$ is negative: $z = -@z$.", z = format!("{z:.4}")))
            .step(f!(r"$\frac{@x - @mu}{\sigma} = -@z$, so $\sigma = \frac{@d}{@z} = @s$. A negative $\sigma$ would mean you lost the sign of $z$.", x = mu - d, mu, d, z = format!("{z:.4}"), s = s3(sd)))
    }
}

fn approx(r: &mut Rng) -> Question {
    let n = r.int(8, 30) * 10;
    let p = r.pick(&[0.4, 0.45, 0.5, 0.55, 0.6]);
    let (mu, sd) = (n as f64 * p, (n as f64 * p * (1.0 - p)).sqrt());
    let k = (mu + r.pick(&[-1.2, -0.8, 0.7, 1.1, 1.5]) * sd).round() as i64;
    let ge = r.coin();
    let bound = if ge { k as f64 - 0.5 } else { k as f64 + 0.5 };
    let v = if ge { 1.0 - phi((bound - mu) / sd) } else { phi((bound - mu) / sd) };
    let s = if ge { r"\ge" } else { r"\le" };
    q(4, f!(r"$X \sim B(@n, @p)$. Use a normal approximation with a continuity correction to estimate $P(X @s @k)$.", n, p, s, k))
        .num_tol("Probability", "", v, Tol::Abs(0.0015), format!("${v:.4}$"))
        .step(f!(r"$\mu = np = @m$ and $\sigma^2 = np(1 - p) = @v$, so $\sigma = @d$.", m = plain(mu), v = plain(sd * sd), d = s3(sd)))
        .step(f!(r"Continuity correction: $P(X @s @k) \approx P(Y @t @b)$.", s, k, t = if ge { ">" } else { "<" }, b = plain(bound)))
        .step(f!(r"$= @v$. The approximation is suitable because $n$ is large and $p$ is close to 0.5.", v = format!("{v:.4}")))
}

fn crit(r: &mut Rng) -> Question {
    let n = r.int(15, 40);
    let p = r.pick(&[0.2, 0.25, 0.3, 0.35, 0.4]);
    let al = r.pick(&[0.05, 0.05, 0.01, 0.1]);
    let up = r.coin();
    let mut c;
    let size;
    if up {
        c = 0;
        while 1.0 - binom_cdf(n as u64, p, c - 1) > al {
            c += 1;
        }
        size = 1.0 - binom_cdf(n as u64, p, c - 1);
    } else {
        c = -1;
        while binom_cdf(n as u64, p, c + 1) <= al {
            c += 1;
        }
        if c < 0 {
            return crit(r);
        }
        size = binom_cdf(n as u64, p, c);
    }
    let (s, h) = if up { (r"\ge", ">") } else { (r"\le", "<") };
    let next = if up { 1.0 - binom_cdf(n as u64, p, c - 2) } else { binom_cdf(n as u64, p, c + 1) };
    q(5, f!(r"$X \sim B(@n, p)$. A test of $H_0: p = @p$ against $H_1: p @h @p$ uses a @{al}% significance level. The critical region is $X @s c$. Find $c$ and the actual significance level.", n, p, h, al = plain(al * 100.0), s))
        .int("$c$", c)
        .prob("Actual significance level", size)
        .step(f!(r"Assume $H_0$: $X \sim B(@n, @p)$. Look for the largest region with probability no more than $@al$.", n, p, al))
        .step(f!(r"$P(X @s @c) = @a$, which is at most $@al$. One value further gives $@b$, which is too big.", s, c, a = format!("{size:.4}"), b = format!("{next:.4}"), al))
        .step(f!(r"So $c = @c$, and the actual significance level is $@a$ (the probability of wrongly rejecting $H_0$).", c, a = format!("{size:.4}")))
}

fn mean_test(r: &mut Rng) -> Question {
    let (mu, sd, n) = (r.int(20, 90), r.int(2, 10), r.pick(&[9, 16, 20, 25, 30, 36, 50]));
    let se = sd as f64 / (n as f64).sqrt();
    let xb = mu as f64 + (r.pick(&[1.1, 1.4, 1.9, 2.2, 2.6]) * se * 10.0).round() / 10.0;
    let z = (xb - mu as f64) / se;
    let p = 1.0 - phi(z);
    if (p - 0.05).abs() < 0.004 {
        return mean_test(r);
    }
    q(5, f!(r"A machine fills packets with mass $X \sim N(\mu, @s^2)$ grams. A sample of $@n$ packets has mean $@xb$ g. Test at the 5% level whether the mean is greater than $@mu$ g. Find the p-value and state the conclusion.", s = sd, n, xb = plain(xb), mu))
        .num_tol("p-value", "", p, Tol::Abs(0.0008), format!("${p:.4}$"))
        .choice("Conclusion", &["Reject $H_0$", "Do not reject $H_0$"], (p > 0.05) as usize)
        .step(f!(r"$H_0: \mu = @mu$, $H_1: \mu > @mu$, where $\mu$ is the mean mass of all packets.", mu))
        .step(f!(r"Under $H_0$, $\bar{X} \sim N\left(@mu, \frac{@s^2}{@n}\right)$. Divide the variance by $n$.", mu, s = sd, n))
        .step(f!(r"$P(\bar{X} > @xb) = @p$ ($z = @z$).", xb = plain(xb), p = format!("{p:.4}"), z = s3(z)))
        .step(if p < 0.05 { f!(r"$@p < 0.05$, so reject $H_0$. There is sufficient evidence that the mean mass is greater than @mu g.", p = format!("{p:.4}"), mu) } else { f!(r"$@p > 0.05$, so do not reject $H_0$. There is insufficient evidence that the mean mass is greater than @mu g.", p = format!("{p:.4}"), mu) })
}

fn suvat(r: &mut Rng) -> Question {
    let (u, h) = (r.int(5, 25), r.step(1.0, 12.0, 0.5));
    let uf = u as f64;
    let t = (uf + (uf * uf + 2.0 * G * h).sqrt()) / G;
    let v = (uf * uf + 2.0 * G * h).sqrt();
    debug_assert!(near(-h, uf * t - 0.5 * G * t * t));
    let top = h + uf * uf / (2.0 * G);
    q(6, f!(r"A ball is thrown vertically upwards at $@u$ m s⁻¹ from a point $@h$ m above the ground. Take $g = 9.8$ m s⁻². Find its greatest height above the ground, the time until it lands, and its speed as it lands.", u, h = plain(h)))
        .num("Greatest height", "m", top)
        .num("Time", "s", t)
        .num("Speed", "m s⁻¹", v)
        .step(f!(r"At the top $v = 0$: $0 = @u^2 - 2 \times 9.8s$, so $s = @s$ m. Add the $@h$ m.", u, s = s3(uf * uf / (2.0 * G)), h = plain(h)))
        .step(f!(r"Taking up as positive, landing is $s = -@h$: $-@h = @{u}t - 4.9t^2$, so $t = @t$ s (reject the negative root).", h = plain(h), u, t = s3(t)))
        .step(f!(r"$v^2 = @u^2 + 2 \times 9.8 \times @h$, so the speed is $@v$ m s⁻¹. With $g = 9.8$, give 2 or 3 significant figures in the exam.", u, h = plain(h), v = s3(v)))
}

fn variable(r: &mut Rng) -> Question {
    let (p, w) = (r.int(1, 3), r.int(1, 3));
    let s = p + 2 * w;
    let k = 3 * r.int(1, 2);
    // v = k(t-p)(t-s)
    let c = [k, -k * (p + s), k * p * s];
    let t = s;
    let disp = |t: f64| k as f64 * t.powi(3) / 3.0 - (k * (p + s)) as f64 * t * t / 2.0 + (k * p * s) as f64 * t;
    let dist = disp(p as f64).abs() + (disp(t as f64) - disp(p as f64)).abs();
    q(7, f!(r"A particle moves in a straight line with velocity $v = @v$ m s⁻¹ at time $t$ seconds. Find the times when it is at rest, its acceleration when $t = 0$, and the total distance it travels in the first $@t$ seconds.", v = poly_in(&c, "t"), t))
        .list("Times at rest", vec![p as f64, s as f64], Tol::Exact, f!("$t = @p$, $t = @s$", p, s))
        .int("Acceleration", -k * (p + s))
        .num("Distance", "m", dist)
        .step(f!(r"$v = @k(t - @p)(t - @s) = 0$, so $t = @p$ or $@s$.", k, p, s))
        .step(f!(r"$a = \frac{dv}{dt} = @a$, which is $@z$ m s⁻² at $t = 0$.", a = poly_in(&[2 * k, -k * (p + s)], "t"), z = -k * (p + s)))
        .step(f!(r"The particle turns round at $t = @p$, so integrate in two parts: $@a$ m forwards from $0$ to $@p$, then $@b$ m back from $@p$ to $@s$.", p, s, a = s3(disp(p as f64)), b = s3((disp(s as f64) - disp(p as f64)).abs())))
        .step(f!(r"Total distance $= @d$ m. Integrating straight through would give displacement, not distance.", d = s3(dist)))
}

fn vec_motion(r: &mut Rng) -> Question {
    let (ux, uy, ax, ay) = (r.nz(-5, 5), r.nz(-5, 5), r.nz(-3, 3), r.nz(-3, 3));
    let t = r.int(2, 5);
    let (vx, vy) = (ux + ax * t, uy + ay * t);
    let sp = ((vx * vx + vy * vy) as f64).sqrt();
    if sp == 0.0 {
        return vec_motion(r);
    }
    let (m, fx, fy) = (r.int(2, 5), ax, ay);
    let force = m as f64 * ((fx * fx + fy * fy) as f64).sqrt();
    let ij = |x: i64, y: i64| terms(&[(x, r"\mathbf{i}"), (y, r"\mathbf{j}")]);
    q(5, f!(r"A particle of mass $@m$ kg has initial velocity $\left(@u\right)$ m s⁻¹ and constant acceleration $\left(@a\right)$ m s⁻². Find its speed after $@t$ s and the magnitude of the resultant force on it.", m, u = ij(ux, uy), a = ij(ax, ay), t))
        .num("Speed", "m s⁻¹", sp)
        .num("Force", "N", force)
        .step(f!(r"$\mathbf{v} = \mathbf{u} + \mathbf{a}t = @v$.", v = ij(vx, vy)))
        .step(f!(r"Speed $= \sqrt{(@vx)^2 + (@vy)^2} = @s$ m s⁻¹.", vx, vy, s = s3(sp)))
        .step(f!(r"$\mathbf{F} = m\mathbf{a} = @f$, with magnitude $@g$ N.", f = ij(m * ax, m * ay), g = s3(force)))
}

fn proj_level(r: &mut Rng) -> Question {
    let (u, a) = (r.int(12, 40), r.int(20, 70));
    let (sn, cs) = ((a as f64).to_radians().sin(), (a as f64).to_radians().cos());
    let uf = u as f64;
    let (t, h, rg) = (2.0 * uf * sn / G, (uf * sn).powi(2) / (2.0 * G), 2.0 * uf * uf * sn * cs / G);
    q(6, f!(r"A ball is kicked from level ground at $@u$ m s⁻¹ at $@a\degree$ above the horizontal. Take $g = 9.8$ m s⁻². Find the time of flight, the greatest height and the horizontal range.", u, a))
        .num("Time of flight", "s", t)
        .num("Greatest height", "m", h)
        .num("Range", "m", rg)
        .step(f!(r"Resolve: horizontally $@u\cos @a\degree = @c$; vertically $@u\sin @a\degree = @s$ (m s⁻¹).", u, a, c = s3(uf * cs), s = s3(uf * sn)))
        .step(f!(r"Vertical displacement is 0 on landing: $0 = @{s}t - 4.9t^2$, so $t = @t$ s.", s = s3(uf * sn), t = s3(t)))
        .step(f!(r"At the top the vertical velocity is 0: $h = \frac{@s^2}{2 \times 9.8} = @h$ m.", s = s3(uf * sn), h = s3(h)))
        .step(f!(r"Range $= @c \times @t = @r$ m, because there is no horizontal acceleration.", c = s3(uf * cs), t = s3(t), r = s3(rg)))
}

fn proj_cliff(r: &mut Rng) -> Question {
    let (u, h) = (r.int(8, 30), r.int(10, 60));
    let t = (2.0 * h as f64 / G).sqrt();
    let vy = G * t;
    let sp = ((u * u) as f64 + vy * vy).sqrt();
    let ang = (vy / u as f64).atan().to_degrees();
    q(6, f!(r"A stone is thrown horizontally at $@u$ m s⁻¹ from the top of a cliff $@h$ m above the sea. Take $g = 9.8$ m s⁻². Find the time to reach the sea, the speed at which it hits the sea, and the angle its path makes with the horizontal there.", u, h))
        .num("Time", "s", t)
        .num("Speed", "m s⁻¹", sp)
        .num("Angle", "degrees", ang)
        .step(f!(r"Vertically: $u = 0$, so $@h = 4.9t^2$ and $t = @t$ s.", h, t = s3(t)))
        .step(f!(r"Vertical velocity $= 9.8 \times @t = @v$. Horizontal velocity stays $@u$.", t = s3(t), v = s3(vy), u))
        .step(f!(r"Speed $= \sqrt{@u^2 + @v^2} = @s$ m s⁻¹. Angle $= \tan^{-1}\left(\frac{@v}{@u}\right) = @a\degree$.", u, v = s3(vy), s = s3(sp), a = s3(ang)))
}

fn slope(r: &mut Rng) -> Question {
    let (m, a) = (r.int(2, 12), r.int(20, 40));
    let mu = r.step(0.1, 0.35, 0.05);
    let (sn, cs) = ((a as f64).to_radians().sin(), (a as f64).to_radians().cos());
    let mf = m as f64;
    let up = r.coin();
    let n = mf * G * cs;
    if up {
        let acc = r.step(0.5, 2.0, 0.5);
        let p = mf * acc + mf * G * sn + mu * n;
        q(5, f!(r"A block of mass $@m$ kg is pulled up a rough plane inclined at $@a\degree$ by a force $P$ N parallel to the plane. The coefficient of friction is $@mu$ and the block accelerates at $@acc$ m s⁻². Find the normal reaction and $P$.", m, a, mu = plain(mu), acc = plain(acc)))
            .num("Normal reaction", "N", n)
            .num("$P$", "N", p)
            .step(f!(r"Perpendicular to the plane: $R = @{m}g\cos @a\degree = @n$ N.", m, a, n = s3(n)))
            .step(f!(r"The block moves up, so friction acts **down** the plane: $F = \mu R = @f$ N.", f = s3(mu * n)))
            .step(f!(r"Up the plane: $P - @{m}g\sin @a\degree - @f = @m \times @acc$, so $P = @p$ N.", m, a, f = s3(mu * n), acc = plain(acc), p = s3(p)))
    } else {
        let acc = G * (sn - mu * cs);
        if acc < 0.3 {
            return slope(r);
        }
        q(5, f!(r"A block of mass $@m$ kg slides from rest down a rough plane inclined at $@a\degree$. The coefficient of friction is $@mu$. Find the normal reaction and the acceleration.", m, a, mu = plain(mu)))
            .num("Normal reaction", "N", n)
            .num("Acceleration", "m s⁻²", acc)
            .step(f!(r"Perpendicular to the plane: $R = @{m}g\cos @a\degree = @n$ N.", m, a, n = s3(n)))
            .step(f!(r"Friction opposes motion, so it acts **up** the plane: $F = \mu R = @f$ N.", f = s3(mu * n)))
            .step(f!(r"Down the plane: $@{m}g\sin @a\degree - @f = @{m}a$, so $a = @v$ m s⁻². The mass cancels.", m, a, f = s3(mu * n), v = s3(acc)))
    }
}

fn pulley(r: &mut Rng) -> Question {
    let (a, b) = (r.int(3, 9), r.int(1, 8));
    if a <= b {
        return pulley(r);
    }
    let acc = (a - b) as f64 * G / (a + b) as f64;
    let t = b as f64 * (G + acc);
    q(6, f!(r"Particles of mass $@a$ kg and $@b$ kg hang from the ends of a light inextensible string over a smooth fixed pulley. The system is released from rest. Find the acceleration, the tension, and the force the string exerts on the pulley.", a, b))
        .num("Acceleration", "m s⁻²", acc)
        .num("Tension", "N", t)
        .num("Force on pulley", "N", 2.0 * t)
        .step(f!(r"Heavier particle, down: $@{a}g - T = @{a}a$. Lighter particle, up: $T - @{b}g = @{b}a$.", a = co(a), b = co(b)))
        .step(f!(r"Add: $@{d}g = @{s}a$, so $a = @v$ m s⁻².", d = co(a - b), s = a + b, v = s3(acc)))
        .step(f!(r"$T = @b(9.8 + @v) = @t$ N. The pulley feels the tension on both sides: $2T = @u$ N.", b, v = s3(acc), t = s3(t), u = s3(2.0 * t)))
}

fn table_pulley(r: &mut Rng) -> Question {
    let (a, b, mu) = (r.int(2, 8), r.int(2, 8), r.step(0.1, 0.5, 0.05));
    let (af, bf) = (a as f64, b as f64);
    let acc = (bf - mu * af) * G / (af + bf);
    if acc < 0.4 {
        return table_pulley(r);
    }
    let t = bf * (G - acc);
    debug_assert!(near(t - mu * af * G, af * acc));
    let h = r.step(0.5, 2.0, 0.1);
    let v = (2.0 * acc * h).sqrt();
    q(7, f!(r"Particle $A$ of mass $@a$ kg lies on a rough horizontal table, with $\mu = @mu$. It is joined by a light inextensible string over a smooth pulley at the table's edge to particle $B$ of mass $@b$ kg, which hangs freely. The system is released from rest. Find the acceleration, the tension, and the speed of $B$ after it has fallen $@h$ m.", a, b, mu = plain(mu), h = plain(h)))
        .num("Acceleration", "m s⁻²", acc)
        .num("Tension", "N", t)
        .num("Speed", "m s⁻¹", v)
        .step(f!(r"Friction on $A$: $F = \mu R = @mu \times @{a}g = @f$ N.", mu = plain(mu), a, f = s3(mu * af * G)))
        .step(f!(r"$A$: $T - @f = @{a}a$. $B$: $@{b}g - T = @{b}a$.", f = s3(mu * af * G), a, b))
        .step(f!(r"Add: $a = @v$ m s⁻². Then $T = @t$ N.", v = s3(acc), t = s3(t)))
        .step(f!(r"$v^2 = 2as = 2 \times @a \times @h$, so $v = @v$ m s⁻¹.", a = s3(acc), h = plain(h), v = s3(v)))
}

fn beam(r: &mut Rng) -> Question {
    let l = r.int(6, 10);
    let m = r.int(10, 40);
    let c = r.int(1, 2);
    let d = l - r.int(1, 2);
    let x = r.int(c + 1, d - 1);
    let load = r.int(20, 70);
    // moments about C
    let w = d - c;
    let rd = (m as f64 * (l as f64 / 2.0 - c as f64) + load as f64 * (x - c) as f64) * G / w as f64;
    let rc = (m + load) as f64 * G - rd;
    q(5, f!(r"A uniform beam $AB$ of length $@l$ m and mass $@m$ kg rests horizontally on supports at $C$ and $D$, where $AC = @c$ m and $AD = @d$ m. A person of mass $@load$ kg stands on the beam $@x$ m from $A$. Find the reactions at $C$ and $D$.", l, m, c, d, load, x))
        .num("Reaction at $C$", "N", rc)
        .num("Reaction at $D$", "N", rd)
        .step("Take moments about $C$, so the unknown reaction there disappears.")
        .step(f!(r"$@{w}R_D = @{m}g \times @a + @{p}g \times @b$, so $R_D = @v$ N.", w, m, p = load, a = plain(l as f64 / 2.0 - c as f64), b = x - c, v = s3(rd)))
        .step(f!(r"Vertically: $R_C + R_D = @{t}g$, so $R_C = @v$ N.", t = m + load, v = s3(rc)))
}

fn ladder(r: &mut Rng) -> Question {
    let (m, l, a) = (r.int(10, 30), r.int(4, 8), r.int(55, 75));
    let w = m as f64 * G;
    let s = w / (2.0 * (a as f64).to_radians().tan());
    q(6, f!(r"A uniform ladder of length $@l$ m and mass $@m$ kg rests in limiting equilibrium with its top against a smooth vertical wall and its foot on rough horizontal ground. It makes an angle of $@a\degree$ with the ground. Find the reaction from the wall and the coefficient of friction.", l, m, a))
        .num("Reaction from wall", "N", s)
        .num(r"$\mu$", "", s / w)
        .step(f!(r"Vertically: $R = @{m}g = @w$ N. Horizontally: $F = S$, where $S$ is the push from the wall.", m, w = s3(w)))
        .step(f!(r"Moments about the foot: $S \times @l\sin @a\degree = @{m}g \times @h\cos @a\degree$. The length cancels.", l, a, m, h = plain(l as f64 / 2.0)))
        .step(f!(r"$S = \frac{@{m}g}{2\tan @a\degree} = @s$ N.", m, a, s = s3(s)))
        .step(f!(r"Limiting equilibrium: $F = \mu R$, so $\mu = \frac{@s}{@w} = @u$.", s = s3(s), w = s3(w), u = s3(s / w)))
}
