//! Circuits and capacitors.
use super::*;

const RHO: [f64; 3] = [4.9e-7, 1.1e-6, 1.7e-8];
fn wire(v: &[f64]) -> f64 {
    RHO[v[2] as usize] * v[0] / (PI * (v[1] / 2000.0).powi(2))
}
/// The pd across a component and the current through it, with 10 Ω in series with the diode.
fn part(v: &[f64]) -> (f64, f64) {
    let x = v[0];
    match v[1] as usize {
        0 => (x, x / 20.0),
        1 => (x, x.signum() * 0.09 * x.abs().powf(0.55)),
        _ => {
            if x <= 0.0 { return (x, 0.0) }
            let i = |u: f64| 1e-9 * ((u / 0.04).exp() - 1.0);
            let (mut a, mut b) = (0.0, x);
            for _ in 0..60 { let m = (a + b) / 2.0; if m + 10.0 * i(m) > x { b = m } else { a = m } }
            (a, i(a))
        }
    }
}
fn sensor(v: &[f64]) -> f64 {
    if v[0] == 0.0 { 10_000.0 * (3950.0 * (1.0 / (v[1] + 273.0) - 1.0 / 298.0)).exp() } else { 500_000.0 / (v[1] * 10.0 + 10.0) }
}
fn rc(v: &[f64]) -> f64 {
    v[0] * 1e3 * v[1] * 1e-6
}
fn plate(v: &[f64]) -> f64 {
    EPS * [1.0, 3.5, 6.0][v[2] as usize] * v[1] * 1e-4 / (v[0] * 1e-3)
}
fn cap(v: &[f64], t: f64) -> f64 {
    let f = (-t / rc(v)).exp();
    v[2] * if v[3] == 0.0 { f } else { 1.0 - f }
}

/// A loop of wire with a cell at the top left.
fn circuit(p: &mut Pic, x: f64, y: f64, w: f64, h: f64) {
    p.path([(x + 26.0, y), (x, y), (x, y + h), (x + w, y + h), (x + w, y), (x + 34.0, y)], "ink", 1.5);
    p.line(x + 26.0, y - 12.0, x + 26.0, y + 12.0, "ink", 1.5);
    p.line(x + 34.0, y - 6.0, x + 34.0, y + 6.0, "ink", 4.0);
}
/// Charges moving round the loop, at a speed that shows the current.
fn flow(p: &mut Pic, x: f64, y: f64, w: f64, h: f64, along: f64) {
    let total = 2.0 * (w + h);
    p.dots((0..14).map(|i| {
        let d = (along + i as f64 * total / 14.0).rem_euclid(total);
        if d < h { (x, y + d) } else if d < h + w { (x + d - h, y + h) } else if d < 2.0 * h + w { (x + w, y + h - (d - h - w)) } else { (x + w - (d - 2.0 * h - w), y) }
    }), 2.6, "blue");
}

pub const LABS: &[Lab] = &[
    Lab {
        id: "iv", topic: "p.elec", name: "Current–voltage characteristics", rp: 0,
        about: "Compare a resistor, a filament lamp and a diode by changing the pd and measuring the current.",
        set: &[s("Supply", "V", -6.0, 6.0, 0.2, 3.0), c("Component", &["Resistor", "Filament lamp", "Diode"])],
        run: ON,
        pic: |v, t, p| {
            let (u, i) = part(v);
            circuit(p, 20.0, 40.0, 130.0, 100.0);
            flow(p, 20.0, 40.0, 130.0, 100.0, t * i * 250.0);
            match v[1] as usize {
                0 => p.rect(65.0, 132.0, 40.0, 16.0, "card", "ink"),
                1 => { p.glow(60.0, 115.0, 50.0, 50.0, "#ffd84a", (i.abs() * 3.0).min(0.9)); p.circ(85.0, 140.0, 13.0, "card", "ink"); p.line(76.0, 131.0, 94.0, 149.0, "ink", 1.5); p.line(94.0, 131.0, 76.0, 149.0, "ink", 1.5) }
                _ => { p.area([(76.0, 130.0), (76.0, 150.0), (94.0, 140.0)], "card", "ink"); p.line(94.0, 130.0, 94.0, 150.0, "ink", 2.0) }
            }
            p.meter(85.0, 186.0, "Voltmeter", &fixed(u, 2, "V"));
            p.meter(150.0, 86.0, "Ammeter", &fixed(i * 1000.0, 0, "mA"));
            let at = |u: f64, i: f64| (275.0 + u * 12.0, 105.0 - (i / 0.3).clamp(-1.0, 1.0) * 85.0);
            p.line(200.0, 105.0, 350.0, 105.0, "mut", 1.0);
            p.line(275.0, 20.0, 275.0, 190.0, "mut", 1.0);
            p.text(350.0, 119.0, 'r', "mut", "V");
            p.text(281.0, 26.0, 'l', "mut", "I");
            p.path((0..=60).map(|k| part(&[-6.0 + k as f64 * 0.2, v[1]])).map(|(u, i)| at(u, i)), "a", 1.8);
            let q = at(u, i);
            p.circ(q.0, q.1, 4.5, "red", "ink");
            if i.abs() > 1e-6 { p.out("Resistance here", with(u / i, "Ω")) }
        },
        cols: &[Col("pd", "V", 0.004, 2), Col("Current", "mA", 0.01, 1)],
        read: |v, _| { let (u, i) = part(v); Ok(vec![u, i * 1000.0]) },
        vary: Some(0),
        graph: Some(Graph { x: ("pd / V", |r, _| r[0]), y: ("Current / mA", |r, _| r[1]), fit: None }),
        steps: &["Take readings from −6 V to 6 V for each component.", "Compare the shapes: only the resistor gives a straight line.", "The diode has another resistor in series to protect it, so its own pd stays small."],
        asks: &[
            ("Explain the shape for the filament lamp.", "As the current grows, the filament gets hotter. Its ions vibrate more, so electrons collide with them more often and the resistance rises. The graph curves towards the voltage axis."),
            ("Describe how a diode behaves.", "It hardly conducts backwards. Forwards, almost no current flows until about 0.6 V, and then the current rises steeply."),
        ],
    },
    Lab {
        id: "resistivity", topic: "p.elec", name: "Resistivity of a wire", rp: 5,
        about: "Measure the resistance of different lengths of wire, using a crocodile clip that slides along a ruler.",
        set: &[s("Length", "m", 0.1, 1.0, 0.05, 0.5), s("Diameter", "mm", 0.15, 0.5, 0.01, 0.28), c("Metal", &["Constantan", "Nichrome", "Copper"])],
        run: ON,
        pic: |v, t, p| {
            let r = wire(v);
            let end = 30.0 + v[0] * 290.0;
            p.rect(30.0, 128.0, 290.0, 16.0, "side", "mut");
            for i in 0..=10 { let x = 30.0 + i as f64 * 29.0; p.line(x, 128.0, x, 136.0, "ink", 1.0); if i % 2 == 0 { p.text(x, 158.0, 'm', "mut", &format!("{:.1}", i as f64 / 10.0)) } }
            p.text(180.0, 176.0, 'm', "mut", "Length in m");
            p.line(30.0, 120.0, 320.0, 120.0, "org", 0.8 + v[1] * 5.0);
            p.path([(30.0, 120.0), (30.0, 60.0), (end, 60.0), (end, 120.0)], "ink", 1.5);
            p.area([(end - 5.0, 104.0), (end + 5.0, 104.0), (end, 119.0)], "red", "ink");
            p.dots((0..8).map(|i| (30.0 + (t * 20.0 + i as f64 * (end - 30.0) / 8.0).rem_euclid(end - 30.0), 120.0)), 1.8, "blue");
            p.meter(30.0 + (end - 30.0).max(76.0) / 2.0, 60.0, "Ohmmeter", &with(r, "Ω"));
            p.out("Cross-sectional area", with(PI * (v[1] / 2000.0).powi(2), "m²"));
        },
        cols: &[Col("Length", "m", 0.002, 3), Col("Resistance", "Ω", 0.01, 3)],
        read: |v, _| Ok(vec![v[0], wire(v)]),
        vary: Some(0),
        graph: Some(Graph { x: ("Length / m", |r, _| r[0]), y: ("Resistance / Ω", |r, _| r[1]), fit: Some(|m, _, v| vec![res("Resistivity (gradient × area)", m * PI * (v[1] / 2000.0).powi(2), "Ω m", RHO[v[2] as usize])]) }),
        steps: &["Record the resistance for at least six lengths.", r"$R = \frac{\rho L}{A}$, so the gradient is $\frac{\rho}{A}$.", "Try copper. Its resistance is so small that it’s hard to measure well."],
        asks: &[
            ("Why keep the current small?", "A bigger current heats the wire, and its resistivity changes with temperature. Switch off between readings too."),
            ("How do you find the diameter well?", "Use a micrometer in several places along the wire and in different directions, take the mean, and check for a zero error."),
        ],
    },
    Lab {
        id: "emf", topic: "p.elec", name: "Emf and internal resistance", rp: 6,
        about: "Change the resistance connected to a cell and watch its terminal pd fall as the current rises.",
        set: &[s("Variable resistor", "Ω", 1.0, 50.0, 1.0, 10.0), s("Emf", "V", 1.0, 9.0, 0.5, 1.5), s("Internal resistance", "Ω", 0.2, 3.0, 0.1, 1.0)],
        run: ON,
        pic: |v, t, p| {
            let i = v[1] / (v[0] + v[2]);
            circuit(p, 40.0, 50.0, 210.0, 90.0);
            flow(p, 40.0, 50.0, 210.0, 90.0, t * (i * 45.0).min(90.0));
            p.rect(88.0, 42.0, 34.0, 16.0, "card", "ink");
            p.text(105.0, 54.0, 'm', "ink", "r");
            p.dash(54.0, 28.0, 130.0, 28.0, "mut");
            p.dash(54.0, 70.0, 130.0, 70.0, "mut");
            p.dash(54.0, 28.0, 54.0, 70.0, "mut");
            p.dash(130.0, 28.0, 130.0, 70.0, "mut");
            p.text(92.0, 20.0, 'm', "mut", "The cell");
            p.rect(120.0, 131.0, 50.0, 18.0, "card", "ink");
            p.arrow(125.0, 160.0, 165.0, 122.0, "ink");
            p.meter(145.0, 188.0, "Voltmeter", &fixed(v[1] - i * v[2], 2, "V"));
            p.meter(250.0, 95.0, "Ammeter", &fixed(i, 3, "A"));
            // where the volts go
            p.text(330.0, 20.0, 'm', "mut", "Emf");
            let lost = i * v[2] / v[1] * 160.0;
            p.rect(316.0, 28.0, 28.0, lost, "red", "none");
            p.rect(316.0, 28.0 + lost, 28.0, 160.0 - lost, "green", "none");
            p.out("Lost volts (red)", fixed(i * v[2], 2, "V"));
            p.out("Terminal pd (green)", fixed(v[1] - i * v[2], 2, "V"));
            p.out("Power to the resistor", with(i * i * v[0], "W"));
        },
        cols: &[Col("Current", "A", 0.006, 3), Col("Terminal pd", "V", 0.002, 3)],
        read: |v, _| { let i = v[1] / (v[0] + v[2]); Ok(vec![i, v[1] - i * v[2]]) },
        vary: Some(0),
        graph: Some(Graph { x: ("Current / A", |r, _| r[0]), y: ("Terminal pd / V", |r, _| r[1]), fit: Some(|m, c, v| vec![res("Emf (the intercept)", c, "V", v[1]), res("Internal resistance (minus the gradient)", -m, "Ω", v[2])]) }),
        steps: &["Change the resistor and record the current and the terminal pd. Small resistances spread the points out most.", r"$V = \varepsilon - Ir$, so the intercept is the emf and the gradient is $-r$.", "Find the resistance that gets the most power. It’s the same as the internal resistance."],
        asks: &[
            ("Why switch off between readings?", "A large current runs the cell down and warms it up, which changes its emf and internal resistance."),
            ("Why does a car’s lights dim when the engine starts?", "The starter motor draws a very large current, so more volts are lost across the battery’s internal resistance and the terminal pd falls."),
        ],
    },
    Lab {
        id: "divider", topic: "p.elec", name: "Sensing with a potential divider", rp: 0,
        about: "A thermistor or an LDR shares the supply with a fixed resistor, so the output changes with temperature or light.",
        set: &[c("Sensor", &["Thermistor", "LDR"]), s("Temperature (°C) or brightness (%)", "", 0.0, 100.0, 1.0, 25.0), s("Fixed resistor", "kΩ", 1.0, 20.0, 1.0, 10.0), s("Supply", "V", 3.0, 12.0, 0.5, 6.0)],
        run: ON,
        pic: |v, t, p| {
            let (r, f) = (sensor(v), v[2] * 1000.0);
            let out = v[3] * f / (r + f);
            p.path([(120.0, 20.0), (40.0, 20.0), (40.0, 190.0), (120.0, 190.0), (120.0, 20.0)], "ink", 1.5);
            p.line(28.0, 100.0, 52.0, 100.0, "ink", 1.5);
            p.line(34.0, 108.0, 46.0, 108.0, "ink", 4.0);
            p.rect(37.0, 101.0, 6.0, 6.0, "card", "none");
            p.dots((0..6).map(|i| (120.0, 190.0 - (t * 8000.0 * v[3] / (r + f) * 4.0 + i as f64 * 28.0).rem_euclid(168.0))), 2.2, "blue");
            p.rect(110.0, 42.0, 20.0, 44.0, "card", "ink");
            if v[0] == 0.0 { p.path([(100.0, 88.0), (108.0, 88.0), (134.0, 40.0)], "ink", 1.5) } else { p.arrow(88.0, 40.0, 106.0, 54.0, "org"); p.arrow(88.0, 54.0, 106.0, 68.0, "org") }
            p.rect(110.0, 126.0, 20.0, 44.0, "card", "ink");
            p.text(140.0, 60.0, 'l', "ink", &with(r, "Ω"));
            p.text(140.0, 152.0, 'l', "ink", &format!("{:.0} kΩ", v[2]));
            p.path([(120.0, 106.0), (240.0, 106.0)], "ink", 1.5);
            p.path([(120.0, 190.0), (240.0, 190.0)], "ink", 1.5);
            p.meter(262.0, 148.0, "Output", &fixed(out, 2, "V"));
            p.rect(316.0, 20.0, 26.0, 170.0, "side", "mut");
            p.rect(316.0, 190.0 - 170.0 * out / v[3], 26.0, 170.0 * out / v[3], "green", "none");
            p.out("Output", fixed(out, 2, "V"));
            p.out("Current", with(v[3] / (r + f), "A"));
        },
        cols: &[Col("Temperature or brightness", "", 0.0, 0), Col("Output", "V", 0.004, 2)],
        read: |v, _| Ok(vec![v[1], v[3] * v[2] * 1000.0 / (sensor(v) + v[2] * 1000.0)]),
        vary: Some(1),
        graph: Some(Graph { x: ("Temperature (°C) or brightness (%)", |r, _| r[0]), y: ("Output / V", |r, _| r[1]), fit: None }),
        steps: &["See how the output changes as the sensor warms up or gets brighter light.", "Change the fixed resistor. The output changes most quickly when the two resistances are about the same.", "Before you look, predict what swapping the two would do."],
        asks: &[
            ("Explain why the output rises when the thermistor warms up.", "Its resistance falls, because more charge carriers are released. It then takes a smaller share of the supply pd, leaving more across the fixed resistor."),
            ("How would you make a light that comes on in the dark?", "Take the output across the LDR instead. In the dark its resistance is large, so the output is large and can switch the light on."),
        ],
    },
    Lab {
        id: "capacitor", topic: "p.cap", name: "Charging and discharging a capacitor", rp: 9,
        about: "Charge or discharge a capacitor through a resistor, and record the pd as time passes.",
        set: &[s("Resistance", "kΩ", 10.0, 100.0, 5.0, 50.0), s("Capacitance", "µF", 20.0, 200.0, 10.0, 100.0), s("Supply", "V", 3.0, 12.0, 0.5, 9.0), c("The capacitor is", &["Discharging", "Charging"])],
        run: |v| 5.0 * rc(v),
        pic: |v, t, p| {
            let u = cap(v, t);
            let i = if v[3] == 0.0 { u } else { v[2] - u } / v[0];
            p.path([(94.0, 90.0), (94.0, 40.0), (20.0, 40.0), (20.0, 170.0), (94.0, 170.0), (94.0, 104.0)], "ink", 1.5);
            p.rect(36.0, 32.0, 40.0, 16.0, "card", "ink");
            if v[3] == 1.0 { p.rect(14.0, 98.0, 12.0, 10.0, "card", "none"); p.line(6.0, 98.0, 34.0, 98.0, "ink", 1.5); p.line(13.0, 108.0, 27.0, 108.0, "ink", 4.0) }
            p.line(74.0, 90.0, 114.0, 90.0, "ink", 3.0);
            p.line(74.0, 104.0, 114.0, 104.0, "ink", 3.0);
            let n = (u / v[2] * 6.0).round() as usize;
            for k in 0..n { p.text(80.0 + k as f64 * 6.0, 86.0, 'm', "red", "+"); p.text(80.0 + k as f64 * 6.0, 117.0, 'm', "blue", "−") }
            p.meter(60.0, 196.0, "Voltmeter", &fixed(u, 2, "V"));
            p.axes(160.0, 20.0, 185.0, 150.0, "Time", "pd");
            let end = 5.0 * rc(v);
            let at = |x: f64| (160.0 + x / end * 180.0, 170.0 - cap(v, x) / v[2] * 130.0);
            p.path((0..=60).map(|k| at(end * k as f64 / 60.0)), "line", 1.5);
            p.path((0..=60).map(|k| at(t * k as f64 / 60.0)), "a", 2.5);
            p.dash(at(rc(v)).0, 170.0, at(rc(v)).0, at(rc(v)).1, "mut");
            p.text(at(rc(v)).0, 183.0, 'm', "mut", "RC");
            let q = at(t);
            p.circ(q.0, q.1, 4.0, "a", "ink");
            p.out("Time", fixed(t, 1, "s"));
            p.out("Time constant RC", with(rc(v), "s"));
            p.out("Charge", with(u * v[1] * 1e-6, "C"));
            p.out("Current", with(i / 1000.0, "A"));
        },
        cols: &[Col("Time", "s", 0.004, 2), Col("pd", "V", 0.004, 2)],
        read: |v, t| Ok(vec![t, cap(v, t)]),
        vary: None,
        graph: Some(Graph { x: ("Time / s", |r, _| r[0]), y: (r"$\ln V$, or $\ln(V_0 - V)$ if charging", |r, v| (if v[3] == 0.0 { r[1] } else { v[2] - r[1] }).ln()), fit: Some(|m, _, v| vec![res("Time constant (minus 1 over the gradient)", -1.0 / m, "s", rc(v)), res("Capacitance (time constant ÷ resistance)", -1.0 / m / (v[0] * 1000.0), "F", v[1] * 1e-6)]) }),
        steps: &["Press play, then take readings as it runs. Taking them often at the start gives the best line, as the pd is large then.", r"$V = V_0 e^{-t/RC}$, so $\ln V = \ln V_0 - \frac{t}{RC}$: a straight line with gradient $-\frac{1}{RC}$.", "Halve the resistance and check that it takes half as long."],
        asks: &[
            ("What is the time constant?", r"The time for the pd, charge or current to fall to $\frac{1}{e}$ (about 37%) of its starting value while discharging. The time to halve is $0.69RC$."),
            ("Why use a large resistance?", "It makes the time constant long enough to take plenty of readings by hand. A data logger is better if it has to be short."),
        ],
    },
    Lab {
        id: "plates", topic: "p.cap", name: "A parallel-plate capacitor", rp: 0,
        about: "Change the gap, the area and the material between two plates, and measure the capacitance.",
        set: &[s("Gap", "mm", 0.5, 5.0, 0.1, 2.0), s("Area", "cm²", 100.0, 900.0, 50.0, 400.0), c("Between the plates", &["Air", "Paper", "Glass"])],
        run: STILL,
        pic: |v, _, p| {
            let (w, d) = (60.0 + v[1] * 0.16, 12.0 + v[0] * 16.0);
            let (x, y) = (130.0 - w / 2.0, 100.0 - d / 2.0);
            if v[2] > 0.0 { p.glow(x, y, w, d, if v[2] == 1.0 { "org" } else { "blue" }, 0.3) }
            p.rect(x, y - 6.0, w, 6.0, "red", "ink");
            p.rect(x, y + d, w, 6.0, "blue", "ink");
            for i in 0..7 { let q = x + w * (i as f64 + 0.5) / 7.0; p.arrow(q, y + 2.0, q, y + d - 2.0, "mut") }
            p.path([(130.0, y - 6.0), (130.0, 14.0), (290.0, 14.0), (290.0, 80.0)], "ink", 1.5);
            p.path([(130.0, y + d + 6.0), (130.0, 200.0), (290.0, 200.0), (290.0, 114.0)], "ink", 1.5);
            p.meter(290.0, 97.0, "Capacitance", &fixed(plate(v) * 1e12, 0, "pF"));
            p.out("Capacitance", with(plate(v), "F"));
            p.out("Relative permittivity", format!("{}", [1.0, 3.5, 6.0][v[2] as usize]));
        },
        cols: &[Col("Gap", "mm", 0.0, 1), Col("Capacitance", "pF", 0.01, 0)],
        read: |v, _| Ok(vec![v[0], plate(v) * 1e12]),
        vary: Some(0),
        graph: Some(Graph { x: ("1 ÷ gap / m⁻¹", |r, _| 1000.0 / r[0]), y: ("Capacitance / F", |r, _| r[1] * 1e-12), fit: Some(|m, _, v| vec![res("Permittivity of the material (gradient ÷ area)", m / (v[1] * 1e-4), "F m⁻¹", EPS * [1.0, 3.5, 6.0][v[2] as usize])]) }),
        steps: &["Change the gap and record the capacitance.", r"$C = \frac{A \varepsilon_0 \varepsilon_r}{d}$, so capacitance against $\frac{1}{d}$ is a straight line.", "Slide paper or glass in and see how many times bigger the capacitance gets."],
        asks: &[
            ("How does a dielectric increase the capacitance?", "Its molecules become polarised and line up with the field, making a field of their own in the opposite direction. That lowers the pd for the same charge, so the capacitance is greater."),
            ("The capacitor is charged and disconnected, then the gap is doubled. What happens?", r"The charge stays the same and the capacitance halves, so the pd doubles. The energy $\frac{Q^2}{2C}$ doubles too, from the work done pulling the plates apart."),
        ],
    },
];
