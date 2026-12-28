//! Waves and light.
use super::*;

fn fringe(v: &[f64]) -> f64 {
    v[0] * 1e-9 * v[2] / (v[1] * 1e-3)
}
fn sinc2(x: f64) -> f64 {
    if x.abs() < 1e-6 { 1.0 } else { (x.sin() / x).powi(2) }
}
fn bend(v: &[f64]) -> Option<f64> {
    let k = if v[2] == 0.0 { 1.0 / v[1] } else { v[1] };
    let s = v[0].to_radians().sin() * k;
    (s <= 1.0).then(|| s.asin().to_degrees())
}
const LINES: [f64; 4] = [100.0, 300.0, 500.0, 600.0];

/// A strip of screen `w` mm either side of the middle, lit by a function of the distance in mm.
fn screen(p: &mut Pic, y: f64, h: f64, w: f64, nm: f64, light: impl Fn(f64) -> f64) {
    p.rect(10.0, y, 340.0, h, "#0c0c0c", "mut");
    let col = colour(nm);
    for i in 0..170 {
        let l = light((i as f64 - 84.5) / 85.0 * w);
        if l > 0.02 { p.glow(10.0 + i as f64 * 2.0, y, 2.1, h, &col, l) }
    }
    let k = tick(2.0 * w);
    let n = (w / k) as i64;
    for i in -n..=n {
        let x = 180.0 + i as f64 * k / w * 170.0;
        p.line(x, y + h, x, y + h + 5.0, "mut", 1.0);
        p.text(x.clamp(18.0, 340.0), y + h + 17.0, 'm', "mut", &format!("{}", (i as f64 * k * 100.0).round() / 100.0).replace('-', "−"));
    }
}

pub const LABS: &[Lab] = &[
    Lab {
        id: "string", topic: "p.wave", name: "Stationary waves on a string", rp: 1,
        about: "A vibration generator shakes a stretched string. At certain frequencies the waves fit exactly, and a stationary wave appears.",
        set: &[s("Length", "m", 0.4, 1.2, 0.05, 0.8), s("Tension", "N", 1.0, 20.0, 0.5, 5.0), s("Mass per metre", "g m⁻¹", 0.5, 4.0, 0.1, 1.0), s("Harmonic", "", 1.0, 5.0, 1.0, 1.0)],
        run: ON,
        pic: |v, t, p| {
            let (n, w) = (v[3].round(), v[0] * 250.0);
            let f = n / 2.0 / v[0] * (v[1] / (v[2] / 1000.0)).sqrt();
            let y = |i: usize, a: f64| (30.0 + w * i as f64 / 80.0, 90.0 - a * 34.0 * (n * PI * i as f64 / 80.0).sin());
            for a in [1.0, -1.0] { p.path((0..=80).map(|i| y(i, a)), "line", 1.2) }
            p.path((0..=80).map(|i| y(i, (t * 7.0).cos())), "a", 2.5);
            p.rect(12.0, 82.0, 18.0, 40.0, "side", "ink");
            p.circ(30.0 + w + 6.0, 96.0, 6.0, "side", "ink");
            p.line(36.0 + w + 6.0, 96.0, 42.0 + w, 140.0, "ink", 1.2);
            p.rect(34.0 + w, 140.0, 16.0, 10.0 + v[1], "org", "ink");
            for i in 0..=n as usize { p.circ(30.0 + w * i as f64 / n, 90.0, 3.0, "red", "none") }
            p.text(30.0, 190.0, 'l', "red", "Red dots: nodes");
            p.text(30.0, 206.0, 'l', "mut", "Shown much slower than real life");
            p.out("Frequency", fixed(f, 1, "Hz"));
            p.out("Wavelength", with(2.0 * v[0] / n, "m"));
            p.out("Wave speed", with(f * 2.0 * v[0] / n, "m s⁻¹"));
        },
        cols: &[Col("Length", "m", 0.0015, 3), Col("Frequency", "Hz", 0.01, 1)],
        read: |v, _| Ok(vec![v[0], v[3].round() / 2.0 / v[0] * (v[1] / (v[2] / 1000.0)).sqrt()]),
        vary: Some(0),
        graph: Some(Graph { x: ("1 ÷ length / m⁻¹", |r, _| 1.0 / r[0]), y: ("Frequency / Hz", |r, _| r[1]), fit: Some(|m, _, v| vec![res("Wave speed on the string", 2.0 * m / v[3].round(), "m s⁻¹", (v[1] / (v[2] / 1000.0)).sqrt())]) }),
        steps: &["Keep the tension and string the same, and find the frequency of the first harmonic at several lengths.", r"$f = \frac{1}{2l}\sqrt{\frac{T}{\mu}}$, so frequency against $\frac{1}{l}$ is a straight line through the origin.", "Then try changing the tension or the string. Double the frequency needs four times the tension."],
        asks: &[
            ("How does a stationary wave form?", "Two waves with the same frequency and similar amplitude travel in opposite directions and superpose. Where they’re always in antiphase there’s a node, and where they’re in phase there’s an antinode."),
            ("How do you make sure you’ve found the right frequency?", "Adjust it until the amplitude is greatest, coming from above and from below, and take the mean. You can also check the length across several loops."),
        ],
    },
    Lab {
        id: "slits", topic: "p.wave", name: "Young’s double slits", rp: 2,
        about: "Laser light passes through two narrow slits and makes evenly spaced fringes on a screen.",
        set: &[s("Wavelength", "nm", 400.0, 700.0, 5.0, 635.0), s("Slit separation", "mm", 0.2, 1.0, 0.05, 0.4), s("Distance to screen", "m", 0.5, 3.0, 0.1, 2.0)],
        run: STILL,
        pic: |v, _, p| {
            let (w, col) = (fringe(v) * 1000.0, colour(v[0]));
            let far = 110.0 + v[2] * 70.0;
            p.rect(8.0, 48.0, 42.0, 16.0, "side", "ink");
            p.line(50.0, 56.0, 96.0, 56.0, &col, 3.0);
            p.line(98.0, 20.0, 98.0, 92.0, "ink", 3.0);
            for y in [52.0, 60.0] { p.line(98.0, y - 1.5, 98.0, y + 1.5, &col, 4.0); for a in [-28.0, 0.0, 28.0] { p.line(98.0, y, far, 56.0 + a, &col, 0.7) } }
            p.line(far, 16.0, far, 96.0, "ink", 3.0);
            p.arrow(100.0, 106.0, far, 106.0, "mut");
            p.text((98.0 + far) / 2.0, 120.0, 'm', "ink", &format!("{:.1} m", v[2]));
            p.text(10.0, 142.0, 'l', "mut", "On the screen, in mm");
            screen(p, 150.0, 34.0, 20.0, v[0], |x| (PI * x / w).cos().powi(2) * sinc2(x / w * PI / 6.0));
            p.out("Fringe spacing", fixed(w, 2, "mm"));
        },
        cols: &[Col("Distance to screen", "m", 0.002, 3), Col("Fringe spacing", "mm", 0.012, 2)],
        read: |v, _| Ok(vec![v[2], fringe(v) * 1000.0]),
        vary: Some(2),
        graph: Some(Graph { x: ("Distance / m", |r, _| r[0]), y: ("Fringe spacing / m", |r, _| r[1] / 1000.0), fit: Some(|m, _, v| vec![res(r"Wavelength (gradient × $s$)", m * v[1] * 1e-3, "m", v[0] * 1e-9)]) }),
        steps: &["Measure across ten fringes and divide by ten. The readings here do that for you.", r"$w = \frac{\lambda D}{s}$, so fringe spacing against $D$ has gradient $\frac{\lambda}{s}$.", "Change the colour. Longer wavelengths spread out more."],
        asks: &[
            ("Why measure across many fringes?", "The uncertainty of the ruler is shared between them all, so the percentage uncertainty in one spacing is much smaller."),
            ("Why does the light need to be coherent?", "Coherent light has the same frequency and a constant phase difference. Without that, the bright and dark fringes would keep moving and you’d see even light."),
            ("Give one safety precaution with a laser.", "Never look along the beam or let it reflect off something shiny. Work in a room with the lights on, so your pupils stay small, and put up a warning sign."),
        ],
    },
    Lab {
        id: "grating", topic: "p.wave", name: "The diffraction grating", rp: 2,
        about: "A grating with hundreds of slits per millimetre sends light out at a few sharp angles, called orders.",
        set: &[s("Order measured", "", 1.0, 5.0, 1.0, 1.0), s("Wavelength", "nm", 400.0, 700.0, 5.0, 635.0), c("Lines per mm", &["100", "300", "500", "600"])],
        run: STILL,
        pic: |v, _, p| {
            let d = 1e-3 / LINES[v[2] as usize];
            let col = colour(v[1]);
            let pick = v[0].round() as i64;
            p.line(10.0, 110.0, 80.0, 110.0, &col, 4.0);
            p.line(84.0, 60.0, 84.0, 160.0, "ink", 4.0);
            p.text(84.0, 178.0, 'm', "mut", "Grating");
            let top = (d / (v[1] * 1e-9)).floor() as i64;
            for n in -top..=top {
                let a = (n as f64 * v[1] * 1e-9 / d).asin();
                let r = (230.0 / a.cos()).min(98.0 / a.sin().abs().max(1e-3)).min(230.0);
                p.line(84.0, 110.0, 84.0 + r * a.cos(), 110.0 - r * a.sin(), &col, if n == pick { 4.0 } else { 1.6 });
                if n.abs() <= 3 && a.abs() < 0.95 || n == pick { p.text((92.0 + r * a.cos()).min(346.0), (114.0 - r * a.sin()).clamp(12.0, 214.0), 'l', if n == pick { "ink" } else { "mut" }, &n.abs().to_string()) }
            }
            p.out("Highest order", top.to_string());
            if pick <= top { p.out("Angle of this order", fixed((pick as f64 * v[1] * 1e-9 / d).asin().to_degrees(), 1, "°")) }
        },
        cols: &[Col("Order", "", 0.0, 0), Col("Angle", "°", 0.006, 1)],
        read: |v, _| {
            let s = v[0].round() * v[1] * 1e-9 * LINES[v[2] as usize] * 1e3;
            if s > 1.0 { Err("That order doesn’t exist: its sine would be more than 1") } else { Ok(vec![v[0].round(), s.asin().to_degrees()]) }
        },
        vary: Some(0),
        graph: Some(Graph { x: ("Order", |r, _| r[0]), y: (r"$\sin\theta$", |r, _| r[1].to_radians().sin()), fit: Some(|m, _, v| vec![res(r"Wavelength (gradient × $d$)", m * 1e-3 / LINES[v[2] as usize], "m", v[1] * 1e-9)]) }),
        steps: &["Measure the angle of each order. Measuring between the two beams on either side and halving it is more accurate.", r"$d \sin\theta = n\lambda$, so $\sin\theta$ against $n$ has gradient $\frac{\lambda}{d}$. With only one or two orders there aren’t enough points, so start with 100 or 300 lines per mm.", "Find the highest order that exists for each grating before you check it."],
        asks: &[
            ("How do you find the highest order?", r"$\sin\theta$ can’t be more than 1, so $n \le \frac{d}{\lambda}$. Work that out and always round down."),
            ("What would white light do?", "The middle is white. Each other order is a spectrum, with violet nearest the middle because it has the shortest wavelength."),
        ],
    },
    Lab {
        id: "single", topic: "p.wave", name: "Single slit diffraction", rp: 0,
        about: "Light spreads out as it passes through a narrow slit, making a wide bright middle with dimmer fringes beside it.",
        set: &[s("Slit width", "µm", 40.0, 200.0, 5.0, 80.0), s("Wavelength", "nm", 400.0, 700.0, 5.0, 635.0), s("Distance to screen", "m", 0.5, 3.0, 0.1, 2.0)],
        run: STILL,
        pic: |v, _, p| {
            let half = v[1] * 1e-9 * v[2] / (v[0] * 1e-6) * 1000.0;
            let light = |x: f64| sinc2(PI * x / half);
            p.axes(10.0, 14.0, 340.0, 110.0, "", "Intensity");
            p.path((0..=170).map(|i| { let x = (i as f64 - 85.0) / 85.0 * 60.0; (10.0 + i as f64 * 2.0, 124.0 - 100.0 * light(x)) }), "a", 2.0);
            p.text(10.0, 146.0, 'l', "mut", "On the screen, in mm");
            screen(p, 152.0, 32.0, 60.0, v[1], |x| light(x).powf(0.6));
            p.out("Width of the middle", fixed(2.0 * half, 1, "mm"));
        },
        cols: &[Col("Slit width", "µm", 0.0, 0), Col("Width of the middle", "mm", 0.015, 1)],
        read: |v, _| Ok(vec![v[0], 2.0 * v[1] * 1e-9 * v[2] / (v[0] * 1e-6) * 1000.0]),
        vary: Some(0),
        graph: Some(Graph { x: ("1 ÷ slit width / m⁻¹", |r, _| 1e6 / r[0]), y: ("Width of the middle / m", |r, _| r[1] / 1000.0), fit: Some(|m, _, v| vec![res(r"Wavelength (gradient ÷ $2D$)", m / 2.0 / v[2], "m", v[1] * 1e-9)]) }),
        steps: &["Make the slit narrower and watch the pattern spread out.", "Compare red with blue at the same width.", "The middle is twice as wide as the other fringes, and much brighter."],
        asks: &[
            ("What happens to the middle when the slit is made narrower?", "It gets wider and dimmer. The light spreads more, and less of it gets through."),
            ("How does this change a real double-slit pattern?", "Each slit has its own single-slit pattern, so the double-slit fringes get dimmer away from the middle, and some go missing."),
        ],
    },
    Lab {
        id: "refract", topic: "p.wave", name: "Refraction and total internal reflection", rp: 0,
        about: "Shine a ray at the edge of a clear block, from either side.",
        set: &[s("Angle of incidence", "°", 0.0, 85.0, 1.0, 40.0), s("Refractive index", "", 1.3, 2.4, 0.01, 1.5), c("The ray goes", &["Into the block", "Out of the block"])],
        run: STILL,
        pic: |v, _, p| {
            let (cx, cy, l) = (180.0, 110.0, 100.0);
            let (i, out) = (v[0].to_radians(), v[2] == 1.0);
            if out { p.rect(0.0, 0.0, W, cy, "side", "none") } else { p.rect(0.0, cy, W, H - cy, "side", "none") }
            p.line(0.0, cy, W, cy, "mut", 1.5);
            p.dash(cx, 6.0, cx, 214.0, "mut");
            p.text(6.0, 16.0, 'l', "mut", if out { "Block" } else { "Air" });
            p.text(6.0, 212.0, 'l', "mut", if out { "Air" } else { "Block" });
            p.arrow(cx - l * i.sin(), cy - l * i.cos(), cx, cy, "red");
            match bend(v) {
                Some(r) => {
                    let a = r.to_radians();
                    p.arrow(cx, cy, cx + l * a.sin(), cy + l * a.cos(), "red");
                    p.path([(cx, cy), (cx + l * 0.8 * i.sin(), cy - l * 0.8 * i.cos())], "line", 1.2);
                    p.out("Angle of refraction", fixed(r, 1, "°"));
                }
                None => { p.arrow(cx, cy, cx + l * i.sin(), cy - l * i.cos(), "red"); p.text(cx, 180.0, 'm', "ink", "Total internal reflection") }
            }
            p.out("Critical angle", fixed((1.0 / v[1]).asin().to_degrees(), 1, "°"));
            p.out("Speed in the block", with(C / v[1], "m s⁻¹"));
        },
        cols: &[Col("Angle of incidence", "°", 0.0, 0), Col("Angle of refraction", "°", 0.012, 1)],
        read: |v, _| bend(v).map(|r| vec![v[0], r]).ok_or("There’s no refracted ray: it’s all reflected"),
        vary: Some(0),
        graph: Some(Graph { x: ("Sine of the angle in air", |r, v| r[if v[2] == 0.0 { 0 } else { 1 }].to_radians().sin()), y: ("Sine of the angle in the block", |r, v| r[if v[2] == 0.0 { 1 } else { 0 }].to_radians().sin()), fit: Some(|m, _, v| vec![res("Refractive index (1 over the gradient)", 1.0 / m, "", v[1])]) }),
        steps: &["Send the ray in at several angles and record the angle it bends to.", "Send it out of the block, and increase the angle until it stops getting through. That’s the critical angle."],
        asks: &[
            ("What two things are needed for total internal reflection?", "The light must be going from a higher refractive index to a lower one, and the angle of incidence must be greater than the critical angle."),
            ("Why does an optical fibre have cladding?", "Its refractive index is lower than the core’s, so light is totally internally reflected. It also protects the core from scratches and stops light crossing into fibres that touch."),
        ],
    },
    Lab {
        id: "phase", topic: "p.wave", name: "Phase along a wave", rp: 0,
        about: "Follow two points on a travelling wave and see how far out of step they are.",
        set: &[s("Distance between the points", "m", 0.0, 3.0, 0.05, 0.5), s("Wavelength", "m", 0.5, 3.0, 0.1, 2.0), s("Frequency", "Hz", 0.2, 1.5, 0.1, 0.5), s("Amplitude", "cm", 1.0, 5.0, 0.5, 3.0)],
        run: ON,
        pic: |v, t, p| {
            let y = |x: f64| 90.0 - v[3] * 12.0 * (2.0 * PI * (v[2] * t - x / v[1])).sin();
            p.line(10.0, 90.0, 350.0, 90.0, "line", 1.0);
            p.path((0..=170).map(|i| (10.0 + i as f64 * 2.0, y(i as f64 * 2.0 / 95.0))), "a", 2.0);
            for (x, col) in [(0.3, "blue"), (0.3 + v[0], "org")] { p.circ(10.0 + x * 95.0, y(x), 6.0, col, "ink"); p.dash(10.0 + x * 95.0, 30.0, 10.0 + x * 95.0, 150.0, col) }
            let turn = (v[0] / v[1]).fract();
            for (i, (x, col)) in [(0.3, "blue"), (0.3 + v[0], "org")].into_iter().enumerate() {
                let a = 2.0 * PI * (v[2] * t - x / v[1]);
                p.circ(60.0, 185.0, 26.0, if i == 0 { "card" } else { "none" }, "mut");
                p.arrow(60.0, 185.0, 60.0 + 26.0 * a.cos(), 185.0 - 26.0 * a.sin(), col);
            }
            p.text(100.0, 190.0, 'l', "ink", if (0.02..0.98).contains(&turn) { if (turn - 0.5).abs() < 0.02 { "In antiphase" } else { "Out of phase" } } else { "In phase" });
            p.out("Phase difference", format!("{} rad ({}°)", num(2.0 * PI * v[0] / v[1]), (360.0 * v[0] / v[1]).round()));
            p.out("Wave speed", with(v[1] * v[2], "m s⁻¹"));
        },
        cols: &[], read: NONE, vary: None, graph: None,
        steps: &["Move the second point until it moves exactly with the first. How far apart are they?", "Now find where they’re always opposite.", r"Phase difference in radians is $\frac{2\pi x}{\lambda}$."],
        asks: &[
            ("Two points are three quarters of a wavelength apart. What’s their phase difference?", r"$\frac{3}{4} \times 2\pi = \frac{3\pi}{2}$ rad, or 270°."),
            ("How is this different on a stationary wave?", "All the points between two neighbouring nodes are in phase, and points either side of a node are in antiphase. The amplitude changes along it too."),
        ],
    },
];
