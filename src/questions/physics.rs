use super::{Skill, near, s};
use crate::f;
use crate::fmt::*;
use crate::model::*;
use crate::rng::Rng;
use std::f64::consts::PI;

pub const SKILLS: &[Skill] = &[
    s("p.meas.unc", "p.meas", "Combining uncertainties", unc),
    s("p.meas.units", "p.meas", "Base units", units),
    s("p.part.specific", "p.part", "Specific charge", specific),
    s("p.part.quark", "p.part", "Quark composition", quark),
    s("p.part.conserve", "p.part", "Conservation laws", conserve),
    s("p.quant.photo", "p.quant", "Photoelectric effect", photo),
    s("p.quant.levels", "p.quant", "Energy levels", levels),
    s("p.quant.debroglie", "p.quant", "De Broglie wavelength", broglie),
    s("p.wave.string", "p.wave", "Stationary waves on strings", string),
    s("p.wave.young", "p.wave", "Double slit interference", young),
    s("p.wave.grating", "p.wave", "Diffraction gratings", grating),
    s("p.wave.snell", "p.wave", "Refraction and critical angle", snell),
    s("p.mech.collide", "p.mech", "Collisions and energy", collide),
    s("p.mech.impulse", "p.mech", "Impulse and force", impulse),
    s("p.mech.power", "p.mech", "Work, power and efficiency", power),
    s("p.mat.young", "p.mat", "Young modulus", young_mod),
    s("p.mat.springs", "p.mat", "Springs in series and parallel", springs),
    s("p.elec.resist", "p.elec", "Resistivity", resist),
    s("p.elec.emf", "p.elec", "Emf and internal resistance", emf),
    s("p.elec.divider", "p.elec", "Potential dividers", divider),
    s("p.circ.motion", "p.circ", "Circular motion", circular),
    s("p.circ.shm", "p.circ", "Simple harmonic motion", shm),
    s("p.circ.period", "p.circ", "Pendulums and springs", periods),
    s("p.therm.heat", "p.therm", "Heating and changes of state", heat),
    s("p.therm.gas", "p.therm", "Ideal gases", gas),
    s("p.therm.kinetic", "p.therm", "Kinetic theory", kinetic),
    s("p.grav.field", "p.grav", "Field strength and potential", grav),
    s("p.grav.orbit", "p.grav", "Orbits", orbit),
    s("p.efield.coulomb", "p.efield", "Coulomb's law and potential", coulomb),
    s("p.efield.plates", "p.efield", "Charges between plates", plates),
    s("p.cap.discharge", "p.cap", "Capacitor discharge", discharge),
    s("p.cap.energy", "p.cap", "Capacitors and dielectrics", cap_energy),
    s("p.mag.force", "p.mag", "Charges in magnetic fields", mag_circle),
    s("p.mag.induce", "p.mag", "Induced emf", induce),
    s("p.mag.trans", "p.mag", "Transformers and rms", transformer),
    s("p.nuc.decay", "p.nuc", "Radioactive decay", decay),
    s("p.nuc.binding", "p.nuc", "Binding energy", binding),
    s("p.nuc.radius", "p.nuc", "Nuclear radius and density", radius),
    s("p.nuc.inverse", "p.nuc", "Gamma inverse square law", inverse_sq),
    s("p.prac.gradient", "p.prac", "Constants from a graph", gradient),
    s("a.tel.mag", "a.tel", "Telescope magnification", tele),
    s("a.tel.resolve", "a.tel", "Resolution and collecting power", resolve),
    s("a.star.mag", "a.star", "Absolute magnitude and distance", magnitude),
    s("a.star.bright", "a.star", "Comparing brightness", brightness),
    s("a.star.wien", "a.star", "Wien and Stefan", stefan),
    s("a.star.class", "a.star", "Spectral classes", spectral),
    s("a.star.hole", "a.star", "Schwarzschild radius", schwarz),
    s("a.cos.hubble", "a.cos", "Red shift and Hubble's law", hubble),
    s("a.cos.binary", "a.cos", "Binary stars", binary),
    s("a.cos.age", "a.cos", "Age of the universe", age),
    s("a.cos.transit", "a.cos", "Exoplanet transits", transit),
];

const H: f64 = 6.63e-34;
const C: f64 = 3.00e8;
const E: f64 = 1.60e-19;
const ME: f64 = 9.11e-31;
const MP: f64 = 1.67e-27;
const GG: f64 = 6.67e-11;
const G: f64 = 9.81;
const E0: f64 = 8.85e-12;
const KB: f64 = 1.38e-23;
const R: f64 = 8.31;
const SB: f64 = 5.67e-8;

fn unc(r: &mut Rng) -> Question {
    let (d, dd) = (r.step(15.0, 30.0, 0.1), r.pick(&[0.1, 0.2]));
    // a real metal: aluminium to lead
    let (m, dm) = ((r.step(2.7, 11.3, 0.1) * PI * (d / 10.0f64).powi(3) / 6.0 * 2.0).round() / 2.0, r.pick(&[0.1, 0.5]));
    // density of a sphere: m/(π d³/6)
    let vol = PI * (d / 10.0f64).powi(3) / 6.0;
    let rho = m / vol;
    let (pm, pd) = (100.0 * dm / m, 100.0 * dd / d);
    let pc = pm + 3.0 * pd;
    q(5, f!(r"A sphere has mass $(@m \pm @dm)$ g and diameter $(@d \pm @dd)$ mm. Find the percentage uncertainty in its density, the density in g cm⁻³, and the absolute uncertainty in the density.", m = plain(m), dm = plain(dm), d = plain(d), dd = plain(dd)))
        .num("Percentage uncertainty", "%", pc)
        .num("Density", "g cm⁻³", rho)
        .num_tol("Absolute uncertainty", "g cm⁻³", rho * pc / 100.0, Tol::Sf(2), format!("${}$", sf(rho * pc / 100.0, 2)))
        .step(f!(r"Mass: $\frac{@dm}{@m} \times 100 = @a$%. Diameter: $\frac{@dd}{@d} \times 100 = @b$%.", dm = plain(dm), m = plain(m), dd = plain(dd), d = plain(d), a = s3(pm), b = s3(pd)))
        .step(f!(r"$\rho \propto \frac{m}{d^3}$, so multiply the diameter's percentage by 3 and add: $@a + 3 \times @b = @c$%.", a = s3(pm), b = s3(pd), c = s3(pc)))
        .step(f!(r"$\rho = \frac{6m}{\pi d^3} = @r$ g cm⁻³, so the absolute uncertainty is $\pm@u$ g cm⁻³ (usually quoted to 1 s.f.).", r = s3(rho), u = sf(rho * pc / 100.0, 2)))
}

fn units(r: &mut Rng) -> Question {
    let t = [
        ("the joule (energy)", "kg m² s⁻²", "$E = Fd$, and force is kg m s⁻²."),
        ("the watt (power)", "kg m² s⁻³", "Power is energy ÷ time."),
        ("the pascal (pressure)", "kg m⁻¹ s⁻²", "Pressure is force ÷ area."),
        ("the volt (pd)", "kg m² s⁻³ A⁻¹", "$V = W/Q$ and $Q$ is A s."),
        ("the ohm (resistance)", "kg m² s⁻³ A⁻²", "$R = V/I$."),
        ("the farad (capacitance)", "A² s⁴ kg⁻¹ m⁻²", "$C = Q/V$."),
        ("the tesla (flux density)", "kg s⁻² A⁻¹", "$B = F/(Il)$."),
        ("the gravitational constant $G$", "m³ kg⁻¹ s⁻²", "$G = Fr^2/m^2$."),
        ("the Planck constant $h$", "kg m² s⁻¹", "$h = E/f$, so its unit is J s."),
    ];
    let v = r.distinct(4, 0, 8);
    let i = r.int(0, 3) as usize;
    let o: Vec<&str> = v.iter().map(|k| t[*k as usize].1).collect();
    let x = t[v[i] as usize];
    q(1, f!("What is the unit of @w in SI base units?", w = x.0)).choice("Base units", &o, i).step("Start from a defining equation and replace each quantity with its base units.").step(f!("@w So it is @u.", w = x.2, u = x.1))
}

fn specific(r: &mut Rng) -> Question {
    let (name, z, a) = r.pick(&[("helium-4", 2, 4), ("carbon-12", 6, 12), ("lithium-7", 3, 7), ("oxygen-16", 8, 16), ("sodium-23", 11, 23), ("iron-56", 26, 56), ("magnesium-24", 12, 24)]);
    let ion = r.int(1, 2.min(z));
    let m = a as f64 * MP;
    let (n, i) = (z as f64 * E / m, ion as f64 * E / m);
    q(4, f!(r"Find the specific charge of a nucleus of @name, and of an ion of @name with a charge of $+@{c}e$. The proton number is $@z$. Take the mass of a nucleon as $1.67 \times 10^{-27}$ kg.", name, c = co(ion), z))
        .num("Nucleus", "C kg⁻¹", n)
        .num("Ion", "C kg⁻¹", i)
        .step(r"Specific charge = charge ÷ mass.")
        .step(f!(r"Nucleus: $\frac{@z \times 1.60 \times 10^{-19}}{@a \times 1.67 \times 10^{-27}} = @v$ C kg⁻¹.", z, a, v = s3(n)))
        .step(f!(r"Ion: only $@{c}e$ of net charge, and the electrons' mass is negligible: $@v$ C kg⁻¹.", c = co(ion), v = s3(i)))
}

fn quark(r: &mut Rng) -> Question {
    let t = [
        ("proton", "uud", "+1", "baryon"), ("neutron", "udd", "0", "baryon"), ("antiproton", r"$\bar{u}\bar{u}\bar{d}$", "−1", "antibaryon"),
        ("positive pion", r"$u\bar{d}$", "+1", "meson"), ("negative pion", r"$\bar{u}d$", "−1", "meson"),
        ("positive kaon", r"$u\bar{s}$", "+1", "meson"), ("neutral kaon", r"$d\bar{s}$", "0", "meson"), ("negative kaon", r"$\bar{u}s$", "−1", "meson"),
    ];
    let v = r.distinct(4, 0, 7);
    let i = r.int(0, 3) as usize;
    let x = t[v[i] as usize];
    let o: Vec<&str> = v.iter().map(|k| t[*k as usize].1).collect();
    q(1, f!("What is the quark composition of the @n?", n = x.0))
        .choice("Quarks", &o, i)
        .step(r"u has charge $+\frac{2}{3}e$; d and s have $-\frac{1}{3}e$. Antiquarks have the opposite charge.")
        .step(f!("The @n is a @t with charge @q, so it is @c. Strange quarks have strangeness −1 and antistrange +1.", n = x.0, t = x.3, q = if x.2 == "0" { "0".to_string() } else { format!("{}e", x.2.trim_end_matches('1')) }, c = x.1))
}

fn conserve(r: &mut Rng) -> Question {
    let t = [
        (r"n \to p + e^- + \bar{\nu}_e", 0, "Beta-minus decay. Charge, baryon number and lepton number are all conserved."),
        (r"p \to n + e^+ + \nu_e", 0, "Beta-plus decay, which happens inside a nucleus. Everything is conserved."),
        (r"p + e^- \to n + \nu_e", 0, "Electron capture. Everything is conserved."),
        (r"\mu^- \to e^- + \bar{\nu}_e + \nu_\mu", 0, "Muon decay. Electron and muon lepton numbers are conserved separately."),
        (r"n \to p + e^- + \nu_e", 1, "The lepton number is 0 before and $1 + 1 = 2$ after. It should be an antineutrino."),
        (r"n \to p + \pi^+", 2, "The charge is 0 before and $+2$ after."),
        (r"p + p \to p + p + n", 3, "The baryon number is 2 before and 3 after. (Charge is conserved.)"),
        (r"\mu^- \to e^- + \gamma", 1, "The muon lepton number goes from 1 to 0, and the electron lepton number from 0 to 1."),
        (r"p \to \pi^+ + \pi^0", 3, "The baryon number is 1 before and 0 after."),
        (r"\pi^- + p \to n + \pi^+", 2, "The charge is 0 before and $+1$ after."),
    ];
    let (eq, i, why) = r.pick(&t);
    q(2, f!("Is this process allowed? If not, which conservation law does it break?\n$$@eq$$", eq))
        .choice("Verdict", &["Allowed", "Breaks lepton number", "Breaks charge", "Breaks baryon number"], i)
        .step("Check charge, then baryon number, then each lepton number. Strangeness can change by 0 or ±1 in weak interactions only.")
        .step(why)
}

fn photo(r: &mut Rng) -> Question {
    let (metal, w) = r.pick(&[("caesium", 2.1), ("sodium", 2.3), ("potassium", 2.2), ("calcium", 2.9), ("zinc", 4.3), ("magnesium", 3.7)]);
    let max = (H * C / (w * E) * 1e9) as i64;
    let l = r.int(max * 5 / 10, max * 9 / 10);
    let e = H * C / (l as f64 * 1e-9);
    let ek = e - w * E;
    q(5, f!(r"Light of wavelength $@l$ nm falls on @metal, which has a work function of $@w$ eV. Find the threshold frequency, the maximum kinetic energy of the photoelectrons in joules, and the stopping potential.", l, metal, w))
        .num("Threshold frequency", "Hz", w * E / H)
        .num("Maximum kinetic energy", "J", ek)
        .num("Stopping potential", "V", ek / E)
        .step(f!(r"Convert first: $\phi = @w \times 1.60 \times 10^{-19} = @p$ J. Then $f_0 = \frac{\phi}{h} = @f$ Hz.", w, p = s3(w * E), f = s3(w * E / H)))
        .step(f!(r"Photon energy: $\frac{hc}{\lambda} = @e$ J.", e = s3(e)))
        .step(f!(r"$E_{k(max)} = hf - \phi = @k$ J.", k = s3(ek)))
        .step(f!(r"$eV_s = E_{k(max)}$, so $V_s = @v$ V. Brighter light would release more electrons per second, not faster ones.", v = s3(ek / E)))
}

fn levels(r: &mut Rng) -> Question {
    let e: [f64; 4] = r.pick(&[[-13.6, -3.40, -1.51, -0.85], [-10.4, -5.5, -3.7, -1.6], [-9.2, -4.6, -2.8, -1.3]]);
    let up = r.int(2, 4) as usize;
    let lo = r.int(1, up as i64 - 1) as usize;
    let de = e[up - 1] - e[lo - 1];
    let l = H * C / (de * E);
    let rows = vec![vec!["Level".into(), "$n = 1$".into(), "$n = 2$".into(), "$n = 3$".into(), "$n = 4$".into()], std::iter::once("Energy / eV".to_string()).chain(e.iter().map(|x| format!("${x:.2}$"))).collect()];
    q(4, f!(r"An electron in this atom falls from $n = @up$ to $n = @lo$. Find the wavelength of the photon emitted. How many different wavelengths could be emitted altogether by atoms excited to $n = @up$?", up, lo))
        .fig(Figure::Table { rows, header: true })
        .num("Wavelength", "m", l)
        .int("Number of wavelengths", (up * (up - 1) / 2) as i64)
        .step(f!(r"$\Delta E = @d$ eV $= @j$ J.", d = s3(de), j = s3(de * E)))
        .step(f!(r"$\lambda = \frac{hc}{\Delta E} = @l$ m.", l = s3(l)))
        .step(f!(r"Count every downward jump between levels 1 to $@up$: $@k$.", up, k = up * (up - 1) / 2))
}

fn broglie(r: &mut Rng) -> Question {
    let v = r.int(100, 5000);
    let sp = (2.0 * E * v as f64 / ME).sqrt();
    let l = H / (ME * sp);
    q(4, f!(r"Electrons are accelerated from rest through a potential difference of $@v$ V. Find their speed and their de Broglie wavelength.", v))
        .num("Speed", "m s⁻¹", sp)
        .num("Wavelength", "m", l)
        .step(f!(r"$eV = \frac{1}{2}mv^2$, so $v = \sqrt{\frac{2eV}{m}} = @s$ m s⁻¹.", s = s3(sp)))
        .step(f!(r"$\lambda = \frac{h}{mv} = @l$ m.", l = s3(l)))
        .step("Raising the pd raises the momentum, so the wavelength falls and electron diffraction rings get **smaller**.")
}

fn string(r: &mut Rng) -> Question {
    let (l, t, mu) = (r.step(0.4, 1.2, 0.05), r.int(20, 120), r.step(0.4, 6.0, 0.2));
    let f1 = (t as f64 / (mu * 1e-3)).sqrt() / (2.0 * l);
    let n = r.int(2, 4);
    q(4, f!(r"A string of length $@l$ m and mass per unit length $@mu \times 10^{-3}$ kg m⁻¹ is fixed at both ends under a tension of $@t$ N. Find the frequency of the first harmonic and of harmonic number $@n$, and the speed of waves on the string.", l = plain(l), mu = plain(mu), t, n))
        .num("First harmonic", "Hz", f1)
        .num(&f!("Harmonic @n", n), "Hz", n as f64 * f1)
        .num("Wave speed", "m s⁻¹", 2.0 * l * f1)
        .step(f!(r"$f = \frac{1}{2l}\sqrt{\frac{T}{\mu}} = @f$ Hz.", f = s3(f1)))
        .step(f!(r"Harmonics are multiples: $@n \times @f = @g$ Hz.", n, f = s3(f1), g = s3(n as f64 * f1)))
        .step(f!(r"In the first harmonic $\lambda = 2l$, so $v = f\lambda = @v$ m s⁻¹.", v = s3(2.0 * l * f1)))
}

fn young(r: &mut Rng) -> Question {
    let (l, sep, d) = (r.int(420, 690), r.step(0.15, 0.6, 0.05), r.step(1.0, 4.0, 0.1));
    let w = l as f64 * 1e-9 * d / (sep * 1e-3);
    let n = r.int(5, 12);
    q(3, f!(r"Laser light of wavelength $@l$ nm passes through two slits $@s$ mm apart onto a screen $@d$ m away. Find the fringe spacing in mm, and the distance across $@n$ fringe spacings in mm.", l, s = plain(sep), d = plain(d), n))
        .num("Fringe spacing", "mm", w * 1e3)
        .num(&f!("@n spacings", n), "mm", w * 1e3 * n as f64)
        .step(f!(r"$w = \frac{\lambda D}{s} = \frac{@l \times 10^{-9} \times @d}{@s \times 10^{-3}} = @w$ mm.", l, d = plain(d), s = plain(sep), w = s3(w * 1e3)))
        .step(f!(r"$@n \times @w = @t$ mm. Measuring across many fringes cuts the percentage uncertainty.", n, w = s3(w * 1e3), t = s3(w * 1e3 * n as f64)))
}

fn grating(r: &mut Rng) -> Question {
    let (n, l) = (r.pick(&[100, 200, 300, 400, 500, 600]), r.int(420, 690));
    let d = 1e-3 / n as f64;
    let m = (d / (l as f64 * 1e-9)).floor() as i64;
    let k = r.int(1, m.min(3));
    let th = (k as f64 * l as f64 * 1e-9 / d).asin().to_degrees();
    if th > 85.0 {
        return grating(r);
    }
    q(5, f!(r"Light of wavelength $@l$ nm falls normally on a grating with $@n$ lines per mm. Find the angle of the order $n = @k$ maximum, the highest order visible, and the total number of maxima.", l, n, k))
        .num("Angle", "degrees", th)
        .int("Highest order", m)
        .int("Total maxima", 2 * m + 1)
        .step(f!(r"$d = \frac{1 \times 10^{-3}}{@n} = @d$ m.", n, d = s3(d)))
        .step(f!(r"$\sin\theta = \frac{n\lambda}{d}$, so $\theta = @t\degree$.", t = s3(th)))
        .step(f!(r"$\sin\theta \le 1$ gives $n \le \frac{d}{\lambda} = @x$. Round **down**: $@m$.", x = s3(d / (l as f64 * 1e-9)), m))
        .step(f!(r"Both sides plus the centre: $2 \times @m + 1 = @t$.", m, t = 2 * m + 1))
}

fn snell(r: &mut Rng) -> Question {
    let (n1, n2) = (r.step(1.45, 1.7, 0.01), r.step(1.3, 1.42, 0.01));
    let i = r.int(15, 45);
    let t = (n1 / n2 * (i as f64).to_radians().sin()).asin().to_degrees();
    let c = (n2 / n1).asin().to_degrees();
    q(4, f!(r"Light travels from a glass core ($n = @a$) into cladding ($n = @b$). The angle of incidence is $@i\degree$. Find the angle of refraction, the critical angle, and the speed of light in the core.", a = format!("{n1:.2}"), b = format!("{n2:.2}"), i))
        .num("Angle of refraction", "degrees", t)
        .num("Critical angle", "degrees", c)
        .num("Speed in core", "m s⁻¹", C / n1)
        .step(f!(r"$n_1\sin\theta_1 = n_2\sin\theta_2$, so $\theta_2 = @t\degree$. It bends away from the normal because it speeds up.", t = s3(t)))
        .step(f!(r"$\sin\theta_c = \frac{n_2}{n_1}$, so $\theta_c = @c\degree$. Total internal reflection needs $n_1 > n_2$ and an angle greater than this.", c = s3(c)))
        .step(f!(r"$c_s = \frac{c}{n} = @v$ m s⁻¹.", v = s3(C / n1)))
}

fn collide(r: &mut Rng) -> Question {
    let (m1, m2) = (r.step(0.5, 4.0, 0.5), r.step(0.5, 4.0, 0.5));
    let (u1, u2) = (r.int(3, 9) as f64, -(r.int(0, 3) as f64));
    let v = (m1 * u1 + m2 * u2) / (m1 + m2);
    let ke = |m: f64, v: f64| 0.5 * m * v * v;
    let loss = ke(m1, u1) + ke(m2, u2) - ke(m1 + m2, v);
    if v.abs() < 0.1 {
        return collide(r);
    }
    q(5, f!(r"A trolley of mass $@a$ kg moving at $@u$ m s⁻¹ hits a trolley of mass $@b$ kg @w. They stick together. Taking the first trolley's direction as positive, find their velocity afterwards and the kinetic energy lost.", a = plain(m1), u = u1, b = plain(m2), w = if u2 == 0.0 { "at rest".to_string() } else { f!(r"moving towards it at $@v$ m s⁻¹", v = -u2) }))
        .num("Velocity", "m s⁻¹", v)
        .num("Kinetic energy lost", "J", loss)
        .step(f!(r"Momentum before: $@a \times @u + @b \times (@w) = @p$ kg m s⁻¹.", a = plain(m1), u = u1, b = plain(m2), w = u2, p = s3(m1 * u1 + m2 * u2)))
        .step(f!(r"$v = \frac{@p}{@m} = @v$ m s⁻¹.", p = s3(m1 * u1 + m2 * u2), m = plain(m1 + m2), v = s3(v)))
        .step(f!(r"Kinetic energy: $@x$ J before and $@y$ J after, so $@l$ J is lost. Kinetic energy is not conserved, so the collision is inelastic.", x = s3(ke(m1, u1) + ke(m2, u2)), y = s3(ke(m1 + m2, v)), l = s3(loss)))
}

fn impulse(r: &mut Rng) -> Question {
    let (m, u, v, t) = (r.int(5, 45) * 10, r.int(8, 30), r.int(5, 25), r.int(5, 60));
    let p = m as f64 * 1e-3 * (u + v) as f64;
    q(3, f!(r"A ball of mass $@m$ g hits a wall at $@u$ m s⁻¹ and rebounds straight back at $@v$ m s⁻¹. The contact lasts $@t$ ms. Find the size of the impulse on the ball and the average force on it.", m, u, v, t))
        .num("Impulse", "N s", p)
        .num("Average force", "N", p / (t as f64 * 1e-3))
        .step(f!(r"The direction reverses, so the change in velocity is $@u + @v = @w$ m s⁻¹.", u, v, w = u + v))
        .step(f!(r"$\Delta p = @a \times @w = @p$ N s.", a = plain(m as f64 / 1000.0), w = u + v, p = s3(p)))
        .step(f!(r"$F = \frac{\Delta p}{\Delta t} = \frac{@p}{@t \times 10^{-3}} = @f$ N.", p = s3(p), t, f = s3(p / (t as f64 * 1e-3))))
}

fn power(r: &mut Rng) -> Question {
    let (m, h, t, eff) = (r.int(40, 400), r.int(3, 30), r.int(5, 40), r.int(50, 90));
    let w = m as f64 * G * h as f64;
    let p = w / t as f64;
    q(4, f!(r"A motor lifts a load of $@m$ kg through $@h$ m at a steady speed in $@t$ s. Its efficiency is @eff%. Find the useful power output and the electrical power input. Take $g = 9.81$ N kg⁻¹.", m, h, t, eff))
        .num("Useful output", "W", p)
        .num("Input", "W", p / (eff as f64 / 100.0))
        .step(f!(r"Work done: $mgh = @w$ J.", w = s3(w)))
        .step(f!(r"$P = \frac{W}{t} = @p$ W. This is also $Fv$, with $F = mg$ at steady speed.", p = s3(p)))
        .step(f!(r"Input $= \frac{\text{useful output}}{\text{efficiency}} = \frac{@p}{@e} = @i$ W.", p = s3(p), e = plain(eff as f64 / 100.0), i = s3(p / (eff as f64 / 100.0))))
}

fn young_mod(r: &mut Rng) -> Question {
    let (l, d) = (r.step(1.5, 3.0, 0.1), r.step(0.3, 0.9, 0.02));
    // a stress of 40 to 90 MPa, within the limit of proportionality
    let f_ = (r.step(40.0, 90.0, 1.0) * PI * d * d / 4.0).round() as i64;
    let (mat, y) = r.pick(&[("steel", 2.0e11), ("copper", 1.2e11), ("brass", 1.0e11), ("aluminium", 7.0e10)]);
    let a = PI * (d * 1e-3 / 2.0).powi(2);
    let x = f_ as f64 * l / (a * y);
    let xm = round_sf(x * 1e3, 3);
    let ym = f_ as f64 * l / (a * xm * 1e-3);
    q(5, f!(r"A @mat wire of length $@l$ m and diameter $@d$ mm extends by $@x$ mm when a force of $@f$ N is applied. It obeys Hooke's law. Find the stress, the Young modulus and the energy stored.", mat, l = plain(l), d = plain(d), x = plain(xm), f = f_))
        .num("Stress", "Pa", f_ as f64 / a)
        .num("Young modulus", "Pa", ym)
        .num("Energy stored", "J", 0.5 * f_ as f64 * xm * 1e-3)
        .step(f!(r"$A = \pi r^2 = @a$ m². Halve the diameter and convert to metres.", a = s3(a)))
        .step(f!(r"Stress $= \frac{F}{A} = @s$ Pa. Strain $= \frac{\Delta l}{l} = @e$.", s = s3(f_ as f64 / a), e = s3(xm * 1e-3 / l)))
        .step(f!(r"$E = \frac{\text{stress}}{\text{strain}} = @y$ Pa.", y = s3(ym)))
        .step(f!(r"Energy $= \frac{1}{2}F\Delta l = @w$ J.", w = s3(0.5 * f_ as f64 * xm * 1e-3)))
}

fn springs(r: &mut Rng) -> Question {
    let (k, f_) = (r.int(20, 80), r.int(2, 12));
    let ser = r.coin();
    let ke = if ser { k as f64 / 2.0 } else { 2.0 * k as f64 };
    let x = f_ as f64 / ke;
    q(3, f!(r"Two identical springs, each of stiffness $@k$ N m⁻¹, are joined in @w and support a load of $@f$ N. Find the effective stiffness, the total extension in metres, and the total energy stored.", k, f = f_, w = if ser { "series" } else { "parallel" }))
        .num("Stiffness", "N m⁻¹", ke)
        .num("Extension", "m", x)
        .num("Energy", "J", 0.5 * f_ as f64 * x)
        .step(if ser { r"In series each spring carries the full load, so the extension doubles and the stiffness halves: $\frac{1}{k} = \frac{1}{k_1} + \frac{1}{k_2}$." } else { "In parallel the load is shared, so the stiffnesses add: $k = k_1 + k_2$." })
        .step(f!(r"$\Delta L = \frac{F}{k} = @x$ m and $E = \frac{1}{2}F\Delta L = @e$ J.", x = s3(x), e = s3(0.5 * f_ as f64 * x)))
}

fn resist(r: &mut Rng) -> Question {
    let (mat, rho) = r.pick(&[("constantan", 4.9e-7), ("nichrome", 1.1e-6), ("manganin", 4.3e-7)]);
    let (l, d) = (r.step(0.5, 3.0, 0.1), r.step(0.2, 0.6, 0.02));
    let a = PI * (d * 1e-3 / 2.0).powi(2);
    let rr = rho * l / a;
    let k = r.int(2, 3);
    q(4, f!(r"A @mat wire has length $@l$ m, diameter $@d$ mm and resistivity $@p$ Ω m. Find its resistance. A second wire of the same material and length has $@k$ times the diameter: find its resistance too.", mat, l = plain(l), d = plain(d), p = sci(rho, 2), k))
        .num("First wire", "Ω", rr)
        .num("Second wire", "Ω", rr / (k * k) as f64)
        .step(f!(r"$A = \pi r^2 = @a$ m².", a = s3(a)))
        .step(f!(r"$R = \frac{\rho L}{A} = @r$ Ω.", r = s3(rr)))
        .step(f!(r"$@k$ times the diameter gives $@s$ times the area, so divide the resistance by $@s$: $@r$ Ω.", k, s = k * k, r = s3(rr / (k * k) as f64)))
}

fn emf(r: &mut Rng) -> Question {
    let (e, ri) = (r.pick(&[1.5, 6.0, 9.0, 12.0]), r.step(0.2, 1.5, 0.1));
    let (r1, r2) = (r.int(2, 12) as f64, r.int(2, 12) as f64);
    let par = r.coin();
    let rx = if par { r1 * r2 / (r1 + r2) } else { r1 + r2 };
    let i = e / (rx + ri);
    q(5, f!(r"A battery of emf $@e$ V and internal resistance $@ri$ Ω is connected to resistors of $@a$ Ω and $@b$ Ω in @w. Find the current from the battery, the terminal pd, and the power wasted inside the battery.", e, ri = plain(ri), a = r1, b = r2, w = if par { "parallel" } else { "series" }))
        .num("Current", "A", i)
        .num("Terminal pd", "V", e - i * ri)
        .num("Power wasted", "W", i * i * ri)
        .step(f!(r"External resistance: $@r$ Ω.", r = s3(rx)))
        .step(f!(r"$\varepsilon = I(R + r)$, so $I = \frac{@e}{@r + @ri} = @i$ A.", e, r = s3(rx), ri = plain(ri), i = s3(i)))
        .step(f!(r"$V = \varepsilon - Ir = @v$ V. Power wasted $= I^2r = @p$ W.", v = s3(e - i * ri), p = s3(i * i * ri)))
}

fn divider(r: &mut Rng) -> Question {
    let v = r.pick(&[5.0, 6.0, 9.0, 12.0]);
    let r1 = r.step(1.0, 10.0, 0.5);
    let (hot, cold) = (r.step(0.2, 1.0, 0.1), r.step(4.0, 15.0, 0.5));
    let out = |x: f64| v * x / (x + r1);
    q(4, f!(r"A potential divider has a supply of $@v$ V, a fixed resistor of $@a$ kΩ, and a thermistor. The output is the pd across the thermistor. Its resistance is $@c$ kΩ when cold and $@h$ kΩ when hot. Find the output in each case.", v, a = plain(r1), c = plain(cold), h = plain(hot)))
        .num("Cold", "V", out(cold))
        .num("Hot", "V", out(hot))
        .step(r"$V_{out} = V \times \frac{R_T}{R_T + R}$. The kΩ cancel, so there is no need to convert.")
        .step(f!(r"Cold: $@v \times \frac{@c}{@c + @a} = @x$ V. Hot: $@y$ V.", v, c = plain(cold), a = plain(r1), x = s3(out(cold)), y = s3(out(hot))))
        .step("As an ntc thermistor warms, its resistance falls, so its share of the pd falls.")
}

fn circular(r: &mut Rng) -> Question {
    let (m, rad, n) = (r.step(0.1, 2.0, 0.1), r.step(0.3, 1.5, 0.1), r.int(30, 150));
    let w = 2.0 * PI * n as f64 / 60.0;
    let f_ = m * w * w * rad;
    q(4, f!(r"An object of mass $@m$ kg moves in a horizontal circle of radius $@r$ m at $@n$ revolutions per minute. Find its angular speed, linear speed and the centripetal force.", m = plain(m), r = plain(rad), n))
        .num("Angular speed", "rad s⁻¹", w)
        .num("Linear speed", "m s⁻¹", w * rad)
        .num("Force", "N", f_)
        .step(f!(r"$f = \frac{@n}{60}$ Hz, so $\omega = 2\pi f = @w$ rad s⁻¹.", n, w = s3(w)))
        .step(f!(r"$v = \omega r = @v$ m s⁻¹.", v = s3(w * rad)))
        .step(f!(r"$F = m\omega^2r = @f$ N, towards the centre. It does no work, because it is perpendicular to the motion.", f = s3(f_)))
}

fn shm(r: &mut Rng) -> Question {
    let (a, t) = (r.int(3, 20), r.step(0.4, 3.0, 0.1));
    let w = 2.0 * PI / t;
    let am = a as f64 / 100.0;
    let x = r.int(1, a - 1);
    let v = w * (am * am - (x as f64 / 100.0).powi(2)).sqrt();
    q(5, f!(r"An object oscillates with simple harmonic motion of amplitude $@a$ cm and period $@t$ s. Find its maximum speed, its maximum acceleration, and its speed when the displacement is $@x$ cm.", a, t = plain(t), x))
        .num("Maximum speed", "m s⁻¹", w * am)
        .num("Maximum acceleration", "m s⁻²", w * w * am)
        .num(&f!("Speed at @x cm", x), "m s⁻¹", v)
        .step(f!(r"$\omega = \frac{2\pi}{T} = @w$ rad s⁻¹. Convert the amplitude to metres.", w = s3(w)))
        .step(f!(r"$v_{max} = \omega A = @v$ m s⁻¹ (at the centre). $a_{max} = \omega^2A = @a$ m s⁻² (at the ends).", v = s3(w * am), a = s3(w * w * am)))
        .step(f!(r"$v = \omega\sqrt{A^2 - x^2} = @v$ m s⁻¹.", v = s3(v)))
}

fn periods(r: &mut Rng) -> Question {
    let (l, m, k) = (r.step(0.3, 2.0, 0.05), r.step(0.1, 1.0, 0.05), r.int(10, 60));
    let (tp, ts) = (2.0 * PI * (l / G).sqrt(), 2.0 * PI * (m / k as f64).sqrt());
    q(4, f!(r"Find the period of a simple pendulum of length $@l$ m, and of a mass of $@m$ kg on a spring of stiffness $@k$ N m⁻¹. Then find the period of the pendulum on the Moon, where $g = 1.62$ N kg⁻¹.", l = plain(l), m = plain(m), k))
        .num("Pendulum on Earth", "s", tp)
        .num("Mass on spring", "s", ts)
        .num("Pendulum on Moon", "s", tp * (G / 1.62f64).sqrt())
        .step(f!(r"$T = 2\pi\sqrt{\frac{l}{g}} = @a$ s.", a = s3(tp)))
        .step(f!(r"$T = 2\pi\sqrt{\frac{m}{k}} = @a$ s. This does not depend on $g$.", a = s3(ts)))
        .step(f!(r"On the Moon the pendulum's period is $@a$ s.", a = s3(tp * (G / 1.62f64).sqrt())))
}

fn heat(r: &mut Rng) -> Question {
    let (m, t, p) = (r.step(0.05, 0.6, 0.05), r.int(5, 25), r.pick(&[150, 250, 500, 1000]));
    let (cw, lf) = (4190.0, 3.34e5);
    let q1 = m * lf;
    let q2 = m * cw * t as f64;
    q(4, f!(r"A heater of power $@p$ W melts $@m$ kg of ice at 0 °C and then warms the water to $@t$ °C. For ice $l = 3.34 \times 10^5$ J kg⁻¹, and for water $c = 4190$ J kg⁻¹ K⁻¹. Find the total energy needed and the time taken, ignoring losses.", p, m = plain(m), t))
        .num("Energy", "J", q1 + q2)
        .num("Time", "s", (q1 + q2) / p as f64)
        .step(f!(r"Melting: $Q = ml = @a$ J.", a = s3(q1)))
        .step(f!(r"Warming: $Q = mc\Delta\theta = @a$ J.", a = s3(q2)))
        .step(f!(r"Total $@a$ J, so $t = \frac{Q}{P} = @t$ s.", a = s3(q1 + q2), t = s3((q1 + q2) / p as f64)))
        .step("While it melts the temperature stays constant: energy goes into potential energy, not kinetic energy.")
}

fn gas(r: &mut Rng) -> Question {
    let (p, v, t) = (r.step(1.0, 6.0, 0.1), r.step(0.5, 9.0, 0.1), r.int(5, 60));
    let tk = t as f64 + 273.0;
    let n = p * 1e5 * v * 1e-3 / (R * tk);
    let t2 = t + r.int(20, 150);
    let p2 = p * (t2 as f64 + 273.0) / tk;
    q(5, f!(r"A sealed container of volume $@v \times 10^{-3}$ m³ holds an ideal gas at $@p \times 10^5$ Pa and $@t$ °C. Find the number of moles and the number of molecules. The gas is heated to $@u$ °C at constant volume: find the new pressure.", v = plain(v), p = plain(p), t, u = t2))
        .num("Moles", "mol", n)
        .num("Molecules", "", n * 6.02e23)
        .num("New pressure", "Pa", p2 * 1e5)
        .step(f!(r"Use kelvin: $T = @t + 273 = @k$ K.", t, k = tk))
        .step(f!(r"$n = \frac{pV}{RT} = @n$ mol and $N = nN_A = @m$.", n = s3(n), m = s3(n * 6.02e23)))
        .step(f!(r"Constant volume: $\frac{p_1}{T_1} = \frac{p_2}{T_2}$, so $p_2 = @p$ Pa. Using °C here is the classic mistake.", p = s3(p2 * 1e5)))
}

fn kinetic(r: &mut Rng) -> Question {
    let (g, m) = r.pick(&[("nitrogen", 28.0), ("oxygen", 32.0), ("helium", 4.0), ("argon", 40.0), ("carbon dioxide", 44.0)]);
    let t = r.int(250, 600);
    let ek = 1.5 * KB * t as f64;
    let c = (3.0 * R * t as f64 / (m * 1e-3)).sqrt();
    q(4, f!(r"Find the average kinetic energy of a molecule of @g (molar mass $@m$ g mol⁻¹) at $@t$ K when treated as an ideal gas, and its root mean square speed.", g, m, t))
        .num("Average kinetic energy", "J", ek)
        .num("rms speed", "m s⁻¹", c)
        .step(f!(r"$\frac{1}{2}m(c_{rms})^2 = \frac{3}{2}kT = @e$ J.", e = s3(ek)))
        .step(f!(r"Mass of one molecule: $\frac{@m \times 10^{-3}}{6.02 \times 10^{23}} = @k$ kg.", m, k = s3(m * 1e-3 / 6.02e23)))
        .step(f!(r"$c_{rms} = \sqrt{\frac{3kT}{m}} = @c$ m s⁻¹.", c = s3(c)))
}

fn grav(r: &mut Rng) -> Question {
    let (name, m, rad) = r.pick(&[("Mars", 6.42e23, 3.39e6), ("the Moon", 7.35e22, 1.74e6), ("Venus", 4.87e24, 6.05e6), ("Mercury", 3.30e23, 2.44e6), ("the Earth", 5.97e24, 6.37e6)]);
    let g = GG * m / rad / rad;
    let v = -GG * m / rad;
    q(5, f!(r"The mass of @name is $@m$ kg and its radius is $@r$ m. Find the gravitational field strength at the surface, the gravitational potential at the surface, and the escape velocity.", name, m = sci(m, 3), r = sci(rad, 3)))
        .num("Field strength", "N kg⁻¹", g)
        .num("Potential", "J kg⁻¹", v)
        .num("Escape velocity", "m s⁻¹", (-2.0 * v).sqrt())
        .step(f!(r"$g = \frac{GM}{r^2} = @g$ N kg⁻¹.", g = s3(g)))
        .step(f!(r"$V = -\frac{GM}{r} = @v$ J kg⁻¹. It is negative because work must be done to reach infinity, where $V = 0$.", v = s3(v)))
        .step(f!(r"$\frac{1}{2}mv^2 = \frac{GMm}{r}$, so $v = \sqrt{\frac{2GM}{r}} = @v$ m s⁻¹.", v = s3((-2.0 * v).sqrt())))
}

fn orbit(r: &mut Rng) -> Question {
    let h = r.int(3, 200) * 100;
    let (m, re) = (5.97e24, 6.37e6);
    let rad = re + h as f64 * 1e3;
    let v = (GG * m / rad).sqrt();
    let t = 2.0 * PI * rad / v;
    debug_assert!(near(t * t, 4.0 * PI * PI * rad.powi(3) / (GG * m)));
    let ms = r.int(2, 20) * 100;
    q(5, f!(r"A satellite of mass $@s$ kg orbits $@h$ km above the Earth's surface. The Earth has mass $5.97 \times 10^{24}$ kg and radius $6.37 \times 10^6$ m. Find its speed, its period and its total energy.", s = ms, h))
        .num("Speed", "m s⁻¹", v)
        .num("Period", "s", t)
        .num("Total energy", "J", -0.5 * ms as f64 * v * v)
        .step(f!(r"Orbital radius: $r = R + h = @r$ m. Forgetting to add the radius is the usual error.", r = s3(rad)))
        .step(f!(r"$\frac{GMm}{r^2} = \frac{mv^2}{r}$, so $v = \sqrt{\frac{GM}{r}} = @v$ m s⁻¹.", v = s3(v)))
        .step(f!(r"$T = \frac{2\pi r}{v} = @t$ s.", t = s3(t)))
        .step(f!(r"Total energy $= \frac{1}{2}mv^2 - \frac{GMm}{r} = -\frac{GMm}{2r} = @e$ J.", e = s3(-0.5 * ms as f64 * v * v)))
}

fn coulomb(r: &mut Rng) -> Question {
    let (a, b, d) = (r.int(1, 9), r.int(1, 9), r.int(5, 60));
    let k = 1.0 / (4.0 * PI * E0);
    let x = d as f64 / 100.0;
    let f_ = k * (a * b) as f64 * 1e-18 / x / x;
    let mid = k * (a - b) as f64 * 1e-9 / (x / 2.0);
    let em = k * (a + b) as f64 * 1e-9 / (x / 2.0).powi(2);
    q(5, f!(r"Point charges of $+@a$ nC and $-@b$ nC are $@d$ cm apart in a vacuum. Find the size of the force between them, and the electric potential and the size of the field strength at the midpoint. Take $\varepsilon_0 = 8.85 \times 10^{-12}$ F m⁻¹.", a, b, d))
        .num("Force", "N", f_)
        .num("Potential at midpoint", "V", mid)
        .num("Field strength at midpoint", "V m⁻¹", em)
        .step(f!(r"$F = \frac{1}{4\pi\varepsilon_0}\frac{Q_1Q_2}{r^2} = @f$ N, attractive.", f = s3(f_)))
        .step(f!(r"Potential is a scalar, so add with signs: $V = \frac{1}{4\pi\varepsilon_0}\left(\frac{+@a}{r} + \frac{-@b}{r}\right) \times 10^{-9}$ with $r = @h$ m, giving $@v$ V.", a, b, h = plain(x / 2.0), v = s3(mid)))
        .step(f!(r"Field strength is a vector. Between opposite charges both fields point the same way, so the sizes add: $@e$ V m⁻¹.", e = s3(em)))
}

fn plates(r: &mut Rng) -> Question {
    let (v, d) = (r.int(2, 60) * 100, r.int(5, 40));
    let e = v as f64 / (d as f64 * 1e-3);
    let n = r.int(2, 8);
    q(4, f!(r"Two parallel plates $@d$ mm apart have a pd of $@v$ V. Find the field strength between them. An oil drop carrying $@n$ excess electrons is held stationary between the plates: find its mass. Take $g = 9.81$ N kg⁻¹.", d, v, n))
        .num("Field strength", "V m⁻¹", e)
        .num("Mass", "kg", e * n as f64 * E / G)
        .step(f!(r"$E = \frac{V}{d} = @e$ V m⁻¹.", e = s3(e)))
        .step(f!(r"Balanced forces: $QE = mg$, with $Q = @n \times 1.60 \times 10^{-19}$ C.", n))
        .step(f!(r"$m = \frac{QE}{g} = @m$ kg.", m = s3(e * n as f64 * E / G)))
}

fn discharge(r: &mut Rng) -> Question {
    let (c, rr, v) = (r.pick(&[47, 100, 220, 470, 1000]), r.pick(&[10, 22, 47, 68, 100]), r.pick(&[6, 9, 12]));
    let tau = c as f64 * 1e-6 * rr as f64 * 1e3;
    let t = round_sf(tau * r.step(0.5, 2.5, 0.1), 2);
    let vt = v as f64 * (-t / tau).exp();
    q(5, f!(r"A $@c$ μF capacitor charged to $@v$ V discharges through a $@r$ kΩ resistor. Find the time constant, the pd after $@t$ s, and the time for the pd to halve.", c, v, r = rr, t = plain(t)))
        .num("Time constant", "s", tau)
        .num("Pd", "V", vt)
        .num("Time to halve", "s", 2f64.ln() * tau)
        .step(f!(r"$RC = @r \times 10^3 \times @c \times 10^{-6} = @t$ s.", r = rr, c, t = s3(tau)))
        .step(f!(r"$V = V_0e^{-t/RC} = @{v}e^{-@t/@k} = @w$ V.", v, t = plain(t), k = s3(tau), w = s3(vt)))
        .step(f!(r"$T_{1/2} = \ln 2 \times RC = 0.69RC = @h$ s.", h = s3(2f64.ln() * tau)))
}

fn cap_energy(r: &mut Rng) -> Question {
    let (a, d, er, v) = (r.int(20, 300), r.step(0.1, 1.0, 0.1), r.step(2.0, 7.0, 0.5), r.int(10, 200));
    let c = a as f64 * 1e-4 * E0 * er / (d * 1e-3);
    q(4, f!(r"A parallel plate capacitor has plates of area $@a$ cm² separated by $@d$ mm of dielectric with relative permittivity $@e$. It is charged to $@v$ V. Find its capacitance, the charge stored and the energy stored.", a, d = plain(d), e = plain(er), v))
        .num("Capacitance", "F", c)
        .num("Charge", "C", c * v as f64)
        .num("Energy", "J", 0.5 * c * (v * v) as f64)
        .step(f!(r"$A = @a \times 10^{-4}$ m². (There are $10^4$ cm² in a m².)", a))
        .step(f!(r"$C = \frac{A\varepsilon_0\varepsilon_r}{d} = @c$ F.", c = s3(c)))
        .step(f!(r"$Q = CV = @q$ C and $E = \frac{1}{2}CV^2 = @e$ J.", q = s3(c * v as f64), e = s3(0.5 * c * (v * v) as f64)))
}

fn mag_circle(r: &mut Rng) -> Question {
    let (name, m) = r.pick(&[("electron", ME), ("proton", MP)]);
    let (v, b) = if name == "electron" { (r.step(0.5, 8.0, 0.1) * 1e7, r.int(1, 20) as f64 * 1e-3) } else { (r.step(0.5, 8.0, 0.1) * 1e6, r.step(0.05, 1.5, 0.05)) };
    let rad = m * v / (b * E);
    let t = 2.0 * PI * m / (b * E);
    q(4, f!(r"A @n moves at $@v$ m s⁻¹ at right angles to a uniform magnetic field of $@b$ T. Find the force on it, the radius of its path and the time for one revolution.", n = name, v = sci(v, 2), b = sf(b, 2)))
        .num("Force", "N", b * E * v)
        .num("Radius", "m", rad)
        .num("Period", "s", t)
        .step(f!(r"$F = BQv = @f$ N.", f = s3(b * E * v)))
        .step(f!(r"This is the centripetal force: $BQv = \frac{mv^2}{r}$, so $r = \frac{mv}{BQ} = @r$ m.", r = s3(rad)))
        .step(f!(r"$T = \frac{2\pi r}{v} = \frac{2\pi m}{BQ} = @t$ s. The speed cancels, which is why a cyclotron works.", t = s3(t)))
}

fn induce(r: &mut Rng) -> Question {
    let (n, a, b, f_) = (r.int(5, 60) * 10, r.int(5, 60), r.int(2, 30), r.int(5, 50));
    let link = n as f64 * a as f64 * 1e-4 * b as f64 * 1e-2;
    let t = r.int(5, 50);
    q(5, f!(r"A coil of $@n$ turns and area $@a$ cm² lies with its plane at right angles to a field of $@b \times 10^{-2}$ T. Find the flux linkage. The field falls steadily to zero in $@t$ ms: find the induced emf. The coil is instead rotated at $@f$ Hz in the original field: find the peak emf.", n, a, b, t, f = f_))
        .num("Flux linkage", "Wb turns", link)
        .num("Induced emf", "V", link / (t as f64 * 1e-3))
        .num("Peak emf", "V", link * 2.0 * PI * f_ as f64)
        .step(f!(r"$N\Phi = BAN = @l$ Wb turns.", l = s3(link)))
        .step(f!(r"Faraday: $\varepsilon = N\frac{\Delta\Phi}{\Delta t} = @e$ V.", e = s3(link / (t as f64 * 1e-3))))
        .step(f!(r"$\varepsilon = BAN\omega\sin\omega t$, so the peak is $BAN \times 2\pi f = @p$ V.", p = s3(link * 2.0 * PI * f_ as f64)))
}

fn transformer(r: &mut Rng) -> Question {
    let (np, ns) = (r.int(5, 24) * 100, r.int(3, 30) * 10);
    let (vs, eff, i) = (230.0 * ns as f64 / np as f64, r.int(80, 98), r.step(0.5, 6.0, 0.5));
    let ip = vs * i / (eff as f64 / 100.0) / 230.0;
    q(5, f!(r"A transformer has $@p$ primary turns and $@s$ secondary turns. The primary is connected to a 230 V rms supply, the secondary current is $@i$ A and the efficiency is @e%. Find the peak primary voltage, the secondary voltage (rms) and the primary current.", p = np, s = ns, i = plain(i), e = eff))
        .num("Peak primary voltage", "V", 230.0 * 2f64.sqrt())
        .num("Secondary voltage", "V", vs)
        .num("Primary current", "A", ip)
        .step(r"$V_0 = V_{rms}\sqrt{2} = 325$ V.")
        .step(f!(r"$\frac{N_s}{N_p} = \frac{V_s}{V_p}$, so $V_s = @v$ V.", v = s3(vs)))
        .step(f!(r"Efficiency $= \frac{I_sV_s}{I_pV_p}$, so $I_p = @i$ A.", i = s3(ip)))
}

fn decay(r: &mut Rng) -> Question {
    let (iso, th, unit, sec) = r.pick(&[("iodine-131", 8.0, "days", 86400.0), ("technetium-99m", 6.0, "hours", 3600.0), ("carbon-14", 5730.0, "years", 3.156e7), ("cobalt-60", 5.27, "years", 3.156e7), ("radon-222", 3.8, "days", 86400.0)]);
    let a0 = r.int(2, 90) as f64 * 10.0;
    let t = round_sf(th * r.step(0.5, 3.5, 0.1), 2);
    let l = 2f64.ln() / (th * sec);
    let a = a0 * (-2f64.ln() * t / th).exp();
    q(5, f!(r"A sample of @iso has an activity of $@a$ kBq. Its half-life is $@h$ @u. Find the decay constant in s⁻¹, the number of undecayed nuclei at the start, and the activity after $@t$ @u in kBq.", iso, a = a0, h = plain(th), u = unit, t = plain(t)))
        .num("Decay constant", "s⁻¹", l)
        .num("Number of nuclei", "", a0 * 1e3 / l)
        .num("Activity later", "kBq", a)
        .step(f!(r"$\lambda = \frac{\ln 2}{T_{1/2}} = @l$ s⁻¹, with the half-life in seconds.", l = s3(l)))
        .step(f!(r"$A = \lambda N$, so $N = @n$.", n = s3(a0 * 1e3 / l)))
        .step(f!(r"$A = A_0e^{-\lambda t} = @a$ kBq. In the exponent you may use any units as long as $\lambda$ and $t$ match.", a = s3(a)))
}

fn binding(r: &mut Rng) -> Question {
    let (name, z, a, m) = r.pick(&[("helium-4", 2, 4, 4.00151), ("carbon-12", 6, 12, 11.99671), ("oxygen-16", 8, 16, 15.99052), ("iron-56", 26, 56, 55.92067), ("lithium-7", 3, 7, 7.01436)]);
    let d = z as f64 * 1.00728 + (a - z) as f64 * 1.00867 - m;
    let mev = d * 931.5;
    let _ = r.int(0, 1);
    q(4, f!(r"The nucleus of @n ($Z = @z$) has a mass of $@m$ u. Find its mass defect in u, and its binding energy per nucleon in MeV. Use proton 1.00728 u, neutron 1.00867 u and 1 u = 931.5 MeV.", n = name, z, m = format!("{m:.5}")))
        .num_tol("Mass defect", "u", d, Tol::Abs(d * 0.005), format!("${d:.5}$"))
        .num("Binding energy per nucleon", "MeV", mev / a as f64)
        .step(f!(r"$\Delta m = @z \times 1.00728 + @n \times 1.00867 - @m = @d$ u.", z, n = a - z, m = format!("{m:.5}"), d = format!("{d:.5}")))
        .step(f!(r"Binding energy: $@d \times 931.5 = @e$ MeV. Divide by $@a$ nucleons: $@f$ MeV.", d = format!("{d:.5}"), e = s3(mev), a, f = s3(mev / a as f64)))
        .step("The higher this value, the more stable the nucleus. It peaks near iron-56, so lighter nuclei release energy by fusion and heavier ones by fission.")
}

fn radius(r: &mut Rng) -> Question {
    let (name, a) = r.pick(&[("carbon-12", 12), ("aluminium-27", 27), ("iron-56", 56), ("silver-107", 107), ("gold-197", 197), ("uranium-238", 238), ("calcium-40", 40)]);
    let r0 = r.pick(&[1.20, 1.25, 1.30, 1.05]);
    let rad = r0 * 1e-15 * (a as f64).cbrt();
    let rho = MP / (4.0 / 3.0 * PI * (r0 * 1e-15f64).powi(3));
    q(4, f!(r"Taking $R_0 = @r$ fm, find the radius of a @n nucleus and its density. The mass of a nucleon is $1.67 \times 10^{-27}$ kg.", r = format!("{r0:.2}"), n = name))
        .num("Radius", "m", rad)
        .num("Density", "kg m⁻³", rho)
        .step(f!(r"$R = R_0A^{1/3} = @r$ m.", r = s3(rad)))
        .step(f!(r"$\rho = \frac{Am}{\frac{4}{3}\pi R_0^3A} = \frac{3m}{4\pi R_0^3} = @d$ kg m⁻³.", d = s3(rho)))
        .step(r"$A$ cancels, so nuclear density is the same for all nuclei. That is evidence that nucleons are packed at a constant separation.")
}

fn inverse_sq(r: &mut Rng) -> Question {
    let (d1, k, bg) = (r.int(10, 30), r.step(1.5, 4.0, 0.5), r.int(15, 40));
    let c1 = r.int(300, 2000);
    let d2 = d1 as f64 * k;
    let c2 = (c1 - bg) as f64 / k / k + bg as f64;
    q(3, f!(r"A gamma source gives a measured count rate of $@c$ counts per minute at $@d$ cm. The background count is $@b$ counts per minute. Predict the measured count rate at $@e$ cm.", c = c1, d = d1, b = bg, e = plain(d2)))
        .num("Count rate", "min⁻¹", c2)
        .step(f!(r"Take off the background first: $@c - @b = @x$.", c = c1, b = bg, x = c1 - bg))
        .step(f!(r"The distance is $@k$ times bigger, so divide by $@k^2$: $@y$.", k = plain(k), y = s3((c1 - bg) as f64 / k / k)))
        .step(f!(r"The detector still records background, so add it back: $@z$.", z = s3(c2)))
}

fn gradient(r: &mut Rng) -> Question {
    match r.int(0, 3) {
        0 => {
            let m = round_sf(4.0 * PI * PI / r.step(9.5, 10.1, 0.05), 3);
            q(3, f!(r"A student times pendulums of different lengths $l$ and plots $T^2$ (y-axis) against $l$ (x-axis). The gradient is $@m$ s² m⁻¹. Find $g$.", m)).num("$g$", "m s⁻²", 4.0 * PI * PI / m).step(r"$T = 2\pi\sqrt{\frac{l}{g}}$, so $T^2 = \frac{4\pi^2}{g}l$. This has the form $y = mx$.").step(f!(r"Gradient $= \frac{4\pi^2}{g}$, so $g = \frac{4\pi^2}{@m} = @g$ m s⁻².", m, g = s3(4.0 * PI * PI / m)))
        }
        1 => {
            let (e, ri) = (r.step(1.4, 1.6, 0.02), r.step(0.3, 1.5, 0.05));
            q(3, f!(r"A graph of terminal pd $V$ against current $I$ for a cell passes through $(0, @e)$ and $(@i, @v)$, in volts and amps. Find the emf and the internal resistance.", e = plain(e), i = "0.40", v = format!("{:.3}", e - 0.4 * ri))).num("Emf", "V", e).num("Internal resistance", "Ω", ri).step(r"$V = \varepsilon - Ir$, so the intercept is $\varepsilon$ and the gradient is $-r$.").step(f!(r"$\varepsilon = @e$ V and $r = @r$ Ω.", e = plain(e), r = s3(ri)))
        }
        2 => {
            let (k, c) = (r.step(0.02, 0.4, 0.01), r.step(1.5, 3.0, 0.1));
            let rr = r.pick(&[10, 22, 47, 100]);
            q(4, f!(r"A capacitor discharges through a $@r$ kΩ resistor. A graph of $\ln(V/\text{V})$ against $t$ (in s) is a straight line with gradient $-@k$ and intercept $@c$. Find the initial pd and the capacitance.", r = rr, k = plain(k), c = plain(c))).num("Initial pd", "V", c.exp()).num("Capacitance", "F", 1.0 / k / (rr as f64 * 1e3)).step(r"$V = V_0e^{-t/RC}$, so $\ln V = \ln V_0 - \frac{t}{RC}$.").step(f!(r"$V_0 = e^{@c} = @v$ V.", c = plain(c), v = s3(c.exp()))).step(f!(r"$\frac{1}{RC} = @k$, so $C = \frac{1}{@k \times @r \times 10^3} = @f$ F.", k = plain(k), r = rr, f = s3(1.0 / k / (rr as f64 * 1e3))))
        }
        _ => {
            let (phi_, w) = (r.step(1.9, 4.6, 0.1), 0);
            let _ = w;
            q(3, f!(r"A graph of the maximum kinetic energy of photoelectrons (in J) against frequency (in Hz) is a straight line. Its intercept on the frequency axis is $@f$ Hz. State the value of the gradient, and find the work function in eV.", f = s3(phi_ * E / H))).num("Gradient", "J s", H).num("Work function", "eV", phi_).step(r"$E_k = hf - \phi$, so the gradient is $h$ and the vertical intercept is $-\phi$.").step(f!(r"At the frequency axis $E_k = 0$, so $\phi = hf_0 = @j$ J $= @e$ eV.", j = s3(phi_ * E), e = s3(phi_)))
        }
    }
}

fn tele(r: &mut Rng) -> Question {
    let (fe, m) = (r.int(10, 50), r.int(8, 60));
    let fo = fe * m;
    let a = r.step(0.05, 0.5, 0.01);
    q(4, f!(r"An astronomical telescope in normal adjustment has an objective of focal length $@o$ mm and an eyepiece of focal length $@e$ mm. Find its angular magnification and the distance between the lenses in mm. An object subtends $@a \times 10^{-3}$ rad at the unaided eye: what angle does the image subtend?", o = fo, e = fe, a = plain(a)))
        .int("Magnification", m)
        .int("Lens separation in mm", fo + fe)
        .num("Image angle", "rad", a * 1e-3 * m as f64)
        .step(f!(r"$M = \frac{f_o}{f_e} = @m$.", m))
        .step(f!(r"In normal adjustment the focal points coincide, so the separation is $f_o + f_e = @s$ mm, and the image is at infinity.", s = fo + fe))
        .step(f!(r"$M = \frac{\text{angle subtended by image}}{\text{angle subtended by object}}$, so the image angle is $@v$ rad.", v = s3(a * 1e-3 * m as f64)))
}

fn resolve(r: &mut Rng) -> Question {
    let (d1, d2) = (r.step(0.1, 1.0, 0.1), r.step(2.0, 10.0, 0.5));
    let l = r.int(400, 700);
    let th = l as f64 * 1e-9 / d2;
    let ly = r.int(4, 90);
    let sep = th * ly as f64 * 9.46e15;
    q(5, f!(r"Telescope A has an objective of diameter $@a$ m and telescope B one of $@b$ m. How many times greater is the collecting power of B? Find B's minimum angular resolution at $@l$ nm, and the smallest separation it could resolve at a distance of $@y$ light years. (1 ly $= 9.46 \times 10^{15}$ m)", a = plain(d1), b = plain(d2), l, y = ly))
        .num("Ratio of collecting power", "", (d2 / d1).powi(2))
        .num("Resolution", "rad", th)
        .num("Separation", "m", sep)
        .step(f!(r"Collecting power is proportional to (diameter)²: $\left(\frac{@b}{@a}\right)^2 = @v$.", a = plain(d1), b = plain(d2), v = s3((d2 / d1).powi(2))))
        .step(f!(r"Rayleigh criterion: $\theta \approx \frac{\lambda}{D} = @t$ rad.", t = s3(th)))
        .step(f!(r"Small angles: separation $= \theta \times d = @s$ m.", s = s3(sep)))
}

fn magnitude(r: &mut Rng) -> Question {
    let mm = r.step(-6.0, 8.0, 0.1);
    let d = r.pick(&[4.0, 15.0, 25.0, 40.0, 80.0, 120.0, 250.0, 600.0]) * r.step(1.0, 1.5, 0.1);
    let m = ((mm + 5.0 * (d / 10.0f64).log10()) * 100.0).round() / 100.0;
    let d = 10.0 * 10f64.powf((m - mm) / 5.0);
    q(3, f!(r"A star has apparent magnitude $@m$ and absolute magnitude $@a$. Find its distance in parsecs and in light years. (1 pc = 3.26 ly)", m = format!("{m:.2}"), a = plain(mm)))
        .num("Distance", "pc", d)
        .num("Distance", "ly", d * 3.26)
        .step(r"$m - M = 5\log\left(\frac{d}{10}\right)$, with $d$ in parsecs and log to base 10.")
        .step(f!(r"$\log\left(\frac{d}{10}\right) = \frac{@m - (@a)}{5} = @x$.", m = format!("{m:.2}"), a = plain(mm), x = s3((m - mm) / 5.0)))
        .step(f!(r"$d = 10 \times 10^{@x} = @d$ pc $= @l$ ly. Check: $m @s M$ means it is @w than 10 pc.", x = s3((m - mm) / 5.0), d = s3(d), l = s3(d * 3.26), s = if m > mm { ">" } else { "<" }, w = if m > mm { "further away" } else { "closer" }))
}

fn brightness(r: &mut Rng) -> Question {
    let (a, b) = (r.step(-1.5, 3.0, 0.1), r.step(3.5, 6.0, 0.1));
    let k = 2.51f64.powf(b - a);
    q(2, f!(r"Star P has apparent magnitude $@a$ and star Q has $@b$. Which looks brighter, and by what factor?", a = plain(a), b = plain(b)))
        .choice("Brighter", &["P", "Q"], 0)
        .num("Factor", "", k)
        .step("Lower magnitudes are brighter, so it is P. The dimmest stars visible to the naked eye are about magnitude 6.")
        .step(f!(r"One magnitude is a factor of 2.51: $2.51^{@d} = @k$.", d = plain(b - a), k = s3(k)))
}

fn stefan(r: &mut Rng) -> Question {
    let l = r.int(100, 900);
    let t = 2.9e-3 / (l as f64 * 1e-9);
    let k = r.step(0.01, 60.0, 0.01);
    let p = round_sf(k * 3.83e26, 3);
    let rad = (p / (4.0 * PI * SB * t.powi(4))).sqrt();
    q(5, f!(r"A star's black-body curve peaks at $@l$ nm and its total power output is $@p$ W. Find its surface temperature and its radius. ($\sigma = 5.67 \times 10^{-8}$ W m⁻² K⁻⁴)", l, p = sci(p, 3)))
        .num("Temperature", "K", t)
        .num_tol("Radius", "m", rad, Tol::Sf(2), format!("${}$", s3(rad)))
        .step(f!(r"Wien: $\lambda_{max}T = 2.9 \times 10^{-3}$ m K, so $T = @t$ K.", t = s3(t)))
        .step(r"Stefan: $P = \sigma AT^4$ with $A = 4\pi r^2$. Use the full surface area of a sphere, not $\pi r^2$.")
        .step(f!(r"$r = \sqrt{\frac{P}{4\pi\sigma T^4}} = @r$ m. The Sun's radius is about $7 \times 10^8$ m.", r = s3(rad)))
}

fn spectral(r: &mut Rng) -> Question {
    let t = [
        ("O", "blue", "25 000 – 50 000 K", "He⁺, He and H"), ("B", "blue", "11 000 – 25 000 K", "He and H"),
        ("A", "blue-white", "7500 – 11 000 K", "H (strongest) and ionised metals"), ("F", "white", "6000 – 7500 K", "ionised metals"),
        ("G", "yellow-white", "5000 – 6000 K", "ionised and neutral metals"), ("K", "orange", "3500 – 5000 K", "neutral metals"),
        ("M", "red", "below 3500 K", "neutral atoms and TiO"),
    ];
    let i = r.int(0, 6) as usize;
    let mut o = r.distinct(4, 0, 6);
    if !o.contains(&(i as i64)) {
        o[0] = i as i64;
    }
    o.sort();
    let opts: Vec<&str> = o.iter().map(|k| t[*k as usize].0).collect();
    let x = t[i];
    let clue = match r.int(0, 1) { 0 => f!("a surface temperature in the range @t", t = x.2), _ => f!("prominent absorption lines of @l", l = x.3) };
    q(1, f!("Which spectral class of star has @c?", c = clue))
        .choice("Class", &opts, o.iter().position(|k| *k == i as i64).unwrap())
        .step("From hottest to coolest: O B A F G K M.")
        .step(f!("Class @a: @b, @c, with lines of @d.", a = x.0, b = x.1, c = x.2, d = x.3))
        .step("Hydrogen Balmer lines need electrons already in $n = 2$. In cool stars too few are excited; in very hot stars most hydrogen is ionised. So they are strongest in class A.")
}

fn schwarz(r: &mut Rng) -> Question {
    let big = r.coin();
    let k = if big { r.step(1.0, 60.0, 0.5) * 1e6 } else { r.step(3.0, 40.0, 0.5) };
    let m = k * 1.99e30;
    let rs = 2.0 * GG * m / C / C;
    let rho = m / (4.0 / 3.0 * PI * rs.powi(3));
    q(3, f!(r"A black hole has a mass of $@k$ solar masses. Find the radius of its event horizon and the average density inside it. (Mass of the Sun $= 1.99 \times 10^{30}$ kg)", k = if big { sci(k, 3) } else { plain(k) }))
        .num("Radius", "m", rs)
        .num_tol("Average density", "kg m⁻³", rho, Tol::Abs(rho * 0.02), format!("${}$", s3(rho)))
        .step(f!(r"$R_s \approx \frac{2GM}{c^2} = @r$ m. At this radius the escape velocity equals $c$.", r = s3(rs)))
        .step(f!(r"$\rho = \frac{M}{\frac{4}{3}\pi R_s^3} = @d$ kg m⁻³.", d = s3(rho)))
        .step(r"$\rho \propto \frac{1}{M^2}$, so supermassive black holes can have surprisingly low average densities.")
}

fn hubble(r: &mut Rng) -> Question {
    let (l0, name) = r.pick(&[(656.3, "hydrogen alpha"), (486.1, "hydrogen beta"), (393.4, "calcium K")]);
    let z = r.step(0.005, 0.09, 0.001);
    let l = ((l0 * (1.0 + z)) * 10.0f64).round() / 10.0;
    let z = (l - l0) / l0;
    let v = z * 3.0e5;
    q(4, f!(r"The @n line has a wavelength of $@a$ nm in the laboratory and $@b$ nm in the spectrum of a galaxy. Find the galaxy's red shift, its recession velocity in km s⁻¹ and its distance in Mpc. Take $H = 65$ km s⁻¹ Mpc⁻¹.", n = name, a = l0, b = l))
        .num_tol("Red shift (size)", "", z, Tol::Abs(z * 0.012), format!("${}$", s3(z)))
        .num_tol("Velocity", "km s⁻¹", v, Tol::Abs(v * 0.012), format!("${}$", s3(v)))
        .num_tol("Distance", "Mpc", v / 65.0, Tol::Abs(v / 65.0 * 0.012), format!("${}$", s3(v / 65.0)))
        .step(f!(r"$z = \frac{\Delta\lambda}{\lambda} = \frac{@d}{@a} = @z$. Divide by the **laboratory** wavelength.", d = format!("{:.1}", l - l0), a = l0, z = s3(z)))
        .step(f!(r"$v = zc = @v$ km s⁻¹. This is valid only because $v \ll c$.", v = s3(v)))
        .step(f!(r"$d = \frac{v}{H} = @d$ Mpc.", d = s3(v / 65.0)))
}

fn binary(r: &mut Rng) -> Question {
    let l0 = 656.28f64;
    let v = r.int(40, 300) as f64 * 1e3;
    let dl = (l0 * v / C * 1000.0).round() / 1000.0;
    let v = dl / l0 * C;
    let t = r.step(2.0, 30.0, 0.5);
    let rad = v * t * 86400.0 / (2.0 * PI);
    q(4, f!(r"One star in an eclipsing binary has a hydrogen line whose wavelength varies by up to $@d$ nm either side of $656.28$ nm, with a period of $@t$ days. Find its orbital speed and the radius of its orbit, assuming a circular orbit seen edge-on.", d = format!("{dl:.3}"), t = plain(t)))
        .num("Orbital speed", "m s⁻¹", v)
        .num("Orbital radius", "m", rad)
        .step(f!(r"The greatest shift is when it moves directly towards or away from us: $v = \frac{\Delta\lambda}{\lambda}c = @v$ m s⁻¹.", v = s3(v)))
        .step(f!(r"$v = \frac{2\pi r}{T}$, so $r = \frac{vT}{2\pi} = @r$ m, with $T = @t \times 86400$ s.", r = s3(rad), t = plain(t)))
        .step("The light curve dips when one star passes in front of the other. The deeper dip is when the hotter star is hidden.")
}

fn age(r: &mut Rng) -> Question {
    let h = r.int(50, 90);
    let s = h as f64 * 1e3 / 3.08e22;
    let t = 1.0 / s;
    q(3, f!(r"Use a Hubble constant of $@h$ km s⁻¹ Mpc⁻¹ to estimate the age of the universe in seconds and in years. (1 Mpc $= 3.08 \times 10^{22}$ m, 1 year $= 3.16 \times 10^7$ s)", h))
        .num("Age in seconds", "s", t)
        .num("Age in years", "years", t / 3.16e7)
        .step(f!(r"Convert to SI: $H = \frac{@h \times 10^3}{3.08 \times 10^{22}} = @s$ s⁻¹.", h, s = s3(s)))
        .step(f!(r"$t = \frac{d}{v} = \frac{1}{H} = @t$ s $= @y$ years.", t = s3(t), y = s3(t / 3.16e7)))
        .step("Assumption: the universe has always expanded at the same rate, so $H$ has been constant.")
}

fn transit(r: &mut Rng) -> Question {
    let rs = r.step(0.5, 1.8, 0.1);
    let (name, rp) = r.pick(&[("Jupiter-sized", 7.0e7), ("Neptune-sized", 2.5e7), ("Saturn-sized", 5.8e7), ("Earth-sized", 6.4e6)]);
    let star = rs * 6.96e8;
    let d = (rp / star) * (rp / star) * 100.0;
    q(3, f!(r"A @n planet of radius $@p$ m passes in front of a star of radius $@s$ m. Find the percentage drop in the star's measured brightness.", n = name, p = sci(rp, 2), s = s3(star)))
        .num("Drop", "%", d)
        .step(r"The fraction of light blocked is the ratio of the areas of the discs: $\left(\frac{r_p}{r_s}\right)^2$.")
        .step(f!(r"$\left(\frac{@p}{@s}\right)^2 \times 100 = @d$%.", p = sci(rp, 2), s = s3(star), d = s3(d)))
        .step("The dip repeats once every orbit, which gives the period. It only works if the orbit is lined up with our line of sight.")
}
