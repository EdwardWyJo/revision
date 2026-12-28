use super::pure::join;
use super::{Skill, is_derivative, near, s};
use crate::f;
use crate::fmt::*;
use crate::model::*;
use crate::rng::Rng;
use std::f64::consts::PI;

pub const SKILLS: &[Skill] = &[
    s("f.complex.divide", "f.complex", "Dividing complex numbers", c_div),
    s("f.complex.modarg", "f.complex", "Modulus and argument", modarg),
    s("f.complex.cubic", "f.complex", "Cubics with a complex root", c_cubic),
    s("f.complex.demoivre", "f.complex", "De Moivre's theorem", demoivre),
    s("f.complex.roots", "f.complex", "Roots of complex numbers", c_roots),
    s("f.complex.locus", "f.complex", "Loci: greatest and least modulus", locus),
    s("f.matrix.det", "f.matrix", "3×3 determinants and singular matrices", det3),
    s("f.matrix.inv", "f.matrix", "Solving with a 2×2 inverse", inv2),
    s("f.matrix.trans", "f.matrix", "Identifying transformations", trans),
    s("f.matrix.lines", "f.matrix", "Invariant lines", inv_lines),
    s("f.alg.roots", "f.alg", "Symmetric functions of roots", sym_roots),
    s("f.alg.newroots", "f.alg", "Equations with transformed roots", new_roots),
    s("f.alg.sums", "f.alg", "Sums of series", sums),
    s("f.alg.diffs", "f.alg", "Method of differences", diffs),
    s("f.alg.mac", "f.alg", "Maclaurin series", mac),
    s("f.calc.volume", "f.calc", "Volumes of revolution", volume),
    s("f.calc.mean", "f.calc", "Mean value of a function", mean_val),
    s("f.calc.improper", "f.calc", "Improper integrals", improper),
    s("f.calc.invtrig", "f.calc", "Integrals giving arcsin and arctan", inv_trig),
    s("f.vec.angle", "f.vec", "Angles between lines and planes", v_angle),
    s("f.vec.planept", "f.vec", "Line meets plane", line_plane),
    s("f.vec.dist", "f.vec", "Point to plane distance", pt_plane),
    s("f.vec.skew", "f.vec", "Distance between skew lines", skew),
    s("f.polar.area", "f.polar", "Polar areas", polar_area),
    s("f.polar.convert", "f.polar", "Polar and Cartesian equations", polar_conv),
    s("f.hyp.solve", "f.hyp", "Hyperbolic equations", hyp_solve),
    s("f.hyp.diff", "f.hyp", "Differentiating hyperbolics", hyp_diff),
    s("f.de.first", "f.de", "Integrating factors", int_factor),
    s("f.de.second", "f.de", "Second order with initial conditions", second_order),
    s("f.de.pi", "f.de", "Particular integrals", part_int),
    s("f.de.damp", "f.de", "Types of damping", damping),
    s("f.proof.div", "f.proof", "Divisibility induction step", induct),
];

fn cx(a: i64, b: i64) -> String {
    terms(&[(a, ""), (b, "i")])
}

fn c_div(r: &mut Rng) -> Question {
    let (a, b, c, d) = (r.nz(-6, 6), r.nz(-6, 6), r.nz(-4, 4), r.nz(-4, 4));
    let den = c * c + d * d;
    let (x, y) = (a * c + b * d, b * c - a * d);
    q(3, f!(r"Write $\frac{@z}{@w}$ in the form $x + iy$.", z = cx(a, b), w = cx(c, d)))
        .frac("$x$", x, den)
        .frac("$y$", y, den)
        .step(f!(r"Multiply top and bottom by the conjugate of the bottom, $@c$.", c = cx(c, -d)))
        .step(f!(r"Bottom: $@c^2 + @d^2 = @den$. Top: $@t$.", c = c.abs(), d = d.abs(), den, t = cx(x, y)))
        .step(f!(r"$x = @x$, $y = @y$.", x = frac(x, den), y = frac(y, den)))
}

fn modarg(r: &mut Rng) -> Question {
    let (a, b) = (r.nz(-8, 8), r.nz(-8, 8));
    let arg = (b as f64).atan2(a as f64);
    let quad = match (a > 0, b > 0) { (true, true) => "first", (false, true) => "second", (false, false) => "third", _ => "fourth" };
    let ac = (b as f64 / a as f64).abs().atan();
    q(3, f!(r"$z = @z$. Find the exact modulus of $z$ and its argument, with $-\pi < \arg z \le \pi$, to 3 significant figures.", z = cx(a, b)))
        .exact("$|z|$", ((a * a + b * b) as f64).sqrt(), &surd(a * a + b * b))
        .num(r"$\arg z$", "rad", arg)
        .step(f!(r"$|z| = \sqrt{@s} = @t$.", s = a * a + b * b, t = surd(a * a + b * b)))
        .step(f!(r"$z$ is in the @quad quadrant. Acute angle: $\tan^{-1}\frac{@b}{@a} = @ac$.", quad, a = a.abs(), b = b.abs(), ac = s3(ac)))
        .step(match quad {
            "first" => "First quadrant: that is the argument.".to_string(),
            "second" => f!(r"Second quadrant: $\pi - @ac = @v$.", ac = s3(ac), v = s3(arg)),
            "third" => f!(r"Third quadrant: $-\pi + @ac = @v$.", ac = s3(ac), v = s3(arg)),
            _ => f!(r"Fourth quadrant: $@v$.", v = s3(arg)),
        })
}

fn c_cubic(r: &mut Rng) -> Question {
    let (a, b, c) = (r.nz(-4, 4), r.int(1, 5), r.nz(-5, 5));
    let (sm, pr) = (2 * a, a * a + b * b);
    // (z² - sm z + pr)(z - c)
    let p = [1, -sm - c, pr + sm * c, -pr * c];
    q(4, f!(r"$f(z) = z^3 + pz^2 + qz + s$ has real coefficients. Two of the roots of $f(z) = 0$ are $@w$ and $@c$. Find $p$, $q$ and $s$.", w = cx(a, b), c))
        .int("$p$", p[1])
        .int("$q$", p[2])
        .int("$s$", p[3])
        .step(f!(r"Real coefficients mean complex roots come in conjugate pairs, so $@w$ is a root too.", w = cx(a, -b)))
        .step(f!(r"Sum of the pair is $@sm$ and product is $@pr$, giving the factor $@e$.", sm, pr, e = poly_in(&[1, -sm, pr], "z")))
        .step(f!(r"Multiply by $\left(@l\right)$: $@p$.", l = poly_in(&[1, -c], "z"), p = poly_in(&p, "z")))
}

fn demoivre(r: &mut Rng) -> Question {
    let (a, b, n) = (r.pick(&[1, -1, 2, -2]), r.pick(&[1, -1, 2, -2, 3]), r.int(4, 8));
    let (mut x, mut y) = (1i64, 0i64);
    for _ in 0..n {
        (x, y) = (x * a - y * b, x * b + y * a);
    }
    let (m, th) = (((a * a + b * b) as f64).sqrt(), (b as f64).atan2(a as f64));
    debug_assert!(near(m.powi(n as i32) * (n as f64 * th).cos(), x as f64));
    q(4, f!(r"Use de Moivre's theorem to write $\left(@z\right)^{@n}$ in the form $x + iy$, where $x$ and $y$ are integers.", z = cx(a, b), n))
        .int("$x$", x)
        .int("$y$", y)
        .step(f!(r"$|z| = @m$ and $\arg z = @t$.", m = surd(a * a + b * b), t = s3(th)))
        .step(f!(r"$z^{@n} = \left(@m\right)^{@n}\left(\cos @{n}\theta + i\sin @{n}\theta\right)$ with $\theta = @t$.", n, m = surd(a * a + b * b), t = s3(th)))
        .step(f!(r"$= @v$. Keep the exact argument in your calculator's memory.", v = cx(x, y)))
}

fn c_roots(r: &mut Rng) -> Question {
    let n = r.int(3, 5);
    let m = r.int(2, 3);
    let (p, d) = r.pick(&[(1, 2), (1, 3), (2, 3), (1, 4), (3, 4), (1, 6), (5, 6)]);
    let mut args: Vec<(i64, i64)> = (0..n).map(|k| (p + 2 * d * k, d * n)).map(|(a, b)| if a > b { (a - 2 * b, b) } else { (a, b) }).collect();
    args.sort_by(|a, b| (a.0 * b.1).cmp(&(b.0 * a.1)));
    let shown = args.iter().map(|(a, b)| pi_frac(*a, *b)).collect::<Vec<_>>().join(", ");
    let big = m.pow(n as u32);
    q(5, f!(r"Solve $z^{@n} = @big\left(\cos@t + i\sin@t\right)$. Give the modulus of the roots, and all @n arguments in radians with $-\pi < \theta \le \pi$ (type pi for $\pi$).", n, big, t = pi_frac(p, d)))
        .int("Modulus", m)
        .list("Arguments, separated by commas", args.iter().map(|(a, b)| *a as f64 / *b as f64 * PI).collect(), Tol::Abs(0.011), format!("${shown}$"))
        .step(f!(r"Modulus: $@big^{\frac{1}{@n}} = @m$.", big, n, m))
        .step(f!(r"Add multiples of $2\pi$ **before** dividing: $\theta = \frac{1}{@n}\left(@t + 2k\pi\right)$.", n, t = pi_frac(p, d)))
        .step(f!(r"In range: $@shown$. They are $\frac{2\pi}{@n}$ apart, so the roots form a regular polygon.", shown, n))
}

fn pi_frac(n: i64, d: i64) -> String {
    let (n, d) = reduce(n, d);
    let s = if n < 0 { "-" } else { "" };
    let t = if n.abs() == 1 { r"\pi".to_string() } else if n == 0 { return "0".into() } else { format!(r"{}\pi", n.abs()) };
    if d == 1 { format!("{s}{t}") } else { format!(r"{s}\frac{{{t}}}{{{d}}}") }
}

fn locus(r: &mut Rng) -> Question {
    let (a, b) = r.pick(&[(3, 4), (4, 3), (-3, 4), (5, 12), (-6, 8), (8, -6), (-5, -12), (4, -3)]);
    let d = ((a * a + b * b) as f64).sqrt() as i64;
    let rad = r.int(1, d - 1);
    let sine = rad as f64 / d as f64;
    let mid = (b as f64).atan2(a as f64);
    let mx = mid + sine.asin();
    if mx > PI {
        return locus(r);
    }
    q(5, f!(r"The complex number $z$ satisfies $\left|z @w\right| = @rad$. Find the least and greatest values of $|z|$, and the greatest value of $\arg z$ in radians.", w = tidy(&format!("- ({})", cx(a, b))), rad))
        .int("Least $|z|$", d - rad)
        .int("Greatest $|z|$", d + rad)
        .num(r"Greatest $\arg z$", "rad", mx)
        .step(f!(r"The locus is a circle, centre $(@a, @b)$, radius $@rad$. The centre is $@d$ from the origin.", a, b, rad, d))
        .step(f!(r"The nearest and furthest points lie on the line through the origin and the centre: $@d - @rad$ and $@d + @rad$.", d, rad))
        .step(f!(r"The greatest argument is at a tangent from the origin: $\arg(@c) + \sin^{-1}\frac{@rad}{@d} = @v$.", c = cx(a, b), rad, d, v = s3(mx)))
}

fn det(m: &[[i64; 3]; 3]) -> i64 {
    m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1]) - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0]) + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0])
}

fn det3(r: &mut Rng) -> Question {
    let mut m = [[0; 3]; 3];
    m.iter_mut().flatten().for_each(|x| *x = r.int(-3, 4));
    // entry (0,0) is k: det = k*A + B
    let a = m[1][1] * m[2][2] - m[1][2] * m[2][1];
    m[0][0] = 0;
    let b = det(&m);
    if a == 0 || m[0][1] == 0 && m[0][2] == 0 {
        return det3(r);
    }
    let k0 = r.int(1, 5);
    let e = |i: usize, j: usize| m[i][j].to_string();
    let tex = format!(r"\begin{{pmatrix}}k&{}&{}\\{}&{}&{}\\{}&{}&{}\end{{pmatrix}}", e(0, 1), e(0, 2), e(1, 0), e(1, 1), e(1, 2), e(2, 0), e(2, 1), e(2, 2));
    q(4, f!(r"$\mathbf{M} = @tex$. Find $\det\mathbf{M}$ when $k = @k0$, and the value of $k$ for which $\mathbf{M}$ is singular.", tex, k0))
        .int(&f!(r"$\det\mathbf{M}$ when $k = @k0$", k0), a * k0 + b)
        .frac("Singular when $k$ =", -b, a)
        .step(f!(r"Expand along the top row with signs $+, -, +$: $\det\mathbf{M} = k(@a) - (@m)(@c) + (@n)(@d)$.", a, m = m[0][1], n = m[0][2], c = m[1][0] * m[2][2] - m[1][2] * m[2][0], d = m[1][0] * m[2][1] - m[1][1] * m[2][0]))
        .step(f!(r"$\det\mathbf{M} = @e$. At $k = @k0$ this is $@v$.", e = terms(&[(a, "k"), (b, "")]), k0, v = a * k0 + b))
        .step(f!(r"Singular means the determinant is zero: $k = @v$.", v = frac(-b, a)))
}

fn inv2(r: &mut Rng) -> Question {
    let (a, b, c, d) = (r.nz(-4, 5), r.nz(-4, 4), r.nz(-4, 4), r.nz(-4, 5));
    let dt = a * d - b * c;
    if dt == 0 {
        return inv2(r);
    }
    let (x, y) = (r.nz(-5, 5), r.nz(-5, 5));
    let k = r.int(2, 12);
    q(4, f!(r"$\mathbf{A} = @m$ maps the point $P$ to the point $(@u, @v)$. Find the coordinates $(x, y)$ of $P$. A shape of area $@k$ is also transformed by $\mathbf{A}$: find the area of its image.", m = mat(&[&[a, b], &[c, d]]), u = a * x + b * y, v = c * x + d * y, k))
        .int("$x$", x)
        .int("$y$", y)
        .int("Area of image", k * dt.abs())
        .step(f!(r"$\det\mathbf{A} = @dt$ and $\mathbf{A}^{-1} = @f@m$.", dt, f = if dt == 1 { String::new() } else { frac(1, dt) }, m = mat(&[&[d, -b], &[-c, a]])))
        .step(f!(r"$P = \mathbf{A}^{-1}@w = @p$.", w = col(&[a * x + b * y, c * x + d * y]), p = col(&[x, y])))
        .step(f!(r"Area scale factor is $|\det\mathbf{A}| = @s$, so the area is $@t$.", s = dt.abs(), t = k * dt.abs()))
}

fn trans(r: &mut Rng) -> Question {
    let k = r.int(2, 5);
    let opts = [
        (mat(&[&[0, -1], &[1, 0]]), r"Rotation of $90\degree$ anticlockwise about the origin".to_string()),
        (mat(&[&[0, 1], &[-1, 0]]), r"Rotation of $90\degree$ clockwise about the origin".into()),
        (mat(&[&[0, 1], &[1, 0]]), "Reflection in $y = x$".into()),
        (mat(&[&[0, -1], &[-1, 0]]), "Reflection in $y = -x$".into()),
        (mat(&[&[1, 0], &[0, -1]]), "Reflection in the $x$-axis".into()),
        (mat(&[&[-1, 0], &[0, 1]]), "Reflection in the $y$-axis".into()),
        (mat(&[&[-1, 0], &[0, -1]]), r"Rotation of $180\degree$ about the origin".into()),
        (mat(&[&[k, 0], &[0, k]]), f!("Enlargement, centre the origin, scale factor $@k$", k)),
        (mat(&[&[k, 0], &[0, 1]]), f!("Stretch parallel to the $x$-axis, scale factor $@k$", k)),
        (mat(&[&[1, 0], &[0, k]]), f!("Stretch parallel to the $y$-axis, scale factor $@k$", k)),
    ];
    let v = r.distinct(4, 0, 9);
    let right = r.int(0, 3) as usize;
    let o: Vec<&str> = v.iter().map(|i| opts[*i as usize].1.as_str()).collect();
    q(2, f!(r"Describe the transformation represented by $@m$.", m = opts[v[right] as usize].0))
        .choice("Transformation", &o, right)
        .step(r"The columns are the images of $\begin{pmatrix}1\\0\end{pmatrix}$ and $\begin{pmatrix}0\\1\end{pmatrix}$. Sketch where they go.")
        .step(f!("@d. Describing it fully means type, centre or line, and angle or scale factor.", d = opts[v[right] as usize].1))
}

fn inv_lines(r: &mut Rng) -> Question {
    // invariant lines y = m x through origin: eigenvectors (1,m1),(1,m2)
    let ms = r.distinct(2, -3, 3);
    let (m1, m2) = (ms[0], ms[1]);
    let ls = r.distinct(2, -3, 4);
    let (l1, l2) = (ls[0], ls[1]);
    // M = P D P^-1 ; P=[[1,1],[m1,m2]], det = m2-m1
    let dt = m2 - m1;
    let e = [l1 * m2 - l2 * m1, l2 - l1, m1 * m2 * (l1 - l2), l2 * m2 - l1 * m1];
    if e.iter().any(|x| x % dt != 0) || l1 == 0 || l2 == 0 {
        return inv_lines(r);
    }
    let e: Vec<i64> = e.iter().map(|x| x / dt).collect();
    q(5, f!(r"Find the gradients of the two lines through the origin that are invariant under $@m$.", m = mat(&[&[e[0], e[1]], &[e[2], e[3]]])))
        .list("Both values of $m$", vec![m1 as f64, m2 as f64], Tol::Exact, f!("$m = @m1$, $m = @m2$", m1, m2))
        .step(r"A point on $y = mx$ is $\begin{pmatrix}x\\mx\end{pmatrix}$. Its image must also satisfy $Y = mX$.")
        .step(f!(r"$X = \left(@a\right)x$ and $Y = \left(@b\right)x$.", a = terms(&[(e[0], ""), (e[1], "m")]), b = terms(&[(e[2], ""), (e[3], "m")])))
        .step(f!(r"$@b = m\left(@a\right)$, so $@q = 0$.", a = terms(&[(e[0], ""), (e[1], "m")]), b = terms(&[(e[2], ""), (e[3], "m")]), q = poly_in(&[e[1], e[0] - e[3], -e[2]], "m")))
        .step(f!(r"$m = @m1$ or $m = @m2$.", m1, m2))
}

fn sym_roots(r: &mut Rng) -> Question {
    let (b, c, d) = (r.nz(-6, 6), r.nz(-6, 6), r.nz(-6, 6));
    let a = r.pick(&[1, 1, 2]);
    let (s1n, s2n, s3n) = (-b, c, -d);
    q(5, f!(r"The equation $@p = 0$ has roots $\alpha$, $\beta$ and $\gamma$. Without solving it, find $\alpha^2 + \beta^2 + \gamma^2$ and $\frac{1}{\alpha} + \frac{1}{\beta} + \frac{1}{\gamma}$.", p = poly(&[a, b, c, d])))
        .frac(r"$\alpha^2 + \beta^2 + \gamma^2$", b * b - 2 * a * c, a * a)
        .frac(r"$\frac{1}{\alpha} + \frac{1}{\beta} + \frac{1}{\gamma}$", -c, d)
        .step(f!(r"$\sum\alpha = @x$, $\sum\alpha\beta = @y$, $\alpha\beta\gamma = @z$.", x = frac(s1n, a), y = frac(s2n, a), z = frac(s3n, a)))
        .step(f!(r"$\sum\alpha^2 = \left(\sum\alpha\right)^2 - 2\sum\alpha\beta = @v$.", v = frac(b * b - 2 * a * c, a * a)))
        .step(f!(r"$\sum\frac{1}{\alpha} = \frac{\sum\alpha\beta}{\alpha\beta\gamma} = @v$.", v = frac(-c, d)))
}

fn new_roots(r: &mut Rng) -> Question {
    let (b, c, d) = (r.nz(-4, 4), r.nz(-5, 5), r.nz(-6, 6));
    let (k, m) = (r.int(1, 3), r.nz(-3, 3));
    // w = kx + m, x = (w-m)/k : (w-m)³ + bk(w-m)² + ck²(w-m) + dk³
    let p = -3 * m + b * k;
    let s = 3 * m * m - 2 * b * k * m + c * k * k;
    let t = -m * m * m + b * k * m * m - c * k * k * m + d * k * k * k;
    let nr = |g: &str| format!(r"{}{g}{}", co(k), if m < 0 { format!(" - {}", -m) } else { format!(" + {m}") });
    q(5, f!(r"The equation $@e = 0$ has roots $\alpha$, $\beta$ and $\gamma$. The equation with roots $@x$, $@y$ and $@z$ is $w^3 + pw^2 + qw + s = 0$. Find $p$, $q$ and $s$.", e = poly(&[1, b, c, d]), x = nr(r"\alpha"), y = nr(r"\beta"), z = nr(r"\gamma")))
        .int("$p$", p)
        .int("$q$", s)
        .int("$s$", t)
        .step(f!(r"Let $w = @r$, so $x = @i$.", r = nr("x"), i = if k == 1 { terms(&[(1, "w"), (-m, "")]) } else { format!(r"\frac{{{}}}{{{k}}}", terms(&[(1, "w"), (-m, "")])) }))
        .step(if k == 1 { "Substitute into the original equation and expand.".to_string() } else { f!(r"Substitute into the original equation, then multiply through by $@c$ to clear the fractions.", c = k * k * k) })
        .step(f!(r"$@e = 0$.", e = poly_in(&[1, p, s, t], "w")))
}

fn sums(r: &mut Rng) -> Question {
    let (a, b, c) = (r.int(1, 4), r.nz(-5, 5), r.int(-6, 6));
    let (lo, n) = (r.int(5, 12), r.int(20, 50));
    let f_ = |n: i64| a * n * (n + 1) * (2 * n + 1) / 6 + b * n * (n + 1) / 2 + c * n;
    let v = f_(n) - f_(lo - 1);
    debug_assert_eq!(v, (lo..=n).map(|r| a * r * r + b * r + c).sum::<i64>());
    q(4, f!("Use the standard results to evaluate the sum.\n$$\\sum_{r=@lo}^{@n} \\left(@p\\right)$$", lo, n, p = poly_in(&[a, b, c], "r")))
        .int("Sum", v)
        .step(f!(r"$\sum_{r=@lo}^{@n} = \sum_{r=1}^{@n} - \sum_{r=1}^{@m}$. Subtract up to $@m$, not $@lo$.", lo, n, m = lo - 1))
        .step(r"$\sum r^2 = \frac{1}{6}n(n+1)(2n+1)$, $\sum r = \frac{1}{2}n(n+1)$, $\sum 1 = n$.")
        .step(f!(r"$@x - @y = @v$.", x = f_(n), y = if f_(lo - 1) < 0 { format!("({})", f_(lo - 1)) } else { f_(lo - 1).to_string() }, v))
}

fn diffs(r: &mut Rng) -> Question {
    let (k, g) = (r.int(1, 6), r.int(1, 3));
    // sum k/(r(r+g)) = k/g * (H_g - tail)
    let inf_n: i64 = (1..=g).map(|i| 6 / i).sum(); // over 6
    let (n, d) = reduce(k * inf_n, 6 * g);
    let sum: f64 = (1..=200_000).map(|r| k as f64 / (r as f64 * (r + g) as f64)).sum();
    debug_assert!((sum - n as f64 / d as f64).abs() < 1e-3);
    let nn = 10;
    let fin: f64 = (1..=nn).map(|r| k as f64 / (r * (r + g)) as f64).sum();
    q(5, f!("Use the method of differences to find the sum below when $n = 10$ (to 3 significant figures) and as $n \\to \\infty$.\n$$\\sum_{r=1}^{n} \\frac{@k}{r(r + @g)}$$", k, g))
        .num("When $n = 10$", "", fin)
        .frac(r"As $n \to \infty$", n, d)
        .step(f!(r"Partial fractions: $\frac{@k}{r(r + @g)} = @c\left(\frac{1}{r} - \frac{1}{r + @g}\right)$.", k, g, c = cofrac(k, g)))
        .step(f!(r"Write out the first few terms and the last few. All cancel except the first @g and the last @g.", g))
        .step(f!(r"$S_n = @c\left(@a - @t\right)$.", c = cofrac(k, g), a = (1..=g).map(|i| if i == 1 { "1".into() } else { format!(r"\frac{{1}}{{{i}}}") }).collect::<Vec<_>>().join(" + "), t = (1..=g).map(|i| format!(r"\frac{{1}}{{n + {i}}}")).collect::<Vec<_>>().join(" - ")))
        .step(f!(r"$S_{10} = @f$, and the terms in $n$ vanish as $n \to \infty$, leaving $@v$.", f = s3(fin), v = frac(n, d)))
}

fn mac(r: &mut Rng) -> Question {
    let (a, b) = (r.int(1, 3), r.int(2, 4));
    // e^{ax} * sin bx or e^{ax} cos bx or ln(1+ax) ... up to x^3
    let (tex, c, how) = match r.int(0, 2) {
        0 => (f!(r"e^{@{a}x}\sin @{b}x", a = co(a), b), [(0, 1), (b, 1), (a * b, 1), (3 * a * a * b - b * b * b, 6)], f!(r"$\left(1 + @{a}x + \frac{(@{a}x)^2}{2}\right)\left(@{b}x - \frac{(@{b}x)^3}{6}\right)$", a = co(a), b)),
        1 => (f!(r"e^{@{a}x}\cos @{b}x", a = co(a), b), [(1, 1), (a, 1), (a * a - b * b, 2), (a * a * a - 3 * a * b * b, 6)], f!(r"$\left(1 + @{a}x + \frac{(@{a}x)^2}{2} + \frac{(@{a}x)^3}{6}\right)\left(1 - \frac{(@{b}x)^2}{2}\right)$", a = co(a), b)),
        _ => (f!(r"(1 + @{b}x)\ln(1 + @{a}x)", a = co(a), b), [(0, 1), (a, 1), (2 * a * b - a * a, 2), (2 * a * a * a - 3 * a * a * b, 6)], f!(r"$\left(1 + @{b}x\right)\left(@{a}x - \frac{(@{a}x)^2}{2} + \frac{(@{a}x)^3}{3}\right)$", a = co(a), b)),
    };
    q(4, f!(r"Find the Maclaurin expansion of $@tex$ up to the term in $x^3$. Give the coefficients of $x$, $x^2$ and $x^3$.", tex))
        .frac("$x$", c[1].0, c[1].1)
        .frac("$x^2$", c[2].0, c[2].1)
        .frac("$x^3$", c[3].0, c[3].1)
        .step("Multiply the standard series from the formula booklet, dropping everything above $x^3$.")
        .step(how)
        .step(f!(r"Coefficients: $@a$, $@b$, $@c$.", a = frac(c[1].0, c[1].1), b = frac(c[2].0, c[2].1), c = frac(c[3].0, c[3].1)))
}

fn volume(r: &mut Rng) -> Question {
    let (a, b, h) = (r.int(1, 3), r.int(1, 4), r.int(1, 3));
    match r.int(0, 1) {
        0 => {
            // y = ax² + b, 0..h about x: π∫(a²x⁴ + 2abx² + b²)
            let n = 3 * a * a * h.pow(5) + 10 * a * b * h.pow(3) + 15 * b * b * h;
            debug_assert!(near(integrate(|x| (a as f64 * x * x + b as f64).powi(2), 0.0, h as f64), n as f64 / 15.0));
            q(4, f!(r"The region bounded by $y = @y$, the axes and the line $x = @h$ is rotated through $2\pi$ about the $x$-axis. The volume is $k\pi$. Find $k$.", y = poly(&[a, 0, b]), h))
                .frac("$k$", n, 15)
                .step(r"$V = \pi\int y^2\,dx$. Square $y$ before integrating.")
                .step(f!(r"$y^2 = @e$.", e = poly(&[a * a, 0, 2 * a * b, 0, b * b])))
                .step(f!(r"Integrate from $0$ to $@h$: $k = @k$.", h, k = frac(n, 15)))
        }
        _ => {
            // y = x²/a - ... about y axis: y = a x² → x² = y/a from y=0..H
            let hh = 2 * h * a;
            q(4, f!(r"The region bounded by $y = @{a}x^2$, the $y$-axis and the line $y = @hh$ is rotated through $2\pi$ about the $y$-axis. The volume is $k\pi$. Find $k$.", a = co(a), hh))
                .frac("$k$", hh * hh, 2 * a)
                .step(r"About the $y$-axis: $V = \pi\int x^2\,dy$, with limits in $y$.")
                .step(f!(r"$x^2 = @e$.", e = if a == 1 { "y".into() } else { format!(r"\frac{{y}}{{{a}}}") }))
                .step(f!(r"$k = \left[\frac{y^2}{@d}\right]_0^{@hh} = @k$.", d = 2 * a, hh, k = frac(hh * hh, 2 * a)))
        }
    }
}

fn mean_val(r: &mut Rng) -> Question {
    let (a, b, lo) = (r.int(1, 5), r.int(-4, 6), r.int(0, 2));
    let hi = lo + r.int(2, 4);
    // mean of 3a x² + b
    let v = a * (hi * hi * hi - lo * lo * lo) / (hi - lo) + b;
    q(3, f!(r"Find the mean value of $f(x) = @p$ over the interval $[@lo, @hi]$. Then write down the mean value of $f(x) + @c$ over the same interval.", p = poly(&[3 * a, 0, b]), lo, hi, c = a + 2))
        .int("Mean of $f(x)$", v)
        .int(&f!("Mean of $f(x) + @c$", c = a + 2), v + a + 2)
        .step(r"Mean value $= \frac{1}{b - a}\int_a^b f(x)\,dx$.")
        .step(f!(r"$\frac{1}{@w}\left[@p\right]_{@lo}^{@hi} = @v$.", w = hi - lo, p = poly(&[a, 0, b, 0]), lo, hi, v))
        .step("Adding a constant to a function adds the same constant to its mean.")
}

fn improper(r: &mut Rng) -> Question {
    let (k, a) = (r.int(1, 6), r.int(1, 5));
    let (tex, lo, ok, n, d, why) = match r.int(0, 3) {
        0 => (f!(r"\int_{@a}^{\infty} \frac{@k}{x^2}\,dx", a, k), a, true, k, a, f!(r"$\lim_{t \to \infty}\left[-\frac{@k}{x}\right]_{@a}^{t} = \lim_{t \to \infty}\left(\frac{@k}{@a} - \frac{@k}{t}\right) = @v$.", k, a, v = frac(k, a))),
        1 => (f!(r"\int_0^{\infty} @{k}e^{-@{a}x}\,dx", k = co(k), a = co(a)), a, true, k, a, f!(r"$\lim_{t \to \infty}\left[-@{c}e^{-@{a}x}\right]_0^{t} = @v$, because $e^{-@{a}t} \to 0$.", c = cofrac(k, a), a = co(a), v = frac(k, a))),
        2 => (f!(r"\int_{@a}^{\infty} \frac{@k}{x}\,dx", a, k), a, false, 0, 1, r"The integral is a multiple of $\ln x$, and $\ln t \to \infty$ as $t \to \infty$, so it diverges.".to_string()),
        _ => (f!(r"\int_0^{@b} \frac{@k}{\sqrt{x}}\,dx", b = a * a, k), a, true, 2 * k * a, 1, f!(r"The integrand is undefined at 0. $\lim_{t \to 0}\left[@c\sqrt{x}\right]_t^{@b} = @v$.", c = 2 * k, b = a * a, v = 2 * k * a)),
    };
    let _ = lo;
    let s = q(3, f!("Decide whether this improper integral converges, and find its value if it does. Type 0 for the value if it diverges.\n$$@tex$$", tex))
        .choice("The integral", &["Converges", "Diverges"], !ok as usize)
        .frac("Value (0 if it diverges)", n, d);
    s.step("Replace the awkward limit with $t$, integrate, then let $t$ approach the limit. You must show this limiting step in the exam.").step(why)
}

fn inv_trig(r: &mut Rng) -> Question {
    let (a, k) = (r.int(2, 5), r.int(1, 6));
    let sin = r.coin();
    let (tex, gt, ans, why) = if sin {
        (f!(r"\frac{@k}{\sqrt{@s - x^2}}", k, s = a * a), format!("{k}/sqrt({}-x^2)", a * a), format!("{k}*arcsin(x/{a})"), f!(r"Standard form $\int\frac{1}{\sqrt{a^2 - x^2}}\,dx = \arcsin\left(\frac{x}{a}\right) + c$ with $a = @a$.", a))
    } else {
        (f!(r"\frac{@k}{x^2 + @s}", k, s = a * a), format!("{k}/(x^2+{})", a * a), format!("{k}*arctan(x/{a})/{a}"), f!(r"Standard form $\int\frac{1}{a^2 + x^2}\,dx = \frac{1}{a}\arctan\left(\frac{x}{a}\right) + c$ with $a = @a$. Do not lose the $\frac{1}{a}$.", a))
    };
    debug_assert!(is_derivative(&gt, &ans, 0.1, 1.5));
    q(3, f!(r"Find $\int @tex\,dx$.", tex)).integral(&ans, 0.05, 1.9).step(why).step(if sin { f!(r"The substitution $x = @a\sin\theta$ proves it.", a) } else { f!(r"The substitution $x = @a\tan\theta$ proves it.", a) })
}

fn dot(a: &[i64; 3], b: &[i64; 3]) -> i64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: &[i64; 3], b: &[i64; 3]) -> [i64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn v3(r: &mut Rng, k: i64) -> [i64; 3] {
    loop {
        let v = [r.int(-k, k), r.int(-k, k), r.int(-k, k)];
        if v.iter().filter(|x| **x != 0).count() >= 2 {
            return v;
        }
    }
}
fn line(a: &[i64; 3], b: &[i64; 3], t: &str) -> String {
    format!(r"\mathbf{{r}} = {} + {t}{}", col(a), col(b))
}
fn plane(n: &[i64; 3]) -> String {
    terms(&[(n[0], "x"), (n[1], "y"), (n[2], "z")])
}

fn v_angle(r: &mut Rng) -> Question {
    let (a, b) = (v3(r, 4), v3(r, 4));
    let c = dot(&a, &b).abs() as f64 / ((dot(&a, &a) * dot(&b, &b)) as f64).sqrt();
    if cross(&a, &b) == [0, 0, 0] || c == 0.0 {
        return v_angle(r);
    }
    let p = v3(r, 5);
    let (text, ang, last) = match r.int(0, 2) {
        0 => (f!(r"Find the acute angle between the lines with direction vectors $@a$ and $@b$.", a = col(&a), b = col(&b)), c.acos(), "This is the angle between the lines. The modulus gives the acute one."),
        1 => (f!(r"Find the acute angle between the planes $@a = 5$ and $@b = 2$.", a = plane(&a), b = plane(&b)), c.acos(), "The angle between two planes equals the angle between their normals."),
        _ => (f!(r"Find the acute angle between the line $@l$ and the plane $@n = 4$.", l = line(&p, &a, r"\lambda"), n = plane(&b)), c.asin(), r"The dot product with the normal gives the angle to the normal, so use $\sin\theta$ for the angle to the plane."),
    };
    let deg = ang.to_degrees();
    q(3, text + " Give your answer in degrees.")
        .num("Angle", "degrees", deg)
        .step(f!(r"Dot product: $@d$. Magnitudes: $\sqrt{@m}$ and $\sqrt{@n}$.", d = dot(&a, &b), m = dot(&a, &a), n = dot(&b, &b)))
        .step(f!(r"$\frac{|\mathbf{a} \cdot \mathbf{b}|}{|\mathbf{a}||\mathbf{b}|} = @c$.", c = s3(c)))
        .step(last)
        .step(f!(r"Angle $= @d\degree$.", d = s3(deg)))
}

fn line_plane(r: &mut Rng) -> Question {
    let (a, d, n) = (v3(r, 5), v3(r, 3), v3(r, 3));
    let t = r.nz(-3, 3);
    if dot(&d, &n) == 0 {
        return line_plane(r);
    }
    let p = [a[0] + t * d[0], a[1] + t * d[1], a[2] + t * d[2]];
    let k = dot(&p, &n);
    q(4, f!(r"Find the point where the line $@l$ meets the plane $@n = @k$.", l = line(&a, &d, r"\lambda"), n = plane(&n), k))
        .int("$x$", p[0])
        .int("$y$", p[1])
        .int("$z$", p[2])
        .step(f!(r"A general point on the line is $\left(@x, @y, @z\right)$.", x = terms(&[(a[0], ""), (d[0], r"\lambda")]), y = terms(&[(a[1], ""), (d[1], r"\lambda")]), z = terms(&[(a[2], ""), (d[2], r"\lambda")])))
        .step(f!(r"Substitute into the plane: $@e = @k$, so $\lambda = @t$.", e = terms(&[(dot(&a, &n), ""), (dot(&d, &n), r"\lambda")]), k, t))
        .step(f!(r"The point is $(@p)$.", p = join(&p)))
}

fn pt_plane(r: &mut Rng) -> Question {
    let (p, n, d) = (v3(r, 6), v3(r, 4), r.nz(-9, 9));
    let top = (dot(&p, &n) + d).abs();
    let m = dot(&n, &n);
    if top == 0 {
        return pt_plane(r);
    }
    q(3, f!(r"Find the perpendicular distance from the point $(@p)$ to the plane $@n @d = 0$.", p = join(&p), n = plane(&n), d = if d < 0 { format!("- {}", -d) } else { format!("+ {d}") }))
        .num("Distance", "", top as f64 / (m as f64).sqrt())
        .step(r"Distance $= \frac{|n_1\alpha + n_2\beta + n_3\gamma + d|}{\sqrt{n_1^2 + n_2^2 + n_3^2}}$, from the formula booklet. The plane must be written as $\ldots = 0$.")
        .step(f!(r"$= \frac{@t}{\sqrt{@m}} = @v$.", t = top, m, v = s3(top as f64 / (m as f64).sqrt())))
}

fn skew(r: &mut Rng) -> Question {
    let (a, c, b, d) = (v3(r, 4), v3(r, 4), v3(r, 3), v3(r, 3));
    let n = cross(&b, &d);
    let ac = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let top = dot(&ac, &n).abs();
    if n == [0, 0, 0] || top == 0 {
        return skew(r);
    }
    let g = gcd(gcd(n[0], n[1]), n[2]);
    let n = [n[0] / g, n[1] / g, n[2] / g];
    let v = dot(&ac, &n).abs() as f64 / (dot(&n, &n) as f64).sqrt();
    q(5, f!("Find the shortest distance between the skew lines\n$$@l$$\n$$@m$$", l = line(&a, &b, r"\lambda"), m = line(&c, &d, r"\mu")))
        .num("Distance", "", v)
        .step(f!(r"Find a vector perpendicular to both directions. Using the vector product, or two dot products equal to zero: $\mathbf{n} = @n$.", n = col(&n)))
        .step(f!(r"Join a point on each line: $@j$.", j = col(&ac)))
        .step(f!(r"Project it onto $\mathbf{n}$: $\frac{@t}{\sqrt{@m}} = @v$.", t = dot(&ac, &n).abs(), m = dot(&n, &n), v = s3(v)))
}

fn polar_area(r: &mut Rng) -> Question {
    let (b, k) = (r.int(1, 4), r.int(0, 3));
    let a = b + k;
    // r = a + b cos θ area whole = π(a² + b²/2)
    if r.coin() {
        q(5, f!(r"Find the total area enclosed by the curve $r = @c$, $0 \le \theta < 2\pi$. The area is $k\pi$. Give $k$.", c = terms(&[(a, ""), (b, r"\cos\theta")])))
            .frac("$k$", 2 * a * a + b * b, 2)
            .step(r"$A = \frac{1}{2}\int r^2\,d\theta$.")
            .step(f!(r"$r^2 = @a + @{c}\cos\theta + @{d}\cos^2\theta$, and $\cos^2\theta = \frac{1}{2}(1 + \cos 2\theta)$.", a = a * a, c = 2 * a * b, d = co(b * b)))
            .step(f!(r"The cosine terms integrate to zero over a full turn, so $A = \frac{1}{2} \times 2\pi\left(@a + @h\right)$ and $k = @k$.", a = a * a, h = frac(b * b, 2), k = frac(2 * a * a + b * b, 2)))
    } else {
        let n = r.int(2, 4);
        let area = integrate(|t| 0.5 * (a as f64 * (n as f64 * t).sin()).powi(2), 0.0, PI / n as f64);
        debug_assert!(near(area, PI * (a * a) as f64 / (4 * n) as f64));
        q(5, f!(r"Find the area of one loop of the curve $r = @a\sin @{n}\theta$. The area is $k\pi$. Give $k$.", a, n))
            .frac("$k$", a * a, 4 * n)
            .step(f!(r"One loop runs between consecutive zeros of $r$: $\theta = 0$ to $\theta = \frac{\pi}{@n}$.", n))
            .step(f!(r"$A = \frac{1}{2}\int_0^{\pi/@n} @s\sin^2 @{n}\theta\,d\theta = @q\int_0^{\pi/@n}\left(1 - \cos @{m}\theta\right)d\theta$.", n, s = a * a, q = frac(a * a, 4), m = 2 * n))
            .step(f!(r"$k = @k$.", k = frac(a * a, 4 * n)))
    }
}

fn polar_conv(r: &mut Rng) -> Question {
    let a = r.int(1, 8);
    let list = [
        (f!(r"r = @d\cos\theta", d = 2 * a), f!(r"$(x - @a)^2 + y^2 = @s$", a, s = a * a), r"Multiply by $r$: $r^2 = 2ar\cos\theta$, so $x^2 + y^2 = 2ax$. Complete the square."),
        (f!(r"r = @d\sin\theta", d = 2 * a), f!(r"$x^2 + (y - @a)^2 = @s$", a, s = a * a), r"Multiply by $r$: $r^2 = 2ar\sin\theta$, so $x^2 + y^2 = 2ay$. Complete the square."),
        (f!(r"r = @a\sec\theta", a = co(a)), f!(r"$x = @a$", a), r"$r\cos\theta$ is $x$, so this is a vertical line."),
        (f!(r"r = @a\cosec\theta", a = co(a)), f!(r"$y = @a$", a), r"$r\sin\theta$ is $y$, so this is a horizontal line."),
        (f!(r"r = @a", a), f!(r"$x^2 + y^2 = @s$", s = a * a), r"$r^2 = x^2 + y^2$, so this is a circle centred on the pole."),
        (f!(r"r^2\sin 2\theta = @d", d = 2 * a), f!(r"$xy = @a$", a), r"$\sin 2\theta = 2\sin\theta\cos\theta$, so $2(r\cos\theta)(r\sin\theta) = 2xy$."),
    ];
    let v = r.distinct(4, 0, 5);
    let right = r.int(0, 3) as usize;
    let o: Vec<&str> = v.iter().map(|i| list[*i as usize].1.as_str()).collect();
    let c = &list[v[right] as usize];
    q(2, f!("Which Cartesian equation matches the polar equation $@p$?", p = c.0)).choice("Cartesian equation", &o, right).step(r"Use $x = r\cos\theta$, $y = r\sin\theta$ and $r^2 = x^2 + y^2$.").step(c.2)
}

fn hyp_solve(r: &mut Rng) -> Question {
    // a cosh x + b sinh x = c -> (a+b)/2 e^{2x} - c e^x + (a-b)/2 = 0, roots p,q
    let v = r.distinct(2, 1, 6);
    let (p, w) = (v[0], v[1]);
    let k = r.pick(&[1, 2]);
    // (a+b)/2 = k, (a-b)/2 = k p w, c = k(p+w)
    let (a, b, c) = (k * (1 + p * w), k * (1 - p * w), k * (p + w));
    let sols = vec![(p as f64).ln(), (w as f64).ln()];
    let nm = |n: i64| if n == 1 { "0".to_string() } else { format!(r"\ln {n}") };
    let shown = f!("$x = @p$, $x = @w$", p = nm(p), w = nm(w));
    debug_assert!(near(a as f64 * sols[0].cosh() + b as f64 * sols[0].sinh(), c as f64));
    q(5, f!(r"Solve $@e = @c$. Type exact answers such as ln3.", e = terms(&[(a, r"\cosh x"), (b, r"\sinh x")]), c))
        .list("Both values of $x$", sols, Tol::Sf(3), shown.clone())
        .step(r"Replace with $\cosh x = \frac{1}{2}\left(e^x + e^{-x}\right)$ and $\sinh x = \frac{1}{2}\left(e^x - e^{-x}\right)$.")
        .step(f!(r"$@{k}e^x + @{m}e^{-x} = @c$. Multiply by $e^x$: $@q = 0$.", k = co(k), m = co(k * p * w), c, q = terms(&[(k, "e^{2x}"), (-c, "e^x"), (k * p * w, "")])))
        .step(f!(r"$\left(e^x - @p\right)\left(e^x - @w\right) = 0$, so @shown.", p, w, shown))
}

fn hyp_diff(r: &mut Rng) -> Question {
    let (a, n) = (r.int(2, 5), r.int(2, 3));
    let (y, yt, d, why) = match r.int(0, 4) {
        0 => (f!(r"x^{@n}\cosh @{a}x", n, a), format!("x^{n}*cosh({a}*x)"), format!("{n}*x^{}*cosh({a}*x)+{a}*x^{n}*sinh({a}*x)", n - 1), r"Product rule. $\cosh$ differentiates to $+\sinh$: there is no minus sign."),
        1 => (f!(r"\sinh^{@n} @{a}x", n, a), format!("sinh({a}*x)^{n}"), format!("{}*sinh({a}*x)^{}*cosh({a}*x)", n * a, n - 1), "Chain rule: power first, then sinh, then the inside."),
        2 => (f!(r"\ln(\cosh @{a}x)", a), format!("ln(cosh({a}*x))"), format!("{a}*tanh({a}*x)"), r"$\frac{\sinh}{\cosh} = \tanh$, multiplied by the derivative of the inside."),
        3 => (f!(r"\text{arsinh}\,@{a}x", a), format!("arsinh({a}*x)"), format!("{a}/sqrt(1+{}*x^2)", a * a), r"$\frac{d}{dx}\text{arsinh}\,x = \frac{1}{\sqrt{1 + x^2}}$ is in the booklet. Then use the chain rule."),
        _ => (f!(r"\arctan @{a}x", a), format!("arctan({a}*x)"), format!("{a}/(1+{}*x^2)", a * a), r"$\frac{d}{dx}\arctan x = \frac{1}{1 + x^2}$ is in the booklet. Then use the chain rule."),
    };
    debug_assert!(is_derivative(&d, &yt, 0.1, 0.8));
    q(3, f!(r"Differentiate $y = @y$ with respect to $x$. Type hyperbolics as sinh(2x), cosh(2x) and so on.", y)).expr(r"$\frac{dy}{dx}$", &d, "x", 0.1, 0.9).step(why).step("The answer shown is one form. Any equivalent form is marked right.")
}

fn int_factor(r: &mut Rng) -> Question {
    let (n, k, m) = (r.int(1, 4), r.int(1, 6), r.int(1, 3));
    // dy/dx + n y/x = k x^m, y(1)=y0 -> x^n y = k x^{n+m+1}/(n+m+1) + c
    let t = n + m + 1;
    let kk = k * t;
    let c = r.nz(-4, 5);
    let y0 = k + c;
    q(6, f!("Solve the differential equation below, given that $y = @y0$ when $x = 1$. Give $y$ in terms of $x$.\n$$\\frac{dy}{dx} + \\frac{@n}{x}y = @{kk}@p, \\quad x > 0$$", y0, n, kk, p = if m == 1 { "x".into() } else { format!("x^{m}") }))
        .expr("$y$", &format!("{k}*x^{}+({c})/x^{n}", m + 1), "x", 0.4, 3.0)
        .step(f!(r"Integrating factor: $e^{\int\frac{@n}{x}dx} = e^{@n\ln x} = @p$.", n, p = if n == 1 { "x".into() } else { format!("x^{n}") }))
        .step(f!(r"Multiply through: $\frac{d}{dx}\left(@{p}y\right) = @{kk}x^{@e}$.", p = if n == 1 { "x".into() } else { format!("x^{n}") }, kk, e = n + m))
        .step(f!(r"Integrate: $@{p}y = @{k}x^{@t} + c$. At $x = 1$: $c = @c$.", p = if n == 1 { "x".into() } else { format!("x^{n}") }, k = co(k), t, c))
        .step(f!(r"$y = @{k}x^{@e} @s\frac{@a}{@p}$. Add $c$ before dividing, not after.", k = co(k), e = m + 1, s = if c < 0 { "- " } else { "+ " }, a = c.abs(), p = if n == 1 { "x".into() } else { format!("x^{n}") }))
}

fn second_order(r: &mut Rng) -> Question {
    let (kind, a) = (r.int(0, 2), r.nz(-3, 3));
    let (y0, v0);
    let (b, c, gen_, ans, aux);
    let (p, w) = (r.nz(-4, 4), r.nz(-4, 4));
    match kind {
        0 => {
            let m = loop { let m = r.nz(-4, 4); if m != a { break m; } };
            (b, c) = (-(a + m), a * m);
            (y0, v0) = (p + w, a * p + m * w);
            gen_ = f!(r"y = Ae^{@{a}x} + Be^{@{m}x}", a = co(a), m = co(m));
            ans = format!("({p})*e^({a}*x)+({w})*e^({m}*x)");
            aux = f!(r"$m = @a$ or $m = @m$ (real and different)", a, m);
        }
        1 => {
            (b, c) = (-2 * a, a * a);
            (y0, v0) = (p, a * p + w);
            gen_ = f!(r"y = (A + Bx)e^{@{a}x}", a = co(a));
            ans = format!("({p}+({w})*x)*e^({a}*x)");
            aux = f!(r"$m = @a$ (repeated)", a);
        }
        _ => {
            let k = r.int(1, 4);
            (b, c) = (-2 * a, a * a + k * k);
            (y0, v0) = (p, a * p + k * w);
            gen_ = f!(r"y = e^{@{a}x}\left(A\cos @{k}x + B\sin @{k}x\right)", a = co(a), k = co(k));
            ans = format!("e^({a}*x)*(({p})*cos({k}*x)+({w})*sin({k}*x))");
            aux = f!(r"$m = @a \pm @{k}i$ (complex)", a, k = co(k));
        }
    }
    let lhs = terms(&[(1, r"\frac{d^2y}{dx^2}"), (b, r"\frac{dy}{dx}"), (c, "y")]);
    q(6, f!("Solve the differential equation below, given that $y = @y0$ and $\\frac{dy}{dx} = @v0$ when $x = 0$.\n$$@lhs = 0$$", y0, v0, lhs))
        .expr("$y$", &ans, "x", -0.8, 0.8)
        .step(f!(r"Auxiliary equation: $@e = 0$, so @aux.", e = poly_in(&[1, b, c], "m"), aux))
        .step(f!(r"General solution: $@g$.", g = gen_))
        .step(f!(r"Use $y(0) = @y0$, then differentiate and use $y'(0) = @v0$.", y0, v0))
        .step(f!(r"$A = @p$ and $B = @w$.", p, w))
}

fn part_int(r: &mut Rng) -> Question {
    let (b, c) = (r.int(1, 5), r.int(2, 6));
    let lhs = terms(&[(1, r"\frac{d^2y}{dx^2}"), (b, r"\frac{dy}{dx}"), (c, "y")]);
    if r.coin() {
        let (p, w) = (r.nz(-3, 4), r.nz(-4, 4));
        // PI = p x + w -> rhs = c p x + (b p + c w)
        q(4, f!("Find a particular integral for the equation below.\n$$@lhs = @rhs$$", lhs, rhs = poly(&[c * p, b * p + c * w])))
            .expr("Particular integral", &format!("({p})*x+({w})"), "x", -3.0, 3.0)
            .step(r"The right side is linear, so try $y = \lambda x + \mu$. Then $y' = \lambda$ and $y'' = 0$.")
            .step(f!(r"$@{b}\lambda + @c(\lambda x + \mu) = @rhs$.", b = co(b), c, rhs = poly(&[c * p, b * p + c * w])))
            .step(f!(r"Compare coefficients: $\lambda = @p$ and $\mu = @w$.", p, w))
    } else {
        let (k, l) = (r.int(1, 3), r.int(1, 5));
        let m = l * (k * k + b * k + c);
        q(3, f!("Find a particular integral for the equation below.\n$$@lhs = @{m}e^{@{k}x}$$", lhs, m, k = co(k)))
            .expr("Particular integral", &format!("{l}*e^({k}*x)"), "x", -1.0, 1.0)
            .step(f!(r"Try $y = \lambda e^{@{e}x}$. This works because $m = @k$ is not a root of the auxiliary equation.", e = co(k), k))
            .step(f!(r"$\lambda\left(@a + @b + @c\right) = @m$, so $\lambda = @l$.", a = k * k, b = b * k, c, m, l))
            .step(r"If the exponential were already in the complementary function, you would try $\lambda xe^{kx}$ instead.")
    }
}

fn damping(r: &mut Rng) -> Question {
    let (b, c) = (r.int(1, 10), r.int(1, 16));
    let b = if r.int(0, 2) == 0 { 2 * r.int(1, 4) } else { b };
    let c = if b % 2 == 0 && r.coin() { b * b / 4 } else { c };
    let d = b * b - 4 * c;
    let i = if d < 0 { 0 } else if d == 0 { 1 } else { 2 };
    q(2, f!("The displacement $x$ of a particle satisfies the equation below. What type of damping is this?\n$$\\frac{d^2x}{dt^2} + @b\\frac{dx}{dt} + @{c}x = 0$$", b = co(b), c = co(c)))
        .choice("Damping", &["Light damping", "Critical damping", "Heavy damping"], i)
        .step(f!(r"Auxiliary equation $m^2 + @{b}m + @c = 0$ has discriminant $@b2 - @c4 = @d$.", b = co(b), c, b2 = b * b, c4 = 4 * c, d))
        .step(["Negative: complex roots, so it oscillates with decreasing amplitude (light damping).", "Zero: repeated root, the fastest return without oscillating (critical damping).", "Positive: two real negative roots, a slow return without oscillating (heavy damping)."][i])
}

fn induct(r: &mut Rng) -> Question {
    // f(n) = a^n + (something) divisible by a-1 ; or  b^(n)-c^(n)...
    let d = r.int(3, 9);
    let a = d + 1;
    let e = r.int(1, d - 1);
    // f(n) = a^n + (d*m - 1): divisible by d
    let c = d * e - 1;
    // f(k+1) - f(k) = d * a^k ; f(k+1) = a f(k) - c*(a-1)
    let k = c * (a - 1);
    q(3, f!(r"You are proving by induction that $f(n) = @a^n + @c$ is divisible by $@d$. Assume it is true for $n = k$. Find the constants $P$ and $Q$ in each of these steps: $f(k+1) - f(k) = P \times @a^k$ and $f(k+1) = @{a}f(k) - Q$.", a, c, d))
        .int("$P$", a - 1)
        .int("$Q$", k)
        .step(f!(r"$f(k+1) - f(k) = @a^{k+1} - @a^k = @a^k(@a - 1)$, so $P = @p$, a multiple of $@d$.", a, p = a - 1, d))
        .step(f!(r"$f(k+1) = @a \times @a^k + @c = @a\left(f(k) - @c\right) + @c$, so $Q = @k$, also a multiple of $@d$.", a, c, k, d))
        .step("Finish in words: true for $n = 1$; if true for $n = k$ then true for $n = k + 1$; so true for all positive integers $n$ by induction. The words carry a mark.")
}
