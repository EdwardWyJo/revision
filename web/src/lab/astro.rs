//! The astrophysics option.
use super::*;

fn peak(t: f64) -> f64 {
    2.9e-3 / t
}
/// How bright a black body is at a wavelength in nanometres, against its own peak.
fn planck(nm: f64, t: f64) -> f64 {
    let f = |l: f64| 1.0 / (l.powi(5) * ((0.014388 / (l * t)).min(600.0).exp() - 1.0));
    f(nm * 1e-9) / f(2.898e-3 / t)
}
/// The colour a star of this temperature looks.
fn starlight(t: f64) -> &'static str {
    match t { x if x < 3700.0 => "#ff8a4c", x if x < 5000.0 => "#ffb56b", x if x < 6000.0 => "#ffe08a", x if x < 7500.0 => "#fff5d6", x if x < 11000.0 => "#e6eeff", x if x < 25000.0 => "#b9d0ff", _ => "#93b4ff" }
}
fn class(t: f64) -> (&'static str, &'static str) {
    match t {
        x if x < 3500.0 => ("M", "titanium oxide bands and neutral atoms"),
        x if x < 5000.0 => ("K", "neutral atoms"),
        x if x < 6000.0 => ("G", "ionised and neutral metals"),
        x if x < 7500.0 => ("F", "ionised metals"),
        x if x < 11000.0 => ("A", "strong hydrogen, and ionised metals"),
        x if x < 25000.0 => ("B", "helium, and hydrogen"),
        _ => ("O", "ionised and neutral helium, with weak hydrogen"),
    }
}
/// The airy pattern of a round opening, near enough: a central peak with its first zero at 1.
fn airy(x: f64) -> f64 {
    let x = x * 3.8317;
    if x.abs() < 1e-4 { return 1.0 }
    // J1 by its integral
    let n = 40;
    let j = (0..n).map(|i| { let a = PI * (i as f64 + 0.5) / n as f64; (a - x * a.sin()).cos() }).sum::<f64>() / n as f64;
    (2.0 * j / x).powi(2)
}
fn transit(v: &[f64], t: f64) -> f64 {
    // how much light is left as a dark disc crosses, in units of the star's radius
    let (r, d) = (v[0], ((t / 6.0 - 0.5) * 5.0).abs());
    if d >= 1.0 + r { return 1.0 }
    if d <= 1.0 - r { return 1.0 - r * r }
    let a = (d * d + r * r - 1.0) / (2.0 * d * r);
    let b = (d * d + 1.0 - r * r) / (2.0 * d);
    let k = ((1.0 + r - d) * (d + r - 1.0) * (d - r + 1.0) * (d + r + 1.0)).max(0.0).sqrt() / 2.0;
    1.0 - (r * r * a.clamp(-1.0, 1.0).acos() + b.clamp(-1.0, 1.0).acos() - k) / PI
}

pub const LABS: &[Lab] = &[
    Lab {
        id: "telescope", topic: "a.tel", name: "A refracting telescope", rp: 0,
        about: "Two lenses in normal adjustment: their focal points meet, and the final image is at infinity.",
        set: &[s("Objective focal length", "cm", 40.0, 150.0, 5.0, 100.0), s("Eyepiece focal length", "cm", 5.0, 40.0, 1.0, 20.0), s("Angle of the object", "°", 0.2, 2.0, 0.1, 1.0)],
        run: STILL,
        pic: |v, _, p| {
            let k = 290.0 / (v[0] + v[1]);
            let (a, f, e) = (30.0, 30.0 + v[0] * k, 30.0 + (v[0] + v[1]) * k);
            let y = 90.0;
            // angles are drawn much bigger than they are
            let h = 6.0 + v[2] * 12.0;
            p.line(0.0, y, W, y, "mut", 1.0);
            for (x, r) in [(a, 60.0), (e, 36.0)] { p.path([(x, y - r), (x + 6.0, y - r / 2.0), (x + 7.0, y), (x + 6.0, y + r / 2.0), (x, y + r), (x - 6.0, y + r / 2.0), (x - 7.0, y), (x - 6.0, y - r / 2.0), (x, y - r)], "blue", 1.6) }
            p.line(f, y - 4.0, f, y + 4.0, "ink", 1.5);
            p.arrow(f, y, f, y + h, "org");
            let slope = h / (f - a);
            let out = h / (e - f);
            for s in [-22.0, 0.0, 22.0] {
                let at_e = y + s + (y + h - y - s) / (f - a) * (e - a);
                p.path([(0.0, y + s - slope * a), (a, y + s), (f, y + h), (e, at_e)], "red", 1.3);
                p.line(e, at_e, W, at_e - out * (W - e), "red", 1.3);
            }
            p.text(a, 166.0, 'm', "mut", "Objective");
            p.text(e.min(330.0), 140.0, 'm', "mut", "Eyepiece");
            p.text(f, y + h + 14.0, 'm', "org", "Image");
            p.text(W / 2.0, 200.0, 'm', "mut", "Angles are drawn larger than life");
            p.out("Magnification", with(v[0] / v[1], ""));
            p.out("Length", fixed(v[0] + v[1], 0, "cm"));
            p.out("Angle at the eye", fixed(v[2] * v[0] / v[1], 1, "°"));
        },
        cols: &[Col("Objective focal length", "cm", 0.0, 0), Col("Magnification", "", 0.015, 2)],
        read: |v, _| Ok(vec![v[0], v[0] / v[1]]),
        vary: Some(0),
        graph: Some(Graph { x: ("Objective focal length / cm", |r, _| r[0]), y: ("Magnification", |r, _| r[1]), fit: Some(|m, _, v| vec![res("Eyepiece focal length (1 over the gradient)", 1.0 / m, "cm", v[1])]) }),
        steps: &["Follow the rays: parallel in, crossing at the shared focus, and parallel out at a bigger angle.", r"$M = \frac{f_o}{f_e}$. Find two ways to double the magnification.", "Practise sketching this. You need three rays that aren’t along the axis."],
        asks: &[
            ("Give two drawbacks of refractors compared with reflectors.", "Lenses bring different colours to slightly different focuses (chromatic aberration). Large lenses are heavy, can only be held at the edges, sag, and are hard to make without flaws."),
            ("What are the mirrors in a Cassegrain telescope?", "A large concave parabolic primary, and a small convex secondary that sends the light back through a hole in the primary."),
        ],
    },
    Lab {
        id: "resolve", topic: "a.tel", name: "Resolving two stars", rp: 0,
        about: "Light from each star spreads into a disc as it passes through the telescope. If the discs overlap too much, you only see one star.",
        set: &[s("Aperture", "m", 0.1, 5.0, 0.1, 1.0), s("Wavelength", "nm", 400.0, 700.0, 10.0, 550.0), s("Angle between the stars", "× 10⁻⁷ rad", 1.0, 40.0, 0.5, 8.0)],
        run: STILL,
        pic: |v, _, p| {
            let lim = v[1] * 1e-9 / v[0];
            let gap = v[2] * 1e-7;
            // the view always fits both stars in
            let half = (gap * 1.1).max(lim * 1.8);
            let x = |a: f64| 180.0 + a / half * 170.0;
            p.axes(10.0, 10.0, 340.0, 100.0, "Angle", "Light");
            let l = |a: f64, s: f64| airy((a - s * gap / 2.0) / lim);
            for (s, col) in [(-1.0, "blue"), (1.0, "org")] { p.path((0..=110).map(|i| { let a = (i as f64 / 55.0 - 1.0) * half; (x(a), 110.0 - 58.0 * l(a, s)) }), col, 1.2) }
            p.path((0..=110).map(|i| { let a = (i as f64 / 55.0 - 1.0) * half; (x(a), 110.0 - 48.0 * (l(a, 1.0) + l(a, -1.0))) }), "ink", 2.0);
            p.rect(10.0, 134.0, 340.0, 60.0, "#0c0c0c", "mut");
            for s in [-1.0, 1.0] { for i in (1..=10).rev() { let r = i as f64 / 10.0; let _ = write!(p.svg, "<circle cx=\"{:.1}\" cy=\"164\" r=\"{:.1}\" fill=\"{}\" opacity=\"{:.2}\"/>", x(s * gap / 2.0), (r * lim / half * 170.0).min(29.0 * r.max(0.2) * 1.0), colour(v[1]), 0.05 + 0.3 * airy(r)); } }
            p.text(180.0, 212.0, 'm', "ink", if gap >= lim * 1.001 { "Resolved: you can tell there are two" } else if gap > lim * 0.999 { "Only just resolved" } else { "Not resolved: they look like one" });
            p.out("Smallest angle it can resolve", with(lim, "rad"));
            p.out("Collecting power against the eye (8 mm)", format!("{} times", num((v[0] / 0.008).powi(2))));
        },
        cols: &[Col("Aperture", "m", 0.0, 1), Col("Smallest angle resolved", "× 10⁻⁷ rad", 0.015, 2)],
        read: |v, _| Ok(vec![v[0], v[1] * 1e-9 / v[0] * 1e7]),
        vary: Some(0),
        graph: Some(Graph { x: ("1 ÷ aperture / m⁻¹", |r, _| 1.0 / r[0]), y: ("Smallest angle / rad", |r, _| r[1] * 1e-7), fit: Some(|m, _, v| vec![res("Wavelength (the gradient)", m, "m", v[1] * 1e-9)]) }),
        steps: &["Widen the aperture until the two stars can just be told apart.", r"By the Rayleigh criterion, that’s when the middle of one disc falls on the first dark ring of the other: $\theta \approx \frac{\lambda}{D}$.", "Try a shorter wavelength."],
        asks: &[
            ("Why do radio telescopes have to be so large?", r"Radio waves are far longer than light, so for the same $\frac{\lambda}{D}$ the dish must be far wider. Linking dishes that are far apart gives much better resolution."),
            ("What does collecting power depend on?", "The square of the diameter. Collecting more light means fainter objects can be seen."),
        ],
    },
    Lab {
        id: "blackbody", topic: "a.star", name: "Black-body radiation and Wien’s law", rp: 0,
        about: "The hotter a star is, the shorter the wavelength it’s brightest at, and the more it gives out altogether.",
        set: &[s("Surface temperature", "K", 3000.0, 12000.0, 100.0, 5800.0)],
        run: STILL,
        pic: |v, _, p| {
            let at = |nm: f64, l: f64| (30.0 + nm / 1600.0 * 316.0, 170.0 - l * 130.0);
            for i in 0..37 { let nm = 380.0 + i as f64 * 10.0; p.glow(at(nm, 0.0).0, 16.0, 2.2, 154.0, &colour(nm), 0.35) }
            p.axes(30.0, 16.0, 316.0, 154.0, "Wavelength / nm", "Intensity");
            for nm in [400.0, 800.0] { p.text(at(nm, 0.0).0, 183.0, 'm', "mut", &nm.to_string()) }
            for t in [4000.0, 6000.0, 8000.0] { p.path((3..=100).map(|i| at(i as f64 * 16.0, planck(i as f64 * 16.0, t) * (t / 12000.0f64).powi(5).powf(0.35))), "line", 1.2) }
            let h = (v[0] / 12000.0).powi(5).powf(0.35);
            p.path((3..=160).map(|i| at(i as f64 * 10.0, planck(i as f64 * 10.0, v[0]) * h)), "ink", 2.4);
            let m = peak(v[0]) * 1e9;
            p.dash(at(m, 0.0).0, 170.0, at(m, 0.0).0, at(m, h).1, "red");
            p.circ(320.0, 48.0, 18.0, starlight(v[0]), "ink");
            p.text(180.0, 210.0, 'm', "mut", "Heights are squeezed to fit");
            p.out("Brightest wavelength", fixed(m, 0, "nm"));
            p.out("Power from each square metre", with(5.67e-8 * v[0].powi(4), "W"));
        },
        cols: &[Col("Temperature", "K", 0.0, 0), Col("Brightest wavelength", "nm", 0.01, 0)],
        read: |v, _| Ok(vec![v[0], peak(v[0]) * 1e9]),
        vary: Some(0),
        graph: Some(Graph { x: ("1 ÷ temperature / K⁻¹", |r, _| 1.0 / r[0]), y: ("Brightest wavelength / m", |r, _| r[1] * 1e-9), fit: Some(|m, _, _| vec![res("Wien’s constant (the gradient)", m, "m K", 2.9e-3)]) }),
        steps: &["Raise the temperature and watch the peak move through the visible colours.", r"$\lambda_{max} T = 2.9 \times 10^{-3}$ m K, so the peak wavelength against $\frac{1}{T}$ is a straight line.", "Double the temperature. Each square metre gives out sixteen times the power."],
        asks: &[
            ("What is a black body?", "Something that absorbs all the radiation that falls on it, and gives out radiation at every wavelength. Stars are close to being black bodies."),
            ("Why do measurements from the ground have trouble with this?", "The atmosphere absorbs some wavelengths, such as most ultraviolet and much infrared, so the peak can’t always be seen. The telescope and detector don’t respond equally to all wavelengths either."),
        ],
    },
    Lab {
        id: "hr", topic: "a.star", name: "The Hertzsprung–Russell diagram", rp: 0,
        about: "Choose a star’s temperature and size, and see where it goes.",
        set: &[s("Surface temperature", "K", 2500.0, 40000.0, 100.0, 5800.0), s("Radius, in powers of ten of the Sun’s", "", -2.0, 3.0, 0.1, 0.0)],
        run: STILL,
        pic: |v, _, p| {
            let r = 10f64.powf(v[1]);
            let l = r * r * (v[0] / 5800.0).powi(4);
            let m = 4.8 - 2.5 * l.log10();
            let x = |t: f64| 50.0 + (50000.0 / t).ln() / (50000.0f64 / 2500.0).ln() * 296.0;
            let y = |m: f64| 14.0 + (m + 10.0) / 25.0 * 164.0;
            p.rect(50.0, 14.0, 296.0, 164.0, "card", "mut");
            p.path([(40000.0, -5.5), (20000.0, -2.5), (10000.0, 1.0), (7000.0, 3.0), (5800.0, 4.8), (4500.0, 7.0), (3500.0, 10.0), (2700.0, 14.0)].map(|q| (x(q.0), y(q.1))), "line", 16.0);
            p.area([(5200.0, -1.5), (5000.0, 1.5), (3000.0, 1.0), (2900.0, -2.5)].map(|q| (x(q.0), y(q.1))), "side", "line");
            p.area([(28000.0, -9.3), (28000.0, -6.6), (2900.0, -4.6), (2900.0, -8.8)].map(|q| (x(q.0), y(q.1))), "side", "line");
            p.area([(25000.0, 10.0), (25000.0, 12.5), (6500.0, 14.6), (6500.0, 12.4)].map(|q| (x(q.0), y(q.1))), "side", "line");
            p.text(x(8500.0), y(-7.2), 'm', "mut", "Supergiants");
            p.text(x(3900.0), y(0.3), 'm', "mut", "Giants");
            p.text(x(12500.0), y(12.6), 'm', "mut", "White dwarfs");
            p.text(x(13500.0), y(1.6), 'r', "mut", "Main");
            p.text(x(13500.0), y(3.6), 'r', "mut", "sequence");
            for a in [-10.0, 0.0, 10.0] { p.text(45.0, y(a) + 4.0, 'r', "mut", &format!("{a}").replace('-', "−")) }
            for t in [40000.0, 20000.0, 10000.0, 5000.0, 2500.0] { p.text(x(t).min(334.0), 193.0, 'm', "mut", &t.to_string()) }
            p.text(198.0, 210.0, 'm', "mut", "Temperature / K, getting cooler to the right");
            p.circ(x(5800.0), y(4.8), 3.0, "none", "ink");
            let q = (x(v[0]), y(m).clamp(16.0, 176.0));
            p.circ(q.0, q.1, (6.0 + v[1] * 2.0).max(3.0), starlight(v[0]), "red");
            let (c, lines) = class(v[0]);
            p.out("Absolute magnitude", fixed(m, 1, ""));
            p.out("Power, against the Sun", format!("{} times", num(l)));
            p.out("Spectral class", format!("{c}, with {lines}"));
        },
        cols: &[], read: NONE, vary: None, graph: None,
        steps: &["The small ring is the Sun. Keep its temperature and make the star 100 times wider: it becomes a giant or supergiant.", "Make a white dwarf. Why is it so dim when it’s so hot?", "Go through the temperatures and learn the classes in order: O, B, A, F, G, K, M."],
        asks: &[
            ("Describe the life of the Sun on this diagram.", "It’s on the main sequence now. It will move up and to the right as it becomes a red giant, then down and to the left to end as a white dwarf."),
            ("Two stars have the same temperature, but one is far brighter. Why?", r"By Stefan’s law, $P = \sigma A T^4$. At the same temperature the brighter one must have a larger surface area, so it’s much bigger."),
        ],
    },
    Lab {
        id: "hubble", topic: "a.cos", name: "Red shift and Hubble’s law", rp: 0,
        about: "Look at galaxies at different distances. The further away one is, the more its light is stretched towards red.",
        set: &[s("Distance", "Mpc", 20.0, 600.0, 10.0, 200.0), s("Hubble constant", "km s⁻¹ Mpc⁻¹", 50.0, 90.0, 1.0, 65.0)],
        run: STILL,
        pic: |v, _, p| {
            let z = v[1] * v[0] * 1000.0 / C;
            for (y, k, name) in [(30.0, 0.0, "In the lab"), (110.0, z, "From the galaxy")] {
                p.text(if k > 0.0 { 200.0 } else { 20.0 }, y - 8.0, 'l', "mut", name);
                for i in 0..80 { p.glow(20.0 + i as f64 * 4.0, y, 4.2, 40.0, &colour(390.0 + i as f64 * 4.3), 1.0) }
                for l in [410.0, 434.0, 486.0, 656.0] { let x = 20.0 + (l * (1.0 + k) - 390.0) / 4.3 * 4.0; if x < 340.0 { p.line(x, y, x, y + 40.0, "#000", 2.4) } }
            }
            for l in [410.0, 434.0, 486.0, 656.0] { let x = |k: f64| 20.0 + (l * (1.0 + k) - 390.0) / 4.3 * 4.0; if x(z) < 340.0 { p.dash(x(0.0), 70.0, x(z), 110.0, "mut") } }
            p.circ(60.0, 188.0, 4.0 + 1400.0 / (v[0] + 60.0), "pur", "none");
            p.text(110.0, 184.0, 'l', "mut", "How big a galaxy would look");
            p.out("Red shift, z", with(z, ""));
            p.out("656 nm line seen at", fixed(656.0 * (1.0 + z), 1, "nm"));
            p.out("Speed away", with(v[1] * v[0], "km s⁻¹"));
        },
        cols: &[Col("Distance", "Mpc", 0.02, 0), Col("Line seen at", "nm", 0.0001, 1)],
        read: |v, _| Ok(vec![v[0], 656.0 * (1.0 + v[1] * v[0] * 1000.0 / C)]),
        vary: Some(0),
        graph: Some(Graph { x: ("Distance / Mpc", |r, _| r[0]), y: ("Speed away / km s⁻¹", |r, _| (r[1] / 656.0 - 1.0) * C / 1000.0), fit: Some(|m, _, v| vec![res("Hubble constant (the gradient)", m, "km s⁻¹ Mpc⁻¹", v[1]), res("Age of the universe, $\\frac{1}{H}$", 3.09e19 / m / 3.156e16, "billion years", 3.09e19 / v[1] / 3.156e16)]) }),
        steps: &["Measure where the 656 nm hydrogen line has moved to.", r"$z = \frac{\Delta\lambda}{\lambda} = \frac{v}{c}$ gives the speed. Speed against distance has gradient $H$.", "One over the Hubble constant is a rough age for the universe."],
        asks: &[
            ("What does Hubble’s law tell us?", "The universe is expanding. Running it backwards suggests everything was once very close together, which supports the Big Bang."),
            ("What other evidence is there for the Big Bang?", "Cosmic microwave background radiation from every direction, matching a black body at about 2.7 K, and the amounts of hydrogen and helium, about 3 to 1 by mass."),
        ],
    },
    Lab {
        id: "transit", topic: "a.cos", name: "Finding exoplanets by transits", rp: 0,
        about: "A planet crosses in front of its star and blocks a little of its light.",
        set: &[s("Planet radius, against the star’s", "", 0.02, 0.3, 0.01, 0.12)],
        run: |_| 6.0,
        pic: |v, t, p| {
            let x = (t / 6.0 - 0.5) * 5.0 * 46.0 + 180.0;
            p.rect(0.0, 0.0, W, 104.0, "#0c0c0c", "none");
            p.circ(180.0, 52.0, 46.0, "#ffe08a", "none");
            p.circ(x, 52.0, v[0] * 46.0, "#0c0c0c", "#555555");
            p.axes(40.0, 116.0, 305.0, 80.0, "Time", "");
            let y = |b: f64| 126.0 + (1.0 - b) / (v[0] * v[0]) * 50.0;
            p.path((0..=120).map(|i| { let u = t * i as f64 / 120.0; (40.0 + u / 6.0 * 300.0, y(transit(v, u))) }), "a", 2.4);
            p.text(36.0, 130.0, 'r', "mut", "100%");
            p.text(36.0, 180.0, 'r', "mut", &format!("{:.1}%", 100.0 - v[0] * v[0] * 100.0));
            p.out("Brightness", format!("{:.2}%", transit(v, t) * 100.0));
            p.out("Greatest dip", with(v[0] * v[0] * 100.0, "%"));
        },
        cols: &[Col("Radius ratio", "", 0.0, 2), Col("Greatest dip", "%", 0.01, 3)],
        read: |v, _| Ok(vec![v[0], v[0] * v[0] * 100.0]),
        vary: Some(0),
        graph: Some(Graph { x: ("Radius ratio²", |r, _| r[0] * r[0]), y: ("Greatest dip / %", |r, _| r[1]), fit: Some(|m, _, _| vec![res("Gradient, which should be 100%", m, "%", 100.0)]) }),
        steps: &["Press play and watch the brightness change.", "Make the planet twice as wide. The dip gets four times deeper, as it depends on area.", "The Earth crossing the Sun would only dim it by about 0.008%."],
        asks: &[
            ("Why are exoplanets hard to see directly?", "They’re tiny and dim beside the star, which is so close to them that its light drowns theirs out."),
            ("What’s the radial velocity method?", "A planet and its star orbit their common centre of mass, so the star wobbles. Its spectral lines shift slightly towards red and blue in turn, and the time that takes is the planet’s period."),
            ("Why does the transit method miss most planets?", "The planet’s orbit has to be lined up with us, or it never passes in front of its star."),
        ],
    },
];
