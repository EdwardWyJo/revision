//! Gravitational, electric and magnetic fields.
use super::*;

const GM: [(&str, f64, f64); 3] = [("Earth", 5.97e24, 6.37e6), ("Mars", 6.42e23, 3.39e6), ("Jupiter", 1.90e27, 6.99e7)];
const BIG_G: f64 = 6.67e-11;
/// Radius of the orbit in metres, and its period in seconds.
fn orbit(v: &[f64]) -> (f64, f64) {
    let (_, m, r) = GM[v[1] as usize];
    let r = r * v[0];
    (r, 2.0 * PI * (r * r * r / BIG_G / m).sqrt())
}
fn coil(v: &[f64]) -> f64 {
    // the peak emf in a search coil of area 2 cm² with 50 Hz ac
    2.0 * PI * 50.0 * v[2] * 1e-3 * 2e-4 * v[1] * v[0].to_radians().cos()
}
/// Flux through a coil as a magnet falls through it, in Wb, with y the distance below its middle in m.
fn flux(y: f64) -> f64 {
    2.0e-5 / (1.0 + (y / 0.02).powi(2)).powf(1.5)
}
fn drop(v: &[f64], t: f64) -> (f64, f64) {
    // starts far enough up to be moving at the right speed when it reaches the coil
    let h = v[0] / 100.0;
    let y = 0.5 * G * t * t - h;
    (y, -v[1] * (flux(y + G * t * 1e-5) - flux(y - G * t * 1e-5)) / 2e-5)
}
fn peak(v: &[f64]) -> f64 {
    let end = (2.0 * (v[0] / 100.0 + 0.15) / G).sqrt();
    (0..=1500).map(|i| drop(v, end * i as f64 / 1500.0).1.abs()).fold(0.0, f64::max)
}
fn beam(v: &[f64]) -> f64 {
    (2.0 * ME * v[1] / E).sqrt() / (v[0] * 1e-3)
}

pub const LABS: &[Lab] = &[
    Lab {
        id: "orbit", topic: "p.grav", name: "Satellites in orbit", rp: 0,
        about: "Put a satellite in orbit at different heights and compare its speed and period.",
        set: &[s("Radius of the orbit", "planet radii", 1.1, 8.0, 0.1, 3.0), c("Planet", &["Earth", "Mars", "Jupiter"])],
        run: ON,
        pic: |v, t, p| {
            let (r, per) = orbit(v);
            let near = orbit(&[1.1, v[1]]).1;
            let a = 2.0 * PI * t / (2.0 * per / near);
            let k = 12.0;
            let (cx, cy) = (130.0, 110.0);
            p.circ(cx, cy, v[0] * k, "none", "line");
            p.circ(cx, cy, k, ["#3f7fd0", "#c4633a", "#c9a06a"][v[1] as usize], "ink");
            let (x, y) = (cx + v[0] * k * a.cos(), cy - v[0] * k * a.sin());
            p.arrow(x, y, x - (18.0 * a.cos()).clamp(-40.0, 40.0), y + 18.0 * a.sin(), "red");
            p.arrow(x, y, x - 34.0 / v[0].sqrt() * a.sin(), y - 34.0 / v[0].sqrt() * a.cos(), "blue");
            p.circ(x, y, 4.0, "a", "ink");
            p.text(252.0, 30.0, 'l', "red", "Force");
            p.text(252.0, 48.0, 'l', "blue", "Velocity");
            p.text(252.0, 190.0, 'l', "mut", GM[v[1] as usize].0);
            p.out("Radius", with(r, "m"));
            p.out("Speed", with(2.0 * PI * r / per, "m s⁻¹"));
            p.out("Period", if per < 7200.0 { fixed(per / 60.0, 0, "minutes") } else { fixed(per / 3600.0, 1, "hours") });
            p.out("Field strength there", with(BIG_G * GM[v[1] as usize].1 / r / r, "N kg⁻¹"));
        },
        cols: &[Col("Radius", "× 10⁶ m", 0.002, 2), Col("Period", "s", 0.003, 0)],
        read: |v, _| { let (r, t) = orbit(v); Ok(vec![r / 1e6, t]) },
        vary: Some(0),
        graph: Some(Graph { x: ("Radius³ / m³", |r, _| (r[0] * 1e6).powi(3)), y: ("Period² / s²", |r, _| r[1] * r[1]), fit: Some(|m, _, v| vec![res(r"Mass of the planet, $\frac{4\pi^2}{G \times \text{gradient}}$", 4.0 * PI * PI / BIG_G / m, "kg", GM[v[1] as usize].1)]) }),
        steps: &["Move the satellite further out. It goes slower, and takes much longer to get round.", "Around the Earth, find the radius where the period is 24 hours. That’s a geostationary orbit, if it’s above the equator.", r"$T^2 = \frac{4\pi^2}{GM} r^3$, so the gradient gives the planet’s mass."],
        asks: &[
            (r"Derive $T^2 \propto r^3$.", r"Gravity provides the centripetal force: $\frac{GMm}{r^2} = m\omega^2 r$. With $\omega = \frac{2\pi}{T}$ this gives $T^2 = \frac{4\pi^2 r^3}{GM}$, where everything but $r$ is constant."),
            ("What are geostationary and low polar orbits used for?", "Geostationary satellites stay above one place, so they suit communications and TV. Low polar ones pass over the whole surface as the Earth turns, and are close enough to see detail, so they suit weather and spying."),
        ],
    },
    Lab {
        id: "coulomb", topic: "p.efield", name: "Coulomb’s law", rp: 0,
        about: "One charged ball stands on a balance with another above it. The change in the reading gives the force between them.",
        set: &[s("Distance between centres", "cm", 3.0, 15.0, 0.5, 6.0), s("Lower charge", "nC", 5.0, 50.0, 5.0, 30.0), s("Upper charge", "nC", -50.0, 50.0, 5.0, 30.0)],
        run: STILL,
        pic: |v, _, p| {
            let f = v[1] * v[2] * 1e-18 / (4.0 * PI * EPS * (v[0] / 100.0).powi(2));
            let y = 158.0 - v[0] * 8.0;
            p.rect(80.0, 184.0, 100.0, 24.0, "side", "ink");
            p.rect(90.0, 178.0, 80.0, 6.0, "side", "ink");
            p.line(130.0, 178.0, 130.0, 158.0, "mut", 3.0);
            p.line(130.0, 0.0, 130.0, y, "mut", 3.0);
            let sign = |q: f64| if q >= 0.0 { ("red", "+") } else { ("blue", "−") };
            p.circ(130.0, 158.0, 11.0, sign(v[1]).0, "ink");
            p.text(130.0, 162.0, 'm', "card", "+");
            p.circ(130.0, y, 11.0, if v[2] == 0.0 { "side" } else { sign(v[2]).0 }, "ink");
            p.text(130.0, y + 4.0, 'm', "card", if v[2] == 0.0 { "" } else { sign(v[2]).1 });
            let l = (f.abs() * 1e3 * 12.0).min(46.0) * f.signum();
            p.arrow(152.0, 158.0, 152.0, 158.0 + l, "a");
            p.arrow(152.0, y, 152.0, y - l, "a");
            p.dash(40.0, y, 118.0, y, "mut");
            p.dash(40.0, 158.0, 118.0, 158.0, "mut");
            p.text(48.0, (y + 158.0) / 2.0 + 4.0, 'm', "ink", &format!("{} cm", v[0]));
            p.meter(260.0, 192.0, "Balance", &fixed(f / G * 1e3, 3, "g"));
            p.text(212.0, 80.0, 'l', "mut", if v[2] == 0.0 { "No force" } else if f > 0.0 { "They repel" } else { "They attract" });
            p.out("Force", with(f, "N"));
        },
        cols: &[Col("Distance", "cm", 0.002, 2), Col("Force", "mN", 0.012, 3)],
        read: |v, _| Ok(vec![v[0], v[1] * v[2] * 1e-18 / (4.0 * PI * EPS * (v[0] / 100.0).powi(2)) * 1000.0]),
        vary: Some(0),
        graph: Some(Graph { x: ("1 ÷ distance² / m⁻²", |r, _| (100.0 / r[0]).powi(2)), y: ("Force / N", |r, _| r[1] / 1000.0), fit: Some(|m, _, v| if v[2] == 0.0 { vec![] } else { vec![res(r"$\varepsilon_0$, from $\frac{Q_1 Q_2}{4\pi \times \text{gradient}}$", v[1] * v[2] * 1e-18 / (4.0 * PI * m), "F m⁻¹", EPS)] }) }),
        steps: &["Change the distance and record the force. Halve the distance and it’s four times as big.", "Make the upper charge negative. The balance reading goes down, because the ball is pulled up.", r"$F = \frac{1}{4\pi\varepsilon_0} \frac{Q_1 Q_2}{r^2}$, so force against $\frac{1}{r^2}$ is a straight line."],
        asks: &[
            ("Compare electric and gravitational forces.", "Both follow an inverse-square law and act at a distance. Gravity only attracts, while electric forces attract or repel. Between subatomic particles the electric force is vastly bigger."),
            ("Why might the readings get smaller as time passes?", "Charge leaks away, especially through damp air and along the supports."),
        ],
    },
    Lab {
        id: "deflect", topic: "p.efield", name: "Electrons between charged plates", rp: 0,
        about: "A beam of electrons passes through a uniform electric field and curves like a ball thrown sideways.",
        set: &[s("pd between the plates", "V", -300.0, 300.0, 20.0, 160.0), s("Gap between the plates", "cm", 2.0, 6.0, 0.5, 5.0), s("Accelerating pd", "V", 1000.0, 4000.0, 100.0, 2000.0)],
        run: ON,
        pic: |v, t, p| {
            // the plates are 10 cm long
            let k = 20.0;
            let y = |x: f64| v[0] * x * x / (4.0 * v[1] * v[2]);
            let g = v[1] / 2.0 * k;
            let top = v[0] >= 0.0;
            p.rect(80.0, 105.0 - g - 8.0, 200.0, 8.0, if top { "red" } else { "blue" }, "ink");
            p.rect(80.0, 105.0 + g, 200.0, 8.0, if top { "blue" } else { "red" }, "ink");
            for i in 0..6 { let x = 98.0 + i as f64 * 33.0; if v[0] != 0.0 { if top { p.arrow(x, 105.0 - g + 3.0, x, 105.0 + g - 3.0, "line") } else { p.arrow(x, 105.0 + g - 3.0, x, 105.0 - g + 3.0, "line") } } }
            p.rect(6.0, 93.0, 40.0, 24.0, "side", "ink");
            p.dash(46.0, 105.0, 350.0, 105.0, "mut");
            let hit = (0..=100).map(|i| i as f64 / 10.0).find(|x| y(*x).abs() >= v[1] / 2.0);
            let far = hit.unwrap_or(10.0);
            let slope = v[0] * 10.0 / (2.0 * v[1] * v[2]);
            let mut path: Vec<(f64, f64)> = vec![(46.0, 105.0)];
            path.extend((0..=40).map(|i| far * i as f64 / 40.0).map(|x| (80.0 + x * k, 105.0 - y(x) * k)));
            if hit.is_none() { path.push((350.0, 105.0 - (y(10.0) + slope * 3.5) * k)) }
            p.path(path.iter().copied().filter(|q| (0.0..H).contains(&q.1)), "a", 2.2);
            p.dots((0..5).map(|i| path[((t * 22.0 + i as f64 * path.len() as f64 / 5.0) as usize) % path.len()]).collect::<Vec<_>>(), 3.0, "green");
            p.text(6.0, 134.0, 'l', "mut", "Gun");
            p.out("Field strength", with(v[0].abs() / (v[1] / 100.0), "V m⁻¹"));
            p.out("Deflection at the end", if hit.is_some() { "It hits a plate".into() } else { fixed(y(10.0) * 10.0, 1, "mm") });
        },
        cols: &[Col("pd between the plates", "V", 0.0, 0), Col("Deflection", "mm", 0.012, 2)],
        read: |v, _| { let y = v[0] * 100.0 / (4.0 * v[1] * v[2]); if y.abs() >= v[1] / 2.0 { Err("The beam hits a plate. Lower the pd between them") } else { Ok(vec![v[0], y * 10.0]) } },
        vary: Some(0),
        graph: Some(Graph { x: ("pd between the plates / V", |r, _| r[0]), y: ("Deflection / m", |r, _| r[1] / 1000.0), fit: Some(|m, _, v| vec![res(r"Accelerating pd, $\frac{L^2}{4d \times \text{gradient}}$", 0.01 / (4.0 * v[1] / 100.0 * m), "V", v[2])]) }),
        steps: &["Change the pd between the plates and see the beam bend towards the positive one.", "Raise the accelerating pd. The electrons spend less time in the field, so they bend less.", "It’s a projectile again: constant speed along, constant acceleration across."],
        asks: &[
            ("Why is the path a parabola?", r"There’s no force along the plates, so $x = ut$. Across them the force $eE$ is constant, so $y = \frac{1}{2} a t^2$. Together, $y$ is proportional to $x^2$."),
            ("What does the path look like after the plates?", "A straight line, because there’s no field and so no force."),
        ],
    },
    Lab {
        id: "balance", topic: "p.mag", name: "The force on a wire in a magnetic field", rp: 10,
        about: "Magnets sit on a top-pan balance with a wire held between them. A current in the wire pushes on the magnets and changes the reading.",
        set: &[s("Current", "A", 0.0, 6.0, 0.5, 3.0), s("Length in the field", "cm", 2.0, 10.0, 1.0, 5.0), s("Flux density", "mT", 20.0, 120.0, 10.0, 80.0)],
        run: ON,
        pic: |v, t, p| {
            let f = v[2] * 1e-3 * v[0] * v[1] / 100.0;
            p.rect(90.0, 176.0, 130.0, 30.0, "side", "ink");
            p.rect(110.0, 166.0, 90.0, 10.0, "side", "ink");
            p.rect(112.0, 118.0, 20.0, 48.0, "red", "ink");
            p.rect(178.0, 118.0, 20.0, 48.0, "blue", "ink");
            p.text(122.0, 146.0, 'm', "card", "N");
            p.text(188.0, 146.0, 'm', "card", "S");
            for y in [126.0, 158.0] { p.arrow(134.0, y, 176.0, y, "line") }
            p.path([(20.0, 60.0), (60.0, 60.0), (155.0, 142.0)], "ink", 1.2);
            p.path([(155.0, 142.0), (250.0, 60.0), (300.0, 60.0)], "ink", 1.2);
            p.circ(155.0, 142.0, 7.0, "org", "ink");
            if v[0] > 0.0 { p.circ(155.0, 142.0, 2.2, "ink", "none") }
            p.dots((0..4).map(|i| { let q = (t * v[0] * 0.12 + i as f64 / 4.0).fract(); (60.0 + 95.0 * q, 60.0 + 82.0 * q) }), 2.2, "blue");
            p.arrow(155.0, 134.0, 155.0, 134.0 - f * 2200.0, "green");
            p.arrow(230.0, 150.0, 230.0, 150.0 + (f * 2200.0).min(56.0), "red");
            p.text(240.0, 162.0, 'l', "red", "On the magnets");
            p.text(155.0, 40.0, 'm', "green", "Force on the wire");
            p.meter(300.0, 192.0, "Balance", &fixed(f / G * 1000.0, 2, "g"));
            p.meter(48.0, 100.0, "Ammeter", &fixed(v[0], 1, "A"));
            p.out("Force", with(f, "N"));
        },
        cols: &[Col("Current", "A", 0.0, 1), Col("Change in reading", "g", 0.01, 2)],
        read: |v, _| Ok(vec![v[0], v[2] * 1e-3 * v[0] * v[1] / 100.0 / G * 1000.0]),
        vary: Some(0),
        graph: Some(Graph { x: ("Current / A", |r, _| r[0]), y: ("Force / N", |r, _| r[1] / 1000.0 * G), fit: Some(|m, _, v| vec![res("Flux density (gradient ÷ length)", m / (v[1] / 100.0), "T", v[2] * 1e-3)]) }),
        steps: &["Zero the balance with no current, then record the reading as the current changes.", r"$F = BIl$ and $F = \Delta m \, g$, so force against current has gradient $Bl$.", "Then keep the current the same and change the length or the magnets."],
        asks: &[
            ("The wire is fixed, so why does the balance reading change?", "The field pushes the wire one way. By Newton’s third law, the wire pushes the magnets equally hard the other way, and they’re on the balance."),
            ("How would you make the reading go down instead?", "Reverse the current, or turn the magnets round. Reversing both leaves the force as it was."),
        ],
    },
    Lab {
        id: "search", topic: "p.mag", name: "Flux linkage and a search coil", rp: 11,
        about: "Turn a small coil in a changing magnetic field and see the emf induced in it on an oscilloscope.",
        set: &[s("Angle of the coil", "°", 0.0, 90.0, 5.0, 30.0), s("Turns", "", 500.0, 5000.0, 500.0, 2000.0), s("Peak flux density", "mT", 1.0, 10.0, 1.0, 5.0)],
        run: ON,
        pic: |v, t, p| {
            let a = v[0].to_radians();
            let e = coil(v);
            let b = (t * 4.0).sin();
            for y in [40.0, 70.0, 100.0, 130.0, 160.0] { let l = 60.0 * b; p.arrow(80.0 - l, y, 80.0 + l, y, "line") }
            let (s, c) = (a.sin(), a.cos());
            p.line(80.0 - 42.0 * s, 100.0 - 42.0 * c, 80.0 + 42.0 * s, 100.0 + 42.0 * c, "org", 8.0);
            p.arrow(80.0, 100.0, 80.0 + 46.0 * c, 100.0 - 46.0 * s, "ink");
            p.text(80.0, 200.0, 'm', "mut", "Field, and the coil edge on");
            p.rect(180.0, 24.0, 166.0, 130.0, "#10241a", "ink");
            for i in 1..8 { p.line(180.0 + i as f64 * 20.75, 24.0, 180.0 + i as f64 * 20.75, 154.0, "#26533c", 0.7) }
            for i in 1..6 { p.line(180.0, 24.0 + i as f64 * 21.7, 346.0, 24.0 + i as f64 * 21.7, "#26533c", 0.7) }
            let top = [0.1, 0.2, 0.5, 1.0, 2.0, 5.0].into_iter().find(|k| coil(&[0.0, v[1], v[2]]) <= *k).unwrap_or(5.0);
            p.path((0..=80).map(|i| (182.0 + i as f64 * 2.0, 89.0 - e / top * 60.0 * (i as f64 * 0.157 + t * 4.0).cos())), "#7dff9a", 2.0);
            p.text(263.0, 174.0, 'm', "mut", &format!("Top of the screen: {} V", num(top * 65.0 / 60.0)));
            p.out("Peak emf", with(e, "V"));
            p.out("Peak flux linkage", with(v[2] * 1e-3 * 2e-4 * v[1] * c, "Wb turns"));
        },
        cols: &[Col("Angle", "°", 0.0, 0), Col("Peak emf", "mV", 0.01, 1)],
        read: |v, _| Ok(vec![v[0], coil(v) * 1000.0]),
        vary: Some(0),
        graph: Some(Graph { x: (r"$\cos\theta$", |r, _| r[0].to_radians().cos()), y: ("Peak emf / V", |r, _| r[1] / 1000.0), fit: Some(|m, _, v| vec![res(r"Peak flux density, $\frac{\text{gradient}}{2\pi f A N}$", m / (2.0 * PI * 50.0 * 2e-4 * v[1]), "T", v[2] * 1e-3)]) }),
        steps: &["The coil’s area is 2.0 cm² and the field changes at 50 Hz. Record the peak emf at each angle.", r"Flux linkage is $BAN\cos\theta$, where $\theta$ is between the field and the coil’s normal, so the emf against $\cos\theta$ is a straight line."],
        asks: &[
            ("Why must the current making the field be alternating?", "An emf is only induced while the flux linkage changes. A steady field through a coil that isn’t moving gives nothing."),
            ("How do you read the peak emf well?", "Turn the time base off, so the trace is a vertical line. Measure its whole length, halve it, and multiply by the volts per division."),
        ],
    },
    Lab {
        id: "magnet", topic: "p.mag", name: "A magnet falling through a coil", rp: 0,
        about: "Drop a bar magnet through a coil and watch the emf it induces.",
        set: &[s("Height above the coil", "cm", 10.0, 100.0, 5.0, 30.0), s("Turns", "", 100.0, 1000.0, 50.0, 500.0)],
        run: |_| 5.0,
        pic: |v, t, p| {
            // only the last stretch is shown, slowed right down
            let at = |h: f64| (2.0 * h / G).sqrt();
            let h = v[0] / 100.0;
            let (a, b) = (at(h - 0.09), at(h + 0.12));
            let now = a + (b - a) * t / 5.0;
            let (y, e) = drop(v, now);
            let cy = 110.0 + y * 900.0;
            p.rect(56.0, 94.0, 60.0, 32.0, "org", "ink");
            for i in 0..7 { p.line(56.0, 98.0 + i as f64 * 4.0, 116.0, 98.0 + i as f64 * 4.0, "ink", 0.8) }
            p.rect(76.0, (cy - 26.0).max(-60.0), 20.0, 26.0, "red", "ink");
            p.rect(76.0, cy, 20.0, 26.0, "blue", "ink");
            p.line(116.0, 110.0, 150.0, 110.0, "ink", 1.2);
            p.axes(160.0, 24.0, 185.0, 160.0, "Time", "Emf");
            p.line(160.0, 104.0, 345.0, 104.0, "line", 1.0);
            let top = peak(&[100.0, v[1]]);
            let k = |x: f64| (160.0 + (x - a) / (b - a) * 180.0, 104.0 - drop(v, x).1 / top * 68.0);
            p.path((0..=120).map(|i| k(a + (now - a) * i as f64 / 120.0)), "a", 2.2);
            p.text(86.0, 212.0, 'm', "mut", "Slowed down");
            p.out("Emf now", with(e, "V"));
            p.out("Greatest emf", with(peak(v), "V"));
            p.out("Speed", with(G * now, "m s⁻¹"));
        },
        cols: &[Col("Height", "cm", 0.0, 0), Col("Greatest emf", "mV", 0.012, 1)],
        read: |v, _| Ok(vec![v[0], peak(v) * 1000.0]),
        vary: Some(0),
        graph: Some(Graph { x: ("√height / cm$^{\\frac{1}{2}}$", |r, _| r[0].sqrt()), y: ("Greatest emf / mV", |r, _| r[1]), fit: None }),
        steps: &["Look at the shape: one peak as it goes in and an opposite one as it comes out.", "Drop it from higher up. Both peaks get taller and narrower.", r"The speed at the coil goes as $\sqrt{h}$, and so does the greatest emf, very nearly."],
        asks: &[
            ("Why is the second peak the other way up, and larger?", "The flux linkage falls as the magnet leaves, so the emf reverses. The magnet has sped up by then, so the flux changes faster and the peak is bigger and shorter."),
            ("What’s the same about the areas under the two peaks?", "They’re equal. The area is the total change in flux linkage, which is the same going in as coming out."),
            ("How does Lenz’s law show up here?", "The induced current makes a field that opposes the change, so it pushes up on the magnet both as it goes in and as it leaves. It falls slightly more slowly than it would freely."),
        ],
    },
    Lab {
        id: "generator", topic: "p.mag", name: "An ac generator", rp: 0,
        about: "Spin a coil in a magnetic field and see how its emf links to its position.",
        set: &[s("Frequency", "Hz", 10.0, 100.0, 5.0, 50.0), s("Turns", "", 50.0, 500.0, 50.0, 200.0), s("Flux density", "mT", 20.0, 200.0, 20.0, 100.0)],
        run: ON,
        pic: |v, t, p| {
            // the coil's area is 40 cm²
            let e = 2.0 * PI * v[0] * v[1] * v[2] * 1e-3 * 4e-3;
            let a = t * v[0] * 0.04;
            p.rect(6.0, 60.0, 26.0, 80.0, "red", "ink");
            p.rect(138.0, 60.0, 26.0, 80.0, "blue", "ink");
            p.text(19.0, 104.0, 'm', "card", "N");
            p.text(151.0, 104.0, 'm', "card", "S");
            for y in [70.0, 100.0, 130.0] { p.arrow(34.0, y, 136.0, y, "line") }
            let (s, c) = a.sin_cos();
            p.line(85.0 - 38.0 * s, 100.0 - 38.0 * c, 85.0 + 38.0 * s, 100.0 + 38.0 * c, "org", 5.0);
            p.circ(85.0, 100.0, 4.0, "ink", "none");
            p.arrow(85.0, 100.0, 85.0 + 30.0 * c, 100.0 - 30.0 * s, "ink");
            p.line(190.0, 100.0, 350.0, 100.0, "line", 1.0);
            let big = 2.0 * PI * 100.0 * 500.0 * 0.2 * 4e-3;
            let k = 70.0 * (e / big).powf(0.4);
            p.path((0..=80).map(|i| (190.0 + i as f64 * 2.0, 100.0 - k * (a - i as f64 * 0.002 * v[0]).sin())), "a", 2.2);
            p.path((0..=80).map(|i| (190.0 + i as f64 * 2.0, 100.0 - 34.0 * (a - i as f64 * 0.002 * v[0]).cos())), "mut", 1.2);
            p.text(190.0, 200.0, 'l', "a", "Emf");
            p.text(230.0, 200.0, 'l', "mut", "Flux linkage");
            p.out("Peak emf", with(e, "V"));
            p.out("Rms emf", with(e / 2f64.sqrt(), "V"));
            p.out("Emf now", fixed(e * s, 1, "V"));
        },
        cols: &[Col("Frequency", "Hz", 0.0, 0), Col("Peak emf", "V", 0.01, 2)],
        read: |v, _| Ok(vec![v[0], 2.0 * PI * v[0] * v[1] * v[2] * 1e-3 * 4e-3]),
        vary: Some(0),
        graph: Some(Graph { x: ("Frequency / Hz", |r, _| r[0]), y: ("Peak emf / V", |r, _| r[1]), fit: Some(|m, _, v| vec![res(r"Flux density, $\frac{\text{gradient}}{2\pi A N}$", m / (2.0 * PI * 4e-3 * v[1]), "T", v[2] * 1e-3)]) }),
        steps: &["The coil’s area is 40 cm². Watch where it is when the emf is greatest, and when it’s zero.", r"$\varepsilon = BAN\omega \sin\omega t$, so the peak emf goes up with the frequency."],
        asks: &[
            ("When is the emf greatest?", "When the plane of the coil is parallel to the field. The flux linkage is zero then, but it’s changing fastest."),
            ("What does doubling the speed do to the output?", "It doubles both the peak emf and the frequency."),
        ],
    },
    Lab {
        id: "transformer", topic: "p.mag", name: "A transformer", rp: 0,
        about: "Change the number of turns on each side of an iron core and measure the output.",
        set: &[s("Secondary turns", "", 50.0, 1000.0, 50.0, 100.0), s("Primary turns", "", 50.0, 1000.0, 50.0, 400.0), s("Primary pd", "V", 2.0, 24.0, 1.0, 12.0), s("Load", "Ω", 5.0, 100.0, 5.0, 20.0)],
        run: ON,
        pic: |v, t, p| {
            let out = v[2] * v[0] / v[1];
            p.rect(110.0, 40.0, 140.0, 130.0, "mut", "ink");
            p.rect(140.0, 66.0, 80.0, 78.0, "card", "ink");
            let b = (t * 4.0).cos();
            for (x1, y1, x2, y2) in [(130.0, 53.0, 230.0, 53.0), (230.0, 157.0, 130.0, 157.0)] { let m = (x1 + x2) / 2.0; let l = (x2 - x1) / 2.0 * b; p.arrow(m - l, y1, m + l, y2, "card") }
            for (x, n, col) in [(125.0, v[1], "blue"), (235.0, v[0], "org")] {
                let k = (n / 50.0).ceil() as usize;
                for i in 0..k { let y = 105.0 + (i as f64 - (k as f64 - 1.0) / 2.0) * (72.0 / k as f64).min(8.0); p.line(x - 18.0, y - 1.5, x + 18.0, y + 1.5, col, 2.4) }
            }
            p.meter(48.0, 105.0, "Primary", &fixed(v[2], 1, "V"));
            p.meter(312.0, 105.0, "Secondary", &fixed(out, 1, "V"));
            p.text(125.0, 192.0, 'm', "ink", &format!("{} turns", v[1]));
            p.text(235.0, 192.0, 'm', "ink", &format!("{} turns", v[0]));
            let i2 = out / v[3];
            p.out("Kind", if v[0] > v[1] { "Step-up" } else if v[0] < v[1] { "Step-down" } else { "Neither" }.into());
            p.out("Secondary current", with(i2, "A"));
            p.out("Primary current, 95% efficient", with(out * i2 / 0.95 / v[2], "A"));
        },
        cols: &[Col("Secondary turns", "", 0.0, 0), Col("Secondary pd", "V", 0.01, 2)],
        read: |v, _| Ok(vec![v[0], v[2] * v[0] / v[1]]),
        vary: Some(0),
        graph: Some(Graph { x: ("Secondary turns", |r, _| r[0]), y: ("Secondary pd / V", |r, _| r[1]), fit: Some(|m, _, v| vec![res("Primary pd (gradient × primary turns)", m * v[1], "V", v[2])]) }),
        steps: &["Predict the output before you read it.", r"$\frac{N_s}{N_p} = \frac{V_s}{V_p}$. Raising the pd lowers the current by at least as much.", "Change the load and see how the primary current follows the secondary."],
        asks: &[
            ("Name three causes of energy loss, and how each is reduced.", "Resistance of the coils: use thick copper wire. Eddy currents in the core: laminate it. Turning the core’s magnetism back and forth: use soft iron."),
            ("Why is electricity transmitted at a high pd?", r"For the same power, a higher pd means a smaller current. The heating in the cables is $I^2R$, so it falls with the square of the current."),
        ],
    },
    Lab {
        id: "beam", topic: "p.mag", name: "Electrons curving in a magnetic field", rp: 0,
        about: "A magnetic field bends a beam of electrons into a circle, because the force is always at right angles to the velocity.",
        set: &[s("Flux density", "mT", 0.6, 3.0, 0.1, 1.2), s("Accelerating pd", "V", 100.0, 300.0, 10.0, 200.0)],
        run: ON,
        pic: |v, t, p| {
            let r = beam(v);
            let k = 1100.0;
            for i in 0..8 { for j in 0..5 { let (x, y) = (24.0 + i as f64 * 44.0, 20.0 + j as f64 * 44.0); p.line(x - 3.0, y - 3.0, x + 3.0, y + 3.0, "line", 1.2); p.line(x - 3.0, y + 3.0, x + 3.0, y - 3.0, "line", 1.2) } }
            let (cx, cy) = (170.0, 196.0 - r * k);
            // into the page, so electrons moving to the right are pushed down: drawn turning the way they really would
            let (cx, cy) = (cx, 220.0 - cy);
            let at = |a: f64| (cx + r * k * a.sin(), cy - r * k * a.cos());
            p.path((0..=90).map(|i| at(i as f64 * 2.0 * PI / 90.0)).filter(|q| (0.0..H).contains(&q.1) && (0.0..W).contains(&q.0)), "green", 2.4);
            p.rect(130.0, 16.0, 36.0, 16.0, "side", "ink");
            let q = at((t * 1.6) % (2.0 * PI));
            if (0.0..H).contains(&q.1) {
                p.circ(q.0, q.1, 4.0, "blue", "ink");
                let a = t * 1.6;
                p.arrow(q.0, q.1, q.0 - 24.0 * a.sin(), q.1 + 24.0 * a.cos(), "red");
                p.arrow(q.0, q.1, q.0 + 30.0 * a.cos(), q.1 + 30.0 * a.sin(), "blue");
            }
            p.text(6.0, 212.0, 'l', "mut", "Crosses: field going into the screen");
            p.out("Radius", fixed(r * 100.0, 2, "cm"));
            p.out("Speed", with((2.0 * E * v[1] / ME).sqrt(), "m s⁻¹"));
        },
        cols: &[Col("Flux density", "mT", 0.0, 1), Col("Radius", "cm", 0.01, 2)],
        read: |v, _| Ok(vec![v[0], beam(v) * 100.0]),
        vary: Some(0),
        graph: Some(Graph { x: ("1 ÷ flux density / T⁻¹", |r, _| 1000.0 / r[0]), y: ("Radius / m", |r, _| r[1] / 100.0), fit: Some(|m, _, v| vec![res(r"$\frac{e}{m}$ of an electron, $\frac{2V}{\text{gradient}^2}$", 2.0 * v[1] / (m * m), "C kg⁻¹", E / ME)]) }),
        steps: &["Make the field stronger and watch the circle shrink. Raise the pd and it grows.", r"$Bev = \frac{mv^2}{r}$ gives $r = \frac{mv}{Be}$. With $eV = \frac{1}{2}mv^2$, the gradient of $r$ against $\frac{1}{B}$ gives $\frac{e}{m}$."],
        asks: &[
            ("Why does the speed stay the same?", "The force is always at right angles to the velocity, so it does no work. It changes the direction but not the kinetic energy."),
            ("How does a cyclotron use this?", r"Charged particles move in semicircles inside two D-shaped electrodes, and an alternating pd speeds them up each time they cross the gap. The time for each semicircle, $\frac{\pi m}{Bq}$, doesn’t depend on speed, so the frequency can stay the same."),
        ],
    },
];
