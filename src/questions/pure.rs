use super::{Skill, is_derivative, near, s};
use crate::f;
use crate::fmt::*;
use crate::model::*;
use crate::rng::Rng;
use std::f64::consts::PI;

pub const SKILLS: &[Skill] = &[
    s("m.quad.disc", "m.alg", "Discriminant conditions", disc),
    s("m.quad.square", "m.alg", "Completing the square", square),
    s("m.alg.factor", "m.alg", "Factor theorem", factor),
    s("m.alg.pf", "m.alg", "Partial fractions", partial),
    s("m.alg.inverse", "m.alg", "Inverse functions", inverse),
    s("m.alg.composite", "m.alg", "Composite functions", composite),
    s("m.alg.modulus", "m.alg", "Modulus equations", modulus),
    s("m.alg.surds", "m.alg", "Rationalising surds", surds),
    s("m.coord.circle", "m.coord", "Centre and radius of a circle", circle),
    s("m.coord.tangent", "m.coord", "Tangent to a circle", tangent_circle),
    s("m.coord.bisector", "m.coord", "Perpendicular bisector", bisector),
    s("m.coord.param", "m.coord", "Parametric to Cartesian", param_cart),
    s("m.seq.arith", "m.seq", "Arithmetic series", arith),
    s("m.seq.geo", "m.seq", "Geometric series to infinity", geo),
    s("m.seq.binom", "m.seq", "Binomial coefficient", binom_int),
    s("m.seq.binomfrac", "m.seq", "Binomial expansion, any power", binom_any),
    s("m.trig.solve", "m.trig", "Trigonometric equations", trig_solve),
    s("m.trig.quad", "m.trig", "Quadratics in sin or cos", trig_quad),
    s("m.trig.ralpha", "m.trig", "R-alpha form", ralpha),
    s("m.trig.small", "m.trig", "Small angle approximations", small),
    s("m.trig.sector", "m.trig", "Arcs and sectors in radians", sector),
    s("m.exp.logeq", "m.exp", "Logarithmic equations", logeq),
    s("m.exp.expquad", "m.exp", "Hidden quadratics in e^x", expquad),
    s("m.exp.model", "m.exp", "Exponential models", expmodel),
    s("m.exp.loggraph", "m.exp", "Straight lines from log graphs", loggraph),
    s("m.diff.product", "m.diff", "Product rule", product),
    s("m.diff.quotient", "m.diff", "Quotient rule", quotient),
    s("m.diff.chain", "m.diff", "Chain rule", chain),
    s("m.diff.stationary", "m.diff", "Stationary points", stationary),
    s("m.diff.implicit", "m.diff", "Implicit differentiation", implicit),
    s("m.diff.param", "m.diff", "Parametric differentiation", param_diff),
    s("m.diff.rates", "m.diff", "Connected rates of change", rates),
    s("m.int.parts", "m.int", "Integration by parts", parts),
    s("m.int.rchain", "m.int", "Reverse chain rule", rchain),
    s("m.int.pf", "m.int", "Integrating partial fractions", int_pf),
    s("m.int.area", "m.int", "Area between a curve and a line", area),
    s("m.int.trig", "m.int", "Integrating sin² and cos²", int_trig),
    s("m.int.de", "m.int", "Separable differential equations", sep_de),
    s("m.num.newton", "m.num", "Newton-Raphson", newton),
    s("m.num.trap", "m.num", "Trapezium rule", trap),
    s("m.num.iter", "m.num", "Fixed point iteration", iter),
    s("m.vec.mag", "m.vec", "Distances and unit vectors", vec_mag),
    s("m.vec.ratio", "m.vec", "Points dividing a line", vec_ratio),
    s("m.proof.counter", "m.proof", "Counter-examples", counter),
];

fn disc(r: &mut Rng) -> Question {
    // x^2 + kx + (k + c) = 0 with roots of k^2 - 4k - 4c factorising
    let (p, m) = (r.int(-6, 1), r.int(3, 9));
    // (k-p)(k-m) = k^2 - (p+m)k + pm ; use equation x^2 + kx + (bk + c)=0: k^2 - 4bk - 4c
    let (p, m) = (2 * p, 2 * m);
    let sum = p + m;
    let (bn, bd) = reduce(sum, 4);
    let c = -p * m / 4;
    let bk = if bn == 0 { String::new() } else { format!("{}k", cofrac(bn, bd)) };
    let konst = if bk.is_empty() { c.to_string() } else if c == 0 { bk } else { tidy(&format!("{bk} + {c}")) };
    q(4, f!(r"The equation $x^2 + kx + \left(@konst\right) = 0$, where $k$ is a constant, has no real roots. Given that this happens for $p < k < q$, find $p$ and $q$.", konst))
        .int("$p$", p)
        .int("$q$", m)
        .step("No real roots means the discriminant is negative: $b^2 - 4ac < 0$.")
        .step(f!(r"$k^2 - 4\left(@konst\right) < 0$, so $@e < 0$.", konst, e = poly_in(&[1, -sum, p * m], "k")))
        .step(f!(r"Factorise: $\left(@a\right)\left(@b\right) < 0$.", a = terms(&[(1, "k"), (-p, "")]), b = terms(&[(1, "k"), (-m, "")])))
        .step(f!(r"The graph in $k$ is a U shape, so it is negative between the roots: $@p < k < @m$.", p, m))
}

fn square(r: &mut Rng) -> Question {
    let (a, b, c) = (r.pick(&[1, 2, 3, -1, -2]), r.nz(-5, 5), r.nz(-9, 9));
    let (e2, e1, e0) = (a, 2 * a * b, a * b * b + c);
    let kind = if a > 0 { "minimum" } else { "maximum" };
    q(3, f!(r"Write $@e$ in the form $a(x + b)^2 + c$.", e = poly(&[e2, e1, e0])))
        .int("$a$", a)
        .int("$b$", b)
        .int("$c$", c)
        .step(f!(r"Take the coefficient of $x^2$ out of the first two terms: $@{a}\left(@i\right) + @e0$.", a = co(a), i = poly(&[1, 2 * b, 0]), e0))
        .step(f!(r"Halve the coefficient of $x$: $@i = \left(@h\right)^2 - @sq$.", i = poly(&[1, 2 * b, 0]), h = poly(&[1, b]), sq = b * b))
        .step(f!(r"$@{a}\left(@h\right)^2 + @c$. The turning point is a @kind at $(@nb, @c)$.", a = co(a), h = poly(&[1, b]), c, nb = -b, kind))
}

fn factor(r: &mut Rng) -> Question {
    let v = r.distinct(3, -5, 5);
    let (a, b, c) = (v[0], v[1], v[2]);
    let k = r.pick(&[1, 1, 2]);
    // (x - a)(kx - b')(x - c)
    let p = [k, -k * c - b, b * c];
    let full = [p[0], p[1] - a * p[0], p[2] - a * p[1], -a * p[2]];
    debug_assert!(near(eval_poly(&full, a as f64), 0.0));
    let roots = vec![a as f64, b as f64 / k as f64, c as f64];
    if roots[1] == roots[0] || roots[1] == roots[2] {
        return factor(r);
    }
    q(4, f!(r"Given that $\left(@f\right)$ is a factor of $f(x) = @p$, solve $f(x) = 0$.", f = poly(&[1, -a]), p = poly(&full)))
        .list("All three roots", roots, Tol::Sf(3), f!(r"$x = @a$, $x = @b$, $x = @c$", a, b = frac(b, k), c))
        .step(f!(r"Divide by $\left(@f\right)$ to get the quadratic factor: $f(x) = \left(@f\right)\left(@g\right)$.", f = poly(&[1, -a]), g = poly(&p)))
        .step(f!(r"Factorise: $@g = \left(@h\right)\left(@i\right)$.", g = poly(&p), h = poly(&[k, -b]), i = poly(&[1, -c])))
        .step(f!(r"So $x = @a$, $x = @b$ or $x = @c$.", a, b = frac(b, k), c))
}

fn partial(r: &mut Rng) -> Question {
    let v = r.distinct(2, -5, 5);
    let (a, b) = (v[0], v[1]);
    let (p, qq) = (r.nz(-6, 6), r.nz(-6, 6));
    // p/(x+a) + q/(x+b)
    let num = poly(&[p + qq, p * b + qq * a]);
    if num == "0" {
        return partial(r);
    }
    let (fa, fb) = (poly(&[1, a]), poly(&[1, b]));
    let (da, db) = (if a == 0 { "x".into() } else { format!(r"\left({fa}\right)") }, if b == 0 { "x".into() } else { format!(r"\left({fb}\right)") });
    q(3, f!(r"Given that
$$\frac{@num}{@da@db} \equiv \frac{A}{@fa} + \frac{B}{@fb}$$
find $A$ and $B$.", num, da, db, fa, fb))
        .int("$A$", p)
        .int("$B$", qq)
        .step(f!(r"Multiply through: $@num \equiv A@db + B@da$.", num, da, db))
        .step(f!(r"Put $x = @x$: $@l = @{m}A$, so $A = @p$.", x = -a, l = p * (b - a), m = co(b - a), p))
        .step(f!(r"Put $x = @x$: $@l = @{m}B$, so $B = @qq$.", x = -b, l = qq * (a - b), m = co(a - b), qq))
}

fn inverse(r: &mut Rng) -> Question {
    let (a, c, d) = (r.int(2, 6), r.int(1, 5), r.nz(-6, 6));
    let b = r.nz(-7, 7);
    if a * d == b * c {
        return inverse(r);
    }
    // f = (ax+b)/(cx+d) ; inverse (dx - b)/(a - cx)
    let e = f!("(@d*x-(@b))/(@a-(@c)*x)", a, b, c, d);
    let pole = a as f64 / c as f64;
    q(3, f!(r"$$f(x) = \frac{@n}{@m}, \quad x \ne @p$$", n = poly(&[a, b]), m = poly(&[c, d]), p = frac(-d, c)) + "\nFind $f^{-1}(x)$.")
        .expr("$f^{-1}(x)$", &e, "x", pole + 0.4, pole + 3.0)
        .shown(f!(r"$\frac{@n}{@m}$", n = poly(&[d, -b]), m = terms(&[(a, ""), (-c, "x")])))
        .step(f!(r"Let $y = f(x)$ and multiply up: $y\left(@m\right) = @n$.", n = poly(&[a, b]), m = poly(&[c, d])))
        .step(f!(r"Collect the $x$ terms: $x\left(@t\right) = @u$.", t = terms(&[(c, "y"), (-a, "")]), u = terms(&[(b, ""), (-d, "y")])))
        .step(f!(r"Divide, then swap $y$ for $x$: $f^{-1}(x) = \frac{@n}{@m}$.", n = poly(&[d, -b]), m = terms(&[(a, ""), (-c, "x")])))
}

fn composite(r: &mut Rng) -> Question {
    let (a, b, c, x) = (r.int(2, 5), r.nz(-6, 6), r.nz(-5, 5), r.int(-3, 4));
    let g = a * x + b;
    let v = g * g + c;
    let h = a * (x * x + c) + b;
    q(3, f!(r"$f(x) = x^2 + @c$ and $g(x) = @g$. Find $fg(@x)$ and $gf(@x)$.", c, g = poly(&[a, b]), x))
        .int(&f!("$fg(@x)$", x), v)
        .int(&f!("$gf(@x)$", x), h)
        .step(f!(r"$fg(x)$ means do $g$ first. $g(@x) = @g$, then $f(@g) = @v$.", x, g, v))
        .step(f!(r"$gf(x)$ means do $f$ first. $f(@x) = @y$, then $g(@y) = @h$.", x, y = x * x + c, h))
}

fn modulus(r: &mut Rng) -> Question {
    let (a, x1) = (r.int(2, 4), r.int(2, 6));
    let c = r.int(1, a - 1);
    let b = r.int(1, 7);
    // |ax - b| = cx + d ; right branch at x1
    let d = a * x1 - b - c * x1;
    // left branch: b - ax = cx + d -> x = (b-d)/(a+c)
    let x2 = (b - d) as f64 / (a + c) as f64;
    if a * x1 < b || c as f64 * x2 + (d as f64) < 1e-9 || a as f64 * x2 > b as f64 {
        return modulus(r);
    }
    q(4, f!(r"Solve $|@l| = @m$.", l = poly(&[a, -b]), m = poly(&[c, d])))
        .list("Both values of $x$", vec![x1 as f64, x2], Tol::Sf(3), f!("$x = @x1$, $x = @b$", x1, b = frac(b - d, a + c)))
        .step(f!(r"Positive case: $@l = @m$ gives $x = @x1$.", l = poly(&[a, -b]), m = poly(&[c, d]), x1))
        .step(f!(r"Negative case: $-\left(@l\right) = @m$ gives $x = @x2$.", l = poly(&[a, -b]), m = poly(&[c, d]), x2 = frac(b - d, a + c)))
        .step("Check both: the right-hand side must not be negative, because a modulus never is. Both values pass. A sketch shows the line crossing both arms of the V.")
}

fn surds(r: &mut Rng) -> Question {
    let n = r.pick(&[2, 3, 5, 6, 7]);
    let (a, b, c) = (r.int(1, 7), r.nz(-4, 4), r.int(3, 6));
    // (a + b√n)/(c + √n) = (a + b√n)(c - √n)/(c² - n)
    let den = c * c - n;
    let (p, qq) = (a * c - b * n, b * c - a);
    if qq == 0 || den == 0 {
        return surds(r);
    }
    q(3, f!(r"Write $\frac{@t}{@c + \sqrt{@n}}$ in the form $p + q\sqrt{@n}$, where $p$ and $q$ are rational.", t = terms(&[(a, ""), (b, &format!(r"\sqrt{{{n}}}"))]), c, n))
        .frac("$p$", p, den)
        .frac("$q$", qq, den)
        .step(f!(r"Multiply top and bottom by the conjugate, $@c - \sqrt{@n}$.", c, n))
        .step(f!(r"Bottom: $@c^2 - @n = @den$.", c, n, den))
        .step(f!(r"Top: $@t$.", t = terms(&[(p, ""), (qq, &format!(r"\sqrt{{{n}}}"))])))
        .step(f!(r"So $p = @p$ and $q = @q$.", p = frac(p, den), q = frac(qq, den)))
}

fn circle(r: &mut Rng) -> Question {
    let (a, b, rad) = (r.nz(-7, 7), r.nz(-7, 7), r.int(2, 60));
    let k = a * a + b * b - rad;
    q(3, f!(r"A circle has equation $x^2 + y^2 @p @q @k = 0$. Find its centre $(a, b)$ and its exact radius.", p = signed(-2 * a, "x"), q = signed(-2 * b, "y"), k = signed(k, "")))
        .int("$a$", a)
        .int("$b$", b)
        .exact("Radius", (rad as f64).sqrt(), &surd(rad))
        .step(f!(r"Complete the square for $x$ and $y$: $\left(@x\right)^2 - @aa + \left(@y\right)^2 - @bb @k = 0$.", x = terms(&[(1, "x"), (-a, "")]), y = terms(&[(1, "y"), (-b, "")]), aa = a * a, bb = b * b, k = signed(k, "")))
        .step(f!(r"$\left(@x\right)^2 + \left(@y\right)^2 = @rad$.", x = terms(&[(1, "x"), (-a, "")]), y = terms(&[(1, "y"), (-b, "")]), rad))
        .step(f!(r"Centre $(@a, @b)$, radius $\sqrt{@rad}@s$.", a, b, rad, s = if surd(rad) == format!(r"\sqrt{{{rad}}}") { String::new() } else { format!(" = {}", surd(rad)) }))
}

fn signed(c: i64, v: &str) -> String {
    match c {
        0 if v.is_empty() => String::new(),
        0 => String::new(),
        _ => format!("{} {}{v}", if c < 0 { "-" } else { "+" }, if c.abs() == 1 && !v.is_empty() { String::new() } else { c.abs().to_string() }),
    }
}

fn tangent_circle(r: &mut Rng) -> Question {
    let (a, b) = (r.int(-5, 5), r.int(-5, 5));
    let (dx, dy) = r.pick(&[(3, 4), (4, 3), (-3, 4), (5, 12), (-4, 3), (1, 2), (2, 1), (-1, 3), (2, -3), (1, -4)]);
    let (px, py) = (a + dx, b + dy);
    let r2 = dx * dx + dy * dy;
    // tangent: dx x + dy y = dx px + dy py
    let c = dx * px + dy * py;
    q(4, f!(r"The circle $\left(@x\right)^2 + \left(@y\right)^2 = @r2$ passes through $P(@px, @py)$. The tangent at $P$ is $y = mx + c$. Find $m$ and $c$.", x = terms(&[(1, "x"), (-a, "")]), y = terms(&[(1, "y"), (-b, "")]), r2, px, py))
        .frac("$m$", -dx, dy)
        .frac("$c$", c, dy)
        .step(f!(r"The centre is $(@a, @b)$. Gradient of the radius to $P$: $\frac{@dy}{@dx}$.", a, b, dx, dy))
        .step(f!(r"The tangent is perpendicular to the radius, so $m = @m$.", m = frac(-dx, dy)))
        .step(f!(r"Through $P$: $y - @py = @m\left(x - @px\right)$, so $c = @c$.", py = if py < 0 { format!("({py})") } else { py.to_string() }, px = if px < 0 { format!("({px})") } else { px.to_string() }, m = frac(-dx, dy), c = frac(c, dy)))
}

fn bisector(r: &mut Rng) -> Question {
    let (x1, y1) = (r.int(-6, 6), r.int(-6, 6));
    let (dx, dy) = (2 * r.nz(-4, 4), 2 * r.nz(-4, 4));
    let (mx, my) = (x1 + dx / 2, y1 + dy / 2);
    let c = dy * my + dx * mx;
    q(4, f!(r"Find the perpendicular bisector of $AB$, where $A$ is $(@x1, @y1)$ and $B$ is $(@x2, @y2)$, in the form $y = mx + c$.", x1, y1, x2 = x1 + dx, y2 = y1 + dy))
        .frac("$m$", -dx, dy)
        .frac("$c$", c, dy)
        .step(f!(r"Midpoint of $AB$: $(@mx, @my)$.", mx, my))
        .step(f!(r"Gradient of $AB$: $@g$, so the perpendicular gradient is $@m$.", g = frac(dy, dx), m = frac(-dx, dy)))
        .step(f!(r"Substitute the midpoint into $y = mx + c$: $c = @c$.", c = frac(c, dy)))
}

fn param_cart(r: &mut Rng) -> Question {
    let (a, b, c, d) = (r.int(2, 4), r.nz(-5, 5), r.int(1, 3), r.nz(-6, 6));
    // x = a t + b, y = c t^2 + d
    let e = f!("@c*((x-(@b))/@a)^2+(@d)", a, b, c, d);
    q(3, f!(r"A curve has parametric equations $x = @x$, $y = @y$. Find $y$ in terms of $x$.", x = poly_in(&[a, b], "t"), y = poly_in(&[c, 0, d], "t")))
        .expr("$y$", &e, "x", -5.0, 5.0)
        .shown(f!(r"$@{c}\left(\frac{@n}{@a}\right)^2 @d$", c = co(c), n = poly(&[1, -b]), a, d = signed(d, "")))
        .step(f!(r"Make $t$ the subject: $t = \frac{@n}{@a}$.", n = poly(&[1, -b]), a))
        .step(f!(r"Substitute: $y = @{c}\left(\frac{@n}{@a}\right)^2 @d$. Any equivalent form is fine.", c = co(c), n = poly(&[1, -b]), a, d = signed(d, "")))
}

fn arith(r: &mut Rng) -> Question {
    let (a, d) = (r.int(-10, 20), r.nz(-5, 7));
    let (m, n) = (r.int(4, 8), r.int(11, 18));
    let (um, un) = (a + (m - 1) * d, a + (n - 1) * d);
    let k = r.pick(&[20, 25, 30, 40]);
    let sk = k * (2 * a + (k - 1) * d) / 2;
    q(5, f!(r"The @{m}th term of an arithmetic series is $@um$ and the @{n}th term is $@un$. Find the first term $a$, the common difference $d$, and the sum of the first $@k$ terms.", m, n, um, un, k))
        .int("$a$", a)
        .int("$d$", d)
        .int(&f!("$S_{@k}$", k), sk)
        .step(f!(r"$a + @{p}d = @um$ and $a + @{s}d = @un$.", p = m - 1, s = n - 1, um, un))
        .step(f!(r"Subtract: $@{w}d = @v$, so $d = @d$ and $a = @a$.", w = n - m, v = un - um, d, a))
        .step(f!(r"$S_{@k} = \frac{@k}{2}\left(2 \times @a + @j \times @d\right) = @sk$.", k, a = if a < 0 { format!("({a})") } else { a.to_string() }, j = k - 1, d = if d < 0 { format!("({d})") } else { d.to_string() }, sk))
}

fn geo(r: &mut Rng) -> Question {
    let (n, d) = r.pick(&[(1, 2), (1, 3), (2, 3), (3, 4), (1, 4), (2, 5), (3, 5), (-1, 2), (-1, 3), (-2, 3)]);
    let a = r.int(1, 6) * d * d * d;
    let (u2, u3) = (a * n / d, a * n * n / d / d);
    q(5, f!(r"The second and third terms of a convergent geometric series are $@u2$ and $@u3$. Find the common ratio, the first term, and the sum to infinity.", u2, u3))
        .frac("$r$", n, d)
        .int("$a$", a)
        .frac(r"$S_\infty$", a * d, d - n)
        .step(f!(r"$r = \frac{@u3}{@u2} = @r$.", u2, u3, r = frac(n, d)))
        .step(f!(r"$a = @u2 \div @r = @a$.", u2, r = if n < 0 { format!(r"\left({}\right)", frac(n, d)) } else { frac(n, d) }, a))
        .step(f!(r"$|r| < 1$, so $S_\infty = \frac{a}{1 - r} = @s$.", s = frac(a * d, d - n)))
}

fn binom_int(r: &mut Rng) -> Question {
    let (n, a, b) = (r.int(5, 9), r.int(1, 3), r.nz(-4, 4));
    let k = r.int(2, 4);
    let c = choose(n as u64, k as u64) as i64 * a.pow((n - k) as u32) * b.pow(k as u32);
    q(3, f!(r"Find the coefficient of $x^{@k}$ in the expansion of $\left(@t\right)^{@n}$.", k, n, t = terms(&[(a, ""), (b, "x")])))
        .int(&f!("Coefficient of $x^{@k}$", k), c)
        .step(f!(r"The term is $\binom{@n}{@k}(@a)^{@m}(@{b}x)^{@k}$.", n, k, m = n - k, a, b = co(b)))
        .step(f!(r"$@c0 \times @p \times @w = @c$. @note", c0 = choose(n as u64, k as u64) as i64, p = a.pow((n - k) as u32), w = b.pow(k as u32), c, note = if b.abs() == 1 { String::new() } else { format!("Remember to raise the ${b}$ to the power as well.") }))
}

fn binom_any(r: &mut Rng) -> Question {
    let (pn, pd) = r.pick(&[(1, 2), (-1, 2), (1, 3), (-1, 1), (-2, 1), (-3, 1), (-1, 3), (3, 2)]);
    let b = r.nz(-4, 4);
    let c1 = reduce(pn * b, pd);
    let c2 = reduce(pn * (pn - pd) * b * b, 2 * pd * pd);
    let e = f!("1+(@a)*x/(@b)+(@c)*x^2/(@d)", a = c1.0, b = c1.1, c = c2.0, d = c2.1);
    q(4, f!(r"Expand $\left(@t\right)^{@p}$ in ascending powers of $x$ up to the term in $x^2$, and state the value of $k$ for which the expansion is valid when $|x| < k$.", t = terms(&[(1, ""), (b, "x")]), p = frac(pn, pd)))
        .expr("Expansion", &e, "x", -1.0, 1.0)
        .shown(f!(r"$1 + @{a}x + @{b}x^2$", a = cofrac(c1.0, c1.1), b = cofrac(c2.0, c2.1)))
        .frac("$k$", 1, b.abs())
        .step(r"Use $(1 + y)^n = 1 + ny + \frac{n(n-1)}{2!}y^2 + \ldots$")
        .step(f!(r"Here $n = @n$ and $y = @{b}x$.", n = frac(pn, pd), b = co(b)))
        .step(f!(r"$x$ term: $@{a}x$. $x^2$ term: $\frac{1}{2}\left(@n\right)\left(@m\right)\left(@{b}x\right)^2 = @{c}x^2$.", a = cofrac(c1.0, c1.1), n = frac(pn, pd), m = frac(pn - pd, pd), b = co(b), c = cofrac(c2.0, c2.1)))
        .step(if b.abs() == 1 { "Valid when $|x| < 1$.".to_string() } else { f!(r"Valid when $|@{b}x| < 1$, so $|x| < @k$.", b = co(b), k = frac(1, b.abs())) })
}

fn trig_solve(r: &mut Rng) -> Question {
    let which = r.int(0, 2);
    let name = ["sin", "cos", "tan"][which as usize];
    let base = r.int(12, 75) as f64;
    let n = r.pick(&[1, 2, 2, 3]);
    let sh = r.pick(&[0, 0, 10, 15, 20, 25, 30, 40]);
    let k = match which { 0 => base.to_radians().sin(), 1 => base.to_radians().cos(), _ => base.to_radians().tan() };
    let k = (k * 100.0).round() / 100.0;
    let g = |x: f64| { let t = (n as f64 * x + sh as f64).to_radians(); match which { 0 => t.sin(), 1 => t.cos(), _ => t.tan() } };
    let a = match which { 0 => k.asin(), 1 => k.acos(), _ => k.atan() }.to_degrees();
    let second = match which { 0 => 180.0 - a, 1 => 360.0 - a, _ => a + 180.0 };
    let mut sols = vec![];
    for turn in -2..5 {
        for b in [a, second] {
            let x = (b + 360.0 * turn as f64 - sh as f64) / n as f64;
            if (0.0..180.0).contains(&x) && x > 0.05 && x < 179.95 {
                sols.push(x);
            }
        }
    }
    if sols.is_empty() {
        return trig_solve(r);
    }
    sols.sort_by(|a, b| a.total_cmp(b));
    debug_assert!(sols.iter().all(|x| (g(*x) - k).abs() < 1e-6));
    let shown = sols.iter().map(|x| format!("{x:.1}")).collect::<Vec<_>>().join(", ");
    let inner = terms(&[(n, "x"), (sh, r"\degree")]);
    q(4, f!(r"Solve $\@name\left(@inner\right) = @k$ for $0 < x < 180\degree$. Give your answers in degrees to 1 decimal place.", name, inner, k = plain(k)))
        .list("All values of $x$ in degrees", sols, Tol::Abs(0.11), format!("${shown}$"))
        .step(f!(r"Principal value: $@inner = @a\degree$.", inner, a = format!("{a:.2}")))
        .step(match which {
            0 => r"Second value from $180\degree - \theta$, then add or subtract $360\degree$.",
            1 => r"Second value from $360\degree - \theta$, then add or subtract $360\degree$.",
            _ => r"Tan repeats every $180\degree$.",
        })
        .step(f!(r"Work with the range $@lo\degree < @inner < @hi\degree$ and find every value inside it **before** you rearrange for $x$.", lo = sh, hi = 180 * n + sh, inner))
        .step(f!("$x = @shown$ (degrees).", shown))
}

fn trig_quad(r: &mut Rng) -> Question {
    // a s^2 + b s + c with roots p/q and out-of-range or in-range, disguised by sin²+cos²=1
    let (n1, d1) = r.pick(&[(1, 2), (1, 3), (2, 3), (1, 4), (-1, 3), (3, 4), (-1, 4), (2, 5)]);
    let root2 = r.pick(&[2, -2, 3, -3]);
    let sin = r.coin();
    // (d1 s - n1)(s - root2) = d1 s² - (d1 root2 + n1) s + n1 root2
    let (a, b, c) = (d1, -(d1 * root2 + n1), n1 * root2);
    let (u, v) = if sin { ("sin", "cos") } else { ("cos", "sin") };
    // a u² + b u + c = 0  <=>  a v² = b u + (a + c)
    let k = n1 as f64 / d1 as f64;
    let sols: Vec<f64> = if sin {
        let p = k.asin().to_degrees();
        if p > 0.0 { vec![p, 180.0 - p] } else { vec![180.0 - p, 360.0 + p] }
    } else {
        let p = k.acos().to_degrees();
        vec![p, 360.0 - p]
    };
    let shown = sols.iter().map(|x| format!("{x:.1}")).collect::<Vec<_>>().join(", ");
    let us = format!(r"\{u} x");
    q(5, f!(r"Solve $@{a}\@v^2 x = @rhs$ for $0 \le x < 360\degree$. Give your answers in degrees to 1 decimal place.", a = co(a), v, rhs = terms(&[(b, &us), (a + c, "")])))
        .list("All values of $x$ in degrees", sols, Tol::Abs(0.11), format!("${shown}$"))
        .step(f!(r"Replace $\@v^2 x$ with $1 - \@u^2 x$ and collect terms: $@e = 0$.", v, u, e = terms(&[(a, &format!(r"\{u}^2 x")), (b, &us), (c, "")])))
        .step(f!(r"Factorise: $\left(@f\right)\left(@g\right) = 0$.", f = terms(&[(d1, &us), (-n1, "")]), g = terms(&[(1, &us), (-root2, "")])))
        .step(f!(r"$\@u x = @root2$ is impossible because $-1 \le \@u x \le 1$. Say this in the exam: it earns a mark.", u, root2))
        .step(f!(r"$\@u x = @k$ gives $x = @shown$ (degrees).", u, k = frac(n1, d1), shown))
}

fn ralpha(r: &mut Rng) -> Question {
    let (a, b) = r.pick(&[(3, 4), (4, 3), (5, 12), (12, 5), (8, 15), (2, 3), (1, 2), (3, 2), (5, 2), (7, 4), (6, 5)]);
    let form = r.int(0, 1);
    let rr = ((a * a + b * b) as f64).sqrt();
    let al = (b as f64 / a as f64).atan();
    let c = r.int(1, 5);
    let (text, target) = if form == 0 { (f!(r"@a\sin\theta + @b\cos\theta", a, b), r"R\sin(\theta + \alpha)") } else { (f!(r"@a\cos\theta + @b\sin\theta", a, b), r"R\cos(\theta - \alpha)") };
    q(5, f!(r"Write $@text$ in the form $@target$, where $R > 0$ and $0 < \alpha < \frac{\pi}{2}$. Give $\alpha$ in radians to 3 significant figures. Hence find the maximum value of $@text + @c$.", text, target, c))
        .exact("$R$", rr, &surd(a * a + b * b))
        .num(r"$\alpha$", "rad", al)
        .exact("Maximum", rr + c as f64, &f!("@s + @c", s = surd(a * a + b * b), c))
        .step(f!(r"Expand $@target$ and compare coefficients: $R\cos\alpha = @a$ and $R\sin\alpha = @b$.", target, a, b))
        .step(f!(r"$R = \sqrt{@a^2 + @b^2} = @s$.", a, b, s = surd(a * a + b * b)))
        .step(f!(r"$\tan\alpha = \frac{@b}{@a}$, so $\alpha = @al$ rad.", a, b, al = s3(al)))
        .step(f!(r"The largest value of sin or cos is 1, so the maximum is $R + @c$.", c))
}

fn small(r: &mut Rng) -> Question {
    let (a, b, c) = (r.int(2, 6), r.int(2, 5), r.int(1, 4));
    // (1 - cos aθ)/(b θ sin cθ) → a²/(2bc)
    q(3, f!(r"Given that $\theta$ is small and in radians, find the value that $\frac{1 - \cos @{a}\theta}{@{b}\theta\sin @{c}\theta}$ is close to.", a, b, c = co(c)))
        .frac("Value", a * a, 2 * b * c)
        .step(r"For small $\theta$ in radians: $\sin\theta \approx \theta$ and $\cos\theta \approx 1 - \frac{\theta^2}{2}$.")
        .step(f!(r"Top: $1 - \left(1 - \frac{(@{a}\theta)^2}{2}\right) = \frac{@{s}\theta^2}{2}$.", a, s = a * a))
        .step(f!(r"Bottom: $@{b}\theta \times @{c}\theta = @{d}\theta^2$.", b, c = co(c), d = b * c))
        .step(f!(r"The $\theta^2$ cancels, leaving $@v$.", v = frac(a * a, 2 * b * c)))
}

fn sector(r: &mut Rng) -> Question {
    let rad = r.step(4.0, 15.0, 0.5);
    let th = r.step(0.5, 2.4, 0.1);
    let area = 0.5 * rad * rad * th;
    let seg = 0.5 * rad * rad * (th - th.sin());
    q(4, f!(r"A sector of a circle has radius $@rad$ cm and angle $@th$ radians. Find the arc length, the area of the sector, and the area of the segment cut off by the chord.", rad = plain(rad), th = plain(th)))
        .num("Arc length", "cm", rad * th)
        .num("Sector area", "cm²", area)
        .num("Segment area", "cm²", seg)
        .step(f!(r"$s = r\theta = @v$ cm.", v = s3(rad * th)))
        .step(f!(r"$A = \frac{1}{2}r^2\theta = @v$ cm².", v = s3(area)))
        .step(f!(r"Segment = sector − triangle = $\frac{1}{2}r^2\left(\theta - \sin\theta\right) = @v$ cm². Your calculator must be in radians.", v = s3(seg)))
}

fn logeq(r: &mut Rng) -> Question {
    // log_b(x + p) + log_b(x + q) = n ; one valid root x0
    let b: i64 = r.pick(&[2, 3, 5]);
    let n = if b == 2 { r.int(3, 5) } else { 2 };
    let t = b.pow(n as u32);
    let divs: Vec<i64> = (1..t).filter(|d| t % d == 0 && *d * *d < t).collect();
    let d1 = r.pick(&divs);
    let d2 = t / d1;
    let x = r.int(-1, 6) + 3;
    let (p, qq) = (d1 - x, d2 - x);
    let bad = -(d1 + d2) + x; // other root: x' + p = -d2
    q(5, f!(r"Solve $\log_{@b}\left(@l\right) + \log_{@b}\left(@m\right) = @n$.", b, l = poly(&[1, p]), m = poly(&[1, qq]), n))
        .list("$x$", vec![x as f64], Tol::Exact, format!("${x}$"))
        .step(f!(r"Add the logs: $\log_{@b}\left[\left(@l\right)\left(@m\right)\right] = @n$.", b, l = poly(&[1, p]), m = poly(&[1, qq]), n))
        .step(f!(r"Undo the log: $\left(@l\right)\left(@m\right) = @b^{@n} = @t$.", l = poly(&[1, p]), m = poly(&[1, qq]), b, n, t))
        .step(f!(r"$@e = 0$, so $x = @x$ or $x = @bad$.", e = poly(&[1, p + qq, p * qq - t]), x, bad))
        .step(f!(r"Reject $x = @bad$ because it makes the logs undefined. The only solution is $x = @x$.", x, bad))
}

fn expquad(r: &mut Rng) -> Question {
    let v = r.distinct(2, 2, 9);
    let (a, b) = (v[0], v[1]);
    let neg = r.coin();
    let b2 = if neg { -b } else { b };
    // e^{2x} - (a+b2) e^x + a b2 = 0
    let sols = if neg { vec![(a as f64).ln()] } else { vec![(a as f64).ln(), (b as f64).ln()] };
    let shown = if neg { format!(r"$x = \ln {a}$") } else { format!(r"$x = \ln {a}$, $x = \ln {b}$") };
    q(4, f!(r"Solve $@e = 0$. You can type exact answers such as ln5.", e = terms(&[(1, "e^{2x}"), (-(a + b2), "e^x"), (a * b2, "")])))
        .list("All values of $x$", sols, Tol::Sf(3), shown.clone())
        .step(r"Let $y = e^x$, so $e^{2x} = y^2$.")
        .step(f!(r"$@e = \left(@f\right)\left(@g\right) = 0$.", e = poly_in(&[1, -(a + b2), a * b2], "y"), f = terms(&[(1, "y"), (-a, "")]), g = terms(&[(1, "y"), (-b2, "")])))
        .step(if neg { f!(r"$e^x = @b2$ is impossible because $e^x > 0$. So @shown.", b2, shown) } else { f!("Both values are positive, so @shown.", shown) })
}

fn expmodel(r: &mut Rng) -> Question {
    let (room, a) = (r.int(15, 24), r.int(50, 75));
    let t1 = r.int(4, 12);
    let drop = r.step(0.55, 0.85, 0.05);
    let th1 = (room as f64 + a as f64 * drop).round();
    let k = -((th1 - room as f64) / a as f64).ln() / t1 as f64;
    let target = room + r.int(8, 20);
    let t = (a as f64 / (target - room) as f64).ln() / k;
    q(6, f!(r"The temperature $T$ (in °C) of a drink $t$ minutes after it is made is modelled by $T = @room + @{a}e^{-kt}$. After $@t1$ minutes the temperature is $@th1$ °C. Find $k$, and the time taken to cool to $@target$ °C.", room, a, t1, th1, target))
        .num("$k$", "min⁻¹", k)
        .num("Time", "min", t)
        .step(f!(r"$@th1 = @room + @{a}e^{-@{t1}k}$, so $e^{-@{t1}k} = \frac{@d}{@a}$.", th1, room, a, t1, d = th1 - room as f64))
        .step(f!(r"Take logs: $k = -\frac{1}{@t1}\ln\left(\frac{@d}{@a}\right) = @k$.", t1, d = th1 - room as f64, a, k = s3(k)))
        .step(f!(r"$@target = @room + @{a}e^{-kt}$ gives $t = \frac{1}{k}\ln\left(\frac{@a}{@e}\right) = @t$ minutes. Use the unrounded $k$.", target, room, a, e = target - room, t = s3(t)))
}

fn loggraph(r: &mut Rng) -> Question {
    let power = r.coin();
    let (m, c) = if power { (r.step(0.5, 3.0, 0.1), r.step(0.2, 1.6, 0.1)) } else { (r.step(0.02, 0.4, 0.02), r.step(0.4, 2.2, 0.1)) };
    let a = 10f64.powf(c);
    let (law, axes, second) = if power { ("y = ax^n", r"\log_{10} y \text{ against } \log_{10} x", "$n$") } else { ("y = ab^x", r"\log_{10} y \text{ against } x", "$b$") };
    let v = if power { m } else { 10f64.powf(m) };
    let s = q(4, f!(r"Data are modelled by $@law$. The graph of $@axes$ is a straight line with gradient $@m$ and vertical intercept $@c$. Find $a$ and @second.", law, axes, m = plain(m), c = plain(c), second))
        .num("$a$", "", a)
        .num(second, "", v);
    if power {
        s.step(r"Take logs: $\log y = \log a + n\log x$.").step(f!(r"The gradient is $n = @m$.", m = plain(m)))
    } else {
        s.step(r"Take logs: $\log y = \log a + x\log b$.").step(f!(r"The gradient is $\log b$, so $b = 10^{@m} = @v$.", m = plain(m), v = s3(v)))
    }
    .step(f!(r"The intercept is $\log a$, so $a = 10^{@c} = @a$.", c = plain(c), a = s3(a)))
}

/// A function as (typeset, typed, typeset derivative, typed derivative).
fn piece(r: &mut Rng, kind: i64) -> (String, String, String, String) {
    let k = r.int(2, 5);
    match kind {
        0 => {
            let n = r.int(2, 4);
            (format!("x^{{{n}}}"), format!("x^{n}"), if n == 2 { "2x".into() } else { format!("{n}x^{{{}}}", n - 1) }, format!("{n}*x^{}", n - 1))
        }
        1 => (format!("e^{{{k}x}}"), format!("e^({k}x)"), format!("{k}e^{{{k}x}}"), format!("{k}*e^({k}x)")),
        2 => (format!(r"\sin {k}x"), format!("sin({k}x)"), format!(r"{k}\cos {k}x"), format!("{k}*cos({k}x)")),
        3 => (format!(r"\cos {k}x"), format!("cos({k}x)"), format!(r"-{k}\sin {k}x"), format!("(-{k})*sin({k}x)")),
        _ => (r"\ln x".into(), "ln(x)".into(), r"\frac{1}{x}".into(), "(1/x)".into()),
    }
}

fn product(r: &mut Rng) -> Question {
    let ks = r.distinct(2, 0, 4);
    let (u, v) = (piece(r, ks[0].min(ks[1])), piece(r, ks[0].max(ks[1])));
    let d = format!("{}*{}+{}*{}", u.3, v.1, u.1, v.3);
    debug_assert!(is_derivative(&d, &format!("{}*{}", u.1, v.1), 0.4, 1.4));
    q(3, f!(r"Differentiate $y = @u\,@v$ with respect to $x$.", u = u.0, v = v.0))
        .expr(r"$\frac{dy}{dx}$", &d, "x", 0.3, 1.6)
        .step(r"Product rule: $\frac{dy}{dx} = u'v + uv'$.")
        .step(f!(r"$u = @a$, $u' = @b$; $v = @c$, $v' = @d$.", a = u.0, b = u.2, c = v.0, d = v.2))
        .step(f!(r"$\frac{dy}{dx} = \left(@b\right)\left(@c\right) + \left(@a\right)\left(@d\right)$. Any equivalent form is marked right.", a = u.0, b = u.2, c = v.0, d = v.2))
}

fn quotient(r: &mut Rng) -> Question {
    let k = r.int(1, 4);
    let (a, b) = (r.int(1, 4), r.int(1, 6));
    let u = piece(r, k);
    let v = poly(&[a, b]);
    let d = f!("((@du)*(@{a}*x+@b)-(@u)*@a)/(@{a}*x+@b)^2", du = u.3, u = u.1, a, b);
    debug_assert!(is_derivative(&d, &f!("(@u)/(@{a}*x+@b)", u = u.1, a, b), 0.4, 1.4));
    q(4, f!(r"Differentiate $y = \frac{@u}{@v}$ with respect to $x$.", u = u.0, v))
        .expr(r"$\frac{dy}{dx}$", &d, "x", 0.3, 1.6)
        .step(r"Quotient rule: $\frac{dy}{dx} = \frac{u'v - uv'}{v^2}$. The order on top matters.")
        .step(f!(r"$u = @a$, $u' = @b$; $v = @v$, $v' = @c$.", a = u.0, b = u.2, v, c = a))
        .step(f!(r"$\frac{dy}{dx} = \frac{\left(@b\right)\left(@v\right) - @c\left(@a\right)}{\left(@v\right)^2}$.", a = u.0, b = u.2, v, c = co(a)))
}

fn chain(r: &mut Rng) -> Question {
    let (a, b, n) = (r.int(1, 4), r.int(1, 6), r.int(3, 6));
    let inner = poly(&[a, 0, b]);
    let it = format!("{a}*x^2+{b}");
    let (y, yt, d, rule) = match r.int(0, 4) {
        0 => (f!(r"\left(@inner\right)^{@n}", inner, n), format!("({it})^{n}"), format!("{}*x*({it})^{}", 2 * a * n, n - 1), f!(r"$@{n}\left(@inner\right)^{@m} \times @{k}x$", n, inner, m = n - 1, k = 2 * a)),
        1 => (f!(r"\ln\left(@inner\right)", inner), format!("ln({it})"), format!("{}*x/({it})", 2 * a), f!(r"$\frac{1}{@inner} \times @{k}x$", inner, k = 2 * a)),
        2 => (f!(r"e^{@inner}", inner), format!("e^({it})"), format!("{}*x*e^({it})", 2 * a), f!(r"$e^{@inner} \times @{k}x$", inner, k = 2 * a)),
        3 => (f!(r"\sqrt{@inner}", inner), format!("sqrt({it})"), format!("{a}*x/sqrt({it})"), f!(r"$\frac{1}{2}\left(@inner\right)^{-\frac{1}{2}} \times @{k}x$", inner, k = 2 * a)),
        _ => (f!(r"\sin^{@n} @{b}x", n, b = co(b)), format!("sin({b}*x)^{n}"), format!("{}*sin({b}*x)^{}*cos({b}*x)", n * b, n - 1), f!(r"$@n\sin^{@m} @{c}x \times @{b}\cos @{c}x$", n, m = n - 1, b = co(b), c = co(b))),
    };
    debug_assert!(is_derivative(&d, &yt, 0.3, 1.0));
    q(2, f!(r"Differentiate $y = @y$ with respect to $x$.", y))
        .expr(r"$\frac{dy}{dx}$", &d, "x", 0.2, 1.2)
        .step("Differentiate the outside, leave the inside alone, then multiply by the derivative of the inside.")
        .step(f!(r"$\frac{dy}{dx} =$ @rule", rule))
}

fn stationary(r: &mut Rng) -> Question {
    let (p, d) = (r.int(-4, 2), r.int(1, 3) * 2);
    let s = p + d;
    // y' = 3(x-p)(x-s) -> y = x³ - 3(p+s)/2 x² + 3ps x + c
    let c = r.int(-9, 9);
    let cs = [1, -3 * (p + s) / 2, 3 * p * s, c];
    let (yp, ys) = (eval_poly(&cs, p as f64), eval_poly(&cs, s as f64));
    q(5, f!(r"The curve $y = @y$ has a maximum at $(x_1, y_1)$ and a minimum at $(x_2, y_2)$. Find all four values.", y = poly(&cs)))
        .int("$x_1$ (maximum)", p)
        .int("$y_1$", yp as i64)
        .int("$x_2$ (minimum)", s)
        .int("$y_2$", ys as i64)
        .step(f!(r"$\frac{dy}{dx} = @d = @f = 0$.", d = poly(&[3, -3 * (p + s), 3 * p * s]), f = f!(r"3\left(@a\right)\left(@b\right)", a = poly(&[1, -p]), b = poly(&[1, -s]))))
        .step(f!(r"$x = @p$ or $x = @s$. Substitute into $y$: $y = @a$ and $y = @b$.", p, s, a = yp, b = ys))
        .step(f!(r"$\frac{d^2y}{dx^2} = @e$. At $x = @p$ it is negative (maximum); at $x = @s$ it is positive (minimum).", e = poly(&[6, -3 * (p + s)]), p, s))
}

fn implicit(r: &mut Rng) -> Question {
    let (a, b, c) = (r.int(1, 3), r.nz(-3, 3), r.int(1, 3));
    let (x, y) = (r.nz(-3, 3), r.nz(-3, 3));
    // a x² + b xy + c y² = k
    let k = a * x * x + b * x * y + c * y * y;
    let (n, d) = (-(2 * a * x + b * y), b * x + 2 * c * y);
    if d == 0 || n == 0 {
        return implicit(r);
    }
    q(5, f!(r"A curve has equation $@e = @k$. Find the gradient of the curve at the point $(@x, @y)$.", e = terms(&[(a, "x^2"), (b, "xy"), (c, "y^2")]), k, x, y))
        .frac("Gradient", n, d)
        .step(f!(r"Differentiate every term. $xy$ needs the product rule: $@l + @{b}\left(y + x\frac{dy}{dx}\right) + @{t}y\frac{dy}{dx} = 0$.", l = terms(&[(2 * a, "x")]), b = co(b), t = 2 * c))
        .step(f!(r"Collect: $\frac{dy}{dx} = \frac{-\left(@n\right)}{@d}$.", n = terms(&[(2 * a, "x"), (b, "y")]), d = terms(&[(b, "x"), (2 * c, "y")])))
        .step(f!(r"At $(@x, @y)$: $\frac{dy}{dx} = @v$.", x, y, v = frac(n, d)))
}

fn param_diff(r: &mut Rng) -> Question {
    let (a, b, c) = (r.int(1, 3), r.int(1, 4), r.nz(-6, 6));
    let t = r.pick(&[1, 2, 3, -1, -2]);
    // x = a t² + b, y = t³ + c t
    let (n, d) = (3 * t * t + c, 2 * a * t);
    let (px, py) = (a * t * t + b, t * t * t + c * t);
    q(5, f!(r"A curve has parametric equations $x = @x$, $y = @y$. Find the gradient of the curve where $t = @t$, and the $y$-intercept of the tangent there.", x = poly_in(&[a, 0, b], "t"), y = poly_in(&[1, 0, c, 0], "t"), t))
        .frac("Gradient", n, d)
        .frac("$y$-intercept", py * d - n * px, d)
        .step(f!(r"$\frac{dx}{dt} = @{d}t$ and $\frac{dy}{dt} = @n$.", d = 2 * a, n = poly_in(&[3, 0, c], "t")))
        .step(f!(r"$\frac{dy}{dx} = \frac{dy}{dt} \div \frac{dx}{dt} = \frac{@n}{@{d}t}$, which is $@g$ at $t = @t$.", d = 2 * a, n = poly_in(&[3, 0, c], "t"), g = frac(n, d), t))
        .step(f!(r"The point is $(@px, @py)$, so the intercept is $@py - \left(@g\right)(@px) = @v$.", px, py, g = frac(n, d), v = frac(py * d - n * px, d)))
}

fn rates(r: &mut Rng) -> Question {
    let (rate, rad) = (r.int(2, 30), r.int(3, 15));
    if r.coin() {
        let v = rate as f64 / (4.0 * PI * (rad * rad) as f64);
        q(4, f!(r"Air is pumped into a spherical balloon at $@rate$ cm³ s⁻¹. Find the rate at which the radius is increasing when the radius is $@rad$ cm.", rate, rad))
            .num(r"$\frac{dr}{dt}$", "cm s⁻¹", v)
            .step(r"$V = \frac{4}{3}\pi r^3$, so $\frac{dV}{dr} = 4\pi r^2$.")
            .step(r"$\frac{dr}{dt} = \frac{dr}{dV} \times \frac{dV}{dt} = \frac{1}{4\pi r^2} \times \frac{dV}{dt}$.")
            .step(f!(r"$= \frac{@rate}{4\pi \times @rad^2} = @v$ cm s⁻¹.", rate, rad, v = s3(v)))
    } else {
        let rate = rate as f64 / 10.0;
        let v = 2.0 * PI * rad as f64 * rate;
        q(3, f!(r"The radius of a circular oil patch grows at $@rate$ m s⁻¹. Find the rate at which its area is increasing when the radius is $@rad$ m.", rate = plain(rate), rad))
            .num(r"$\frac{dA}{dt}$", "m² s⁻¹", v)
            .step(r"$A = \pi r^2$, so $\frac{dA}{dr} = 2\pi r$.")
            .step(r"Chain rule: $\frac{dA}{dt} = \frac{dA}{dr} \times \frac{dr}{dt}$.")
            .step(f!(r"$= 2\pi \times @rad \times @rate = @v$ m² s⁻¹.", rad, rate = plain(rate), v = s3(v)))
    }
}

fn parts(r: &mut Rng) -> Question {
    let (a, k) = (r.int(1, 5), r.int(2, 5));
    let kk = k * k;
    let (g, gt, ans, u, steps) = match r.int(0, 3) {
        0 => (format!("{}xe^{{{k}x}}", co(a)), format!("{a}*x*e^({k}*x)"), format!("{a}*x*e^({k}*x)/{k}-{a}*e^({k}*x)/{kk}"), format!("{}x", co(a)), f!(r"$\frac{@{a}x}{@k}e^{@{k}x} - \int \frac{@a}{@k}e^{@{k}x}\,dx$", a, k)),
        1 => (format!(r"{}x\cos {k}x", co(a)), format!("{a}*x*cos({k}*x)"), format!("{a}*x*sin({k}*x)/{k}+{a}*cos({k}*x)/{kk}"), format!("{}x", co(a)), f!(r"$\frac{@{a}x}{@k}\sin @{k}x - \int \frac{@a}{@k}\sin @{k}x\,dx$", a, k)),
        2 => (format!(r"{}x\sin {k}x", co(a)), format!("{a}*x*sin({k}*x)"), format!("-{a}*x*cos({k}*x)/{k}+{a}*sin({k}*x)/{kk}"), format!("{}x", co(a)), f!(r"$-\frac{@{a}x}{@k}\cos @{k}x + \int \frac{@a}{@k}\cos @{k}x\,dx$", a, k)),
        _ => (format!(r"x^{{{k}}}\ln x"), format!("x^{k}*ln(x)"), format!("x^{}*ln(x)/{}-x^{}/{}", k + 1, k + 1, k + 1, (k + 1) * (k + 1)), r"\ln x".into(), f!(r"$\frac{x^{@m}}{@m}\ln x - \int \frac{x^{@k}}{@m}\,dx$", m = k + 1, k)),
    };
    debug_assert!(is_derivative(&gt, &ans, 0.4, 1.4));
    q(4, f!(r"Find $\int @g\,dx$. You can leave out $+c$ here, but never in the exam.", g))
        .integral(&ans, 0.3, 1.6)
        .step(r"By parts: $\int u\frac{dv}{dx}\,dx = uv - \int v\frac{du}{dx}\,dx$.")
        .step(f!(r"Choose $u = @u$. (Logs first, then powers of $x$, then trig and exponentials.)", u))
        .step(f!("This gives @steps, and the last integral is standard.", steps))
}

fn rchain(r: &mut Rng) -> Question {
    let (a, b, n, k) = (r.int(1, 4), r.int(1, 5), r.int(3, 6), r.int(1, 4));
    let (g, gt, ans, why) = match r.int(0, 3) {
        0 => (f!(r"@{c}x\left(@i\right)^{@n}", c = co(k), i = poly(&[a, 0, b]), n), format!("{k}*x*({a}*x^2+{b})^{n}"), format!("{k}*({a}*x^2+{b})^{}/{}", n + 1, 2 * a * (n + 1)), f!(r"Try $\left(@i\right)^{@m}$. Its derivative is $@{d}x\left(@i\right)^{@n}$, so divide to match.", i = poly(&[a, 0, b]), m = n + 1, n, d = 2 * a * (n + 1))),
        1 => (f!(r"\frac{@{c}x}{@i}", c = co(k), i = poly(&[a, 0, b])), format!("{k}*x/({a}*x^2+{b})"), format!("{k}*ln({a}*x^2+{b})/{}", 2 * a), f!(r"The top is a multiple of the derivative of the bottom, so it is a log. The derivative of $\ln\left(@i\right)$ is $\frac{@{d}x}{@i}$.", i = poly(&[a, 0, b]), d = 2 * a)),
        2 => (f!(r"@{c}\sin^{@n} x\cos x", c = co(k), n), format!("{k}*sin(x)^{n}*cos(x)"), format!("{k}*sin(x)^{}/{}", n + 1, n + 1), f!(r"Try $\sin^{@m} x$. Its derivative is $@m\sin^{@n} x\cos x$.", m = n + 1, n)),
        _ => (f!(r"@{c}\left(@i\right)^{@n}", c = co(k), i = poly(&[a, b]), n), format!("{k}*({a}*x+{b})^{n}"), format!("{k}*({a}*x+{b})^{}/{}", n + 1, a * (n + 1)), f!(r"Raise the power by 1, divide by the new power $@m$, and divide by $@a$ (the derivative of the bracket).", m = n + 1, a)),
    };
    debug_assert!(is_derivative(&gt, &ans, 0.3, 1.1));
    q(3, f!(r"Find $\int @g\,dx$.", g))
        .integral(&ans, 0.2, 1.3)
        .step("Look for a function together with (a multiple of) its derivative.")
        .step(why)
}

fn int_pf(r: &mut Rng) -> Question {
    let v = r.distinct(2, 1, 6);
    let (a, b, p, w) = (v[0], v[1], r.nz(-4, 5), r.nz(-4, 5));
    if p + w == 0 {
        return int_pf(r);
    }
    let up = r.int(1, 3);
    let exact = p as f64 * ((up + a) as f64 / a as f64).ln() + w as f64 * ((up + b) as f64 / b as f64).ln();
    let g = |x: f64| ((p + w) as f64 * x + (p * b + w * a) as f64) / ((x + a as f64) * (x + b as f64));
    debug_assert!(near(integrate(g, 0.0, up as f64), exact));
    if exact.abs() < 0.05 {
        return int_pf(r);
    }
    q(6, f!(r"Evaluate the integral below. Give your answer to 3 significant figures, or in terms of ln.", ) + &f!("\n$$\\int_0^{@up} \\frac{@n}{(x + @a)(x + @b)}\\,dx$$", up, n = poly(&[p + w, p * b + w * a]), a, b))
        .num("Value", "", exact)
        .step(f!(r"Partial fractions: $\frac{@p}{x + @a} + \frac{@w}{x + @b}$.", p, w, a, b))
        .step(f!(r"Integrate: $\left[@p\ln|x + @a| + @w\ln|x + @b|\right]_0^{@up}$.", p, w, a, b, up))
        .step(f!(r"$= @p\ln\frac{@c}{@a} + @w\ln\frac{@d}{@b} = @v$.", p, w, a, b, c = up + a, d = up + b, v = s3(exact)))
}

fn area(r: &mut Rng) -> Question {
    let (p, w) = (r.int(-3, 1), r.int(2, 5));
    let s = p + w;
    let m = r.int(-2, 3);
    let c = r.int(0, 6);
    // line y = mx + c ; curve y = -(x-p)(x-s) + mx + c
    let cu = [-1, p + s + m, -p * s + c];
    q(5, f!(r"Find the area enclosed between the curve $y = @a$ and the line $y = @b$.", a = poly(&cu), b = poly(&[m, c])))
        .frac("Area", w * w * w, 6)
        .step(f!(r"They meet where $@a = @b$, which gives $@e = 0$, so $x = @p$ and $x = @s$.", a = poly(&cu), b = poly(&[m, c]), e = poly(&[1, -(p + s), p * s]), p, s))
        .step(f!(r"Area $= \int_{@p}^{@s} \left(\text{curve} - \text{line}\right)dx = \int_{@p}^{@s}\left(@d\right)dx$.", p, s, d = poly(&[-1, p + s, -p * s])))
        .step(f!(r"$= @v$. Subtracting before integrating saves time and errors.", v = frac(w * w * w, 6)))
}

fn int_trig(r: &mut Rng) -> Question {
    let k = r.int(1, 4);
    let sin = r.coin();
    let a = r.int(1, 4) * 2;
    let sg = if sin { "-" } else { "+" };
    let name = if sin { "sin" } else { "cos" };
    let ans = format!("{}*x{sg}{}*sin({}*x)/{}", a / 2, a / 2, 2 * k, 2 * k);
    debug_assert!(is_derivative(&format!("{a}*{name}({k}*x)^2"), &ans, 0.2, 2.0));
    q(3, f!(r"Find $\int @a\@name^2 @{k}x\,dx$.", a, name, k = co(k)))
        .integral(&ans, 0.1, 3.0)
        .step(f!(r"You cannot integrate $\@name^2$ directly. Use $\cos 2\theta$: $\@name^2\theta = \frac{1}{2}\left(1 @sg \cos 2\theta\right)$.", name, sg))
        .step(f!(r"So the integrand is $@h\left(1 @sg \cos @{d}x\right)$.", h = a / 2, sg, d = 2 * k))
        .step(f!(r"Integrate: $@{h}x @sg @m\sin @{d}x + c$.", h = co(a / 2), sg, m = frac(a / 2, 2 * k), d = 2 * k))
}

fn sep_de(r: &mut Rng) -> Question {
    let (a, y0) = (r.int(1, 4), r.int(2, 6));
    match r.int(0, 1) {
        0 => {
            // dy/dx = 2a x y, y(0)=y0
            q(5, f!(r"Solve $\frac{dy}{dx} = @{k}xy$ given that $y = @y0$ when $x = 0$. Give $y$ in terms of $x$.", k = 2 * a, y0))
                .expr("$y$", &format!("{y0}*e^({a}*x^2)"), "x", 0.0, 1.2)
                .step(f!(r"Separate: $\int \frac{1}{y}\,dy = \int @{k}x\,dx$.", k = 2 * a))
                .step(f!(r"$\ln|y| = @{a}x^2 + c$. Put in $x = 0$, $y = @y0$: $c = \ln @y0$.", a = co(a), y0))
                .step(f!(r"$y = @{y}e^{@{a}x^2}$.", y = co(y0), a = co(a)))
        }
        _ => {
            // dy/dx = a y² ... 1/y0 - a x
            let k = r.int(1, 3);
            q(5, f!(r"Solve $\frac{dy}{dx} = -@{t}x\,y^2$ given that $y = \frac{1}{@y0}$ when $x = 0$. Give $y$ in terms of $x$.", t = 2 * k, y0))
                .expr("$y$", &format!("1/({k}*x^2+{y0})"), "x", 0.0, 3.0)
                .step(f!(r"Separate: $\int \frac{1}{y^2}\,dy = \int -@{t}x\,dx$.", t = 2 * k))
                .step(f!(r"$-\frac{1}{y} = -@{k}x^2 + c$. At $x = 0$, $\frac{1}{y} = @y0$, so $c = -@y0$.", k = co(k), y0))
                .step(f!(r"$\frac{1}{y} = @e$, so $y = \frac{1}{@e}$.", e = poly(&[k, 0, y0])))
        }
    }
}

fn newton(r: &mut Rng) -> Question {
    let (a, b) = (r.int(1, 5), r.int(3, 20));
    let c = [1, 0, a, -b];
    let x0 = (1..5).find(|x| eval_poly(&c, *x as f64) >= 0.0).unwrap_or(4) as f64;
    let step = |x: f64| x - eval_poly(&c, x) / (3.0 * x * x + a as f64);
    let x1 = step(x0);
    let x2 = step(x1);
    q(4, f!(r"$f(x) = @p$. Taking $x_0 = @x0$, use the Newton-Raphson method twice to find $x_1$ and $x_2$. Give each to 4 decimal places.", p = poly(&c), x0))
        .num_tol("$x_1$", "", x1, Tol::Abs(0.0002), format!("${x1:.4}$"))
        .num_tol("$x_2$", "", x2, Tol::Abs(0.0002), format!("${x2:.4}$"))
        .step(f!(r"$f'(x) = @d$.", d = poly(&[3, 0, a])))
        .step(r"$x_{n+1} = x_n - \frac{f(x_n)}{f'(x_n)}$.")
        .step(f!(r"$x_1 = @a$, then $x_2 = @b$. Use the ANS key so nothing is rounded between steps.", a = format!("{x1:.4}"), b = format!("{x2:.4}")))
}

fn trap(r: &mut Rng) -> Question {
    let (n, h) = (r.int(4, 5), r.pick(&[0.5, 0.25, 0.2]));
    let a = r.int(0, 2) as f64;
    let k = r.int(1, 4);
    let (tex, g, convex): (String, Box<dyn Fn(f64) -> f64>, bool) = match r.int(0, 2) {
        0 => (f!(r"\sqrt{x^2 + @k}", k), Box::new(move |x| (x * x + k as f64).sqrt()), true),
        1 => (f!(r"\ln(x + @m)", m = k + 1), Box::new(move |x| (x + k as f64 + 1.0).ln()), false),
        _ => (r"e^{0.5x}".to_string(), Box::new(|x| (0.5 * x).exp()), true),
    };
    let xs: Vec<f64> = (0..=n).map(|i| a + i as f64 * h).collect();
    let ys: Vec<f64> = xs.iter().map(|x| g(*x)).collect();
    let v = h / 2.0 * (ys[0] + ys[n as usize] + 2.0 * ys[1..n as usize].iter().sum::<f64>());
    let b = a + n as f64 * h;
    q(4, f!(r"Use the trapezium rule with $@n$ strips to estimate the integral below to 3 significant figures, and say whether it is an over-estimate or an under-estimate.", n) + &f!("\n$$\\int_{@a}^{@b} @tex\\,dx$$", a, b = plain(b), tex))
        .num("Estimate", "", v)
        .choice("Type", &["Over-estimate", "Under-estimate"], !convex as usize)
        .step(f!(r"$h = @h$. The $y$ values are @y.", h, y = ys.iter().map(|y| format!("{y:.4}")).collect::<Vec<_>>().join(", ")))
        .step(f!(r"$\frac{h}{2}\left[y_0 + y_n + 2\left(y_1 + \ldots + y_{n-1}\right)\right] = @v$.", v = s3(v)))
        .step(if convex { "The curve is convex, so the tops of the trapezia lie above it: an over-estimate." } else { "The curve is concave, so the tops of the trapezia lie below it: an under-estimate." })
}

fn iter(r: &mut Rng) -> Question {
    let (a, b) = (r.int(2, 6), r.int(5, 30));
    // x³ + ... rearranged as x = cuberoot(b - a x)? diverges; use x = sqrt(b/(x+a)) from x³ + a x² = b
    let x0 = r.int(1, 3) as f64;
    let g = |x: f64| (b as f64 / (x + a as f64)).sqrt();
    let xs = [g(x0), g(g(x0)), g(g(g(x0)))];
    let mut root = x0;
    for _ in 0..200 {
        root = g(root);
    }
    debug_assert!(near(root.powi(3) + a as f64 * root * root, b as f64));
    q(4, f!(r"The equation $x^3 + @{a}x^2 = @b$ can be written as $x = \sqrt{\frac{@b}{x + @a}}$. Starting with $x_0 = @x0$, find $x_1$ and $x_3$ to 4 decimal places, and the root to 3 decimal places.", a, b, x0))
        .num_tol("$x_1$", "", xs[0], Tol::Abs(0.0002), format!("${:.4}$", xs[0]))
        .num_tol("$x_3$", "", xs[2], Tol::Abs(0.0002), format!("${:.4}$", xs[2]))
        .num_tol("Root", "", root, Tol::Abs(0.0011), format!("${root:.3}$"))
        .step(f!(r"Type $@x0 =$ then $\sqrt{@b \div (\text{ANS} + @a)}$ and keep pressing =.", x0, a, b))
        .step(f!(r"$x_1 = @p$, $x_2 = @q$, $x_3 = @s$.", p = format!("{:.4}", xs[0]), q = format!("{:.4}", xs[1]), s = format!("{:.4}", xs[2])))
        .step(f!(r"It settles at $@z$. To prove it is right to 3 d.p., show a change of sign between $@l$ and $@u$.", z = format!("{root:.3}"), l = format!("{:.4}", (root * 1000.0).round() / 1000.0 - 0.0005), u = format!("{:.4}", (root * 1000.0).round() / 1000.0 + 0.0005)))
}

fn vec_mag(r: &mut Rng) -> Question {
    let a = [r.int(-5, 5), r.int(-5, 5), r.int(-5, 5)];
    let d = r.pick(&[[1, 2, 2], [2, 3, 6], [4, -4, 7], [-2, 6, 9], [2, -1, -2], [1, 4, -8], [3, 1, -2], [-1, 5, 2]]);
    let b = [a[0] + d[0], a[1] + d[1], a[2] + d[2]];
    let m2 = d.iter().map(|x| x * x).sum::<i64>();
    q(3, f!(r"$A$ has position vector $@a$ and $B$ has position vector $@b$. Find the exact distance $AB$ and the first component of the unit vector in the direction of $\overrightarrow{AB}$.", a = col(&a), b = col(&b)))
        .exact("$|AB|$", (m2 as f64).sqrt(), &surd(m2))
        .num("First component", "", d[0] as f64 / (m2 as f64).sqrt())
        .step(f!(r"$\overrightarrow{AB} = \mathbf{b} - \mathbf{a} = @d$.", d = col(&d)))
        .step(f!(r"$|AB| = \sqrt{@m2} = @s$.", m2, s = surd(m2)))
        .step(f!(r"Divide by the length to get a unit vector: first component $\frac{@x}{@s}$.", x = d[0], s = surd(m2)))
}

fn vec_ratio(r: &mut Rng) -> Question {
    let (m, n) = r.pick(&[(1, 2), (2, 1), (1, 3), (3, 1), (2, 3), (3, 2)]);
    let t = m + n;
    let a = [r.int(-5, 5), r.int(-5, 5), r.int(-5, 5)];
    let k = [r.nz(-3, 3), r.nz(-3, 3), r.nz(-3, 3)];
    let b = [a[0] + t * k[0], a[1] + t * k[1], a[2] + t * k[2]];
    let p = [a[0] + m * k[0], a[1] + m * k[1], a[2] + m * k[2]];
    q(3, f!(r"$A$ is $(@a)$ and $B$ is $(@b)$. The point $P$ lies on $AB$ with $AP : PB = @m : @n$. Find the coordinates of $P$.", a = join(&a), b = join(&b), m, n))
        .int("$x$", p[0])
        .int("$y$", p[1])
        .int("$z$", p[2])
        .step(f!(r"$\overrightarrow{OP} = \overrightarrow{OA} + \frac{@m}{@t}\overrightarrow{AB}$.", m, t))
        .step(f!(r"$\overrightarrow{AB} = @d$.", d = col(&[t * k[0], t * k[1], t * k[2]])))
        .step(f!(r"$P$ is $(@p)$.", p = join(&p)))
}

pub fn join(v: &[i64]) -> String {
    v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(", ")
}

fn counter(r: &mut Rng) -> Question {
    type Case = (&'static str, [&'static str; 4], usize, &'static str);
    let cases: [Case; 7] = [
        ("If $n$ is prime then $n^2 + 2$ is prime.", ["$n = 3$", "$n = 5$", "$n = 4$", "$n = 9$"], 1, "$5$ is prime but $5^2 + 2 = 27$ is not. $n = 3$ gives 11, which is prime, and 4 and 9 are not prime so they say nothing."),
        ("If $a > b$ then $a^2 > b^2$.", ["$a = 3, b = 1$", "$a = 1, b = -2$", "$a = 0.5, b = 0.1$", "$a = 2, b = -1$"], 1, "$1 > -2$ but $1 < 4$."),
        ("$n^2 - n + 11$ is prime for every positive integer $n$.", ["$n = 10$", "$n = 5$", "$n = 11$", "$n = 7$"], 2, "When $n = 11$ the value is $121$, which is $11^2$."),
        ("If $xy$ is rational then $x$ and $y$ are both rational.", [r"$x = 2, y = \sqrt{2}$", r"$x = \sqrt{2}, y = \sqrt{8}$", r"$x = \pi, y = 2$", r"$x = \frac{1}{2}, y = 6$"], 1, r"$\sqrt{2} \times \sqrt{8} = 4$ is rational, but neither number is."),
        (r"$|x + y| = |x| + |y|$ for all real $x$ and $y$.", ["$x = 2, y = 3$", "$x = -2, y = -3$", "$x = 0, y = -3$", "$x = 2, y = -3$"], 3, "The left side is 1 and the right side is 5. It only fails when the signs differ."),
        (r"$\sin 2x = 2\sin x$ for all $x$.", ["$x = 0$", r"$x = \pi$", r"$x = \frac{\pi}{2}$", r"$x = 2\pi$"], 2, r"At $x = \frac{\pi}{2}$ the left side is 0 and the right side is 2."),
        ("$2^n > n^2$ for all positive integers $n$.", ["$n = 1$", "$n = 3$", "$n = 5$", "$n = 6$"], 1, "$2^3 = 8$ but $3^2 = 9$."),
    ];
    let (claim, opts, right, why) = r.pick(&cases);
    let mut order = vec![0, 1, 2, 3];
    r.shuffle(&mut order);
    let o: Vec<&str> = order.iter().map(|i| opts[*i]).collect();
    q(2, f!("Which of these is a counter-example to the claim below?\n**Claim:** @claim", claim))
        .choice("Counter-example", &o, order.iter().position(|i| *i == right).unwrap())
        .step("A counter-example must satisfy the condition in the claim and break its conclusion.")
        .step(why)
}
