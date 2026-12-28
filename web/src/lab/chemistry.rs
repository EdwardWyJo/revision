//! Chemistry experiments, for Alfie Mode.
use super::*;

const R: f64 = 8.31;

/// A flask with liquid in it, its base in the middle at (x, y).
fn flask(p: &mut Pic, x: f64, y: f64, col: &str, level: f64) {
    let half = |h: f64| if h < 58.0 { 40.0 - h * 0.52 } else { 10.0 };
    let top = 14.0 + level * 34.0;
    let side = |s: f64, to: f64| (0..=8).map(move |i| { let h = to * i as f64 / 8.0; (x + s * half(h), y - h) });
    p.area(side(-1.0, top).chain(side(1.0, top).collect::<Vec<_>>().into_iter().rev()), col, "none");
    p.path([(x - 10.0, y - 82.0), (x - 10.0, y - 58.0), (x - 40.0, y), (x + 40.0, y), (x + 10.0, y - 58.0), (x + 10.0, y - 82.0)], "ink", 1.8);
}
fn beaker(p: &mut Pic, x: f64, y: f64, w: f64, h: f64, col: &str, level: f64) {
    p.glow(x, y + h * (1.0 - level), w, h * level, col, 0.55);
    p.path([(x, y), (x, y + h), (x + w, y + h), (x + w, y)], "ink", 1.8);
}

fn titre(v: &[f64]) -> f64 { 25.0 * v[0] / v[1] }
fn added(v: &[f64], t: f64) -> f64 { (titre(v) + 0.6) * (1.0 - (1.0 - t / 12.0).max(0.0).powi(2)) }

const WARM: f64 = 217.0; // kJ for each mole of copper(II) ions
fn rise(v: &[f64]) -> f64 { v[0] * 0.05 * WARM * 1000.0 / (50.0 * 4.18) }
fn temperature(v: &[f64], m: f64) -> f64 {
    if m < 4.0 { return 20.0 }
    let k = if v[1] == 0.0 { 0.014 } else { 0.045 };
    20.0 + rise(v) * (1.0 - (-(m - 4.0) / 0.35).exp()) * (1.0 - k * (m - 4.0))
}

const EA: f64 = 55_000.0;
fn cross(v: &[f64]) -> f64 { 100.0 * (EA / R * (1.0 / (v[0] + 273.0) - 1.0 / 293.0)).exp() * 0.1 / v[1] }

fn iodide(v: &[f64]) -> f64 { v[0] * 0.1 / 50.0 }
fn blue(v: &[f64]) -> f64 { 60.0 * 0.03 / iodide(v) * 10.0 / v[1] }

fn most(v: &[f64]) -> f64 { v[1] / 24.3 * 24_000.0 }
fn gas(v: &[f64], t: f64) -> f64 { most(v) * (1.0 - (-0.03 * v[0] * v[0] * t).exp()) }

const LEFT: [(&str, f64); 3] = [("Zn", -0.76), ("Fe", -0.44), ("Pb", -0.13)];
const RIGHT: [(&str, f64, f64, &str); 2] = [("Cu", 0.34, 2.0, "#3b82d6"), ("Ag", 0.80, 1.0, "#b9c2cc")];
fn emf(v: &[f64]) -> f64 { let r = RIGHT[v[1] as usize]; r.1 - LEFT[v[0] as usize].1 + R * 298.0 / (r.2 * 96_500.0) * v[2].ln() }

/// The pH when base is added to 25 cm³ of acid, both 0.100 mol dm⁻³, by balancing the charges.
pub fn ph(kind: usize, base: f64) -> f64 {
    let (ka, kb) = (1.74e-5, 1.78e-5);
    let v = 25.0 + base;
    let (a, b) = (2.5 / v, 0.1 * base / v);
    let (mut lo, mut hi) = (0.0f64, 14.0f64);
    for _ in 0..60 {
        let m = (lo + hi) / 2.0;
        let h = 10f64.powf(-m);
        let oh = 1e-14 / h;
        let neg = oh + if kind == 1 || kind == 3 { a * ka / (ka + h) } else { a };
        let pos = h + if kind >= 2 { b * kb / (kb + oh) } else { b };
        if pos > neg { lo = m } else { hi = m }
    }
    (lo + hi) / 2.0
}

fn rf(v: &[f64], k: usize) -> f64 { [0.12, 0.28, 0.46][k] + (v[1] - 20.0) / 60.0 * [0.16, 0.24, 0.32][k] }
fn front(t: f64) -> f64 { 8.0 * (t / 10.0).clamp(0.0, 1.0).sqrt() }

/// The share of gas at equilibrium that's ammonia, starting from nitrogen and hydrogen 1 to 3.
fn ammonia(v: &[f64]) -> f64 {
    let t = v[1] + 273.0;
    let k = ((105_000.0 - t * 231.0) / (R * t)).exp();
    let (mut lo, mut hi) = (0.0f64, 1.0f64);
    for _ in 0..60 {
        let x = (lo + hi) / 2.0;
        let n = 4.0 - 2.0 * x;
        let q = (2.0 * x).powi(2) * n * n / ((1.0 - x) * (3.0 - 3.0 * x).powi(3) * v[0] * v[0]);
        if q < k { lo = x } else { hi = x }
    }
    100.0 * 2.0 * lo / (4.0 - 2.0 * lo)
}

/// How many molecules have each energy, in kJ mol⁻¹, at a temperature.
fn spread(e: f64, t: f64) -> f64 { let k = R * t / 1000.0; 2.0 * (e / PI).sqrt() * k.powf(-1.5) * (-e / k).exp() }

pub const LABS: &[Lab] = &[
    Lab {
        id: "titrate", topic: "ch.mole", name: "An acid–base titration", rp: 1,
        about: "Titrate 25.0 cm³ of sodium hydroxide with hydrochloric acid, and find the acid’s concentration from several titres.",
        set: &[s("Sodium hydroxide", "mol dm⁻³", 0.04, 0.16, 0.01, 0.1), s("Hydrochloric acid", "mol dm⁻³", 0.1, 0.2, 0.01, 0.12), c("Indicator", &["Phenolphthalein", "Methyl orange"])],
        run: |_| 12.0,
        pic: |v, t, p| {
            let (a, end) = (added(v, t), titre(v));
            p.rect(168.0, 6.0, 14.0, 104.0, "card", "ink");
            p.glow(169.0, 7.0 + a * 2.0, 12.0, 102.0 - a * 2.0, "blue", 0.25);
            for k in 0..=5 { p.line(182.0, 7.0 + k as f64 * 20.0, 188.0, 7.0 + k as f64 * 20.0, "mut", 1.0); p.text(192.0, 11.0 + k as f64 * 20.0, 'l', "mut", &(k * 10).to_string()) }
            p.line(175.0, 110.0, 175.0, 124.0, "ink", 3.0);
            p.line(168.0, 115.0, 182.0, 115.0, "ink", 3.0);
            if t > 0.0 && t < 12.0 { p.circ(175.0, 128.0 + (t * 3.0).fract() * 22.0, 2.0, "blue", "none") }
            let done = a >= end;
            let col = match (v[2] as usize, done) { (0, false) => "#e85a9b", (0, _) => "#dfe8ee", (_, false) => "#e8c33a", _ => "#e06a3a" };
            flask(p, 175.0, 208.0, col, (a / 50.0).min(1.0));
            p.rect(118.0, 209.0, 114.0, 6.0, "#ffffff", "mut");
            p.text(16.0, 120.0, 'l', "ink", if done { "End point reached" } else { "Still alkaline" });
            p.text(250.0, 180.0, 'l', "mut", "Conical flask");
            p.text(250.0, 60.0, 'l', "mut", "Burette");
            p.out("Acid added", fixed(a.min(50.0), 2, "cm³"));
            p.out("Colour", match (v[2] as usize, done) { (0, false) => "Pink", (0, _) => "Colourless", (_, false) => "Yellow", _ => "Orange" }.into());
        },
        cols: &[Col("Sodium hydroxide", "mol dm⁻³", 0.0, 2), Col("Mean titre", "cm³", 0.003, 2)],
        read: |v, _| Ok(vec![v[0], titre(v)]),
        vary: Some(0),
        graph: Some(Graph { x: ("Concentration of sodium hydroxide / mol dm⁻³", |r, _| r[0]), y: ("Titre / cm³", |r, _| r[1]), fit: Some(|m, _, v| vec![res("Concentration of the acid (25.0 ÷ gradient)", 25.0 / m, "mol dm⁻³", v[1])]) }),
        steps: &["Press play to run the acid in, and watch for the first lasting colour change.", "Take a reading to record a mean titre, then change the alkali’s concentration and do it again.", r"They react 1 : 1, so $c_{acid} \times V = c_{alkali} \times 25.0$. The gradient of titre against alkali concentration is $\frac{25.0}{c_{acid}}$."],
        asks: &[("Why does the acid go in slowly near the end?", "One drop is enough to go past the end point, and that would make the titre too large."), ("What are concordant titres?", "Titres within 0.10 cm³ of each other. Only those go into the mean.")],
    },
    Lab {
        id: "calorimetry", topic: "ch.energy", name: "Measuring an enthalpy change", rp: 2,
        about: "Add extra zinc powder to 50.0 cm³ of copper(II) sulfate at the 4th minute, and find the temperature rise by drawing the cooling line back.",
        set: &[s("Copper(II) sulfate", "mol dm⁻³", 0.1, 0.5, 0.05, 0.2), c("Container", &["Polystyrene cup and lid", "Glass beaker, no lid"])],
        run: |_| 15.0,
        pic: |v, m, p| {
            let now = temperature(v, m);
            beaker(p, 24.0, 70.0, 76.0, 100.0, "#3b82d6", 0.72);
            if v[1] == 0.0 { p.rect(18.0, 62.0, 88.0, 8.0, "side", "ink"); p.rect(16.0, 70.0, 8.0, 106.0, "side", "mut"); p.rect(100.0, 70.0, 8.0, 106.0, "side", "mut") }
            p.rect(58.0, 24.0, 8.0, 120.0, "card", "ink");
            let h = (now - 15.0) / 35.0 * 100.0;
            p.rect(60.0, 142.0 - h, 4.0, h, "red", "none");
            p.circ(62.0, 146.0, 6.0, "red", "ink");
            if m >= 4.0 { p.dots((0..18).map(|i| (32.0 + (i * 37 % 60) as f64, 164.0 - (i % 3) as f64 * 3.0)), 2.0, "#b0683a") }
            p.axes(150.0, 20.0, 196.0, 160.0, "Time / min", "°C");
            let top = 22.0 + rise(v) * 1.1;
            let at = |x: f64, y: f64| (150.0 + x / 15.0 * 190.0, 180.0 - (y - 18.0) / (top - 18.0) * 145.0);
            p.path((0..=(m * 8.0) as usize).map(|i| at(i as f64 / 8.0, temperature(v, i as f64 / 8.0))), "a", 2.5);
            if m > 8.0 {
                let k = if v[1] == 0.0 { 0.014 } else { 0.045 };
                let (a, b, c) = (at(4.0, 20.0 + rise(v)), at(m, 20.0 + rise(v) * (1.0 - k * (m - 4.0))), at(4.0, 20.0));
                p.dash(a.0, a.1, b.0, b.1, "mut");
                p.arrow(c.0, c.1, a.0, a.1, "red");
            }
            p.text(at(4.0, 18.0).0, 194.0, 'm', "mut", "4");
            p.out("Time", fixed(m, 1, "min"));
            p.out("Temperature", fixed(now, 1, "°C"));
            if m > 8.0 { p.out("Rise at 4 minutes, from the lines", fixed(rise(v), 1, "°C")) }
        },
        cols: &[Col("Concentration", "mol dm⁻³", 0.0, 2), Col("Temperature rise", "°C", 0.012, 1)],
        read: |v, _| Ok(vec![v[0], rise(v)]),
        vary: Some(0),
        graph: Some(Graph { x: ("Copper(II) sulfate used / mol", |r, _| r[0] * 0.05), y: ("Heat given out / kJ", |r, _| 50.0 * 4.18 * r[1] / 1000.0), fit: Some(|m, _, _| vec![res("Size of the enthalpy change, which is negative", m, "kJ mol⁻¹", WARM)]) }),
        steps: &["Press play. The temperature is steady for 4 minutes, then the zinc goes in.", "After the peak, the cooling line is carried back to 4 minutes. The arrow is the rise you would have had with no heat lost.", r"$q = mc\Delta T$ with $m = 50.0$ g and $c = 4.18$ J g⁻¹ K⁻¹. The gradient of $q$ against moles is the size of $\Delta H$."],
        asks: &[("What does the glass beaker change?", "It cools faster, so the peak is lower. Carrying the line back still gives nearly the right rise."), ("Why is the enthalpy change negative?", "The solution warms up, so the reaction gives out heat. It’s exothermic.")],
    },
    Lab {
        id: "clocktemp", topic: "ch.kin", name: "Temperature and the disappearing cross", rp: 3,
        about: "Mix sodium thiosulfate with acid at different temperatures, and time how long the sulfur takes to hide a cross.",
        set: &[s("Temperature", "°C", 10.0, 55.0, 1.0, 20.0), s("Sodium thiosulfate", "mol dm⁻³", 0.05, 0.2, 0.01, 0.1)],
        run: |_| 8.0,
        pic: |v, t, p| {
            let f = t / 8.0;
            p.circ(110.0, 108.0, 86.0, "#ffffff", "ink");
            p.line(75.0, 73.0, 145.0, 143.0, "#111111", 9.0);
            p.line(145.0, 73.0, 75.0, 143.0, "#111111", 9.0);
            let _ = write!(p.svg, r##"<circle cx="110" cy="108" r="85" fill="#ecdf9a" opacity="{:.3}"/>"##, (f * 1.02).min(1.0).powf(0.7));
            p.text(110.0, 212.0, 'm', "mut", "Looking straight down");
            p.meter(270.0, 60.0, "Stopwatch", &fixed(cross(v) * f, 1, "s"));
            p.meter(270.0, 120.0, "Thermometer", &fixed(v[0], 0, "°C"));
            p.text(270.0, 170.0, 'm', "ink", if f >= 1.0 { "The cross has gone" } else { "The cross still shows" });
            p.out("Time in real life", fixed(cross(v) * f, 1, "s"));
            p.out("1 ÷ total time", with(1.0 / cross(v), "s⁻¹"));
        },
        cols: &[Col("Temperature", "°C", 0.003, 1), Col("Time", "s", 0.015, 1)],
        read: |v, _| Ok(vec![v[0], cross(v)]),
        vary: Some(0),
        graph: Some(Graph { x: (r"$\frac{1000}{T}$ / K⁻¹", |r, _| 1000.0 / (r[0] + 273.0)), y: (r"$\ln\frac{1}{t}$", |r, _| -r[1].ln()), fit: Some(|m, _, _| vec![res("Activation energy (−gradient × R)", -m * R, "kJ mol⁻¹", EA / 1000.0)]) }),
        steps: &["Press play and watch the cross. It’s sped up, with the real time on the stopwatch.", r"The rate is proportional to $\frac{1}{t}$, as the same amount of sulfur hides the cross each time.", r"By the Arrhenius equation, $\ln\frac{1}{t}$ against $\frac{1}{T}$ is a straight line with gradient $-\frac{E_a}{R}$. The axis here uses $\frac{1000}{T}$, so the answer comes out in kJ."],
        asks: &[("About how much faster is it for every 10 °C?", "Roughly twice as fast. Compare 20 °C with 30 °C."), ("Why not go above 55 °C?", "Too much toxic sulfur dioxide is given off, and the times get too short to measure well.")],
    },
    Lab {
        id: "initialrate", topic: "ch.rate", name: "An iodine clock", rp: 7,
        about: "Change the volume of potassium iodide, keep the total volume at 50 cm³, and time how long the mixture takes to turn blue-black.",
        set: &[s("Potassium iodide", "cm³", 5.0, 25.0, 1.0, 15.0), s("Hydrogen peroxide", "cm³", 5.0, 15.0, 1.0, 10.0)],
        run: |_| 7.0,
        pic: |v, t, p| {
            let f = t / 7.0;
            beaker(p, 50.0, 60.0, 120.0, 130.0, if f >= 1.0 { "#141a4a" } else { "#cfd8df" }, 0.7);
            if f >= 1.0 { p.glow(51.0, 99.0, 118.0, 90.0, "#141a4a", 0.9) }
            p.text(110.0, 212.0, 'm', "mut", "With starch and thiosulfate");
            p.meter(270.0, 70.0, "Stopwatch", &fixed(blue(v) * f, 1, "s"));
            p.text(270.0, 130.0, 'm', "ink", if f >= 1.0 { "Blue-black" } else { "Colourless" });
            p.text(270.0, 150.0, 'm', "mut", if f >= 1.0 { "The thiosulfate ran out" } else { "Iodine is used up as it forms" });
            p.out("Water added", fixed(40.0 - v[0] - v[1], 0, "cm³"));
            p.out("Concentration of iodide", with(iodide(v), "mol dm⁻³"));
            p.out("Time in real life", fixed(blue(v) * f, 1, "s"));
        },
        cols: &[Col("Iodide", "mol dm⁻³", 0.0, 3), Col("Time", "s", 0.015, 1)],
        read: |v, _| Ok(vec![iodide(v), blue(v)]),
        vary: Some(0),
        graph: Some(Graph { x: (r"$\ln[I^-]$", |r, _| r[0].ln()), y: (r"$\ln\frac{1}{t}$", |r, _| -r[1].ln()), fit: Some(|m, _, _| vec![res("Order with respect to iodide (gradient)", m, "", 1.0)]) }),
        steps: &["Take readings for several volumes of potassium iodide. The water makes up the rest, so everything else stays constant.", r"The initial rate is proportional to $\frac{1}{t}$.", r"$\text{rate} = k'[I^-]^n$, so $\ln\text{rate} = n\ln[I^-] + \text{constant}$. The gradient is the order $n$."],
        asks: &[("Why does the colour appear so suddenly?", "Thiosulfate turns iodine back into iodide as fast as it forms. The moment the thiosulfate runs out, iodine stays and turns the starch blue-black."), ("What would the graph look like for a zero-order reactant?", "A flat line, as changing its concentration wouldn’t change the rate.")],
    },
    Lab {
        id: "monitor", topic: "ch.rate", name: "Collecting gas from magnesium and acid", rp: 7,
        about: "React magnesium with extra hydrochloric acid, and follow the hydrogen in a gas syringe as time passes.",
        set: &[s("Acid", "mol dm⁻³", 0.5, 2.0, 0.1, 1.0), s("Magnesium", "g", 0.02, 0.1, 0.01, 0.08)],
        run: |v| (5.0 / (0.03 * v[0] * v[0]) / 60.0 * 8.0).clamp(4.0, 60.0),
        pic: |v, t, p| {
            let real = t * 7.5;
            let g = gas(v, real);
            flask(p, 60.0, 190.0, "#cfe3ee", 0.5);
            p.path([(60.0, 112.0), (60.0, 60.0), (84.0, 60.0)], "ink", 3.0);
            let left = 1.0 - g / most(v);
            p.rect(48.0, 182.0, 24.0 * left.max(0.02), 4.0, "mut", "ink");
            p.dots((0..(left * 22.0) as usize).map(|i| (50.0 + (i * 17 % 22) as f64, 180.0 - ((i as f64 * 7.3 + t * 26.0) % 34.0))), 1.5, "ink");
            p.rect(84.0, 48.0, 80.0, 24.0, "card", "ink");
            p.rect(84.0 + g * 0.8, 49.0, 5.0, 22.0, "mut", "ink");
            p.line(89.0 + g * 0.8, 60.0, 176.0 + g * 0.8 * 0.2, 60.0, "ink", 2.5);
            p.text(124.0, 40.0, 'm', "mut", "Gas syringe, 100 cm³");
            p.axes(206.0, 90.0, 142.0, 90.0, "Time", "Volume");
            let end = (LABS[4].run)(v) * 7.5;
            let at = |x: f64| (206.0 + x / end * 138.0, 180.0 - gas(v, x) / 100.0 * 76.0);
            p.path((0..=60).map(|i| at(real * i as f64 / 60.0)), "a", 2.5);
            p.out("Time", fixed(real, 0, "s"));
            p.out("Hydrogen", fixed(g, 1, "cm³"));
            p.out("Rate now", with(0.03 * v[0] * v[0] * (most(v) - g), "cm³ s⁻¹"));
        },
        cols: &[Col("Time", "s", 0.0, 0), Col("Volume of hydrogen", "cm³", 0.008, 1)],
        read: |v, t| Ok(vec![t * 7.5, gas(v, t * 7.5)]),
        vary: None,
        graph: Some(Graph { x: ("Time / s", |r, _| r[0]), y: ("Volume of hydrogen / cm³", |r, _| r[1]), fit: None }),
        steps: &["Press play, and take readings often at the start.", "Draw a tangent at time 0 on paper or in your head. Its gradient is the initial rate, and the first “Rate now” tells you what it should be.", "Change the acid’s concentration. The curve starts steeper but levels off at the same volume.", "Change the mass of magnesium. The final volume changes."],
        asks: &[("Why does the curve level off?", "The magnesium has all reacted, as the acid is in excess."), ("How much hydrogen should 0.08 g of magnesium give?", r"$\frac{0.08}{24.3} = 0.00329$ mol, and at 24.0 dm³ mol⁻¹ that’s 79 cm³.")],
    },
    Lab {
        id: "cell", topic: "ch.cell", name: "The emf of a cell", rp: 8,
        about: "Join two half-cells with a salt bridge, and see how the emf depends on the metals and on the concentration.",
        set: &[c("Left half-cell", &["Zinc", "Iron", "Lead"]), c("Right half-cell", &["Copper", "Silver"]), s("Ions on the right", "mol dm⁻³", 0.05, 1.0, 0.05, 1.0)],
        run: STILL,
        pic: |v, _, p| {
            let (l, r) = (LEFT[v[0] as usize], RIGHT[v[1] as usize]);
            beaker(p, 40.0, 110.0, 100.0, 90.0, if v[0] == 1.0 { "#a9d3a0" } else { "#dbe4ea" }, 0.75);
            beaker(p, 220.0, 110.0, 100.0, 90.0, r.3, 0.75);
            p.rect(60.0, 84.0, 14.0, 100.0, "#8c96a0", "ink");
            p.rect(286.0, 84.0, 14.0, 100.0, if v[1] == 0.0 { "#b0683a" } else { "#cfd6dc" }, "ink");
            p.path([(118.0, 170.0), (118.0, 96.0), (242.0, 96.0), (242.0, 170.0)], "#e3d3a4", 9.0);
            p.text(180.0, 84.0, 'm', "mut", "Salt bridge");
            p.path([(67.0, 84.0), (67.0, 34.0), (142.0, 34.0)], "ink", 1.6);
            p.path([(218.0, 34.0), (293.0, 34.0), (293.0, 84.0)], "ink", 1.6);
            p.meter(180.0, 34.0, "Voltmeter", &fixed(emf(v), 3, "V"));
            p.arrow(82.0, 24.0, 124.0, 24.0, "blue");
            p.text(82.0, 14.0, 'l', "blue", "electrons");
            p.text(67.0, 214.0, 'm', "ink", l.0);
            p.text(293.0, 214.0, 'm', "ink", r.0);
            p.out("Left electrode potential", fixed(l.1, 2, "V"));
            p.out("Right electrode potential, at 1.00 mol dm⁻³", fixed(r.1, 2, "V"));
            p.out("Cell", format!("{0} | {0}²⁺ || {1}{2} | {1}", l.0, r.0, if v[1] == 0.0 { "²⁺" } else { "⁺" }));
        },
        cols: &[Col("Ions on the right", "mol dm⁻³", 0.0, 2), Col("emf", "V", 0.0005, 3)],
        read: |v, _| Ok(vec![v[2], emf(v)]),
        vary: Some(2),
        graph: Some(Graph { x: (r"$\ln(\text{concentration})$", |r, _| r[0].ln()), y: ("emf / V", |r, _| r[1]), fit: Some(|_, c, v| vec![res("Standard emf (intercept, at 1.00 mol dm⁻³)", c, "V", RIGHT[v[1] as usize].1 - LEFT[v[0] as usize].1)]) }),
        steps: &["Try each pair of metals at 1.00 mol dm⁻³. The emf is the right potential minus the left.", "Now lower the concentration on the right. The emf falls a little.", "The graph’s line crosses where the concentration is 1.00, as the log of 1 is 0. That’s the standard emf. You don’t need to learn this graph for AQA."],
        asks: &[("Why does the emf fall when the ions on the right are diluted?", "The equilibrium Cu²⁺ + 2e⁻ ⇌ Cu moves to the left, giving more electrons, so the electrode is less positive."), ("Which electrode is negative?", "The left one. Its metal gives up electrons more easily, so it’s oxidised.")],
    },
    Lab {
        id: "phcurve", topic: "ch.acid", name: "pH curves", rp: 9,
        about: "Add 0.100 mol dm⁻³ base to 25.0 cm³ of 0.100 mol dm⁻³ acid, and plot how the pH changes.",
        set: &[s("Base added", "cm³", 0.0, 50.0, 0.5, 12.5), c("Acid and base", &["Strong acid, strong base", "Weak acid, strong base", "Strong acid, weak base", "Weak acid, weak base"])],
        run: STILL,
        pic: |v, _, p| {
            let k = v[1] as usize;
            let at = |x: f64, y: f64| (44.0 + x / 50.0 * 300.0, 190.0 - y / 14.0 * 172.0);
            for (a, b, col, name) in [(8.3, 10.0, "#e85a9b", "Phenolphthalein"), (3.1, 4.4, "#e8a33a", "Methyl orange")] {
                p.glow(44.0, at(0.0, b).1, 300.0, at(0.0, a).1 - at(0.0, b).1, col, 0.28);
                p.text(340.0, at(0.0, (a + b) / 2.0).1 + 4.0, 'r', "mut", name);
            }
            p.axes(44.0, 18.0, 300.0, 172.0, "Base added / cm³", "pH");
            for y in [2, 4, 6, 8, 10, 12] { p.text(38.0, at(0.0, y as f64).1 + 4.0, 'r', "mut", &y.to_string()) }
            for x in [10, 25] { p.text(at(x as f64, 0.0).0, 203.0, 'm', "mut", &x.to_string()) }
            p.path((0..=250).map(|i| at(i as f64 / 5.0, ph(k, i as f64 / 5.0))), "line", 2.0);
            p.path((0..=(v[0] * 5.0) as usize).map(|i| at(i as f64 / 5.0, ph(k, i as f64 / 5.0))), "a", 2.8);
            let q = at(v[0], ph(k, v[0]));
            p.circ(q.0, q.1, 4.5, "a", "ink");
            p.out("pH", fixed(ph(k, v[0]), 2, ""));
            p.out("pH at the equivalence point", fixed(ph(k, 25.0), 2, ""));
            if k == 1 || k == 3 { p.out("Half-equivalence, at 12.5 cm³", format!("pH = pKa = {}", fixed(ph(1, 12.5), 2, ""))) }
        },
        cols: &[Col("Base added", "cm³", 0.0, 1), Col("pH", "", 0.003, 2)],
        read: |v, _| Ok(vec![v[0], ph(v[1] as usize, v[0])]),
        vary: Some(0),
        graph: Some(Graph { x: ("Base added / cm³", |r, _| r[0]), y: ("pH", |r, _| r[1]), fit: None }),
        steps: &["Move the slider to add base. Take more readings between 23 and 27 cm³, where the pH changes fastest.", "The shaded bands show where each indicator changes colour. It’s suitable only if the steep part goes through its band.", "For a weak acid, read the pH at 12.5 cm³. That’s half-way to equivalence, so it’s the pKa."],
        asks: &[("Which indicator suits a weak acid and strong base?", "Phenolphthalein, as the steep part is above pH 7."), ("Why does the weak acid’s curve have a flat part early on?", "The mixture of the acid and its salt is a buffer, so the pH changes slowly.")],
    },
    Lab {
        id: "tlc", topic: "ch.anal", name: "Thin-layer chromatography", rp: 12,
        about: "Watch the solvent carry three substances up a plate, and find an Rf value from the distances.",
        set: &[c("Measure", &["Spot A", "Spot B", "Spot C"]), s("Ethyl ethanoate in the solvent", "%", 20.0, 80.0, 5.0, 50.0)],
        run: |_| 10.0,
        pic: |v, t, p| {
            let f = front(t);
            let (y0, k) = (184.0, 19.0);
            p.path([(90.0, 30.0), (90.0, 210.0), (270.0, 210.0), (270.0, 30.0)], "ink", 1.8);
            p.rect(84.0, 24.0, 192.0, 6.0, "side", "ink");
            p.glow(91.0, 192.0, 178.0, 17.0, "blue", 0.3);
            p.rect(130.0, 34.0, 100.0, 170.0, "#fbfaf4", "mut");
            p.glow(130.0, y0 - f * k, 100.0, 204.0 - y0 + f * k, "blue", 0.12);
            p.line(130.0, y0, 230.0, y0, "#777777", 1.0);
            p.line(130.0, y0 - f * k, 230.0, y0 - f * k, "#4a6fa5", 1.2);
            for (i, (n, col)) in [("A", "#c0392b"), ("B", "#2e7d5b"), ("C", "#6b4fa0")].into_iter().enumerate() {
                let y = y0 - f * rf(v, i) * k;
                p.circ(152.0 + i as f64 * 28.0, y, 5.0, col, if v[0] as usize == i { "ink" } else { "none" });
                p.text(152.0 + i as f64 * 28.0, 201.0, 'm', "#444444", n);
            }
            p.text(282.0, (y0 - f * k + 4.0).max(44.0), 'l', "mut", "Solvent front");
            p.text(282.0, y0 + 4.0, 'l', "mut", "Pencil line");
            p.out("Solvent has moved", fixed(f, 1, "cm"));
            p.out("Your spot has moved", fixed(f * rf(v, v[0] as usize), 1, "cm"));
        },
        cols: &[Col("Solvent moved", "cm", 0.004, 1), Col("Spot moved", "cm", 0.01, 1)],
        read: |v, t| if front(t) < 1.0 { Err("Wait until the solvent has moved further") } else { Ok(vec![front(t), front(t) * rf(v, v[0] as usize)]) },
        vary: None,
        graph: Some(Graph { x: ("Solvent moved / cm", |r, _| r[0]), y: ("Spot moved / cm", |r, _| r[1]), fit: Some(|m, _, v| vec![res("Rf (gradient)", m, "", rf(v, v[0] as usize))]) }),
        steps: &["Press play and take readings as the solvent rises.", r"$R_f = \frac{\text{distance moved by the spot}}{\text{distance moved by the solvent}}$, so it’s the gradient of the graph.", "Change the solvent. Every Rf changes, so a value only means something with its solvent."],
        asks: &[("Which spot is the most polar?", "A. It’s held most strongly by the polar plate, so it moves least."), ("Can an Rf value be more than 1?", "No. A spot can’t get ahead of the solvent that carries it.")],
    },
    Lab {
        id: "maxwell", topic: "ch.kin", name: "The Maxwell–Boltzmann distribution", rp: 0,
        about: "See how temperature and a catalyst change how many molecules have enough energy to react.",
        set: &[s("Temperature", "K", 250.0, 700.0, 10.0, 300.0), s("Activation energy", "kJ mol⁻¹", 5.0, 25.0, 1.0, 14.0), c("Catalyst", &["None", "Added"])],
        run: STILL,
        pic: |v, _, p| {
            let ea = v[1] * if v[2] == 1.0 { 0.65 } else { 1.0 };
            let top = spread(R * 250.0 / 2000.0, 250.0);
            let at = |e: f64, t: f64| (40.0 + e / 30.0 * 300.0, 186.0 - spread(e, t) / top * 150.0);
            p.area([(at(ea, v[0]).0, 186.0)].into_iter().chain((0..=80).map(|i| at(ea + (30.0 - ea) * i as f64 / 80.0, v[0]))).chain([(340.0, 186.0)]), "org", "none");
            p.axes(40.0, 16.0, 304.0, 170.0, "Energy", "Molecules");
            p.path((0..=150).map(|i| at(i as f64 / 5.0, 300.0)), "line", 2.0);
            p.path((0..=150).map(|i| at(i as f64 / 5.0, v[0])), "a", 2.6);
            p.dash(at(v[1], v[0]).0, 40.0, at(v[1], v[0]).0, 186.0, if v[2] == 1.0 { "mut" } else { "ink" });
            if v[2] == 1.0 { p.dash(at(ea, v[0]).0, 60.0, at(ea, v[0]).0, 186.0, "ink") }
            p.text(at(ea, v[0]).0, if v[2] == 1.0 { 54.0 } else { 34.0 }, 'm', "ink", if v[2] == 1.0 { "Ea with catalyst" } else { "Ea" });
            p.text(340.0, 206.0, 'r', "mut", "");
            let share: f64 = (0..4000).map(|i| spread(ea + i as f64 * 0.05 + 0.025, v[0]) * 0.05).sum();
            p.out("Molecules with at least the activation energy", with(share * 100.0, "%"));
            p.out("Most likely energy", with(R * v[0] / 2000.0, "kJ mol⁻¹"));
        },
        cols: &[], read: NONE, vary: None, graph: None,
        steps: &["Raise the temperature. The peak moves **right and down**, and the area past Ea grows a lot. The faint curve stays at 300 K to compare.", "Put it back, and add a catalyst. The curve doesn’t change, but Ea moves left.", "The whole area under the curve is the number of molecules, so it stays the same."],
        asks: &[("Why does the curve start at the origin?", "No molecules have zero energy."), ("Why does a small temperature rise speed a reaction up so much?", "Many more molecules have at least the activation energy, so there are many more successful collisions in a given time.")],
    },
    Lab {
        id: "haber", topic: "ch.equil", name: "Moving an equilibrium", rp: 0,
        about: "Change the pressure and temperature of the Haber process, N₂ + 3H₂ ⇌ 2NH₃, and see how much ammonia there is at equilibrium.",
        set: &[s("Pressure", "atm", 10.0, 400.0, 10.0, 200.0), s("Temperature", "°C", 300.0, 600.0, 10.0, 450.0)],
        run: ON,
        pic: |v, t, p| {
            let y = ammonia(v);
            let w = 200.0 - v[0] * 0.3;
            p.rect(20.0, 40.0, 200.0, 130.0, "card", "ink");
            p.rect(20.0 + w, 41.0, 8.0, 128.0, "mut", "ink");
            p.line(28.0 + w, 105.0, 224.0, 105.0, "ink", 4.0);
            let share = [100.0 - y, y];
            let n = (60.0 - 30.0 * y / 100.0) as usize;
            let speed = ((v[1] + 273.0) / 723.0).sqrt();
            let mirror = |x: f64, l: f64| { let m = x.rem_euclid(2.0 * l); if m > l { 2.0 * l - m } else { m } };
            for (kind, col, r) in [(0, "blue", 2.6), (1, "org", 4.0)] {
                let from = if kind == 0 { 0 } else { (n as f64 * share[0] / 100.0) as usize };
                let to = if kind == 0 { (n as f64 * share[0] / 100.0) as usize } else { n };
                p.dots((from..to).map(|i| { let a = i as f64; (26.0 + mirror(a * 53.7 + t * speed * 40.0 * (a * 1.7).cos(), (w - 14.0).max(20.0)), 47.0 + mirror(a * 31.3 + t * speed * 40.0 * (a * 1.7).sin(), 116.0)) }), r, col);
            }
            p.dots([(26.0, 190.0)], 2.6, "blue");
            p.text(34.0, 194.0, 'l', "mut", "Nitrogen and hydrogen");
            p.dots([(176.0, 190.0)], 4.0, "org");
            p.text(184.0, 194.0, 'l', "mut", "Ammonia");
            p.rect(270.0, 40.0, 34.0, 130.0, "side", "ink");
            p.rect(270.0, 170.0 - y * 1.3, 34.0, y * 1.3, "org", "ink");
            p.text(287.0, 32.0, 'm', "ink", &fixed(y, 0, "%"));
            p.text(287.0, 186.0, 'm', "mut", "ammonia");
            p.out("Ammonia at equilibrium", fixed(y, 1, "%"));
        },
        cols: &[Col("Pressure", "atm", 0.0, 0), Col("Ammonia", "%", 0.01, 1)],
        read: |v, _| Ok(vec![v[0], ammonia(v)]),
        vary: Some(0),
        graph: Some(Graph { x: ("Pressure / atm", |r, _| r[0]), y: ("Ammonia at equilibrium / %", |r, _| r[1]), fit: None }),
        steps: &["Raise the pressure. There are 4 moles of gas on the left and 2 on the right, so the equilibrium moves right to oppose the change.", "Raise the temperature. The forward reaction is exothermic, so the equilibrium moves left.", "Take a full set at one temperature, then at another, and compare."],
        asks: &[("Why does industry use about 450 °C, when a lower temperature gives more ammonia?", "It’s a compromise. At a low temperature the reaction would be too slow."), ("What does the iron catalyst do to the yield?", "Nothing. It speeds up both directions equally, so equilibrium is reached sooner.")],
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chemistry_is_right() {
        let near = |a: f64, b: f64, by: f64| assert!((a - b).abs() < by, "{a} is not {b}");
        near(ph(0, 0.0), 1.0, 0.01);
        near(ph(0, 25.0), 7.0, 0.01);
        near(ph(1, 0.0), 2.88, 0.02);
        near(ph(1, 12.5), 4.76, 0.01);
        near(ph(1, 25.0), 8.73, 0.02);
        near(ph(2, 25.0), 5.27, 0.02);
        near(ph(0, 50.0), 12.52, 0.02);
        near(emf(&[0.0, 0.0, 1.0]), 1.10, 1e-9);
        near(rise(&[0.2, 0.0]), 10.4, 0.05);
        near(most(&[1.0, 0.08]), 79.0, 0.1);
        // published values at 200 atm are about 36% at 400 °C and 18% at 500 °C
        near(ammonia(&[200.0, 400.0]), 36.0, 5.0);
        near(ammonia(&[200.0, 500.0]), 18.0, 5.0);
        near((0..6000).map(|i| spread(i as f64 * 0.02 + 0.01, 400.0) * 0.02).sum(), 1.0, 0.01);
    }
}
