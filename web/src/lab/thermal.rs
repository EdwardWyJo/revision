//! Circular motion, oscillations, gases and heat.
use super::*;

const PLACES: [(&str, f64); 4] = [("Earth", G), ("Moon", 1.62), ("Mars", 3.71), ("Jupiter", 24.8)];
fn swing(v: &[f64]) -> f64 {
    let a = v[1].to_radians();
    2.0 * PI * (v[0] / PLACES[v[2] as usize].1).sqrt() * (1.0 + a * a / 16.0)
}
fn bounce(v: &[f64]) -> f64 {
    2.0 * PI * (v[0] / 1000.0 / v[1]).sqrt()
}
fn whirl(v: &[f64]) -> f64 {
    2.0 * PI * (v[2] / 1000.0 * v[1] / (v[0] / 1000.0 * G)).sqrt()
}
fn shake(f: f64, damp: f64) -> f64 {
    let z = [0.05, 0.12, 0.35][damp as usize];
    1.0 / ((1.0 - f * f).powi(2) + (2.0 * z * f).powi(2)).sqrt()
}
const GAS: f64 = 8.31;
fn volume(v: &[f64]) -> f64 {
    // in cm³
    v[1] * 1e-3 * GAS * (v[2] + 273.0) / (v[0] * 1000.0) * 1e6
}
const HEAT: [f64; 3] = [900.0, 385.0, 4180.0];
fn warm(v: &[f64], t: f64) -> f64 {
    let mc = v[1] * HEAT[v[2] as usize];
    // without insulation it loses 0.8 W for each degree above the room
    if v[3] == 0.0 { 20.0 + v[0] * t / mc } else { 20.0 + v[0] / 0.8 * (1.0 - (-0.8 * t / mc).exp()) }
}
/// Ice to steam: how hot 0.1 kg of it is once this many joules have gone in, and what it's doing.
fn melt(q: f64, m: f64) -> (f64, &'static str) {
    let steps = [(2100.0 * 20.0, -20.0, 0.0, "Ice warming up"), (3.34e5, 0.0, 0.0, "Melting"), (4180.0 * 100.0, 0.0, 100.0, "Water warming up"), (2.26e6, 100.0, 100.0, "Boiling"), (2000.0 * 20.0, 100.0, 120.0, "Steam warming up")];
    let mut left = q / m;
    for (need, a, b, say) in steps {
        if left <= need { return (a + (b - a) * left / need, say) }
        left -= need;
    }
    (120.0, "Steam")
}
const MELT: f64 = 2100.0 * 20.0 + 3.34e5 + 4180.0 * 100.0 + 2.26e6 + 2000.0 * 20.0;

pub const LABS: &[Lab] = &[
    Lab {
        id: "pendulum", topic: "p.circ", name: "The simple pendulum", rp: 7,
        about: "Time the swings of a small bob on a string, and use them to find g. You can take it to other planets too.",
        set: &[s("Length", "m", 0.2, 1.5, 0.05, 0.8), s("Starting angle", "°", 2.0, 40.0, 1.0, 8.0), c("Where", &["Earth", "Moon", "Mars", "Jupiter"])],
        run: ON,
        pic: |v, t, p| {
            let per = swing(v);
            let a = v[1].to_radians() * (2.0 * PI * t / per).cos();
            let l = v[0] * 118.0;
            let (x, y) = (130.0 + l * a.sin(), 16.0 + l * a.cos());
            p.rect(90.0, 8.0, 80.0, 8.0, "side", "ink");
            p.dash(130.0, 16.0, 130.0, 24.0 + l, "mut");
            p.line(130.0, 16.0, x, y, "ink", 1.5);
            p.circ(x, y, 9.0, "a", "ink");
            let k = a.sin() * 60.0 / v[1].to_radians().sin().max(0.05) * 0.5;
            p.arrow(x, y, x - k, y, "red");
            p.meter(300.0, 60.0, "Stopclock", &fixed(t, 2, "s"));
            p.text(300.0, 104.0, 'm', "mut", &format!("Swings: {}", (t / per).floor()));
            p.text(300.0, 122.0, 'm', "red", "Acceleration");
            p.out("Period", with(per, "s"));
            p.out("g here", with(PLACES[v[2] as usize].1, "m s⁻²"));
        },
        cols: &[Col("Length", "m", 0.0015, 3), Col("Time for 10 swings", "s", 0.004, 2)],
        read: |v, _| Ok(vec![v[0], 10.0 * swing(v)]),
        vary: Some(0),
        graph: Some(Graph { x: ("Length / m", |r, _| r[0]), y: ("Period² / s²", |r, _| (r[1] / 10.0).powi(2)), fit: Some(|m, _, v| vec![res(r"$g$ ($4\pi^2$ ÷ gradient)", 4.0 * PI * PI / m, "m s⁻²", PLACES[v[2] as usize].1 / (1.0 + v[1].to_radians().powi(2) / 16.0).powi(2))]) }),
        steps: &["Time ten swings, starting and stopping as the bob passes the middle, where it’s fastest.", "Change the length and repeat.", r"$T = 2\pi\sqrt{\frac{l}{g}}$, so $T^2$ against $l$ has gradient $\frac{4\pi^2}{g}$.", "Try a large angle. The formula only works for small ones, and the period gets a little longer."],
        asks: &[
            ("Why put a marker at the middle of the swing?", "The bob is moving fastest there, so it’s clearest when it passes, and the reaction-time uncertainty is smallest."),
            ("Why keep the angle below about 10°?", r"The formula uses $\sin\theta \approx \theta$, which only holds for small angles."),
            ("Does the mass of the bob matter?", "No. A bigger mass has a bigger restoring force but is harder to accelerate, and the two cancel."),
        ],
    },
    Lab {
        id: "spring", topic: "p.circ", name: "A mass on a spring", rp: 7,
        about: "Hang masses from a spring, set them bouncing and time the oscillations.",
        set: &[s("Mass", "g", 100.0, 800.0, 50.0, 400.0), s("Spring constant", "N m⁻¹", 15.0, 60.0, 1.0, 25.0), s("Amplitude", "cm", 1.0, 5.0, 0.5, 3.0)],
        run: ON,
        pic: |v, t, p| {
            let w = 2.0 * PI / bounce(v);
            let d = v[2] * 7.0 * (w * t).cos();
            let y = 100.0 + d;
            p.rect(60.0, 8.0, 80.0, 8.0, "side", "ink");
            p.spring(100.0, 16.0, y);
            p.rect(100.0 - 10.0 - v[0] / 60.0, y, 20.0 + v[0] / 30.0, 24.0, "a", "ink");
            p.dash(60.0, 100.0, 350.0, 100.0, "mut");
            p.path((0..=90).map(|i| (160.0 + i as f64 * 2.1, 100.0 + v[2] * 7.0 * (w * (t - i as f64 * 0.03)).cos())), "a", 1.8);
            p.arrow(60.0, y + 12.0, 60.0, y + 12.0 - d * 0.9, "red");
            p.text(6.0, 150.0, 'l', "red", "Resultant");
            p.text(6.0, 164.0, 'l', "red", "force");
            let e = 0.5 * v[1] * (v[2] / 100.0).powi(2);
            let pe = (w * t).cos().powi(2);
            p.text(160.0, 190.0, 'l', "mut", "Kinetic");
            p.rect(216.0, 180.0, 130.0 * (1.0 - pe), 12.0, "green", "none");
            p.text(160.0, 208.0, 'l', "mut", "Potential");
            p.rect(216.0, 198.0, 130.0 * pe, 12.0, "org", "none");
            p.out("Period", with(2.0 * PI / w, "s"));
            p.out("Greatest speed", with(w * v[2] / 100.0, "m s⁻¹"));
            p.out("Total energy", with(e, "J"));
        },
        cols: &[Col("Mass", "g", 0.0, 0), Col("Time for 10 bounces", "s", 0.004, 2)],
        read: |v, _| Ok(vec![v[0], 10.0 * bounce(v)]),
        vary: Some(0),
        graph: Some(Graph { x: ("Mass / kg", |r, _| r[0] / 1000.0), y: ("Period² / s²", |r, _| (r[1] / 10.0).powi(2)), fit: Some(|m, _, v| vec![res(r"Spring constant ($4\pi^2$ ÷ gradient)", 4.0 * PI * PI / m, "N m⁻¹", v[1])]) }),
        steps: &["Time ten bounces for each mass.", r"$T = 2\pi\sqrt{\frac{m}{k}}$, so $T^2$ against $m$ has gradient $\frac{4\pi^2}{k}$.", "Change the amplitude. The period stays the same."],
        asks: &[
            ("Where are the speed and acceleration greatest?", "The speed is greatest at the middle, where the acceleration is zero. The acceleration is greatest at the ends, where the speed is zero."),
            ("A real graph doesn’t quite go through the origin. Why?", "The spring has mass, and part of it moves too. It gives a small positive intercept, but doesn’t change the gradient."),
        ],
    },
    Lab {
        id: "whirl", topic: "p.circ", name: "Circular motion", rp: 0,
        about: "Whirl a bung in a horizontal circle. Its string runs through a tube to a hanging mass that gives the centripetal force.",
        set: &[s("Hanging mass", "g", 50.0, 400.0, 25.0, 150.0), s("Radius", "m", 0.2, 1.0, 0.05, 0.6), s("Mass of the bung", "g", 10.0, 50.0, 5.0, 20.0)],
        run: ON,
        pic: |v, t, p| {
            let per = whirl(v);
            let a = 2.0 * PI * t / per;
            let r = 30.0 + v[1] * 60.0;
            let (cx, cy) = (110.0, 100.0);
            p.circ(cx, cy, r, "none", "line");
            let (x, y) = (cx + r * a.cos(), cy + r * a.sin());
            p.line(cx, cy, x, y, "ink", 1.2);
            p.circ(cx, cy, 5.0, "side", "ink");
            p.circ(x, y, 5.0 + v[2] / 10.0, "org", "ink");
            p.arrow(x, y, x - 0.55 * r * a.cos(), y - 0.55 * r * a.sin(), "red");
            p.arrow(x, y, x - 34.0 * a.sin(), y + 34.0 * a.cos(), "blue");
            p.text(110.0, 212.0, 'm', "mut", "Seen from above");
            p.line(290.0, 60.0, 290.0, 130.0, "ink", 1.2);
            p.rect(284.0, 50.0, 12.0, 44.0, "side", "ink");
            p.line(290.0, 50.0, 344.0, 50.0, "ink", 1.2);
            p.circ(344.0, 50.0, 6.0, "org", "ink");
            p.rect(276.0, 130.0, 28.0, 10.0 + v[0] / 12.0, "a", "ink");
            p.text(290.0, 212.0, 'm', "mut", "From the side");
            p.text(222.0, 18.0, 'l', "red", "Force and acceleration");
            p.text(222.0, 34.0, 'l', "blue", "Velocity");
            p.out("Period", with(per, "s"));
            p.out("Speed", with(2.0 * PI * v[1] / per, "m s⁻¹"));
            p.out("Centripetal force", with(v[0] / 1000.0 * G, "N"));
        },
        cols: &[Col("Hanging mass", "g", 0.0, 0), Col("Time for 10 turns", "s", 0.01, 2)],
        read: |v, _| Ok(vec![v[0], 10.0 * whirl(v)]),
        vary: Some(0),
        graph: Some(Graph { x: ("1 ÷ period² / s⁻²", |r, _| (10.0 / r[1]).powi(2)), y: ("Force / N", |r, _| r[0] / 1000.0 * G), fit: Some(|m, _, v| vec![res(r"Mass of the bung (gradient ÷ $4\pi^2 r$)", m / (4.0 * PI * PI * v[1]), "kg", v[2] / 1000.0)]) }),
        steps: &["Whirl at a steady radius and time ten turns.", r"$F = m\omega^2 r = \frac{4\pi^2 m r}{T^2}$, so force against $\frac{1}{T^2}$ is a straight line."],
        asks: &[
            ("The speed is constant, so why is there an acceleration?", "Velocity has a direction as well as a size, and the direction keeps changing. The acceleration points to the centre."),
            ("What happens if the string breaks?", "There’s no centripetal force any more, so the bung carries on in a straight line along the tangent, falling as it goes."),
        ],
    },
    Lab {
        id: "resonance", topic: "p.circ", name: "Forced vibrations and resonance", rp: 0,
        about: "Shake a mass on a spring at different frequencies. Left alone it would vibrate at 1 Hz.",
        set: &[s("Driving frequency", "Hz", 0.2, 2.0, 0.05, 0.6), c("Damping", &["Light", "Medium", "Heavy"])],
        run: ON,
        pic: |v, t, p| {
            let a = shake(v[0], v[1]);
            let w = 2.0 * PI * v[0];
            let z = [0.05, 0.12, 0.35][v[1] as usize];
            let lag = (2.0 * z * v[0]).atan2(1.0 - v[0] * v[0]);
            let top = 22.0 + 5.0 * (w * t).cos();
            let y = 104.0 + 5.0 * a * (w * t - lag).cos();
            p.rect(50.0, top - 6.0, 60.0, 6.0, "org", "ink");
            p.spring(80.0, top, y);
            p.rect(62.0, y, 36.0, 24.0, "a", "ink");
            p.dash(20.0, 104.0, 140.0, 104.0, "line");
            p.axes(180.0, 16.0, 165.0, 160.0, "Driving frequency / Hz", "Amplitude");
            let at = |f: f64, d: f64| (180.0 + f / 2.0 * 160.0, 176.0 - shake(f, d) / 10.2 * 150.0);
            for d in [0.0, 1.0, 2.0] { p.path((2..=100).map(|i| at(i as f64 * 0.02, d)), if d == v[1] { "a" } else { "line" }, if d == v[1] { 2.0 } else { 1.2 }) }
            p.dash(260.0, 176.0, 260.0, 26.0, "mut");
            let q = at(v[0], v[1]);
            p.circ(q.0, q.1, 5.0, "red", "ink");
            p.out("Amplitude", format!("{} times the driver’s", num(a)));
            p.out("Lag behind the driver", fixed(lag.to_degrees(), 0, "°"));
        },
        cols: &[Col("Driving frequency", "Hz", 0.0, 2), Col("Amplitude", "mm", 0.01, 1)],
        read: |v, _| Ok(vec![v[0], 5.0 * shake(v[0], v[1])]),
        vary: Some(0),
        graph: Some(Graph { x: ("Driving frequency / Hz", |r, _| r[0]), y: ("Amplitude / mm", |r, _| r[1]), fit: None }),
        steps: &["Sweep the frequency slowly past 1 Hz, taking more readings near the peak.", "Repeat with heavier damping. The peak gets lower and wider, and moves to a slightly lower frequency.", "Watch the timing: in step well below 1 Hz, a quarter cycle behind at resonance, and opposite well above it."],
        asks: &[
            ("What is resonance?", "When the driving frequency equals the natural frequency of the system, energy is transferred most efficiently and the amplitude is at its greatest."),
            ("Give one use of damping.", "Car suspension is damped so the car doesn’t keep bouncing after a bump. Tall buildings and bridges are damped so wind and footsteps can’t build up large vibrations."),
        ],
    },
    Lab {
        id: "boyle", topic: "p.therm", name: "Boyle’s law", rp: 8,
        about: "Squeeze a trapped gas slowly, so that its temperature stays the same, and see how its volume changes.",
        set: &[s("Pressure", "kPa", 100.0, 350.0, 10.0, 150.0), s("Amount of gas", "mmol", 0.5, 2.0, 0.1, 1.0), s("Temperature", "°C", 0.0, 100.0, 5.0, 20.0)],
        run: ON,
        pic: |v, t, p| {
            let vol = volume(v);
            let l = 14.0 + vol * 3.6;
            p.rect(40.0, 60.0, 250.0, 60.0, "side", "ink");
            p.rect(41.0, 61.0, l, 58.0, "card", "none");
            p.rect(40.0 + l, 60.0, 10.0, 60.0, "mut", "ink");
            p.rect(50.0 + l, 84.0, (300.0 - l).max(20.0).min(295.0 - l + 5.0), 12.0, "side", "ink");
            let sp = 60.0 * ((v[2] + 273.0) / 293.0).sqrt();
            gas(p, (v[1] * 18.0) as usize, t * sp, 45.0, 65.0, l - 9.0, 50.0);
            for i in 0..=6 { let x = 40.0 + 14.0 + i as f64 * 36.0; p.line(x, 120.0, x, 127.0, "ink", 1.0); p.text(x, 140.0, 'm', "mut", &(i * 10).to_string()) }
            p.text(290.0, 158.0, 'r', "mut", "Volume in cm³");
            p.meter(70.0, 190.0, "Pressure", &fixed(v[0], 0, "kPa"));
            p.out("Volume", fixed(vol, 1, "cm³"));
            p.out("Pressure × volume", with(v[0] * 1000.0 * vol * 1e-6, "J"));
        },
        cols: &[Col("Pressure", "kPa", 0.0, 0), Col("Volume", "cm³", 0.008, 1)],
        read: |v, _| Ok(vec![v[0], volume(v)]),
        vary: Some(0),
        graph: Some(Graph { x: ("1 ÷ volume / m⁻³", |r, _| 1e6 / r[1]), y: ("Pressure / Pa", |r, _| r[0] * 1000.0), fit: Some(|m, _, v| vec![res("Amount of gas (gradient ÷ $RT$)", m / GAS / (v[2] + 273.0), "mol", v[1] * 1e-3)]) }),
        steps: &["Change the pressure and record the volume. Wait a moment between readings, so the gas gets back to room temperature.", r"$pV$ is constant, so pressure against $\frac{1}{V}$ is a straight line through the origin with gradient $nRT$."],
        asks: &[
            ("Why change the pressure slowly?", "Squeezing a gas quickly does work on it and warms it up. The law only holds at constant temperature."),
            ("Explain Boyle’s law using molecules.", "In a smaller volume at the same speed, the molecules hit the walls more often. The rate of change of momentum is greater, so the force and the pressure are too."),
        ],
    },
    Lab {
        id: "charles", topic: "p.therm", name: "Charles’s law and absolute zero", rp: 8,
        about: "Warm some air trapped under a drop of liquid in a thin tube. The pressure stays the same as the air expands.",
        set: &[s("Temperature", "°C", 0.0, 90.0, 5.0, 20.0), s("Length at 0 °C", "mm", 100.0, 200.0, 10.0, 150.0)],
        run: STILL,
        pic: |v, _, p| {
            let l = v[1] * (v[0] + 273.0) / 273.0;
            let k = 0.6;
            p.rect(40.0, 24.0, 100.0, 184.0, "card", "ink");
            p.glow(41.0, 30.0, 98.0, 177.0, if v[0] > 50.0 { "red" } else { "blue" }, 0.12 + (v[0] - 45.0).abs() / 300.0);
            p.rect(82.0, 14.0, 12.0, 188.0, "side", "ink");
            p.rect(83.0, 202.0 - l * k, 10.0, l * k - 1.0, "card", "none");
            p.rect(83.0, 196.0 - l * k, 10.0, 7.0, "org", "none");
            p.line(110.0, 202.0, 110.0, 40.0, "mut", 1.0);
            for i in 0..=5 { let y = 202.0 - i as f64 * 50.0 * k; p.line(106.0, y, 110.0, y, "mut", 1.0); p.text(114.0, y + 4.0, 'l', "mut", &(i * 50).to_string()) }
            p.line(60.0, 60.0, 60.0, 190.0, "red", 4.0);
            p.circ(60.0, 192.0, 6.0, "red", "none");
            // the line carried back to where the length would be nothing
            p.axes(190.0, 40.0, 155.0, 130.0, "Temperature / °C", "");
            let at = |t: f64| (190.0 + (t + 280.0) / 380.0 * 150.0, 170.0 - v[1] * (t + 273.0) / 273.0 / 270.0 * 120.0);
            let (a, b, z) = (at(0.0), at(90.0), at(-273.0));
            p.dash(z.0, z.1, a.0, a.1, "mut");
            p.line(a.0, a.1, b.0, b.1, "a", 2.0);
            p.text(z.0 + 2.0, 34.0 + 150.0, 'l', "ink", "−273");
            let q = at(v[0]);
            p.circ(q.0, q.1, 4.0, "red", "ink");
            p.text(194.0, 34.0, 'l', "mut", "Length of the air");
            p.out("Length of the air", fixed(l, 1, "mm"));
            p.out("In kelvin", fixed(v[0] + 273.0, 0, "K"));
        },
        cols: &[Col("Temperature", "°C", 0.0, 0), Col("Length", "mm", 0.0025, 1)],
        read: |v, _| Ok(vec![v[0], v[1] * (v[0] + 273.0) / 273.0]),
        vary: Some(0),
        graph: Some(Graph { x: ("Temperature / °C", |r, _| r[0]), y: ("Length / mm", |r, _| r[1]), fit: Some(|m, c, _| vec![res("Absolute zero (minus intercept ÷ gradient)", -c / m, "°C", -273.0)]) }),
        steps: &["Record the length at temperatures from 0 °C to 90 °C, stirring the water first.", r"The tube is the same width all along, so length stands for volume. $\frac{V}{T}$ is constant, with $T$ in kelvin.", "Carry the line back to where the length is zero. That’s absolute zero."],
        asks: &[
            ("Why is the result for absolute zero so uncertain?", "The readings only cover 0 °C to 100 °C, but the line has to be carried back almost three times as far. A small change in gradient moves the answer a lot."),
            ("Why stir the water and wait?", "So the trapped air is at the same temperature as the thermometer."),
        ],
    },
    Lab {
        id: "gas", topic: "p.therm", name: "Molecules in a box", rp: 0,
        about: "Change the temperature, volume and number of molecules, and see where pressure comes from.",
        set: &[s("Temperature", "K", 100.0, 900.0, 50.0, 300.0), s("Volume", "× 10⁻²⁵ m³", 2.0, 10.0, 0.5, 6.0), s("Molecules", "", 10.0, 80.0, 5.0, 40.0)],
        run: ON,
        pic: |v, t, p| {
            let w = 26.0 * v[1];
            p.rect(14.0, 20.0, w, 160.0, "card", "ink");
            p.rect(14.0 + w, 16.0, 8.0, 168.0, "mut", "ink");
            gas(p, v[2] as usize, t * 90.0 * (v[0] / 300.0).sqrt(), 18.0, 24.0, w - 8.0, 152.0);
            p.text(14.0, 200.0, 'l', "mut", "Real molecules also hit each other");
            let pr = v[2] * 1.38e-23 * v[0] / (v[1] * 1e-25);
            p.rect(320.0, 20.0, 18.0, 160.0, "side", "ink");
            let h = (pr / 5.0e6 * 160.0).min(160.0);
            p.rect(320.0, 180.0 - h, 18.0, h, "red", "none");
            p.text(329.0, 200.0, 'm', "mut", "p");
            p.out("Pressure", with(pr, "Pa"));
            p.out("Mean kinetic energy", with(1.5 * 1.38e-23 * v[0], "J"));
            p.out("Rms speed (nitrogen)", with((3.0 * 1.38e-23 * v[0] / 4.65e-26).sqrt(), "m s⁻¹"));
        },
        cols: &[Col("Temperature", "K", 0.0, 0), Col("Pressure", "kPa", 0.01, 0)],
        read: |v, _| Ok(vec![v[0], v[2] * 1.38e-23 * v[0] / (v[1] * 1e-25) / 1000.0]),
        vary: Some(0),
        graph: Some(Graph { x: ("Temperature / K", |r, _| r[0]), y: ("Pressure / Pa", |r, _| r[1] * 1000.0), fit: Some(|m, _, v| vec![res(r"Boltzmann constant (gradient × $\frac{V}{N}$)", m * v[1] * 1e-25 / v[2], "J K⁻¹", 1.38e-23)]) }),
        steps: &["Double the temperature in kelvin. The pressure doubles, but the speed only goes up by $\\sqrt{2}$.", "Halve the volume. The molecules hit the walls twice as often.", r"$pV = NkT$ links them all."],
        asks: &[
            ("Give three assumptions of kinetic theory.", "Any three of these: there are many molecules moving randomly; their own volume is tiny compared with the gas; collisions are perfectly elastic; collisions take almost no time compared with the time between them; there are no forces between them except in collisions."),
            ("How do molecules cause pressure?", r"Each one’s momentum changes by $2mv$ when it bounces off a wall. By Newton’s second law the wall exerts a force on it, and by the third it exerts an equal force on the wall. Pressure is the total force over the area."),
        ],
    },
    Lab {
        id: "shc", topic: "p.therm", name: "Specific heat capacity", rp: 0,
        about: "Heat a block, or some water, with an electric heater and record its temperature as time passes.",
        set: &[s("Heater power", "W", 20.0, 60.0, 5.0, 50.0), s("Mass", "kg", 0.5, 2.0, 0.1, 1.0), c("Material", &["Aluminium", "Copper", "Water"]), c("Insulation", &["On", "Off"])],
        run: |_| 20.0,
        pic: |v, t, p| {
            let now = warm(v, t * 30.0);
            let w = 60.0 + v[1] * 30.0;
            if v[3] == 0.0 { p.rect(40.0, 66.0, w + 20.0, 126.0, "#d8c48a", "ink") }
            p.rect(50.0, 76.0, w, 106.0, ["#aab4bd", "#c47f4e", "#6fb1e4"][v[2] as usize], "ink");
            p.glow(50.0, 76.0, w, 106.0, "#ff4a2a", (now - 20.0) / 160.0);
            p.rect(64.0, 40.0, 10.0, 110.0, "red", "ink");
            p.text(69.0, 32.0, 'm', "mut", "Heater");
            p.rect(30.0 + w, 40.0, 5.0, 100.0, "card", "ink");
            p.meter(300.0, 50.0, "Thermometer", &fixed(now, 1, "°C"));
            p.meter(300.0, 100.0, "Clock", &fixed(t * 30.0, 0, "s"));
            p.text(300.0, 146.0, 'm', "mut", "30 times faster");
            p.text(300.0, 162.0, 'm', "mut", "than real life");
            p.out("Energy supplied", with(v[0] * t * 30.0, "J"));
            p.out("Temperature rise", fixed(now - 20.0, 1, "K"));
        },
        cols: &[Col("Time", "s", 0.0, 0), Col("Temperature", "°C", 0.004, 1)],
        read: |v, t| Ok(vec![t * 30.0, warm(v, t * 30.0)]),
        vary: None,
        graph: Some(Graph { x: ("Time / s", |r, _| r[0]), y: ("Temperature / °C", |r, _| r[1]), fit: Some(|m, _, v| if v[3] == 0.0 { vec![res(r"Specific heat capacity, $\frac{P}{m \times \text{gradient}}$", v[0] / (v[1] * m), "J kg⁻¹ K⁻¹", HEAT[v[2] as usize])] } else { vec![] }) }),
        steps: &["Press play and take readings as it warms up.", r"$P t = m c \Delta\theta$, so temperature against time has gradient $\frac{P}{mc}$.", "Take the insulation off. The line curves over as more energy escapes, and your answer would come out too big."],
        asks: &[
            ("Why does losing heat make the answer too big?", "Some of the energy supplied goes to the surroundings, so the temperature rises less. Dividing by a smaller rise gives a larger specific heat capacity."),
            ("Name two ways to improve it.", "Insulate the block. Put a drop of oil in the thermometer’s hole for better contact. You could also start as far below room temperature as you finish above it, so gains and losses roughly cancel."),
        ],
    },
    Lab {
        id: "latent", topic: "p.therm", name: "Ice to steam", rp: 0,
        about: "Heat ice from −20 °C until it’s all steam. Watch what happens to the temperature while it melts and boils.",
        set: &[s("Heater power", "W", 100.0, 1000.0, 50.0, 500.0), s("Mass of ice", "kg", 0.05, 0.5, 0.05, 0.1)],
        run: |_| 24.0,
        pic: |v, t, p| {
            let all = MELT * v[1];
            // it slows down for the ice and the water, which would otherwise be over in a moment
            let f = |x: f64| { let x = x / 24.0; if x < 0.6 { x / 0.6 * 0.28 } else { 0.28 + (x - 0.6) / 0.4 * 0.72 } };
            let q = f(t) * all;
            let (temp, say) = melt(q, v[1]);
            p.axes(52.0, 16.0, 292.0, 150.0, "Energy supplied", "");
            let at = |q: f64| (52.0 + q / all * 288.0, 142.0 - melt(q, v[1]).0 * 0.95);
            for d in [0.0, 100.0] { let y = 142.0 - d * 0.95; p.dash(52.0, y, 340.0, y, "line"); p.text(47.0, y + 4.0, 'r', "mut", &format!("{d} °C")) }
            p.path((0..=240).map(|i| at(all * i as f64 / 240.0)), "line", 1.5);
            p.path((0..=240).map(|i| at(q * i as f64 / 240.0)), "a", 2.6);
            let k = at(q);
            p.circ(k.0, k.1, 4.5, "red", "ink");
            p.text(180.0, 206.0, 'm', "ink", say);
            p.out("Temperature", fixed(temp, 0, "°C"));
            p.out("Energy so far", with(q, "J"));
            p.out("Time it would take", with(q / v[0] / 60.0, "min"));
        },
        cols: &[], read: NONE, vary: None, graph: None,
        steps: &["Before you play it, sketch what you think the graph will look like.", "Compare the flat parts. Boiling takes nearly seven times as much energy as melting."],
        asks: &[
            ("Why doesn’t the temperature rise while it melts?", "The energy goes into breaking bonds, which increases the potential energy of the molecules. Their mean kinetic energy, and so the temperature, stays the same."),
            ("Why is the latent heat of vaporisation so much larger than that of fusion?", "The molecules have to be separated completely, and the gas does work pushing back the atmosphere as it expands. In melting, only some of the bonds are broken."),
        ],
    },
];

/// Molecules bouncing around a box. `far` is how far each has gone.
fn gas(p: &mut Pic, n: usize, far: f64, x: f64, y: f64, w: f64, h: f64) {
    let fold = |d: f64, l: f64| { let m = d.rem_euclid(2.0 * l); if m > l { 2.0 * l - m } else { m } };
    let mut r = Rng::new(77);
    p.dots((0..n).map(|_| {
        let (a, sp) = (r.int(0, 6283) as f64 / 1000.0, 0.5 + r.int(0, 1000) as f64 / 1000.0);
        let (sx, sy) = (r.int(0, 1000) as f64 / 1000.0 * w, r.int(0, 1000) as f64 / 1000.0 * h);
        (x + fold(sx + far * sp * a.cos(), w.max(1.0)), y + fold(sy + far * sp * a.sin(), h.max(1.0)))
    }).collect::<Vec<_>>(), 3.0, "blue");
}
