//! Measurements, motion, forces and materials.
use super::*;

fn flight(v: &[f64]) -> Vec<(f64, f64)> {
    let (a, k) = (v[1].to_radians(), v[3] * 0.012);
    let (mut x, mut y, mut vx, mut vy) = (0.0, v[2], v[0] * a.cos(), v[0] * a.sin());
    let (mut out, dt) = (vec![(x, y)], 0.01);
    while out.len() < 1500 {
        let sp = vx.hypot(vy);
        let (ax, ay) = (-k * sp * vx, -G - k * sp * vy);
        let (nx, ny) = (x + vx * dt + ax * dt * dt / 2.0, y + vy * dt + ay * dt * dt / 2.0);
        if ny < 0.0 {
            let f = if y > ny { y / (y - ny) } else { 0.0 };
            out.push((x + (nx - x) * f, 0.0));
            break;
        }
        (x, y, vx, vy) = (nx, ny, vx + ax * dt, vy + ay * dt);
        out.push((x, y));
    }
    out
}

const WIRES: [(f64, f64); 3] = [(2.0e11, 9e8), (1.2e11, 2.2e8), (1.0e11, 4e8)];
fn stiff(v: &[f64]) -> f64 {
    match v[2] as usize { 1 => v[1] / 2.0, 2 => v[1] * 2.0, _ => v[1] }
}
fn fall(v: &[f64]) -> (f64, f64) {
    // terminal speed and time constant for a steel ball in a thick liquid
    let (r, eta) = (v[0] / 1000.0, v[1]);
    let speed = 2.0 * r * r * (7800.0 - 1260.0) * G / (9.0 * eta);
    (speed, 7800.0 * 2.0 * r * r / (9.0 * eta))
}
fn crash(v: &[f64]) -> (f64, f64) {
    let (m, n, u, w) = (v[0], v[1], v[2], v[3]);
    let e = if v[4] == 0.0 { 1.0 } else { 0.0 };
    let p = m * u + n * w;
    ((p + n * e * (w - u)) / (m + n), (p + m * e * (u - w)) / (m + n))
}

pub const LABS: &[Lab] = &[
    Lab {
        id: "vernier", topic: "p.meas", name: "Reading vernier callipers", rp: 0,
        about: "Move the jaws and read the scale. The vernier lets you read to 0.1 mm, ten times finer than a ruler.",
        set: &[s("Gap between the jaws", "mm", 0.0, 24.0, 0.1, 13.4), c("Reading", &["Hidden", "Shown"])],
        run: STILL,
        pic: |v, _, p| {
            let (x0, k, y) = (30.0, 9.0, 90.0);
            let from = (v[0] - 9.0).floor().clamp(0.0, 15.0);
            let at = |mm: f64| x0 + (mm - from) * k;
            p.rect(0.0, y - 42.0, W, 42.0, "side", "mut");
            for i in 0..=36 {
                let (mm, x) = (from + i as f64, x0 + i as f64 * k);
                let l = if mm % 10.0 == 0.0 { 20.0 } else if mm % 5.0 == 0.0 { 15.0 } else { 10.0 };
                p.line(x, y - l, x, y, "ink", 1.0);
                if mm % 10.0 == 0.0 { p.text(x, y - 25.0, 'm', "ink", &format!("{mm}")) }
            }
            p.text(6.0, 40.0, 'l', "mut", "Main scale, in mm");
            p.rect(at(v[0]) - 8.0, y, 9.0 * k + 18.0, 34.0, "card", "mut");
            let hit = ((v[0] * 10.0).round() as i64).rem_euclid(10);
            for i in 0..=10 {
                let x = at(v[0] + i as f64 * 0.9);
                let on = v[1] == 1.0 && i == hit;
                p.line(x, y, x, y + if i % 5 == 0 { 15.0 } else { 10.0 }, if on { "red" } else { "ink" }, if on { 2.4 } else { 1.0 });
                if i % 5 == 0 { p.text(x, y + 27.0, 'm', "ink", &format!("{i}")) }
            }
            p.text(6.0, 158.0, 'l', "mut", "Whole mm: the last mark before the vernier’s 0.");
            p.text(6.0, 176.0, 'l', "mut", "Tenths: the vernier mark that lines up exactly.");
            if v[1] == 1.0 { p.out("Reading", format!("{:.1} mm: {} whole, then mark {hit} lines up", v[0], ((v[0] * 10.0).round() / 10.0).floor())) }
        },
        cols: &[], read: NONE, vary: None, graph: None,
        steps: &["Move the jaws, then read the callipers yourself.", "Switch the reading on to check.", "Do it until you get five right in a row."],
        asks: &[
            ("The callipers read 0.3 mm when fully closed. What do you do?", "That’s a zero error, which is systematic. Take 0.3 mm off every reading."),
            ("A wire measures 0.38 mm with a micrometer that reads to 0.01 mm. What’s the percentage uncertainty?", r"$\frac{0.01}{0.38} \times 100 = 2.6\%$. In a cross-sectional area it doubles to 5.3%, because the diameter is squared."),
        ],
    },
    Lab {
        id: "freefall", topic: "p.mech", name: "Finding g by free fall", rp: 3,
        about: "An electromagnet drops a steel ball through a trapdoor, and an electronic timer measures how long it takes.",
        set: &[s("Height", "m", 0.2, 2.0, 0.1, 1.0)],
        run: |v| (2.0 * v[0] / G).sqrt() + 0.4,
        pic: |v, t, p| {
            let (top, k, end) = (24.0, 85.0, (2.0 * v[0] / G).sqrt());
            let t = t.min(end);
            let y = top + (0.5 * G * t * t) * k;
            p.line(90.0, 10.0, 90.0, 208.0, "mut", 3.0);
            p.rect(90.0, 8.0, 60.0, 9.0, "side", "ink");
            p.rect(136.0, 12.0, 28.0, 7.0, if t == 0.0 { "a" } else { "side" }, "ink");
            p.text(172.0, 19.0, 'l', "mut", "Electromagnet");
            let base = top + v[0] * k + 5.0;
            if t < end { p.line(128.0, base, 172.0, base, "ink", 3.0) } else { p.line(128.0, base, 140.0, base + 16.0, "ink", 3.0) }
            p.text(180.0, base.min(205.0) + 4.0, 'l', "mut", "Trapdoor");
            p.arrow(60.0, top, 60.0, base, "mut");
            p.text(54.0, (top + base) / 2.0, 'r', "ink", &format!("{:.1} m", v[0]));
            p.circ(150.0, y, 5.0, "a", "ink");
            p.meter(300.0, 110.0, "Timer", &fixed(t, 3, "s"));
        },
        cols: &[Col("Height", "m", 0.002, 3), Col("Time", "s", 0.008, 3)],
        read: |v, _| Ok(vec![v[0], (2.0 * v[0] / G).sqrt()]),
        vary: Some(0),
        graph: Some(Graph { x: ("Time² / s²", |r, _| r[1] * r[1]), y: ("Height / m", |r, _| r[0]), fit: Some(|m, _, _| vec![res("$g$ (twice the gradient)", 2.0 * m, "m s⁻²", G)]) }),
        steps: &["Set a height and take a reading. Take a few at the same height to see how much they vary.", "Repeat for at least six heights over as wide a range as you can.", r"$h = \frac{1}{2} g t^2$, so height against time squared is a straight line with gradient $\frac{g}{2}$."],
        asks: &[
            ("Why use a large height?", "The time is longer, so the timer’s uncertainty is a smaller percentage of it. Too high, though, and air resistance starts to matter."),
            ("The ball sticks to the electromagnet for a moment after the timer starts. What happens to the graph?", "Every time is too long by the same amount. This is a systematic error: plotting $\\sqrt{h}$ against $t$ shows it as an intercept, while the gradient still gives $g$."),
        ],
    },
    Lab {
        id: "projectile", topic: "p.mech", name: "Projectiles", rp: 0,
        about: "Fire a ball and see how speed, angle, height and air resistance change its path.",
        set: &[s("Launch speed", "m s⁻¹", 5.0, 30.0, 1.0, 20.0), s("Angle", "°", 0.0, 85.0, 5.0, 40.0), s("Launch height", "m", 0.0, 20.0, 1.0, 0.0), c("Air resistance", &["None", "Some"])],
        run: |v| (flight(v).len() - 1) as f64 * 0.01,
        pic: |v, t, p| {
            let path = flight(v);
            let (w, h) = path.iter().fold((1.0f64, 1.0f64), |a, q| (a.0.max(q.0), a.1.max(q.1)));
            let k = (320.0 / w).min(165.0 / h);
            let at = |q: &(f64, f64)| (22.0 + q.0 * k, 195.0 - q.1 * k);
            p.line(0.0, 195.0, W, 195.0, "mut", 2.0);
            p.rect(12.0, 195.0 - v[2] * k, 10.0, v[2] * k, "side", "mut");
            if v[3] == 1.0 {
                let free = flight(&[v[0], v[1], v[2], 0.0]);
                p.path(free.iter().step_by(6).map(at).filter(|q| q.0 < W && q.1 > 0.0), "line", 1.5);
            }
            let i = ((t / 0.01) as usize).min(path.len() - 1);
            p.path(path.iter().step_by(6).chain(path.last()).map(at), "mut", 1.0);
            p.path(path[..=i].iter().step_by(4).chain([&path[i]]).map(at), "a", 2.5);
            let q = at(&path[i]);
            let a = &path[i.max(1) - 1];
            let b = &path[i.max(1).min(path.len() - 1)];
            let (vx, vy) = ((b.0 - a.0) / 0.01, (b.1 - a.1) / 0.01);
            if i + 1 < path.len() {
                p.arrow(q.0, q.1, q.0 + vx * 1.6, q.1, "blue");
                p.arrow(q.0, q.1, q.0, q.1 - vy * 1.6, "org");
                p.out("Across", fixed(vx, 1, "m s⁻¹"));
                p.out("Upwards", fixed(vy, 1, "m s⁻¹"));
            }
            p.circ(q.0, q.1, 5.0, "a", "ink");
            p.out("Time", fixed(t, 2, "s"));
            p.out("Range", fixed(path.last().map_or(0.0, |q| q.0), 1, "m"));
            p.out("Greatest height", fixed(h.max(v[2]), 1, "m"));
        },
        cols: &[Col("Angle", "°", 0.0, 0), Col("Range", "m", 0.01, 1)],
        read: |v, _| Ok(vec![v[1], flight(v).last().map_or(0.0, |q| q.0)]),
        vary: Some(1),
        graph: Some(Graph { x: (r"$\sin 2\theta$", |r, _| (2.0 * r[0]).to_radians().sin()), y: ("Range / m", |r, _| r[1]), fit: Some(|m, _, v| if v[2] == 0.0 && v[3] == 0.0 { vec![res(r"Launch speed, $\sqrt{g \times \text{gradient}}$", (m * G).abs().sqrt(), "m s⁻¹", v[0])] } else { vec![] }) }),
        steps: &["Watch the arrows. With no air resistance the one across never changes, while the upward one falls by 9.81 m s⁻¹ every second.", "Find the two angles that give the same range. They always add up to 90°.", "Turn on air resistance. The pale line shows the path without it."],
        asks: &[
            ("Why does the horizontal velocity stay the same without air resistance?", "The only force is the weight, which acts vertically, so there’s no horizontal acceleration."),
            ("How does air resistance change the path?", "The range and greatest height are smaller, and it comes down more steeply than it went up."),
        ],
    },
    Lab {
        id: "trolley", topic: "p.mech", name: "Force and acceleration", rp: 0,
        about: "A hanging mass pulls a trolley along a level track, past light gates. The total mass stays the same.",
        set: &[s("Hanging mass", "g", 20.0, 200.0, 20.0, 100.0), s("Total mass", "kg", 0.5, 2.0, 0.1, 1.0)],
        run: |v| (2.0 / (v[0] / 1000.0 * G / v[1])).sqrt(),
        pic: |v, t, p| {
            let f = v[0] / 1000.0 * G;
            let (a, k) = (f / v[1], 190.0);
            let d = (0.5 * a * t * t).min(1.0) * k;
            p.rect(10.0, 100.0, 290.0, 8.0, "side", "mut");
            for x in [120.0, 220.0] { p.path([(x, 100.0), (x, 58.0), (x + 12.0, 58.0)], "mut", 3.0) }
            p.text(176.0, 50.0, 'm', "mut", "Light gates");
            p.rect(20.0 + d, 78.0, 54.0, 16.0, "a", "ink");
            for x in [32.0, 62.0] { p.circ(x + d, 96.0, 4.0, "ink", "ink") }
            p.line(74.0 + d, 86.0, 310.0, 86.0, "ink", 1.0);
            p.circ(310.0, 94.0, 8.0, "card", "ink");
            let y = 104.0 + d * 0.5;
            p.line(318.0, 94.0, 318.0, y, "ink", 1.0);
            p.rect(308.0, y, 20.0, 18.0, "org", "ink");
            p.arrow(74.0 + d, 72.0, 74.0 + d + f * 14.0, 72.0, "red");
            p.text(10.0, 150.0, 'l', "mut", "Take a mass off the trolley and hang it up:");
            p.text(10.0, 168.0, 'l', "mut", "the force changes but the total mass doesn’t.");
            p.out("Force", with(f, "N"));
            p.out("Speed", fixed(a * t, 2, "m s⁻¹"));
        },
        cols: &[Col("Hanging mass", "g", 0.0, 0), Col("Acceleration", "m s⁻²", 0.015, 3)],
        read: |v, _| Ok(vec![v[0], v[0] / 1000.0 * G / v[1]]),
        vary: Some(0),
        graph: Some(Graph { x: ("Force / N", |r, _| r[0] / 1000.0 * G), y: ("Acceleration / m s⁻²", |r, _| r[1]), fit: Some(|m, _, v| vec![res("Total mass (1 over the gradient)", 1.0 / m, "kg", v[1])]) }),
        steps: &["Change the hanging mass and record the acceleration each time.", "$a = \\frac{F}{m}$, so acceleration against force is a straight line through the origin with gradient $\\frac{1}{m}$."],
        asks: &[
            ("Why must masses be moved from the trolley to the hanger?", "The hanging mass accelerates too. If you added new masses, the total mass would change as well as the force."),
            ("The line crosses the force axis above zero. Why?", "Friction. Some force is needed just to get the trolley moving. Tilting the track slightly makes up for it."),
        ],
    },
    Lab {
        id: "collide", topic: "p.mech", name: "Collisions", rp: 0,
        about: "Two gliders meet on an air track, with almost no friction. Check whether momentum and kinetic energy are conserved.",
        set: &[s("Mass of A", "kg", 0.1, 1.0, 0.1, 0.4), s("Mass of B", "kg", 0.1, 1.0, 0.1, 0.2), s("Velocity of A", "m s⁻¹", 0.1, 1.0, 0.1, 0.6), s("Velocity of B", "m s⁻¹", -1.0, 0.0, 0.1, 0.0), c("They", &["Bounce apart", "Stick together"])],
        run: |v| 0.9 / (v[2] - v[3]) + 1.6,
        pic: |v, t, p| {
            let k = 150.0;
            let hit = 0.9 / (v[2] - v[3]);
            let (a, b) = crash(v);
            let (wa, wb) = (24.0 + v[0] * 30.0, 24.0 + v[1] * 30.0);
            // where they meet, so that it's near the middle
            let mid = (180.0 + (v[2] + v[3]) * 30.0).clamp(120.0, 240.0);
            let (xa, xb) = if t < hit { (mid - v[2] * (hit - t) * k, mid - v[3] * (hit - t) * k) } else { (mid + a * (t - hit) * k, mid + b * (t - hit) * k) };
            p.rect(0.0, 92.0, W, 10.0, "side", "mut");
            p.rect(xa - wa, 66.0, wa, 24.0, "blue", "ink");
            p.rect(xb, 66.0, wb, 24.0, "org", "ink");
            let (va, vb) = if t < hit { (v[2], v[3]) } else { (a, b) };
            p.arrow(xa - wa / 2.0, 52.0, xa - wa / 2.0 + va * 50.0, 52.0, "blue");
            p.arrow(xb + wb / 2.0, 40.0, xb + wb / 2.0 + vb * 50.0, 40.0, "org");
            let ke = |x: f64, y: f64| 0.5 * v[0] * x * x + 0.5 * v[1] * y * y;
            let (before, now) = (ke(v[2], v[3]), ke(va, vb));
            for (i, (n, m, col)) in [("A", v[0] * va, "blue"), ("B", v[1] * vb, "org"), ("Total", v[0] * va + v[1] * vb, "ink")].into_iter().enumerate() {
                let y = 130.0 + i as f64 * 20.0;
                p.text(6.0, y + 4.0, 'l', "mut", n);
                p.line(200.0, y - 8.0, 200.0, y + 8.0, "mut", 1.0);
                p.arrow(200.0, y, 200.0 + m * 130.0, y, col);
            }
            p.text(6.0, 192.0, 'l', "mut", "Arrows: momentum");
            p.glow(6.0, 200.0, 348.0, 8.0, "line", 1.0);
            p.glow(6.0, 200.0, 348.0 * now / before, 8.0, "green", 1.0);
            p.out("Velocity of A", fixed(va, 2, "m s⁻¹"));
            p.out("Velocity of B", fixed(vb, 2, "m s⁻¹"));
            p.out("Total momentum", fixed(v[0] * va + v[1] * vb, 3, "kg m s⁻¹"));
            p.out("Kinetic energy (green bar)", format!("{:.0}% of the start", now / before * 100.0));
        },
        cols: &[], read: NONE, vary: None, graph: None,
        steps: &["Before you press play, work out what the velocities will be afterwards.", "Compare the total momentum before and after, for both kinds of collision.", "Give the gliders equal masses and let them bounce. They swap velocities."],
        asks: &[
            ("Which kind of collision is elastic?", "The one where they bounce apart here, as the kinetic energy is the same before and after. When they stick together it’s inelastic, and some becomes heat and sound."),
            ("Where does the kinetic energy go if momentum is still conserved?", "Into internal energy of the gliders and a little sound. Momentum is conserved in every collision, as long as no outside force acts."),
        ],
    },
    Lab {
        id: "moments", topic: "p.mech", name: "Balancing moments", rp: 0,
        about: "Two loads hang from a uniform beam on a pivot at its middle. Make it balance.",
        set: &[s("Left load", "N", 1.0, 10.0, 0.5, 4.0), s("Left distance", "m", 0.1, 1.0, 0.05, 0.6), s("Right load", "N", 1.0, 10.0, 0.5, 3.0), s("Right distance", "m", 0.1, 1.0, 0.05, 0.5)],
        run: STILL,
        pic: |v, _, p| {
            let (l, r) = (v[0] * v[1], v[2] * v[3]);
            let a = ((r - l) * 0.12).clamp(-0.28, 0.28);
            let (cx, cy, k) = (180.0, 80.0, 150.0);
            let at = |d: f64| (cx + d * k * a.cos(), cy + d * k * a.sin());
            let (e, f) = (at(-1.05), at(1.05));
            p.line(e.0, e.1, f.0, f.1, "ink", 6.0);
            p.area([(cx, cy + 3.0), (cx - 14.0, cy + 34.0), (cx + 14.0, cy + 34.0)], "side", "ink");
            for i in 1..=10 { for s in [-1.0, 1.0] { let q = at(s * i as f64 / 10.0); p.circ(q.0, q.1, 1.2, "card", "none") } }
            for (d, w, col) in [(-v[1], v[0], "blue"), (v[3], v[2], "org")] {
                let q = at(d);
                let size = 12.0 + w * 1.6;
                p.line(q.0, q.1, q.0, q.1 + 24.0, "ink", 1.0);
                p.rect(q.0 - size / 2.0, q.1 + 24.0, size, size, col, "ink");
                p.arrow(q.0, q.1 + 24.0 + size, q.0, q.1 + 30.0 + size + w * 2.5, col);
            }
            p.text(W / 2.0, 200.0, 'm', "ink", if (l - r).abs() < 1e-9 { "Balanced" } else if l > r { "Tips to the left" } else { "Tips to the right" });
            p.out("Anticlockwise moment", with(l, "N m"));
            p.out("Clockwise moment", with(r, "N m"));
        },
        cols: &[Col("Right distance", "m", 0.0, 2), Col("Left load that balances", "N", 0.02, 2)],
        read: |v, _| Ok(vec![v[3], v[2] * v[3] / v[1]]),
        vary: Some(3),
        graph: Some(Graph { x: ("Right distance / m", |r, _| r[0]), y: ("Left load to balance / N", |r, _| r[1]), fit: Some(|m, _, v| vec![res("Right load (gradient × left distance)", m * v[1], "N", v[2])]) }),
        steps: &["Choose one side, then work out where the other load must go for the beam to balance.", "Move it there and see if you’re right."],
        asks: &[
            ("State the principle of moments.", "For an object in equilibrium, the sum of the clockwise moments about any point equals the sum of the anticlockwise moments about that point."),
            ("Why doesn’t the beam’s own weight matter here?", "The beam is uniform, so its weight acts at its middle, which is the pivot. Its moment about the pivot is zero."),
        ],
    },
    Lab {
        id: "terminal", topic: "p.mech", name: "Terminal speed in a liquid", rp: 0,
        about: "A small steel ball falls through glycerol. Drag grows as it speeds up, until it balances the weight less the upthrust.",
        set: &[s("Radius of the ball", "mm", 0.5, 2.0, 0.1, 1.5), s("Viscosity", "Pa s", 1.0, 3.0, 0.1, 1.5)],
        run: |_| 8.0,
        pic: |v, t, p| {
            let (vt, tau) = fall(v);
            let t = t / 8.0 * (0.2 / vt + tau);
            let y = (vt * (t - tau * (1.0 - (-t / tau).exp()))).min(0.2);
            p.rect(60.0, 14.0, 70.0, 192.0, "side", "ink");
            for i in 1..=4 { let q = 20.0 + i as f64 * 36.0; p.line(60.0, q, 72.0, q, "ink", 1.0); p.text(54.0, q + 4.0, 'r', "mut", &format!("{} cm", i * 4)) }
            let cy = 20.0 + y / 0.2 * 178.0;
            let sp = vt * (1.0 - (-t / tau).exp());
            p.circ(95.0, cy, 3.0 + v[0] * 3.0, "mut", "ink");
            p.arrow(95.0, cy, 95.0, (cy + 34.0).min(212.0), "org");
            p.arrow(95.0, cy, 95.0, cy - 34.0 * sp / vt, "blue");
            p.text(180.0, 60.0, 'l', "org", "Weight less upthrust");
            p.text(180.0, 80.0, 'l', "blue", "Drag");
            p.meter(230.0, 130.0, "Speed", &fixed(sp * 1000.0, 1, "mm/s"));
            p.out("Time in real life", with(t, "s"));
            p.out("Terminal speed", with(vt * 1000.0, "mm s⁻¹"));
        },
        cols: &[Col("Radius", "mm", 0.0, 2), Col("Terminal speed", "mm s⁻¹", 0.02, 2)],
        read: |v, _| Ok(vec![v[0], fall(v).0 * 1000.0]),
        vary: Some(0),
        graph: Some(Graph { x: ("Radius² / mm²", |r, _| r[0] * r[0]), y: ("Terminal speed / mm s⁻¹", |r, _| r[1]), fit: Some(|m, _, v| vec![res("Viscosity", 2.0 * 6540.0 * G / (9.0 * m * 1000.0), "Pa s", v[1])]) }),
        steps: &["Time the ball between marks well below the surface, so it has reached its terminal speed.", "Change the radius and see how the speed depends on its square."],
        asks: &[
            ("Explain why the ball reaches a terminal speed.", "At first its weight is greater than the drag and upthrust, so it accelerates. Drag increases with speed until the forces balance. The resultant force is then zero, so the speed stays constant."),
            ("How would you check that it had reached terminal speed?", "Time it over several equal distances one after another. If the times are the same, the speed is constant."),
        ],
    },
    Lab {
        id: "springs", topic: "p.mat", name: "Stretching springs", rp: 0,
        about: "Load one spring, or two joined end to end (series) or side by side (parallel).",
        set: &[s("Load", "N", 0.0, 10.0, 0.5, 4.0), s("Stiffness of each spring", "N m⁻¹", 40.0, 100.0, 5.0, 60.0), c("Springs", &["One", "Two in series", "Two in parallel"])],
        run: STILL,
        pic: |v, _, p| {
            let x = v[0] / stiff(v);
            let n = if v[2] == 1.0 { 2.0 } else { 1.0 };
            let y = 18.0 + n * 38.0 + x * 190.0;
            p.rect(60.0, 8.0, 120.0, 8.0, "side", "ink");
            if v[2] == 2.0 { p.spring(100.0, 16.0, y); p.spring(140.0, 16.0, y); p.line(92.0, y, 148.0, y, "ink", 3.0) }
            else if v[2] == 1.0 { let m = 16.0 + (y - 16.0) / 2.0; p.spring(120.0, 16.0, m); p.circ(120.0, m, 3.0, "ink", "ink"); p.spring(120.0, m, y) }
            else { p.spring(120.0, 16.0, y) }
            p.rect(106.0, y + 4.0, 28.0, 10.0 + v[0] * 1.4, "a", "ink");
            p.line(210.0, 16.0, 210.0, 212.0, "mut", 2.0);
            for i in 0..=19 { p.line(210.0, 16.0 + i as f64 * 10.0, if i % 5 == 0 { 222.0 } else { 216.0 }, 16.0 + i as f64 * 10.0, "mut", 1.0) }
            p.dash(140.0, y, 210.0, y, "red");
            p.out("Extension", fixed(x * 1000.0, 1, "mm"));
            p.out("Energy stored", with(0.5 * v[0] * x, "J"));
        },
        cols: &[Col("Load", "N", 0.0, 1), Col("Extension", "mm", 0.01, 1)],
        read: |v, _| Ok(vec![v[0], v[0] / stiff(v) * 1000.0]),
        vary: Some(0),
        graph: Some(Graph { x: ("Extension / m", |r, _| r[1] / 1000.0), y: ("Load / N", |r, _| r[0]), fit: Some(|m, _, v| vec![res("Stiffness of the arrangement", m, "N m⁻¹", stiff(v))]) }),
        steps: &["Increase the load and record the extension.", "The gradient of load against extension is the stiffness, and the area under it is the energy stored.", "Compare one spring with two in series and two in parallel."],
        asks: &[
            ("Two springs of stiffness $k$ are in series. What’s the stiffness of the pair?", r"$\frac{k}{2}$. Each spring feels the whole load, so the total extension doubles. In parallel they share the load, giving $2k$."),
            ("What does the area under a force–extension graph show?", r"The work done stretching it, which is the elastic strain energy if it’s still elastic: $\frac{1}{2} F \Delta L$."),
        ],
    },
    Lab {
        id: "young", topic: "p.mat", name: "The Young modulus of a wire", rp: 4,
        about: "Load a long, thin wire and measure its tiny extension against a second wire that isn’t loaded.",
        set: &[s("Load", "N", 5.0, 60.0, 5.0, 10.0), s("Length", "m", 1.0, 3.0, 0.1, 2.0), s("Diameter", "mm", 0.3, 0.8, 0.02, 0.5), c("Metal", &["Steel", "Copper", "Brass"])],
        run: STILL,
        pic: |v, _, p| {
            let (e, lim) = WIRES[v[3] as usize];
            let a = PI * (v[2] / 2000.0).powi(2);
            let (stress, x) = (v[0] / a, v[0] * v[1] / a / e);
            let past = stress > lim;
            let y = 90.0 + v[1] * 18.0;
            p.rect(60.0, 8.0, 130.0, 8.0, "side", "ink");
            p.line(90.0, 16.0, 90.0, y, "mut", 1.5);
            p.line(150.0, 16.0, 150.0, y + (x * 4000.0).min(24.0), if past { "red" } else { "org" }, 0.8 + v[2] * 2.0);
            p.rect(80.0, y, 20.0, 16.0, "side", "ink");
            let q = y + (x * 4000.0).min(24.0);
            p.rect(140.0, q, 20.0, 10.0 + v[0] * 0.45, "a", "ink");
            p.text(6.0, 60.0, 'l', "mut", "Comparison");
            p.text(6.0, 74.0, 'l', "mut", "wire");
            p.text(162.0, 60.0, 'l', "mut", "Test wire");
            p.axes(236.0, 40.0, 108.0, 110.0, "Strain", "Stress");
            let k = |s: f64| (236.0 + (s / e / 0.0045 * 108.0).min(108.0), 150.0 - (s / 9e8 * 100.0).min(104.0));
            p.path([k(0.0), k(lim.min(8.6e8))], "line", 2.0);
            if !past { let d = k(stress); p.circ(d.0, d.1, 4.0, "a", "ink") }
            if past { p.text(290.0, 190.0, 'm', "red", "Past its elastic limit") }
            p.out("Stress", with(stress, "Pa"));
            if !past { p.out("Extension", fixed(x * 1000.0, 2, "mm")); p.out("Strain", with(x / v[1], "")) }
        },
        cols: &[Col("Load", "N", 0.0, 0), Col("Extension", "mm", 0.012, 2)],
        read: |v, _| {
            let (e, lim) = WIRES[v[3] as usize];
            let a = PI * (v[2] / 2000.0).powi(2);
            if v[0] / a > lim { Err("The wire is past its elastic limit. Use a smaller load or a thicker wire") } else { Ok(vec![v[0], v[0] * v[1] / a / e * 1000.0]) }
        },
        vary: Some(0),
        graph: Some(Graph { x: ("Extension / m", |r, _| r[1] / 1000.0), y: ("Load / N", |r, _| r[0]), fit: Some(|m, _, v| vec![res("Young modulus", m * v[1] / (PI * (v[2] / 2000.0).powi(2)), "Pa", WIRES[v[3] as usize].0)]) }),
        steps: &["Record the extension for each load, staying below the elastic limit.", r"The gradient is $\frac{EA}{L}$, so $E = \text{gradient} \times \frac{L}{A}$.", "Try a longer, thinner wire and see how much easier the extension is to measure."],
        asks: &[
            ("Why is a second, unloaded wire used?", "It hangs from the same support and is at the same temperature. Any sagging or expansion affects both, so it doesn’t change the extension you measure between them."),
            ("Which measurement usually adds the most uncertainty?", "The diameter. It’s small, so its percentage uncertainty is large, and it’s doubled because the area depends on its square. Measure it with a micrometer in several places and directions."),
            ("Why use a long, thin wire?", "It gives a larger extension for the same load, so the percentage uncertainty in the extension is smaller."),
        ],
    },
];
