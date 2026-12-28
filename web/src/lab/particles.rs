//! Particles, quantum effects and the nucleus.
use super::*;

const METALS: [(&str, f64); 4] = [("Caesium", 2.1), ("Sodium", 2.3), ("Calcium", 2.9), ("Zinc", 4.3)];
fn kick(v: &[f64]) -> f64 {
    PLANCK * v[0] * 1e14 / E - METALS[v[1] as usize].1
}
fn broglie(kv: f64) -> f64 {
    PLANCK / (2.0 * ME * E * kv * 1000.0).sqrt()
}
fn ring(v: &[f64]) -> f64 {
    // the distance to the screen is 0.135 m
    2.0 * 0.135 * broglie(v[0]) / ([0.123, 0.213][v[1] as usize] * 1e-9)
}
/// Which particle three quarks make, as (charge in thirds, baryon number in thirds, strangeness).
fn quarks(v: &[f64]) -> (i32, i32, i32) {
    v.iter().fold((0, 0, 0), |a, q| {
        let (c, b, s) = [(2, 1, 0), (-1, 1, 0), (-1, 1, -1), (-2, -1, 0), (1, -1, 0), (1, -1, 1), (0, 0, 0)][*q as usize];
        (a.0 + c, a.1 + b, a.2 + s)
    })
}
fn hadron(v: &[f64]) -> &'static str {
    let mut q: Vec<usize> = v.iter().map(|x| *x as usize).filter(|x| *x < 6).collect();
    q.sort();
    match q[..] {
        [0, 0, 1] => "Proton",
        [0, 1, 1] => "Neutron",
        [3, 3, 4] => "Antiproton",
        [3, 4, 4] => "Antineutron",
        [0, 4] => "Pion, π⁺",
        [1, 3] => "Pion, π⁻",
        [0, 3] | [1, 4] => "Pion, π⁰",
        [0, 5] => "Kaon, K⁺",
        [2, 3] => "Kaon, K⁻",
        [1, 5] => "Kaon, K⁰",
        [2, 4] => "Antikaon, K̄⁰",
        [a, b, c] if a < 3 && b < 3 && c < 3 => "Another baryon",
        [a, b, c] if a > 2 && b > 2 && c > 2 => "Another antibaryon",
        [a, b] if a < 3 && b > 2 => "Another meson",
        _ => "Not allowed",
    }
}
fn count(v: &[f64]) -> f64 {
    // a gamma source set back 1.5 cm inside its holder, with a background of 0.5 a second
    v[1] * 1000.0 / (v[0] + 1.5).powi(2) + 0.5
}
/// Half-thickness in mm for each kind of radiation in each absorber.
const HALF: [[f64; 3]; 3] = [[0.012, 0.004, 0.002], [2.2, 0.55, 0.1], [90.0, 45.0, 12.0]];
fn through(v: &[f64]) -> f64 {
    let half = HALF[v[1] as usize][v[2] as usize];
    // alpha and beta have a range, while gamma only ever halves
    let x = v[0] / half;
    400.0 * if v[1] == 2.0 { 0.5f64.powf(x) } else { 0.5f64.powf(x) * if x > 9.0 { 0.0 } else { 1.0 } }
}
fn left(v: &[f64], t: f64) -> usize {
    (0..v[1] as usize).filter(|i| life(*i, v) > t).count()
}
/// When each nucleus decays. Spread evenly through the odds and then shuffled, so the count is close to the curve.
fn life(i: usize, v: &[f64]) -> f64 {
    let n = v[1] as usize;
    let mut r = Rng::new(9 + i as u64 * 31 + n as u64);
    let u = (i as f64 + 0.15 + 0.7 * r.int(0, 1000) as f64 / 1000.0) / n as f64;
    -v[0] * u.ln() / 2f64.ln()
}

pub const LABS: &[Lab] = &[
    Lab {
        id: "photo", topic: "p.quant", name: "The photoelectric effect", rp: 0,
        about: "Shine light on a metal in a vacuum. Raise the stopping voltage until even the fastest electrons can’t cross.",
        set: &[s("Frequency", "× 10¹⁴ Hz", 4.0, 15.0, 0.1, 8.0), c("Metal", &["Caesium", "Sodium", "Calcium", "Zinc"]), s("Intensity", "%", 10.0, 100.0, 10.0, 50.0)],
        run: ON,
        pic: |v, t, p| {
            let (k, nm) = (kick(v), C / (v[0] * 1e14) * 1e9);
            p.rect(20.0, 60.0, 320.0, 130.0, "side", "ink");
            p.rect(34.0, 76.0, 14.0, 98.0, "mut", "ink");
            p.rect(312.0, 76.0, 10.0, 98.0, "mut", "ink");
            let n = (v[2] / 10.0) as usize;
            let col = colour(nm);
            for i in 0..n {
                let f = (t * 0.7 + i as f64 * 0.37 + (i * i) as f64 * 0.11).fract();
                let (tx, ty) = (48.0, 86.0 + (i * 37 % 80) as f64);
                let (sx, sy) = (tx + 120.0, ty - 118.0);
                let (x, y) = (sx + (tx - sx) * f, sy + (ty - sy) * f);
                p.path((0..=10).map(|j| { let d = j as f64 * 1.6; let w = 2.6 * (j as f64 * 1.9).sin(); (x + d * 0.71 + w * 0.7, y - d * 0.7 + w * 0.71) }), &col, 1.8);
                if k > 0.0 {
                    let far = (t * 0.7 + i as f64 * 0.37 + (i * i) as f64 * 0.11 + 0.5).fract() * (k.sqrt() * 190.0 + 40.0);
                    if far < 262.0 { p.circ(50.0 + far, ty, 3.2, "blue", "none") }
                }
            }
            p.text(180.0, 16.0, 'l', "ink", if nm < 380.0 { "Ultraviolet" } else { "Visible light" });
            p.text(56.0, 208.0, 'm', "mut", METALS[v[1] as usize].0);
            p.text(180.0, 208.0, 'l', "blue", if k > 0.0 { "Electrons" } else { "" });
            if k <= 0.0 { p.text(190.0, 130.0, 'm', "ink", "No electrons are released") }
            p.out("Photon energy", with(PLANCK * v[0] * 1e14 / E, "eV"));
            p.out("Work function", with(METALS[v[1] as usize].1, "eV"));
            if k > 0.0 { p.out("Greatest kinetic energy", with(k, "eV")) }
        },
        cols: &[Col("Frequency", "× 10¹⁴ Hz", 0.0, 1), Col("Stopping voltage", "V", 0.008, 2)],
        read: |v, _| { let k = kick(v); if k > 0.0 { Ok(vec![v[0], k]) } else { Err("Below the threshold frequency, so there are no electrons to stop") } },
        vary: Some(0),
        graph: Some(Graph { x: ("Frequency / Hz", |r, _| r[0] * 1e14), y: ("Stopping voltage / V", |r, _| r[1]), fit: Some(|m, c, v| vec![res("Planck constant (gradient × $e$)", m * E, "J s", PLANCK), res("Work function (minus the intercept)", -c, "eV", METALS[v[1] as usize].1)]) }),
        steps: &["Raise the frequency until electrons first appear. That’s the threshold frequency.", "Below it, turn the intensity right up. Still nothing happens.", r"$hf = \phi + E_{k(max)}$ and $E_{k(max)} = eV_s$, so the gradient of stopping voltage against frequency is $\frac{h}{e}$."],
        asks: &[
            ("Why can’t the wave model explain the threshold frequency?", "Waves would deliver energy steadily, so any frequency would release electrons if you waited long enough. In fact each electron absorbs one photon, and that photon must have at least the work function."),
            ("What does increasing the intensity do, above the threshold?", "More photons arrive each second, so more electrons are released each second. Their greatest kinetic energy doesn’t change."),
        ],
    },
    Lab {
        id: "ediff", topic: "p.quant", name: "Electron diffraction", rp: 0,
        about: "Electrons fired through thin graphite make rings on a screen, just as waves would.",
        set: &[s("Accelerating pd", "kV", 1.5, 6.0, 0.25, 3.0), c("Ring", &["Outer", "Inner"])],
        run: ON,
        pic: |v, t, p| {
            p.rect(10.0, 92.0, 30.0, 26.0, "side", "ink");
            p.line(120.0, 70.0, 120.0, 140.0, "mut", 3.0);
            p.text(120.0, 158.0, 'm', "mut", "Graphite");
            p.dots((0..6).map(|i| (42.0 + (t * 90.0 + i as f64 * 13.0).rem_euclid(78.0), 105.0)), 2.2, "blue");
            let (cx, cy) = (272.0, 105.0);
            p.circ(cx, cy, 84.0, "#0c0c0c", "ink");
            p.circ(cx, cy, 5.0, "#7dff9a", "none");
            for (i, w) in [(1.0, 3.4), (0.0, 2.4)] {
                let r = ring(&[v[0], i]) / 2.0 * 1000.0 * 1.9;
                let on = v[1] == i;
                if r < 84.0 { let _ = write!(p.svg, "<circle cx=\"{cx}\" cy=\"{cy}\" r=\"{r:.1}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{w}\" opacity=\"{}\"/>", if on { "#b6ffc6" } else { "#3fae5b" }, if on { 1.0 } else { 0.7 }); }
                if on { p.path([(120.0, 105.0), (cx, cy - r)], "line", 1.0); p.path([(120.0, 105.0), (cx, cy + r)], "line", 1.0) }
            }
            p.text(272.0, 206.0, 'm', "mut", "The screen, face on");
            p.out("De Broglie wavelength", with(broglie(v[0]), "m"));
            p.out("Electron speed", with((2.0 * E * v[0] * 1000.0 / ME).sqrt(), "m s⁻¹"));
        },
        cols: &[Col("Accelerating pd", "kV", 0.0, 2), Col("Ring diameter", "mm", 0.012, 1)],
        read: |v, _| Ok(vec![v[0], ring(v) * 1000.0]),
        vary: Some(0),
        graph: Some(Graph { x: (r"$\frac{1}{\sqrt{V}}$ / V$^{-\frac{1}{2}}$", |r, _| 1.0 / (r[0] * 1000.0).sqrt()), y: ("Ring diameter / m", |r, _| r[1] / 1000.0), fit: Some(|m, _, v| vec![res("Spacing of the carbon atoms’ layers", 2.0 * 0.135 * PLANCK / (2.0 * ME * E).sqrt() / m, "m", [0.123e-9, 0.213e-9][v[1] as usize])]) }),
        steps: &["Raise the pd and watch the rings shrink.", r"$\lambda = \frac{h}{p}$ and $p = \sqrt{2meV}$, so faster electrons have a shorter wavelength and diffract less."],
        asks: &[
            ("What does this show about electrons?", "They have wave properties, as diffraction is something only waves do. Their deflection by a magnetic field shows particle properties, so they have wave–particle duality."),
            ("Why do the rings get smaller at a higher pd?", "The electrons have more momentum, so a shorter de Broglie wavelength, and so they diffract through smaller angles."),
        ],
    },
    Lab {
        id: "levels", topic: "p.quant", name: "Energy levels of hydrogen", rp: 0,
        about: "Drop an electron from one level to another and see the photon that’s given out.",
        set: &[s("From level", "", 2.0, 6.0, 1.0, 3.0), s("To level", "", 1.0, 5.0, 1.0, 2.0)],
        run: ON,
        pic: |v, t, p| {
            let (a, b) = (v[0].round(), v[1].round());
            let e = |n: f64| -13.6 / (n * n);
            let y = |n: f64| 22.0 + [0.0, 172.0, 96.0, 62.0, 38.0, 19.0, 4.0][n as usize];
            for n in 1..=6 {
                let n = n as f64;
                p.line(70.0, y(n), 220.0, y(n), "ink", 1.6);
                p.text(64.0, y(n) + 4.0, 'r', "mut", &format!("n = {n}"));
                p.text(226.0, y(n) + 4.0, 'l', "mut", &format!("{} eV", num(e(n))));
            }
            if a > b {
                let ev = e(a) - e(b);
                let nm = PLANCK * C / (ev * E) * 1e9;
                let f = (t * 0.6).fract();
                let q = ((f - 0.2) * 5.0).clamp(0.0, 1.0);
                p.arrow(130.0, y(a), 130.0, y(b), "a");
                p.circ(130.0, y(a) + (y(b) - y(a)) * q, 5.0, "blue", "ink");
                if f > 0.4 {
                    let x = 145.0 + (f - 0.4) * 300.0;
                    let m = (y(a) + y(b)) / 2.0;
                    p.path((0..=24).map(|j| (x + j as f64 * 1.5, m + 5.0 * (j as f64 * 0.9).sin())).filter(|q| q.0 < 358.0), &colour(nm), 2.5);
                }
                p.out("Photon energy", format!("{} eV, or {} J", num(ev), num(ev * E)));
                p.out("Wavelength", fixed(nm, 0, "nm"));
                p.out("Kind of light", if nm < 380.0 { "Ultraviolet" } else if nm > 750.0 { "Infrared" } else { "Visible" }.into());
            } else {
                p.out("Nothing is given out", "The electron must drop to a lower level".into());
            }
        },
        cols: &[], read: NONE, vary: None, graph: None,
        steps: &["Work out the photon’s energy from the two levels before you read it.", r"Turn it into joules, then use $\lambda = \frac{hc}{E}$.", "Find every drop that gives visible light. They all end at the same level."],
        asks: &[
            ("Why does a gas give a line spectrum and not a continuous one?", "Electrons can only have certain energies, so photons are only given out with energies equal to the differences between levels. Each gives one wavelength."),
            ("How do the lines in an absorption spectrum form?", "Photons whose energy exactly matches a difference between levels are absorbed. They’re given out again in all directions, so those wavelengths look dark."),
        ],
    },
    Lab {
        id: "quarks", topic: "p.part", name: "Build a hadron", rp: 0,
        about: "Put quarks and antiquarks together and see which particles are allowed.",
        set: &[c("First", &["u", "d", "s", "ū", "d̄", "s̄"]), c("Second", &["u", "d", "s", "ū", "d̄", "s̄"]), c("Third", &["u", "d", "s", "ū", "d̄", "s̄", "None"])],
        run: ON,
        pic: |v, t, p| {
            let name = hadron(v);
            let q: Vec<usize> = v.iter().map(|x| *x as usize).filter(|x| *x < 6).collect();
            p.circ(120.0, 100.0, 78.0, "side", if name == "Not allowed" { "red" } else { "ink" });
            for (i, k) in q.iter().enumerate() {
                let a = t * 0.5 + i as f64 * 2.0 * PI / q.len() as f64;
                let (x, y) = (120.0 + 40.0 * a.cos(), 100.0 + 40.0 * a.sin());
                p.circ(x, y, 22.0, ["blue", "org", "green"][k % 3], "ink");
                p.text(x, y + 5.0, 'm', "card", ["u", "d", "s", "ū", "d̄", "s̄"][*k]);
            }
            let (c, b, s) = quarks(v);
            let third = |n: i32| if n % 3 == 0 { (n / 3).to_string() } else { format!("{n}/3") }.replace('-', "−");
            for (i, (n, x)) in [("Charge", third(c)), ("Baryon number", third(b)), ("Strangeness", s.to_string().replace('-', "−"))].into_iter().enumerate() {
                p.text(222.0, 70.0 + i as f64 * 34.0, 'l', "mut", n);
                p.text(350.0, 70.0 + i as f64 * 34.0, 'r', "ink", &x);
            }
            p.text(120.0, 204.0, 'm', if name == "Not allowed" { "red" } else { "ink" }, name);
        },
        cols: &[], read: NONE, vary: None, graph: None,
        steps: &["Make a proton, then a neutron. What changes in beta-minus decay?", "Choose None for the third to make mesons: a quark and an antiquark.", "Find all the ways to get a pion with no charge."],
        asks: &[
            ("What are the only two kinds of hadron you need to know?", "Baryons, made of three quarks (or three antiquarks), and mesons, made of a quark and an antiquark."),
            ("Which baryon is stable?", "Only the proton. All the others eventually decay into it."),
        ],
    },
    Lab {
        id: "gamma", topic: "p.nuc", name: "Gamma rays and the inverse-square law", rp: 12,
        about: "Move a Geiger tube away from a gamma source and record the count rate. The source sits a little way back inside its holder.",
        set: &[s("Distance from the holder", "cm", 5.0, 50.0, 2.5, 20.0), s("Strength of the source", "", 5.0, 40.0, 5.0, 20.0)],
        run: ON,
        pic: |v, t, p| {
            let x = 70.0 + v[0] * 4.0;
            p.rect(20.0, 80.0, 50.0, 40.0, "side", "ink");
            p.circ(58.0, 100.0, 4.0, "red", "ink");
            p.rect(x, 88.0, 60.0, 24.0, "a", "ink");
            p.rect(60.0, 132.0, 220.0, 10.0, "side", "mut");
            for i in 0..=5 { let q = 70.0 + i as f64 * 40.0; p.line(q, 132.0, q, 142.0, "ink", 1.0); p.text(q, 156.0, 'm', "mut", &format!("{}", i * 10)) }
            p.dots((0..46).map(|i| {
                let a = (i as f64 * 2.39996).rem_euclid(2.0 * PI);
                let d = (t * 90.0 + i as f64 * 47.0).rem_euclid(300.0);
                (58.0 + d * a.cos(), 100.0 + d * a.sin())
            }).filter(|q| q.0 > 0.0 && q.0 < x && (4.0..210.0).contains(&q.1)), 1.5, "red");
            p.text(20.0, 200.0, 'l', "mut", "Distance in cm. Background: 0.5 counts a second");
            p.out("Corrected count rate", with(count(v) - 0.5, "s⁻¹"));
        },
        cols: &[Col("Distance", "cm", 0.002, 1), Col("Count rate", "s⁻¹", 0.015, 2)],
        read: |v, _| Ok(vec![v[0], count(v)]),
        vary: Some(0),
        graph: Some(Graph { x: ("Distance / cm", |r, _| r[0]), y: (r"$\frac{1}{\sqrt{C}}$, with background taken off / s$^{\frac{1}{2}}$", |r, _| 1.0 / (r[1] - 0.5).sqrt()), fit: Some(|m, c, _| vec![res("How far back the source is (intercept ÷ gradient)", c / m, "cm", 1.5)]) }),
        steps: &["Take the background rate off every reading.", r"$C = \frac{k}{(d + e)^2}$, so $\frac{1}{\sqrt{C}}$ against $d$ is a straight line, where $e$ is how far back the source really is.", "Double the distance from the source itself and check the rate drops to a quarter."],
        asks: &[
            ("Why does gamma follow an inverse-square law?", "It spreads out evenly in all directions and air hardly absorbs it, so the same photons are spread over a sphere whose area grows with the square of the distance."),
            ("Name two safety precautions.", "Handle the source with long tongs, pointing it away from people. Keep it in its lead-lined box when it isn’t in use, and use it for as short a time as you can."),
        ],
    },
    Lab {
        id: "decay", topic: "p.nuc", name: "Radioactive decay", rp: 0,
        about: "Every nucleus has the same chance of decaying each second, but no one can say which will be next.",
        set: &[s("Half-life", "s", 2.0, 10.0, 0.5, 5.0), s("Nuclei at the start", "", 100.0, 400.0, 50.0, 300.0)],
        run: |v| 5.0 * v[0],
        pic: |v, t, p| {
            let n = v[1] as usize;
            let at = |i: usize| { let j = i * 173 % 401 % n.max(1); let j = if n == 400 { i * 173 % 400 } else { j }; (14.0 + (j % 20) as f64 * 7.6, 16.0 + (j / 20) as f64 * 9.4) };
            p.dots((0..n).filter(|i| life(*i, v) <= t).map(at), 2.0, "line");
            p.dots((0..n).filter(|i| life(*i, v) > t).map(at), 3.0, "a");
            p.dots((0..n).filter(|i| (0.0..0.25).contains(&(t - life(*i, v)))).map(at), 5.0, "org");
            p.axes(190.0, 16.0, 155.0, 160.0, "Time", "Left");
            let end = 5.0 * v[0];
            let k = |x: f64, m: f64| (190.0 + x / end * 150.0, 176.0 - m / n as f64 * 140.0);
            p.path((0..=50).map(|i| { let x = end * i as f64 / 50.0; k(x, n as f64 * 0.5f64.powf(x / v[0])) }), "line", 1.5);
            p.path((0..=50).map(|i| { let x = t * i as f64 / 50.0; k(x, left(v, x) as f64) }), "a", 2.2);
            p.out("Time", fixed(t, 1, "s"));
            p.out("Nuclei left", left(v, t).to_string());
            p.out("Activity, λN", with(2f64.ln() / v[0] * left(v, t) as f64, "s⁻¹"));
        },
        cols: &[Col("Time", "s", 0.0, 1), Col("Nuclei left", "", 0.0, 0)],
        read: |v, t| Ok(vec![t, left(v, t) as f64]),
        vary: None,
        graph: Some(Graph { x: ("Time / s", |r, _| r[0]), y: (r"$\ln N$", |r, _| r[1].ln()), fit: Some(|m, _, v| vec![res("Decay constant (minus the gradient)", -m, "s⁻¹", 2f64.ln() / v[0]), res("Half-life", -(2f64.ln()) / m, "s", v[0])]) }),
        steps: &["Press play and take readings as it runs.", r"$N = N_0 e^{-\lambda t}$, so $\ln N$ against time has gradient $-\lambda$.", "Compare 100 nuclei with 400. With more, the line is closer to the smooth curve."],
        asks: &[
            ("What does it mean that decay is random and spontaneous?", "Random: you can’t predict which nucleus will decay next, or when. Spontaneous: nothing outside, such as temperature or pressure, affects it."),
            ("How are half-life and the decay constant linked?", r"$T_{1/2} = \frac{\ln 2}{\lambda}$, where $\lambda$ is the chance of a nucleus decaying per unit time."),
        ],
    },
    Lab {
        id: "absorb", topic: "p.nuc", name: "Absorbing alpha, beta and gamma", rp: 0,
        about: "Put paper, aluminium or lead between a source and a Geiger tube.",
        set: &[s("Thickness", "mm", 0.0, 30.0, 0.5, 5.0), c("Radiation", &["Alpha", "Beta", "Gamma"]), c("Absorber", &["Paper", "Aluminium", "Lead"])],
        run: ON,
        pic: |v, t, p| {
            let share = through(v) / 400.0;
            let w = v[0] * 3.0;
            p.rect(16.0, 80.0, 36.0, 40.0, "side", "ink");
            p.text(34.0, 104.0, 'm', "ink", ["α", "β", "γ"][v[1] as usize]);
            p.rect(130.0, 40.0, w, 120.0, ["#e9dfc4", "#a9b4bf", "#5b6270"][v[2] as usize], "ink");
            p.rect(270.0, 86.0, 70.0, 28.0, "a", "ink");
            for i in 0..24 {
                let u = (i as f64 * 0.618034).fract();
                // where each one stops: spread so the right share gets through
                let stop = if u < share { 270.0 } else { let d = (u - share) / (1.0 - share).max(1e-9); 130.0 + w * d.powf(if share > 0.3 { 1.0 } else { 3.0 }) };
                let x = 54.0 + (t * 110.0 + i as f64 * 37.0).rem_euclid(216.0);
                let y = 90.0 + (i * 7 % 21) as f64;
                if x < stop || stop > 269.0 { p.circ(x, y, if v[1] == 0.0 { 3.4 } else { 2.0 }, ["red", "blue", "green"][v[1] as usize], "none") }
            }
            p.meter(305.0, 148.0, "Count rate", &fixed(through(v), 0, "s⁻¹"));
            p.out("Gets through", format!("{:.1}%", share * 100.0));
        },
        cols: &[Col("Thickness", "mm", 0.0, 1), Col("Count rate", "s⁻¹", 0.012, 1)],
        read: |v, _| Ok(vec![v[0], through(v)]),
        vary: Some(0),
        graph: Some(Graph { x: ("Thickness / mm", |r, _| r[0]), y: (r"$\ln C$", |r, _| if r[1] > 0.5 { r[1].ln() } else { f64::NAN }), fit: Some(|m, _, v| if v[1] == 2.0 { vec![res("Thickness that halves it", -(2f64.ln()) / m, "mm", HALF[2][v[2] as usize])] } else { vec![] }) }),
        steps: &["Find what stops each kind.", "For gamma, plot the logarithm of the count rate against thickness. The line shows it keeps halving and never quite stops.", "Background has already been taken off."],
        asks: &[
            ("What stops alpha, beta and gamma?", "Alpha: a sheet of paper, or a few centimetres of air. Beta: a few millimetres of aluminium. Gamma: nothing completely, but several centimetres of lead reduce it a lot."),
            ("Which would you use to check the thickness of aluminium foil?", "Beta. Some of it gets through, and the amount changes with thickness. Alpha would all be stopped, and nearly all gamma would pass through."),
        ],
    },
    Lab {
        id: "rutherford", topic: "p.nuc", name: "Rutherford scattering", rp: 0,
        about: "Fire alpha particles at a nucleus. Most pass almost straight by, but a few that come very close bounce back.",
        set: &[s("Aim, off centre by", "fm", 2.0, 100.0, 2.0, 20.0), s("Alpha energy", "MeV", 3.0, 8.0, 0.5, 5.0), c("Nucleus", &["Gold", "Silver", "Aluminium"])],
        run: |_| 4.0,
        pic: |v, t, p| {
            let z = [79.0, 47.0, 13.0][v[2] as usize];
            let d = 1.44 * 2.0 * z / v[1];
            let path = |b: f64| {
                // lengths in fm and speed 1 at a distance, so the acceleration is d/2 over r squared
                let (mut x, mut y, mut vx, mut vy) = (-190.0, b, 1.0, 0.0);
                let mut out = vec![(x, y)];
                for i in 0..3000 {
                    let r2: f64 = x * x + y * y;
                    let r = r2.sqrt();
                    let dt = (r * 0.02).min(1.0);
                    let a = d / 2.0 / r2 / r;
                    vx += a * x * dt; vy += a * y * dt;
                    x += vx * dt; y += vy * dt;
                    if i % 3 == 0 { out.push((x, y)) }
                    if x.abs() > 200.0 || y.abs() > 118.0 { break }
                }
                out
            };
            let at = |q: &(f64, f64)| (180.0 + q.0 * 0.95, 110.0 - q.1 * 0.95);
            for b in [-60.0, -30.0, -10.0, 45.0, 80.0] { p.path(path(b).iter().step_by(3).map(at), "line", 1.2) }
            let own = path(v[0]);
            let i = ((t / 4.0 * (own.len() - 1) as f64) as usize).min(own.len() - 1);
            p.path(own.iter().step_by(2).map(at), "mut", 1.2);
            p.path(own[..=i].iter().step_by(2).chain([&own[i]]).map(at), "red", 2.4);
            p.circ(180.0, 110.0, 5.0, "org", "ink");
            let q = at(&own[i]);
            p.circ(q.0, q.1, 4.0, "red", "ink");
            p.text(8.0, 212.0, 'l', "mut", "1 fm is 10⁻¹⁵ m. The nucleus isn’t to scale");
            p.out("Angle it turns through", fixed(2.0 * (d / 2.0 / v[0]).atan().to_degrees(), 1, "°"));
            p.out("Closest it could get, head on", fixed(d, 1, "fm"));
        },
        cols: &[Col("Aim off centre", "fm", 0.0, 0), Col("Angle turned", "°", 0.012, 1)],
        read: |v, _| { let d = 1.44 * 2.0 * [79.0, 47.0, 13.0][v[2] as usize] / v[1]; Ok(vec![v[0], 2.0 * (d / 2.0 / v[0]).atan().to_degrees()]) },
        vary: Some(0),
        graph: Some(Graph { x: (r"$1 \div \tan(\text{half the angle})$", |r, _| 1.0 / (r[1] / 2.0).to_radians().tan()), y: ("Aim off centre / fm", |r, _| r[0]), fit: Some(|m, _, v| vec![res("Closest approach (twice the gradient)", 2.0 * m, "fm", 1.44 * 2.0 * [79.0, 47.0, 13.0][v[2] as usize] / v[1])]) }),
        steps: &["Aim closer and closer to the middle and watch the angle grow.", "Raise the energy. The particle gets closer and turns less.", "You don’t need the graph’s formula for the exam, but you do need the closest approach: all the kinetic energy becomes electric potential energy."],
        asks: &[
            ("What did each result show?", "Most went straight through, so the atom is mostly empty space. Some were deflected, so the nucleus is positively charged. Very few came straight back, so nearly all the mass is in something tiny."),
            ("How do you estimate the size of a nucleus from this?", r"Set the starting kinetic energy equal to $\frac{Qq}{4\pi\varepsilon_0 r}$ and solve for $r$. It’s an upper limit, as the alpha particle doesn’t quite reach the surface."),
        ],
    },
];
