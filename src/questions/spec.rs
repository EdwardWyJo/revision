//! Questions on specification points the other files don't cover.
use super::{Skill, s};
use crate::f;
use crate::fmt::*;
use crate::model::*;
use crate::rng::Rng;
use std::f64::consts::PI;

pub const SKILLS: &[Skill] = &[
    s("m.alg.transform", "m.alg", "Points on transformed graphs", transform),
    s("m.seq.recur", "m.seq", "Recurrence relations", recur),
    s("s.data.hist", "s.data", "Histograms", histogram),
    s("s.hyp.corr", "s.hyp", "Correlation tests", correlation),
    s("p.mech.moment", "p.mech", "Moments", moments),
    s("p.part.exchange", "p.part", "Forces and exchange particles", exchange),
    s("p.therm.first", "p.therm", "First law of thermodynamics", first_law),
    s("p.therm.flow", "p.therm", "Continuous flow heating", flow),
    s("p.grav.move", "p.grav", "Moving between orbits", orbit_change),
    s("p.mag.coil", "p.mag", "Rotating coils", coil),
    s("p.nuc.closest", "p.nuc", "Closest approach", closest),
    s("ch.mole.back", "ch.mole", "Back titrations", back),
    s("ch.acid.basic", "ch.acid", "Basic buffers", basic),
    s("c.net.html", "c.net", "HTML, CSS and JavaScript", html),
    s("c.law.act", "c.law", "Which law applies", act),
    s("c.cpu.device", "c.cpu", "Choosing devices", device),
    s("c.comp.keys", "c.comp", "Public and private keys", keys),
    s("c.dev.method", "c.dev", "Choosing a methodology", method),
    s("c.think.method", "c.think", "Choosing a way to solve it", solve_by),
    s("c.struct.hash", "c.struct", "Hash tables", hash_table),
    s("c.algo.pivot", "c.algo", "Quick sort", quick),
    s("c.data.addfloat", "c.data", "Adding floating point numbers", add_float),
];

const E: f64 = 1.60e-19;
const E0: f64 = 8.85e-12;

/// A question with one right option per row, and the other rows' answers as the wrong ones.
fn match_up(r: &mut Rng, ask: &str, label: &str, options: &[&str], rows: &[(&str, usize, &str)]) -> Question {
    let (what, i, why) = r.pick(rows);
    q(1, format!("{ask}\n{what}")).choice(label, options, i).step(format!("{}: {why}", options[i]))
}

fn transform(r: &mut Rng) -> Question {
    let (x, y) = (r.nz(-4, 4) * 6, r.nz(-6, 6));
    let k = r.int(2, 3);
    let c = r.nz(-5, 5);
    let (ask, nx, ny, why) = match r.int(0, 4) {
        0 => (f!("y = @{k}f(x)", k), x, k * y, f!("Heights are multiplied by @k.", k)),
        1 => (f!("y = f(@{k}x)", k), x / k, y, f!("Distances from the $y$-axis are divided by @k.", k)),
        2 => (format!("y = f(x) {} {}", if c < 0 { "-" } else { "+" }, c.abs()), x, y + c, format!("The graph moves {} by {}.", if c < 0 { "down" } else { "up" }, c.abs())),
        3 => (format!("y = f(x {} {})", if c < 0 { "-" } else { "+" }, c.abs()), x - c, y, format!("The graph moves {} by {}, the opposite way to the sign.", if c < 0 { "right" } else { "left" }, c.abs())),
        _ => ("y = |f(x)|".to_string(), x, y.abs(), "Anything below the $x$-axis is reflected above it.".to_string()),
    };
    q(2, f!("The point $(@x, @y)$ is on the curve $y = f(x)$. Where is the matching point on $@ask$?", x, y, ask))
        .int("x", nx)
        .int("y", ny)
        .step(why)
        .step(f!("The point is $(@nx, @ny)$.", nx, ny))
}

fn recur(r: &mut Rng) -> Question {
    let (a, b, u) = (r.int(2, 4), r.nz(-6, 6), r.int(1, 6));
    let mut v = vec![u];
    for _ in 0..3 {
        v.push(a * v[v.len() - 1] + b);
    }
    let sum: i64 = v.iter().sum();
    q(3, f!(r"A sequence has $u_1 = @u$ and $u_{n+1} = @rule$. Find $u_4$ and $\sum_{r=1}^{4} u_r$.", u, rule = terms(&[(a, "u_n"), (b, "")])))
        .int("$u_4$", v[3])
        .int("Sum", sum)
        .step(f!("$u_2 = @a$, $u_3 = @b$ and $u_4 = @c$.", a = v[1], b = v[2], c = v[3]))
        .step(f!("Add the four terms: $@s$.", s = sum))
}

fn histogram(r: &mut Rng) -> Question {
    let (w1, w2) = (r.pick(&[5, 10]), r.pick(&[15, 20, 25]));
    let d = r.int(2, 8);
    let (f1, d2) = (w1 * d, r.int(1, 6));
    let f2 = w2 * d2;
    let k = r.pick(&[0.2, 0.5]);
    let h = d as f64 * k;
    q(4, f!("On a histogram, a class of width @w has frequency @f and its bar is @h cm tall. Another class has width @v and its bar is @g cm tall. Find the frequency density of the first class and the frequency of the second.", w = w1, f = f1, h = plain(h), v = w2, g = plain(d2 as f64 * k)))
        .int("Frequency density", d)
        .int("Frequency", f2)
        .step(f!(r"Frequency density $= \frac{@f}{@w} = @d$.", f = f1, w = w1, d))
        .step(f!("@h cm stands for a density of @d, so @g cm stands for @e.", h = plain(h), d, g = plain(d2 as f64 * k), e = d2))
        .step(f!(r"Frequency $= @e \times @v = @x$.", e = d2, v = w2, x = f2))
}

fn correlation(r: &mut Rng) -> Question {
    let (n, one, two) = r.pick(&[(8, 0.6215, 0.7067), (10, 0.5494, 0.6319), (12, 0.4973, 0.5760), (15, 0.4409, 0.5140), (20, 0.3783, 0.4438)]);
    let tails = r.int(1, 2);
    let crit: f64 = if tails == 1 { one } else { two };
    let mut v = r.step(0.30, 0.80, 0.01);
    if (v - crit).abs() < 0.015 {
        v += 0.04;
    }
    let reject = v > crit;
    q(2, f!("For a sample of @n pairs, the product moment correlation coefficient is $r = @v$. Test at the 5% level whether there is @w in the population. The critical value is $@c$.", n, v = plain((v * 100.0).round() / 100.0), w = if tails == 1 { "positive correlation" } else { "any correlation" }, c = format!("{crit:.4}")))
        .choice("Alternative hypothesis", &[r"$\rho > 0$", r"$\rho \ne 0$", r"$\rho = 0$"], tails as usize - 1)
        .choice("Conclusion", &["Reject $H_0$: there is evidence of correlation", "Don't reject $H_0$: there isn't enough evidence of correlation"], usize::from(!reject))
        .step(r"$H_0: \rho = 0$. The hypotheses are about the **population** value $\rho$, not $r$.")
        .step(f!("$r$ is @w than the critical value, so @c.", w = if reject { "greater" } else { "less" }, c = if reject { "reject $H_0$" } else { "don't reject $H_0$" }))
}

fn moments(r: &mut Rng) -> Question {
    let (l, w) = (r.step(2.0, 5.0, 0.5), r.int(10, 40) as f64 * 5.0);
    let (x, load) = (r.step(0.4, 1.6, 0.1), r.int(4, 30) as f64 * 5.0);
    let up = (w * l / 2.0 + load * x) / l;
    q(3, f!("A uniform beam @l m long weighs @w N. It rests on supports at its two ends, A and B. A load of @p N hangs @x m from A. Find the upward force from each support.", l = plain(l), w = plain(w), p = plain(load), x = plain(x)))
        .num("At B", "N", up)
        .num("At A", "N", w + load - up)
        .step(f!(r"Take moments about A, so its own force drops out: $F_B \times @l = @w \times @h + @p \times @x$.", l = plain(l), w = plain(w), h = plain(l / 2.0), p = plain(load), x = plain(x)))
        .step(f!("$F_B = @b$ N.", b = s3(up)))
        .step(f!("The upward forces balance the total weight of @t N, so $F_A = @a$ N.", t = plain(w + load), a = s3(w + load - up)))
}

fn exchange(r: &mut Rng) -> Question {
    match_up(r, "Which exchange particle is responsible?", "Exchange particle", &["Virtual photon", "W⁺ boson", "W⁻ boson", "Pion"], &[
        ("Two electrons repel each other.", 0, "the electromagnetic force acts between charged particles."),
        ("A proton attracts an electron.", 0, "the electromagnetic force acts between charged particles."),
        ("A neutron decays to a proton, an electron and an antineutrino.", 2, "beta minus decay is a weak interaction, and the boson carries away negative charge."),
        ("A proton in a nucleus changes to a neutron, a positron and a neutrino.", 1, "beta plus decay is a weak interaction, and the boson carries away positive charge."),
        ("An inner electron is captured by a proton in the nucleus.", 1, "the proton gives a W⁺ to the electron, leaving a neutron and a neutrino."),
        ("Neutrons and protons are held together in a nucleus.", 3, "the strong nuclear force between nucleons is carried by pions."),
    ])
}

fn first_law(r: &mut Rng) -> Question {
    let (heat, work) = (r.int(10, 90) * 10, r.int(5, 60) * 10);
    let (h_in, on) = (r.coin(), r.coin());
    let u = if h_in { heat } else { -heat } + if on { work } else { -work };
    q(2, f!("A gas @a @h J of energy by heating, and @b @w J of work. What is the change in its internal energy? Give a decrease as a negative number.", a = if h_in { "is given" } else { "loses" }, h = heat, b = if on { "its surroundings do" } else { "it does" }, w = work).replace("work. What", if on { "work on it. What" } else { "work on its surroundings. What" }))
        .int("Change (J)", u)
        .step("Change in internal energy = energy supplied by heating + work done **on** the gas.")
        .step(f!("$@h @s @w = @u$ J.", h = if h_in { heat } else { -heat }, s = if on { "+" } else { "-" }, w = work, u))
}

fn flow(r: &mut Rng) -> Question {
    let c = r.pick(&[4200.0, 2400.0, 3900.0]);
    let dt = r.int(5, 12) as f64;
    let (m1, m2) = (r.step(0.010, 0.018, 0.001), r.step(0.004, 0.008, 0.001));
    let loss = r.int(5, 20) as f64;
    let (p1, p2) = ((m1 * c * dt + loss).round(), (m2 * c * dt + loss).round());
    let found = (p1 - p2) / ((m1 - m2) * dt);
    q(4, f!(r"A liquid flows past a heater. At $@a$ kg s⁻¹ the heater's power is @p W. At $@b$ kg s⁻¹, it is @s W. The temperature rises by @t K both times. Find the specific heat capacity of the liquid, and the power lost to the surroundings.", a = plain(m1), p = p1, b = plain(m2), s = p2, t = dt))
        .num("Specific heat capacity", "J kg⁻¹ K⁻¹", found)
        .num_tol("Power lost", "W", p1 - m1 * found * dt, Tol::Abs(1.5), format!("${}$", s3(p1 - m1 * found * dt)))
        .step(r"Each second, $P = \dot{m}c\Delta\theta + \text{loss}$. The loss is the same both times, because the temperatures are.")
        .step(f!(r"Subtract: $@d = @e \times c \times @t$, so $c = @c$ J kg⁻¹ K⁻¹.", d = plain(p1 - p2), e = plain(((m1 - m2) * 1e6).round() / 1e6), t = dt, c = s3(found)))
        .step("Put this back into either equation to find the loss.")
}

fn orbit_change(r: &mut Rng) -> Question {
    let gm = 6.67e-11 * 5.97e24;
    let m = r.int(2, 20) as f64 * 100.0;
    let (a, b) = (r.step(6.8, 9.0, 0.1), r.step(10.0, 42.0, 0.5));
    let e = gm * m / 2.0 * (1.0 / (a * 1e6) - 1.0 / (b * 1e6));
    q(4, f!(r"A satellite of mass @m kg moves from a circular orbit of radius $@a \times 10^6$ m to one of radius $@b \times 10^6$ m around the Earth (mass $5.97 \times 10^{24}$ kg). Find the energy it must be given.", m, a = plain(a), b = plain(b)))
        .num("Energy", "J", e)
        .step(r"In orbit, $\frac{GMm}{r^2} = \frac{mv^2}{r}$, so the kinetic energy is $\frac{GMm}{2r}$ and the total energy is $-\frac{GMm}{2r}$.")
        .step(f!(r"Energy needed $= \frac{GMm}{2}\left(\frac{1}{r_1} - \frac{1}{r_2}\right) = @e$ J.", e = s3(e)))
        .step("It ends up moving more slowly, but its gain in potential energy is twice the kinetic energy it loses.")
}

fn coil(r: &mut Rng) -> Question {
    let (n, a, b, f) = (r.int(2, 20) as f64 * 10.0, r.int(10, 80) as f64, r.int(5, 60) as f64 * 10.0, r.int(5, 60) as f64);
    let (area, field) = (a * 1e-4, b * 1e-3);
    let peak = field * area * n * 2.0 * PI * f;
    q(4, f!("A coil of @n turns and area @a cm² spins at @f revolutions per second in a uniform field of @b mT. Find its greatest flux linkage and its peak emf.", n, a, f, b))
        .num("Greatest flux linkage", "Wb turns", field * area * n)
        .num("Peak emf", "V", peak)
        .step(f!(r"Convert first: $A = @a$ m² and $B = @b$ T.", a = s3(area), b = s3(field)))
        .step(f!(r"$N\Phi = BAN = @x$ Wb turns, when the coil faces the field.", x = s3(field * area * n)))
        .step(f!(r"$\varepsilon = BAN\omega\sin\omega t$, so the peak is $BAN \times 2\pi f = @p$ V. It comes when the flux linkage is zero.", p = s3(peak)))
}

fn closest(r: &mut Rng) -> Question {
    let (name, z) = r.pick(&[("gold", 79), ("silver", 47), ("copper", 29), ("lead", 82), ("aluminium", 13)]);
    let mev = r.step(4.0, 8.0, 0.1);
    let d = 2.0 * z as f64 * E * E / (4.0 * PI * E0 * mev * 1e6 * E);
    q(3, f!(r"An alpha particle with kinetic energy @m MeV heads straight for a nucleus of @name ($Z = @z$). Estimate its distance of closest approach.", m = plain(mev), name, z))
        .num("Distance", "m", d)
        .step(f!(r"The kinetic energy in joules is $@m \times 10^6 \times 1.60 \times 10^{-19} = @e$ J.", m = plain(mev), e = s3(mev * 1e6 * E)))
        .step(r"At the closest point it has stopped, so all of this is electric potential energy: $E_k = \frac{2e \times Ze}{4\pi\varepsilon_0 r}$.")
        .step(f!("$r = @d$ m.", d = s3(d)))
}

fn back(r: &mut Rng) -> Question {
    let mass = r.step(1.0, 1.6, 0.05);
    let pure = r.int(80, 98) as f64;
    let mol = mass * pure / 100.0 / 100.1;
    let left = 0.050 - 2.0 * mol;
    // the titre a student would write down
    let titre = (left / 10.0 / 0.100 * 1000.0 / 0.05).round() * 0.05;
    let used = 0.050 - titre / 1000.0 * 0.100 * 10.0;
    let got = used / 2.0 * 100.1 / mass * 100.0;
    q(5, f!(r"@m g of impure calcium carbonate is added to 50.0 cm³ of 1.00 mol dm⁻³ hydrochloric acid, an excess. The solution is made up to 250 cm³. A 25.0 cm³ sample needs @t cm³ of 0.100 mol dm⁻³ sodium hydroxide. Find the percentage of calcium carbonate by mass ($M_r = 100.1$).", m = format!("{mass:.2}"), t = format!("{titre:.2}")))
        .num_tol("Moles of acid that reacted", "mol", used, Tol::Sf(3), format!("${}$", s3(used)))
        .num_tol("Percentage", "%", got, Tol::Sf(2), format!("${}$", s3(got)))
        .step(f!(r"Acid left in 25.0 cm³ = moles of NaOH $= @a$ mol. In 250 cm³ there is 10 times as much: $@b$ mol.", a = s3(titre * 1e-4), b = s3(titre * 1e-3)))
        .step(f!(r"Acid added $= 0.0500$ mol, so $@u$ mol reacted.", u = s3(used)))
        .step(f!(r"CaCO₃ + 2HCl → CaCl₂ + H₂O + CO₂, so moles of CaCO₃ $= @c$ mol, which is $@g$ g.", c = s3(used / 2.0), g = s3(used / 2.0 * 100.1)))
        .step(f!("That is $@p$% of the sample.", p = s3(got)))
}

fn basic(r: &mut Rng) -> Question {
    let ka: f64 = 5.62e-10;
    let (base, salt) = (r.step(0.10, 0.60, 0.05), r.step(0.10, 0.60, 0.05));
    let h = ka * salt / base;
    q(3, f!(r"A buffer contains @b mol dm⁻³ ammonia and @s mol dm⁻³ ammonium chloride. For the ammonium ion, $K_a = 5.62 \times 10^{-10}$ mol dm⁻³. Find the pH.", b = format!("{base:.2}"), s = format!("{salt:.2}")))
        .num_tol("pH", "", -h.log10(), Tol::Abs(0.011), format!("${:.2}$", -h.log10()))
        .step(r"$K_a = \frac{[NH_3][H^+]}{[NH_4^+]}$. The ammonium ion is the acid.")
        .step(f!(r"$[H^+] = 5.62 \times 10^{-10} \times \frac{@s}{@b} = @h$ mol dm⁻³.", s = format!("{salt:.2}"), b = format!("{base:.2}"), h = s3(h)))
        .step(f!(r"$pH = -\log_{10}[H^+] = @p$.", p = format!("{:.2}", -h.log10())))
}

fn html(r: &mut Rng) -> Question {
    let t = [
        ("make a numbered list", "<ol>", "an ordered list. Each item goes in <li>."), ("make a bulleted list", "<ul>", "an unordered list. Each item goes in <li>."),
        ("mark one item in a list", "<li>", "it goes inside <ul> or <ol>."), ("make a link to another page", "<a href=\"...\">", "href holds the address."),
        ("show a picture", "<img src=\"...\">", "src holds the file's address, and it has no closing tag."), ("attach a stylesheet", "<link rel=\"stylesheet\" href=\"...\">", "it goes in the head."),
        ("style every element of one class", ".name { }", "a full stop means a class."), ("style the one element with a certain id", "#name { }", "a # means an id."),
        ("show a pop-up message in JavaScript", "alert(\"Hi\")", "it stops until the user presses OK."), ("group part of a page together", "<div>", "a division, often given a class or id."),
        ("set the name on the browser tab", "<title>", "it goes in the head."), ("set the text colour in CSS", "color: red;", "background-color sets what's behind it."),
    ];
    let v = r.distinct(4, 0, t.len() as i64 - 1);
    let i = r.int(0, 3) as usize;
    let x = t[v[i] as usize];
    let o: Vec<&str> = v.iter().map(|k| t[*k as usize].1).collect();
    q(1, format!("Which of these would you use to {}?", x.0)).choice("Code", &o, i).step(format!("{}: {}", x.1, x.2))
}

fn act(r: &mut Rng) -> Question {
    match_up(r, "Which law applies most directly?", "Law", &["Data Protection Act", "Computer Misuse Act", "Copyright, Designs and Patents Act", "Regulation of Investigatory Powers Act"], &[
        ("A shop keeps customers' addresses for years after it stopped needing them.", 0, "personal data must not be kept longer than necessary."),
        ("A clinic leaves patients' records where anyone can open them.", 0, "personal data must be kept secure."),
        ("A company uses emails collected for deliveries to send adverts without asking.", 0, "data may only be used for the purpose it was collected for."),
        ("A student guesses a teacher's password and looks at test papers.", 1, "this is unauthorised access."),
        ("Someone sends out a virus that deletes files.", 1, "this is unauthorised modification."),
        ("An employee gets into a payroll system in order to steal money.", 1, "this is unauthorised access with intent to commit another crime."),
        ("A website shares films without the makers' permission.", 2, "copying and giving out someone's work needs their permission."),
        ("A firm installs one single-user licence on fifty computers.", 2, "software may only be used as its licence allows."),
        ("The police want an internet provider to hand over a suspect's messages.", 3, "it sets out who may intercept communications, and when."),
        ("A security service asks someone to give up the key to encrypted files.", 3, "certain bodies can demand keys under it."),
    ])
}

fn device(r: &mut Rng) -> Question {
    match_up(r, "Which kind of storage fits best?", "Storage", &["Hard disk (magnetic)", "SSD (flash)", "Blu-ray (optical)", "Magnetic tape"], &[
        ("A laptop that's often carried about and must start quickly.", 1, "it has no moving parts to break, and it's fast."),
        ("A film sold in shops for a few pounds.", 2, "discs are very cheap to copy, light, and hold enough for a film."),
        ("A home server with many terabytes of video, on a small budget.", 0, "it has a large capacity at a low price for each gigabyte, and speed matters less."),
        ("A bank's yearly archive, which is hardly ever read.", 3, "it's the cheapest for huge amounts, and slow access doesn't matter."),
        ("A phone.", 1, "flash is small, light, uses little power and survives being dropped."),
        ("A data centre's database, where thousands of small reads happen each second.", 1, "it can jump to any item at once, with no head to move."),
        ("Nightly backups of a large company, taken off site.", 3, "cartridges are cheap, hold a lot, and are read in order."),
    ])
}

fn keys(r: &mut Rng) -> Question {
    let n = ["Asha", "Ben", "Cara", "Dev", "Ella", "Finn"];
    let v = r.distinct(2, 0, 5);
    let (a, b) = (n[v[0] as usize], n[v[1] as usize]);
    let o = [format!("{a}'s public key"), format!("{a}'s private key"), format!("{b}'s public key"), format!("{b}'s private key")];
    let (ask, i, why) = match r.int(0, 3) {
        0 => (format!("{a} sends {b} a secret message. Which key does {a} encrypt it with?"), 2, format!("Only {b}'s private key can undo it, and only {b} has that.")),
        1 => (format!("{a} sends {b} a secret message. Which key does {b} decrypt it with?"), 3, format!("It was encrypted with {b}'s public key.")),
        2 => (format!("{a} signs a message to {b}. Which key does {a} use for the signature?"), 1, format!("Only {a} has it, so it proves who sent the message.")),
        _ => (format!("{a} signs a message to {b}. Which key does {b} check the signature with?"), 0, format!("If it works, the signature must have been made with {a}'s private key.")),
    };
    q(1, ask).choice("Key", &[&o[0], &o[1], &o[2], &o[3]], i).step(format!("{}. {why}", o[i])).step("Asymmetric encryption uses a pair of keys: what one locks, only the other can unlock.")
}

fn method(r: &mut Rng) -> Question {
    match_up(r, "Which methodology fits best?", "Methodology", &["Waterfall", "Spiral", "Rapid application development", "Extreme programming"], &[
        ("The requirements are fixed by law, fully known, and won't change.", 0, "each stage is finished and documented before the next."),
        ("The project is huge and expensive, and might fail for many reasons.", 1, "every loop begins by finding and reducing risks."),
        ("The users aren't sure what they want until they see something.", 2, "prototypes are shown to users and improved again and again."),
        ("Code quality matters most, and the customer can join the team every day.", 3, "programmers work in pairs, test constantly and release often."),
        ("A small update to a system whose needs are completely understood.", 0, "a simple order of stages is enough when nothing is uncertain."),
        ("A bank wants to stop early if a new idea turns out too risky.", 1, "each loop ends with a decision about whether to carry on."),
        ("A screen design has to be agreed with users within a few weeks.", 2, "quick prototypes get feedback early."),
    ])
}

fn solve_by(r: &mut Rng) -> Question {
    match_up(r, "Which method fits best?", "Method", &["Backtracking", "Data mining", "Heuristics", "Performance modelling"], &[
        ("Finding a way out of a maze by trying paths and going back at dead ends.", 0, "undo the last choice and try another."),
        ("Placing eight queens on a chessboard so that none attacks another.", 0, "build a solution step by step, and undo any step that fails."),
        ("Finding unexpected patterns in millions of loyalty card records.", 1, "it searches large sets of data for links nobody was looking for."),
        ("Predicting which customers may leave, from years of past behaviour.", 1, "past patterns help to predict the future."),
        ("Finding a good delivery route through 200 towns within seconds.", 2, "a rule of thumb gives a good answer when the best would take too long."),
        ("A virus checker looking for behaviour that's probably harmful.", 2, "it makes a sensible guess without being certain."),
        ("Checking how a website will cope with a million visitors before it opens.", 3, "a model predicts behaviour without the cost or danger of the real thing."),
        ("Testing how a nuclear power station's software reacts to an accident.", 3, "it would be too dangerous to try for real."),
    ])
}

fn hash_table(r: &mut Rng) -> Question {
    let m = r.pick(&[7, 11]);
    let v = r.distinct(5, 12, 98);
    let mut table = vec![None; m as usize];
    let mut steps = vec![];
    let mut last = 0;
    for k in &v {
        let home = k % m;
        let mut at = home;
        while table[at as usize].is_some() {
            at = (at + 1) % m;
        }
        table[at as usize] = Some(*k);
        steps.push(if at == home { f!("$@k$ MOD $@m = @h$, which is free.", k, m, h = home) } else { f!("$@k$ MOD $@m = @h$, which is taken. The next free position is @at.", k, m, h = home, at) });
        last = at;
    }
    let hits = steps.iter().filter(|s| s.contains("taken")).count() as i64;
    let list = v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(", ");
    let mut out = q(3, f!("A hash table has positions 0 to @n. The hash is key MOD @m, and a collision moves on to the next free position, wrapping round at the end. The keys @list are added in order. Where does the last one go, and how many of the keys met a collision?", n = m - 1, m, list))
        .int("Position of the last key", last)
        .int("Keys that met a collision", hits);
    for s in steps {
        out = out.step(s);
    }
    out
}

fn quick(r: &mut Rng) -> Question {
    let mut v = r.distinct(7, 10, 99);
    if v[1..].iter().all(|x| *x > v[0]) || v[1..].iter().all(|x| *x < v[0]) {
        v.sort();
        v.swap(0, 3);
    }
    let p = v[0];
    let small: Vec<i64> = v.iter().copied().filter(|x| *x < p).collect();
    let big: Vec<i64> = v.iter().copied().filter(|x| *x > p).collect();
    let show = |v: &[i64]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(", ");
    let all: Vec<i64> = small.iter().copied().chain([p]).chain(big.iter().copied()).collect();
    q(2, f!("Quick sort is used on @l. The pivot is the first item, and each side keeps its items in their original order. Write the list after the first pass.", l = show(&v)))
        .list("List", all.iter().map(|x| *x as f64).collect(), Tol::Exact, show(&all))
        .step(f!("Pivot @p. Smaller: @s. Larger: @b.", p, s = show(&small), b = show(&big)))
        .step(f!("@p is now in its final place. Repeat on each side.", p))
}

fn add_float(r: &mut Rng) -> Question {
    // mantissas are eighths, so everything fits exactly in 8 bits
    let (e2, gap) = (r.int(1, 2), r.int(1, 2));
    let e1 = e2 + gap;
    let (a, b) = r.pick(&[(4, 4), (4, 5), (4, 6), (4, 7), (5, 4), (5, 5)]);
    let bits = |x: i64| (0..8).rev().map(|i| if x >> i & 1 == 1 { '1' } else { '0' }).collect::<String>();
    let exp = |x: i64| (0..4).rev().map(|i| if x >> i & 1 == 1 { '1' } else { '0' }).collect::<String>();
    let (ma, mb) = (a * 16, b * 16);
    let moved = mb >> gap;
    let sum = ma + moved;
    let value = sum as f64 / 128.0 * f64::from(1 << e1);
    q(4, f!("Two floating point numbers have an 8-bit mantissa and a 4-bit exponent, both in two's complement. Add them.\nA: @a, exponent @x\nB: @b, exponent @y\nGive the answer's mantissa in binary, and its value in denary.", a = bits(ma), x = exp(e1), b = bits(mb), y = exp(e2)))
        .text("Mantissa", &[&bits(sum), &format!("{}.{}", &bits(sum)[..1], &bits(sum)[1..])])
        .num_tol("Value", "", value, Tol::Exact, format!("${}$", plain(value)))
        .step(f!("The exponents are @x and @y. Raise B's to @x by moving its mantissa @g to the right: @m.", x = e1, y = e2, g = if gap == 1 { "1 place" } else { "2 places" }, m = bits(moved)))
        .step(f!("Add the mantissas: @a + @m = @s.", a = bits(ma), m = bits(moved), s = bits(sum)))
        .step(f!(r"It starts 01, so it's already normalised. The value is $@f \times 2^{@x} = @v$.", f = plain(sum as f64 / 128.0), x = e1, v = plain(value)))
}
