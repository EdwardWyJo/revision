use super::{Skill, s};
use crate::f;
use crate::fmt::*;
use crate::model::*;
use crate::rng::Rng;

pub const SKILLS: &[Skill] = &[
    s("ch.atom.ra", "ch.atom", "Relative atomic mass", rel_mass),
    s("ch.atom.tof", "ch.atom", "Time of flight", flight),
    s("ch.atom.config", "ch.atom", "Electron configurations", config),
    s("ch.atom.ionise", "ch.atom", "Successive ionisation energies", jumps),
    s("ch.mole.gas", "ch.mole", "Ideal gas equation", gas),
    s("ch.mole.titrate", "ch.mole", "Titration calculations", titrate),
    s("ch.mole.empirical", "ch.mole", "Empirical formulae", empirical),
    s("ch.mole.hydrate", "ch.mole", "Water of crystallisation", hydrate),
    s("ch.mole.yield", "ch.mole", "Yield and atom economy", yields),
    s("ch.bond.shape", "ch.bond", "Shapes and bond angles", shapes),
    s("ch.bond.force", "ch.bond", "Forces between molecules", forces),
    s("ch.energy.burn", "ch.energy", "Calorimetry", calorimetry),
    s("ch.energy.hess", "ch.energy", "Hess's law with formation data", hess),
    s("ch.energy.bonds", "ch.energy", "Mean bond enthalpies", bonds),
    s("ch.kin.curve", "ch.kin", "Maxwell-Boltzmann curves", curve),
    s("ch.equil.kc", "ch.equil", "Calculating Kc", kc),
    s("ch.equil.kp", "ch.equil", "Calculating Kp", kp),
    s("ch.equil.shift", "ch.equil", "Le Chatelier's principle", shift),
    s("ch.redox.state", "ch.redox", "Oxidation states", states),
    s("ch.redox.half", "ch.redox", "Balancing half-equations", halves),
    s("ch.thermo.born", "ch.thermo", "Born-Haber cycles", born),
    s("ch.thermo.solution", "ch.thermo", "Enthalpy of solution", solution),
    s("ch.thermo.gibbs", "ch.thermo", "Gibbs free energy", gibbs),
    s("ch.rate.order", "ch.rate", "Orders from initial rates", orders),
    s("ch.rate.units", "ch.rate", "Units of the rate constant", rate_units),
    s("ch.rate.arrhenius", "ch.rate", "Arrhenius equation", arrhenius),
    s("ch.cell.emf", "ch.cell", "EMF of a cell", emf),
    s("ch.cell.agent", "ch.cell", "Oxidising and reducing agents", agents),
    s("ch.acid.strong", "ch.acid", "pH of strong acids and bases", strong),
    s("ch.acid.weak", "ch.acid", "pH of weak acids", weak),
    s("ch.acid.buffer", "ch.acid", "Buffer solutions", buffer),
    s("ch.acid.mix", "ch.acid", "pH after mixing", mixing),
    s("ch.period.oxide", "ch.period", "Period 3 oxides with water", oxides),
    s("ch.period.melt", "ch.period", "Structure and melting point", melting),
    s("ch.group.silver", "ch.group", "Testing for halide ions", silver),
    s("ch.group.sulfuric", "ch.group", "Halides with sulfuric acid", sulfuric),
    s("ch.group.two", "ch.group", "Group 2 compounds and their uses", group_two),
    s("ch.metal.shape", "ch.metal", "Shapes of complexes", complexes),
    s("ch.metal.colour", "ch.metal", "Colour and energy", colour),
    s("ch.metal.manganate", "ch.metal", "Manganate(VII) titrations", manganate),
    s("ch.ions.test", "ch.ions", "Metal ions with bases", ions),
    s("ch.org.name", "ch.org", "Naming organic compounds", naming),
    s("ch.org.iso", "ch.org", "Spotting stereoisomers", stereo),
    s("ch.org.burn", "ch.org", "Burning alkanes", burning),
    s("ch.halo.react", "ch.halo", "Reactions of halogenoalkanes", halo),
    s("ch.alkene.add", "ch.alkene", "Addition to alkenes", alkene),
    s("ch.alcohol.oxidise", "ch.alcohol", "Reactions of alcohols", alcohol),
    s("ch.alcohol.ferment", "ch.alcohol", "Ethanol from glucose", ferment),
    s("ch.carb.react", "ch.carb", "Carbonyls, acids and derivatives", carbonyl),
    s("ch.arom.react", "ch.arom", "Reactions of benzene", aromatic),
    s("ch.arom.stable", "ch.arom", "Stability of benzene", stability),
    s("ch.amine.base", "ch.amine", "Amines as bases", amine),
    s("ch.poly.dna", "ch.poly", "Hydrogen bonds in DNA", dna),
    s("ch.poly.repeat", "ch.poly", "Condensation polymers and peptides", polymer),
    s("ch.synth.step", "ch.synth", "Choosing reagents", synthesis),
    s("ch.anal.tube", "ch.anal", "Test-tube reactions", tubes),
    s("ch.anal.carbon", "ch.anal", "Peaks in carbon-13 NMR", carbon),
    s("ch.anal.split", "ch.anal", "Splitting in proton NMR", splitting),
    s("ch.anal.infra", "ch.anal", "Infrared spectra", infrared),
    s("ch.prac.unc", "ch.prac", "Percentage uncertainty", uncertainty),
    s("ch.prac.why", "ch.prac", "Reasons for practical steps", reasons),
    s("ch.prac.rf", "ch.prac", "Rf values", rf),
];

const R: f64 = 8.31;
const L: f64 = 6.022e23;
const DP: Tol = Tol::Abs(0.0151);

/// Answers from other rows that would be right too, so they're never offered as
/// wrong ones: how the question's row starts, then how the option starts.
const ALSO: &[(&str, &str)] = &[
    ("an aldehyde and not a ketone", "Warm with acidified potassium dichromate"),
    ("an acyl chloride", "Add sodium carbonate"),
    ("an aldehyde into a primary alcohol", "H₂ with a nickel"),
    ("nitrobenzene into phenylamine", "H₂ with a nickel"),
    ("to neutralise acidic soil", "Calcium oxide"),
    ("to neutralise acidic soil", "Magnesium hydroxide"),
    ("to remove sulfur dioxide", "Calcium hydroxide"),
    ("to remove sulfur dioxide", "Magnesium hydroxide"),
];

/// A question picked from a table of (thing, answer, why). Wrong options are
/// answers that belong to other rows.
fn table(r: &mut Rng, marks: u32, label: &str, stem: &str, t: &[(&str, &str, &str)]) -> Question {
    let x = r.pick(t);
    let mut others: Vec<&str> = vec![];
    for y in t {
        if y.1 != x.1 && !others.contains(&y.1) && !ALSO.iter().any(|(a, b)| x.0.starts_with(a) && y.1.starts_with(b)) {
            others.push(y.1);
        }
    }
    r.shuffle(&mut others);
    others.truncate(3);
    let i = r.int(0, others.len() as i64) as usize;
    others.insert(i, x.1);
    q(marks, stem.replace("{}", x.0)).choice(label, &others, i).step(x.2)
}

fn dp2(v: f64) -> String {
    format!("{v:.2}")
}

fn signed(v: f64) -> String {
    let t = plain(v.abs());
    if v < 0.0 { format!("−{t}") } else { format!("+{t}") }
}

fn rel_mass(r: &mut Rng) -> Question {
    let (name, m): (&str, &[i64]) = r.pick(&[("magnesium", &[24, 25, 26][..]), ("silicon", &[28, 29, 30]), ("chromium", &[52, 53, 54]), ("strontium", &[86, 87, 88]), ("neon", &[20, 21, 22]), ("titanium", &[47, 48, 49])]);
    let (a, b) = (r.int(8, 25), r.int(5, 20));
    let big = 100 - a - b;
    // the most common isotope is the first, except for strontium and titanium
    let p = match name { "strontium" => [a, b, big], "titanium" => [a, big, b], _ => [big, a, b] };
    let sum: i64 = (0..3).map(|i| m[i] * p[i]).sum();
    let v = sum as f64 / 100.0;
    q(2, f!("A sample of @name contains these isotopes: @p0% has mass number @m0, @p1% has mass number @m1 and @p2% has mass number @m2. Find the relative atomic mass to 1 decimal place.", name, p0 = p[0], p1 = p[1], p2 = p[2], m0 = m[0], m1 = m[1], m2 = m[2]))
        .num_tol("Relative atomic mass", "", v, Tol::Abs(0.051), format!("{v:.1}"))
        .step(f!(r"$A_r = \frac{@p0 \times @m0 + @p1 \times @m1 + @p2 \times @m2}{100} = \frac{@sum}{100} = @v$.", p0 = p[0], p1 = p[1], p2 = p[2], m0 = m[0], m1 = m[1], m2 = m[2], sum, v = plain(v)))
        .step("Check that it lies between the lightest and heaviest isotopes, near the commonest one.")
}

fn flight(r: &mut Rng) -> Question {
    let (ion, a) = r.pick(&[("²⁴Mg⁺", 24), ("⁵²Cr⁺", 52), ("⁴⁸Ti⁺", 48), ("⁸⁸Sr⁺", 88), ("⁶³Cu⁺", 63), ("⁷⁹Br⁺", 79), ("¹³⁷Ba⁺", 137)]);
    let (ke, d) = (r.step(1.1, 2.9, 0.1) * 1e-16, r.step(0.8, 1.6, 0.05));
    let m = a as f64 / 1000.0 / L;
    let v = (2.0 * ke / m).sqrt();
    q(4, f!(r"In a time of flight mass spectrometer, @ion ions are given a kinetic energy of $@k$ J and travel along a flight tube of length $@d$ m. Find the mass of one ion in kg and its time of flight. ($L = 6.022 \times 10^{23}$ mol⁻¹)", ion, k = sf(ke, 2), d = plain(d)))
        .num("Mass of one ion", "kg", m)
        .num("Time of flight", "s", d / v)
        .step(f!(r"One mole of the ions has a mass of $@a$ g, so $m = \frac{@a \times 10^{-3}}{6.022 \times 10^{23}} = @m$ kg.", a, m = s3(m)))
        .step(f!(r"$E_k = \frac{1}{2}mv^2$, so $v = \sqrt{\frac{2E_k}{m}} = @v$ m s⁻¹.", v = s3(v)))
        .step(f!(r"$t = \frac{d}{v} = \frac{@d}{@v} = @t$ s.", d = plain(d), v = s3(v), t = s3(d / v)))
}

fn config(r: &mut Rng) -> Question {
    table(r, 1, "Configuration", "What is the full electron configuration of {}?", &[
        ("a chromium atom, Cr", "1s² 2s² 2p⁶ 3s² 3p⁶ 3d⁵ 4s¹", "Chromium is an exception: the half-filled 3d sub-shell takes an electron from 4s."),
        ("a copper atom, Cu", "1s² 2s² 2p⁶ 3s² 3p⁶ 3d¹⁰ 4s¹", "Copper is an exception: it has a full 3d sub-shell and one 4s electron."),
        ("a copper(II) ion, Cu²⁺", "1s² 2s² 2p⁶ 3s² 3p⁶ 3d⁹", "Start from 3d¹⁰ 4s¹. The 4s electron goes first, then one from 3d."),
        ("an iron(II) ion, Fe²⁺", "1s² 2s² 2p⁶ 3s² 3p⁶ 3d⁶", "Iron is 3d⁶ 4s². Both 4s electrons are lost first."),
        ("an iron(III) ion, Fe³⁺", "1s² 2s² 2p⁶ 3s² 3p⁶ 3d⁵", "Iron is 3d⁶ 4s². It loses both 4s electrons and then one from 3d."),
        ("a vanadium atom, V", "1s² 2s² 2p⁶ 3s² 3p⁶ 3d³ 4s²", "4s fills before 3d, so vanadium's 23 electrons end 3d³ 4s²."),
        ("a sulfide ion, S²⁻", "1s² 2s² 2p⁶ 3s² 3p⁶", "Sulfur has 16 electrons and the ion has gained 2, giving 18: the same as argon."),
        ("an aluminium ion, Al³⁺", "1s² 2s² 2p⁶", "Aluminium loses its three outer electrons, leaving 10: the same as neon."),
        ("a zinc ion, Zn²⁺", "1s² 2s² 2p⁶ 3s² 3p⁶ 3d¹⁰", "Zinc is 3d¹⁰ 4s². Losing the 4s electrons leaves a full 3d sub-shell."),
        ("a phosphorus atom, P", "1s² 2s² 2p⁶ 3s² 3p³", "Phosphorus has 15 electrons."),
    ])
}

fn jumps(r: &mut Rng) -> Question {
    let g = r.int(1, 5) as usize;
    let first = r.int(45, 105) as f64 * 10.0;
    let mut v = vec![first];
    for i in 1..7 {
        let k = if i == g { r.step(4.2, 8.5, 0.1) } else { r.step(1.35, 1.95, 0.05) };
        v.push((v[i - 1] * k / 10.0).round() * 10.0);
    }
    let o = ["Group 1", "Group 2", "Group 3", "Group 4", "Group 5"];
    q(2, f!("The first seven ionisation energies of an element in Period 3, in kJ mol⁻¹, are @v. Which group is it in?", v = v.iter().map(|x| plain(*x)).collect::<Vec<_>>().join(", ")))
        .choice("Group", &o, g - 1)
        .step(f!("The biggest jump is between number @a and number @b: the value is multiplied by about @k.", a = g, b = g + 1, k = format!("{:.1}", v[g] / v[g - 1])))
        .step(f!("Electron number @b comes from a shell closer to the nucleus with less shielding, so there are @a in the outer shell: Group @a.", a = g, b = g + 1))
}

fn gas(r: &mut Rng) -> Question {
    let (name, m) = r.pick(&[("carbon dioxide", 44.0), ("oxygen", 32.0), ("methane", 16.0), ("nitrogen", 28.0), ("sulfur dioxide", 64.1), ("ammonia", 17.0), ("butane", 58.0)]);
    let (g, t, p) = (r.step(0.4, 4.8, 0.05), r.int(20, 95), r.int(95, 125));
    let n = g / m;
    let v = n * R * (t + 273) as f64 / (p as f64 * 1000.0);
    q(4, f!("Find the volume, in cm³, of @g g of @name (Mr = @m) at @t °C and @p kPa. (R = 8.31 J K⁻¹ mol⁻¹)", g = plain(g), name, m = format!("{m:.1}"), t, p))
        .num("Volume", "cm³", v * 1e6)
        .step(f!(r"$n = \frac{@g}{@m} = @n$ mol.", g = plain(g), m = plain(m), n = s3(n)))
        .step(f!(r"Use SI units: $T = @t + 273 = @k$ K and $p = @{p}000$ Pa.", t, k = t + 273, p))
        .step(f!(r"$V = \frac{nRT}{p} = @v$ m³. Multiply by $10^6$ to get $@c$ cm³.", v = s3(v), c = s3(v * 1e6)))
}

fn titrate(r: &mut Rng) -> Question {
    let (acid, k) = r.pick(&[("hydrochloric acid, HCl", 1), ("sulfuric acid, H₂SO₄", 2), ("nitric acid, HNO₃", 1), ("ethanedioic acid, H₂C₂O₄", 2), ("ethanoic acid, CH₃COOH", 1), ("citric acid, C₆H₈O₇, which is triprotic", 3)]);
    let (c, v) = (r.step(0.05, 0.2, 0.005), r.step(18.0, 32.0, 0.05));
    let n = c * v / 1000.0;
    let a = n / k as f64;
    q(3, f!("25.0 cm³ of @acid, needs @v cm³ of @c mol dm⁻³ sodium hydroxide solution to neutralise it. Find the concentration of the acid.", acid, v = dp2(v), c = format!("{c:.3}")))
        .num("Concentration", "mol dm⁻³", a / 0.025)
        .step(f!(r"Moles of NaOH $= @c \times \frac{@v}{1000} = @n$.", c = plain(c), v = dp2(v), n = s3(n)))
        .step(f!("One mole of the acid reacts with @k of NaOH, so there are $@a$ mol of acid.", k, a = s3(a)))
        .step(f!(r"Concentration $= \frac{@a}{0.0250} = @x$ mol dm⁻³.", a = s3(a), x = s3(a / 0.025)))
}

fn empirical(r: &mut Rng) -> Question {
    let t = [("CH₂O", 1, 2, 1), ("C₂H₄O", 2, 4, 1), ("C₃H₆O", 3, 6, 1), ("CH₄O", 1, 4, 1), ("C₂H₆O", 2, 6, 1), ("C₃H₈O", 3, 8, 1), ("C₂H₃O₂", 2, 3, 2), ("CH₃O", 1, 3, 1), ("C₇H₆O₂", 7, 6, 2), ("C₃H₄O₃", 3, 4, 3)];
    let v = r.distinct(4, 0, 9);
    let i = r.int(0, 3) as usize;
    let x = t[v[i] as usize];
    let o: Vec<&str> = v.iter().map(|k| t[*k as usize].0).collect();
    let (c, h, ox) = (x.1 as f64, x.2 as f64, x.3 as f64);
    let m = c * 12.0 + h + ox * 16.0;
    let (pc, ph) = ((c * 12.0 / m * 1000.0).round() / 10.0, (h / m * 1000.0).round() / 10.0);
    let po = 100.0 - pc - ph;
    let (nc, nh, no) = (pc / 12.0, ph, po / 16.0);
    let low = nc.min(no);
    q(3, f!("A compound contains @a% carbon and @b% hydrogen by mass, and the rest is oxygen. What is its empirical formula?", a = format!("{pc:.1}"), b = format!("{ph:.1}")))
        .choice("Empirical formula", &o, i)
        .step(f!("Oxygen: 100 − @a − @b = @c%.", a = format!("{pc:.1}"), b = format!("{ph:.1}"), c = format!("{po:.1}")))
        .step(f!("Divide each by its relative atomic mass. C: @a. H: @b. O: @c.", a = dp2(nc), b = dp2(nh), c = dp2(no)))
        .step(f!("Divide by the smallest: C @a, H @b, O @c. Scale up to whole numbers if you need to: @x.", a = dp2(nc / low), b = dp2(nh / low), c = dp2(no / low), x = x.0))
}

fn hydrate(r: &mut Rng) -> Question {
    let (salt, m, x) = r.pick(&[("CuSO₄", 159.6, 5), ("MgSO₄", 120.4, 7), ("Na₂CO₃", 106.0, 10), ("BaCl₂", 208.3, 2), ("CoCl₂", 129.9, 6), ("FeSO₄", 151.9, 7), ("ZnSO₄", 161.5, 7), ("CaSO₄", 136.2, 2)]);
    let g = r.step(4.0, 9.0, 0.05);
    let dry = (g * m / (m + 18.0 * x as f64) * 1000.0).round() / 1000.0;
    let (na, nw) = (dry / m, (g - dry) / 18.0);
    q(3, f!("@g g of @salt.xH₂O is heated until its mass stops changing. @d g of anhydrous @salt (Mr = @m) is left. Find x, as a whole number.", g = dp2(g), salt, d = format!("{dry:.3}"), m = format!("{m:.1}")))
        .int("x", x)
        .step(f!(r"Water lost: $@g - @d = @w$ g, which is $@n$ mol.", g = dp2(g), d = format!("{dry:.3}"), w = format!("{:.3}", g - dry), n = s3(nw)))
        .step(f!(r"Anhydrous salt: $\frac{@d}{@m} = @n$ mol.", d = format!("{dry:.3}"), m = plain(m), n = s3(na)))
        .step(f!(r"$x = \frac{@a}{@b} = @x$.", a = s3(nw), b = s3(na), x))
}

fn yields(r: &mut Rng) -> Question {
    let (a, ma, b, mb, by, all) = r.pick(&[
        ("cyclohexanol", 100.0, "cyclohexene", 82.0, "C₆H₁₁OH → C₆H₁₀ + H₂O", 100.0),
        ("propan-1-ol", 60.0, "propanoic acid", 74.0, "CH₃CH₂CH₂OH + 2[O] → CH₃CH₂COOH + H₂O", 92.0),
        ("benzene", 78.0, "nitrobenzene", 123.0, "C₆H₆ + HNO₃ → C₆H₅NO₂ + H₂O", 141.0),
        ("ethanol", 46.0, "ethyl ethanoate", 88.0, "C₂H₅OH + CH₃COOH → CH₃COOC₂H₅ + H₂O", 106.0),
        ("salicylic acid", 138.0, "aspirin", 180.0, "C₇H₆O₃ + (CH₃CO)₂O → C₉H₈O₄ + CH₃COOH", 240.0),
        ("butan-1-ol", 74.0, "1-bromobutane", 136.9, "C₄H₉OH + HBr → C₄H₉Br + H₂O", 154.9),
    ]);
    let (g, y) = (r.step(4.0, 16.0, 0.1), r.int(38, 88) as f64);
    let n = g / ma;
    let got = round_sf(n * y / 100.0 * mb, 3);
    let pc = got / (n * mb) * 100.0;
    q(4, f!("@g g of @a (Mr = @ma) makes @got g of @b (Mr = @mb), with the other reactants in excess.\n@by\nFind the percentage yield and the percentage atom economy for making @b.", g = plain(g), a, ma = format!("{ma:.1}"), got = plain(got), b, mb = format!("{mb:.1}"), by))
        .num("Percentage yield", "%", pc)
        .num("Atom economy", "%", 100.0 * mb / all)
        .step(f!(r"Moles of @a $= \frac{@g}{@ma} = @n$, and it makes the same number of moles of @b.", a, g = plain(g), ma = plain(ma), n = s3(n), b))
        .step(f!(r"Most possible: $@n \times @mb = @t$ g. Yield $= \frac{@got}{@t} \times 100 = @p$%.", n = s3(n), mb = plain(mb), t = s3(n * mb), got = plain(got), p = s3(pc)))
        .step(f!(r"Atom economy $= \frac{@mb}{@all} \times 100 = @e$%, using the total Mr of everything on the left.", mb = plain(mb), all = plain(all), e = s3(100.0 * mb / all)))
}

fn shapes(r: &mut Rng) -> Question {
    table(r, 2, "Shape and angle", "What is the shape of {}, and its bond angle?", &[
        ("BF₃", "Trigonal planar, 120°", "Three bonding pairs and no lone pairs repel equally."),
        ("CO₃²⁻", "Trigonal planar, 120°", "Three groups of electrons round carbon and no lone pairs."),
        ("CH₄", "Tetrahedral, 109.5°", "Four bonding pairs and no lone pairs repel equally."),
        ("NH₄⁺", "Tetrahedral, 109.5°", "Nitrogen's lone pair has made a fourth bond, so there are four bonding pairs and no lone pairs."),
        ("NH₃", "Trigonal pyramidal, 107°", "Three bonding pairs and one lone pair. The lone pair repels more, taking about 2.5° off 109.5°."),
        ("H₃O⁺", "Trigonal pyramidal, 107°", "Three bonding pairs and one lone pair, like ammonia."),
        ("PF₃", "Trigonal pyramidal, 107°", "Three bonding pairs and one lone pair, so it is based on a tetrahedron. (Exams accept 107° or a little less.)"),
        ("H₂O", "Bent, 104.5°", "Two bonding pairs and two lone pairs. Each lone pair takes off about 2.5°."),
        ("NH₂⁻", "Bent, 104.5°", "Two bonding pairs and two lone pairs, like water."),
        ("BeCl₂", "Linear, 180°", "Two bonding pairs and no lone pairs."),
        ("CO₂", "Linear, 180°", "Two double bonds and no lone pairs on carbon."),
        ("PF₅", "Trigonal bipyramidal, 90° and 120°", "Five bonding pairs and no lone pairs."),
        ("SF₆", "Octahedral, 90°", "Six bonding pairs and no lone pairs."),
        ("PCl₆⁻", "Octahedral, 90°", "Phosphorus has six bonding pairs and no lone pairs."),
        ("XeF₄", "Square planar, 90°", "Four bonding pairs and two lone pairs, which sit opposite each other."),
        ("ICl₄⁻", "Square planar, 90°", "Four bonding pairs and two lone pairs, which sit opposite each other."),
    ])
}

fn forces(r: &mut Rng) -> Question {
    table(r, 1, "Strongest force", "What is the strongest type of force between molecules of {}?", &[
        ("water", "Hydrogen bonds", "Hydrogen is bonded to oxygen, which is very electronegative and has a lone pair."),
        ("ethanol", "Hydrogen bonds", "The O–H group can form hydrogen bonds."),
        ("ammonia", "Hydrogen bonds", "Hydrogen is bonded to nitrogen, which has a lone pair."),
        ("hydrogen fluoride", "Hydrogen bonds", "Hydrogen is bonded to fluorine, the most electronegative element."),
        ("methylamine", "Hydrogen bonds", "The N–H bonds let it form hydrogen bonds."),
        ("propanone", "Permanent dipole–dipole forces", "The C=O bond is polar, but no hydrogen is bonded to N, O or F."),
        ("ethanal", "Permanent dipole–dipole forces", "The C=O bond is polar, but no hydrogen is bonded to N, O or F."),
        ("iodine", "Van der Waals forces", "I₂ isn't polar. It has only induced dipoles, though these are strong because it has many electrons."),
        ("hexane", "Van der Waals forces", "C and H have similar electronegativities, so the molecule isn't polar."),
        ("carbon dioxide", "Van der Waals forces", "The bonds are polar but the molecule is linear, so the dipoles cancel."),
        ("tetrachloromethane", "Van der Waals forces", "The four polar bonds point to the corners of a tetrahedron, so the dipoles cancel."),
        ("boron trifluoride", "Van der Waals forces", "The three polar bonds are symmetrical, so the dipoles cancel."),
    ])
}

fn calorimetry(r: &mut Rng) -> Question {
    let (name, m, h) = r.pick(&[("methanol", 32.0, 726.0), ("ethanol", 46.0, 1367.0), ("propan-1-ol", 60.0, 2021.0), ("butan-1-ol", 74.0, 2676.0), ("hexane", 86.0, 4163.0)]);
    let (g, w, eff) = (r.step(0.4, 1.1, 0.01), r.int(4, 10) as f64 * 25.0, r.step(0.4, 0.7, 0.01));
    let n = g / m;
    let dt = (n * h * 1000.0 * eff / (w * 4.18) * 10.0).round() / 10.0;
    let kj = w * 4.18 * dt / 1000.0;
    q(3, f!("Burning @g g of @name (Mr = @m) heats @w g of water by @t °C. Find the enthalpy of combustion, including its sign. (c = 4.18 J K⁻¹ g⁻¹)", g = dp2(g), name, m = format!("{m:.1}"), w = plain(w), t = format!("{dt:.1}")))
        .num("Enthalpy of combustion", "kJ mol⁻¹", -kj / n)
        .step(f!(r"$q = mc\Delta T = @w \times 4.18 \times @t = @j$ J, which is $@k$ kJ. Use the mass of the water.", w = plain(w), t = format!("{dt:.1}"), j = s3(kj * 1000.0), k = s3(kj)))
        .step(f!(r"$n = \frac{@g}{@m} = @n$ mol.", g = dp2(g), m = plain(m), n = s3(n)))
        .step(f!(r"$\Delta H = -\frac{@k}{@n} = @h$ kJ mol⁻¹. It is negative because burning gives out heat. The data book value is −@b, since heat is lost to the surroundings.", k = s3(kj), n = s3(n), h = s3(-kj / n), b = plain(h)))
}

fn hess(r: &mut Rng) -> Question {
    let (name, c, h, f) = r.pick(&[("methane, CH₄(g)", 1, 4, -75), ("ethane, C₂H₆(g)", 2, 6, -85), ("propane, C₃H₈(g)", 3, 8, -104), ("butane, C₄H₁₀(g)", 4, 10, -126), ("ethene, C₂H₄(g)", 2, 4, 52), ("propene, C₃H₆(g)", 3, 6, 20), ("benzene, C₆H₆(l)", 6, 6, 49), ("ethanol, C₂H₅OH(l)", 2, 6, -277), ("propanone, CH₃COCH₃(l)", 3, 6, -248)]);
    let v = c * -394 + h / 2 * -286 - f;
    q(3, f!("Use these enthalpies of formation to find the enthalpy of combustion of @name. CO₂(g): −394 kJ mol⁻¹. H₂O(l): −286 kJ mol⁻¹. The fuel: @f kJ mol⁻¹.", name, f = signed(f as f64)))
        .int("Enthalpy of combustion / kJ mol⁻¹", v)
        .step(f!("One mole makes @c CO₂ and @w H₂O.", c, w = h / 2))
        .step(r"$\Delta H = \sum\Delta_fH(\text{products}) - \sum\Delta_fH(\text{reactants})$. Oxygen is an element, so its value is 0.")
        .step(f!(r"$\Delta H = @c(-394) + @w(-286) - (@f) = @v$ kJ mol⁻¹.", c, w = h / 2, f, v))
}

fn bonds(r: &mut Rng) -> Question {
    const E: &[(&str, i64)] = &[("C–H", 412), ("C–C", 348), ("C=C", 612), ("H–H", 436), ("O=O", 496), ("C=O", 743), ("O–H", 463), ("Cl–Cl", 242), ("H–Cl", 431), ("C–Cl", 338), ("Br–Br", 193), ("H–Br", 366), ("C–Br", 276), ("C–O", 360)];
    type Side = &'static [(i64, &'static str)];
    let t: &[(&str, Side, Side)] = &[
        ("CH₂=CH₂ + H₂ → CH₃CH₃", &[(1, "C=C"), (1, "H–H")], &[(1, "C–C"), (2, "C–H")]),
        ("CH₂=CH₂ + Br₂ → CH₂BrCH₂Br", &[(1, "C=C"), (1, "Br–Br")], &[(1, "C–C"), (2, "C–Br")]),
        ("CH₂=CH₂ + HBr → CH₃CH₂Br", &[(1, "C=C"), (1, "H–Br")], &[(1, "C–C"), (1, "C–H"), (1, "C–Br")]),
        ("CH₂=CH₂ + HCl → CH₃CH₂Cl", &[(1, "C=C"), (1, "H–Cl")], &[(1, "C–C"), (1, "C–H"), (1, "C–Cl")]),
        ("CH₂=CH₂ + H₂O → CH₃CH₂OH", &[(1, "C=C"), (1, "O–H")], &[(1, "C–C"), (1, "C–H"), (1, "C–O")]),
        ("CH₄ + Cl₂ → CH₃Cl + HCl", &[(1, "C–H"), (1, "Cl–Cl")], &[(1, "C–Cl"), (1, "H–Cl")]),
        ("CH₄ + 2O₂ → CO₂ + 2H₂O", &[(4, "C–H"), (2, "O=O")], &[(2, "C=O"), (4, "O–H")]),
        ("H₂ + Cl₂ → 2HCl", &[(1, "H–H"), (1, "Cl–Cl")], &[(2, "H–Cl")]),
        ("2H₂ + O₂ → 2H₂O", &[(2, "H–H"), (1, "O=O")], &[(4, "O–H")]),
        ("CH₄ + Br₂ → CH₃Br + HBr", &[(1, "C–H"), (1, "Br–Br")], &[(1, "C–Br"), (1, "H–Br")]),
    ];
    let (eq, a, b) = r.pick(t);
    let val = |n: &str| E.iter().find(|e| e.0 == n).unwrap().1;
    let sum = |x: Side| x.iter().map(|(n, k)| n * val(k)).sum::<i64>();
    let write = |x: Side| x.iter().map(|(n, k)| if *n == 1 { k.to_string() } else { format!("{n} × {k}") }).collect::<Vec<_>>().join(", ");
    let mut need: Vec<&str> = a.iter().chain(b).map(|x| x.1).collect();
    need.sort();
    need.dedup();
    let data = need.iter().map(|n| format!("{n} {}", val(n))).collect::<Vec<_>>().join(", ");
    q(3, f!("Use mean bond enthalpies to find the enthalpy change, with every substance a gas.\n@eq\nIn kJ mol⁻¹: @data.", eq, data))
        .int("Enthalpy change / kJ mol⁻¹", sum(a) - sum(b))
        .step(f!("Bonds broken: @x. That takes in @v kJ.", x = write(a), v = sum(a)))
        .step(f!("Bonds made: @x. That gives out @v kJ. (Bonds that are the same on both sides cancel.)", x = write(b), v = sum(b)))
        .step(f!(r"$\Delta H = @a - @b = @c$ kJ mol⁻¹.", a = sum(a), b = sum(b), c = sum(a) - sum(b)))
}

fn curve(r: &mut Rng) -> Question {
    table(r, 1, "Effect", "A gas has a Maxwell–Boltzmann distribution with the activation energy marked on it. What changes when {}?", &[
        ("the temperature is raised", "The peak is lower and further right; the area is the same", "Molecules have more energy on average, but there are still the same number, so the area can't change."),
        ("the temperature is lowered", "The peak is higher and further left; the area is the same", "Molecules have less energy on average, but there are still the same number."),
        ("the gas is cooled in the same container", "The peak is higher and further left; the area is the same", "Fewer molecules now have the activation energy, so the rate falls sharply."),
        ("a catalyst is added", "The curve is the same, but the activation energy is further left", "A catalyst gives another route with a lower activation energy. It doesn't change the molecules' energies."),
        ("more of the gas is added at the same temperature", "The curve is higher everywhere with the peak at the same energy", "There are more molecules, so the area is bigger, but their average energy is the same."),
        ("half of the gas is removed at the same temperature", "The curve is lower everywhere with the peak at the same energy", "There are fewer molecules, so the area is smaller, but their average energy is the same."),
    ])
}

fn kc(r: &mut Rng) -> Question {
    if r.coin() {
        let (a, b) = (r.step(0.3, 0.9, 0.05), r.step(0.3, 0.9, 0.05));
        let x = ((a.min(b) * r.step(0.45, 0.8, 0.01)) * 100.0).round() / 100.0;
        let k = x * x / ((a - x) * (b - x));
        return q(4, f!("@a mol of ethanoic acid and @b mol of ethanol are left to reach equilibrium.\nCH₃COOH + C₂H₅OH ⇌ CH₃COOC₂H₅ + H₂O\nThe mixture then contains @x mol of the ester. Find Kc.", a = dp2(a), b = dp2(b), x = dp2(x)))
            .num("Kc (no units)", "", k)
            .step(f!("At equilibrium: acid @a − @x = @p, ethanol @b − @x = @q, ester @x and water @x mol.", a = dp2(a), b = dp2(b), x = dp2(x), p = dp2(a - x), q = dp2(b - x)))
            .step("There are two moles on each side, so the volume cancels and Kc has no units.")
            .step(f!(r"$K_c = \frac{@x \times @x}{@p \times @q} = @k$.", x = dp2(x), p = dp2(a - x), q = dp2(b - x), k = s3(k)));
    }
    let (a, v) = (r.step(0.2, 0.8, 0.02), r.pick(&[2.0, 4.0, 5.0, 8.0, 10.0]));
    let x = (a * r.step(0.2, 0.7, 0.01) * 100.0).round() / 100.0;
    let (p, n) = ((a - x) / v, 2.0 * x / v);
    q(5, f!("@a mol of N₂O₄ is put in a sealed @v dm³ flask. At equilibrium @x mol of it has broken down.\nN₂O₄(g) ⇌ 2NO₂(g)\nFind Kc.", a = dp2(a), v = plain(v), x = dp2(x)))
        .num("Kc", "mol dm⁻³", n * n / p)
        .step(f!("At equilibrium there is @a − @x = @p mol of N₂O₄ and 2 × @x = @q mol of NO₂.", a = dp2(a), x = dp2(x), p = dp2(a - x), q = dp2(2.0 * x)))
        .step(f!(r"Divide by @v dm³: $[N_2O_4] = @p$ and $[NO_2] = @q$ mol dm⁻³.", v = plain(v), p = s3(p), q = s3(n)))
        .step(f!(r"$K_c = \frac{[NO_2]^2}{[N_2O_4]} = \frac{(@q)^2}{@p} = @k$ mol dm⁻³.", q = s3(n), p = s3(p), k = s3(n * n / p)))
}

fn kp(r: &mut Rng) -> Question {
    let (b, p) = (r.step(0.4, 1.2, 0.05), r.int(4, 24) as f64 * 50.0);
    let a = 2.0 * b;
    let x = (b * r.step(0.4, 0.85, 0.01) * 100.0).round() / 100.0;
    let (n1, n2, n3) = (a - 2.0 * x, b - x, 2.0 * x);
    let t = n1 + n2 + n3;
    let (p1, p2, p3) = (n1 / t * p, n2 / t * p, n3 / t * p);
    let k = p3 * p3 / (p1 * p1 * p2);
    q(5, f!("@a mol of SO₂ and @b mol of O₂ reach equilibrium at a total pressure of @p kPa. The mixture contains @c mol of SO₃.\n2SO₂(g) + O₂(g) ⇌ 2SO₃(g)\nFind the partial pressure of SO₃, and Kp.", a = dp2(a), b = dp2(b), p = plain(p), c = dp2(n3)))
        .num("Partial pressure of SO₃", "kPa", p3)
        .num("Kp", "kPa⁻¹", k)
        .step(f!("Making @c mol of SO₃ uses @c mol of SO₂ and @x mol of O₂. That leaves @p mol of SO₂ and @q mol of O₂.", c = dp2(n3), x = dp2(x), p = dp2(n1), q = dp2(n2)))
        .step(f!(r"Total @t mol. Partial pressure = mole fraction × total: SO₂ $@a$, O₂ $@b$, SO₃ $@c$ kPa.", t = dp2(t), a = s3(p1), b = s3(p2), c = s3(p3)))
        .step(f!(r"$K_p = \frac{(p_{SO_3})^2}{(p_{SO_2})^2 \times p_{O_2}} = @k$ kPa⁻¹.", k = s3(k)))
}

fn shift(r: &mut Rng) -> Question {
    let (eq, h, left, right, prod, first) = r.pick(&[
        ("N₂(g) + 3H₂(g) ⇌ 2NH₃(g)", -92, 4, 2, "ammonia", "nitrogen"),
        ("2SO₂(g) + O₂(g) ⇌ 2SO₃(g)", -197, 3, 2, "sulfur trioxide", "oxygen"),
        ("CO(g) + 2H₂(g) ⇌ CH₃OH(g)", -91, 3, 1, "methanol", "carbon monoxide"),
        ("CH₄(g) + H₂O(g) ⇌ CO(g) + 3H₂(g)", 206, 2, 4, "hydrogen", "steam"),
        ("N₂O₄(g) ⇌ 2NO₂(g)", 57, 1, 2, "nitrogen dioxide", "N₂O₄"),
        ("H₂(g) + I₂(g) ⇌ 2HI(g)", -9, 2, 2, "hydrogen iodide", "hydrogen"),
    ]);
    let c = r.int(0, 3);
    let (what, y, k, why) = match c {
        0 => ("the temperature is raised".to_string(), if h > 0 { 0 } else { 1 }, if h > 0 { 0 } else { 1 }, f!("The forward reaction is @t, so heating moves the equilibrium to the @s, the endothermic direction. K changes with temperature.", t = if h > 0 { "endothermic" } else { "exothermic" }, s = if h > 0 { "right" } else { "left" })),
        1 => ("the total pressure is raised".to_string(), if left == right { 2 } else if left > right { 0 } else { 1 }, 2, if left == right { "There are equal numbers of gas molecules on each side, so pressure makes no difference. Only temperature changes K.".to_string() } else { f!("There are @l gas molecules on the left and @r on the right, so the equilibrium moves to the side with fewer. Only temperature changes K.", l = left, r = right) }),
        2 => ("a catalyst is added".to_string(), 2, 2, "A catalyst speeds up both directions equally, so equilibrium is reached sooner but in the same place.".to_string()),
        _ => (f!("more @x is added", x = first), 0, 2, "The equilibrium moves right to use up what was added. Only temperature changes K.".to_string()),
    };
    let o = ["Increases", "Decreases", "Stays the same"];
    q(2, f!("@eq   ΔH = @h kJ mol⁻¹\nWhat happens to the amount of @prod at equilibrium, and to the equilibrium constant, when @what?", eq, h = signed(h as f64), prod, what))
        .choice("Amount at equilibrium", &o, y)
        .choice("Equilibrium constant", &o, k)
        .step(why)
}

fn states(r: &mut Rng) -> Question {
    let (el, sp, v, why) = r.pick(&[
        ("sulfur", "H₂SO₄", 6, "2(+1) + S + 4(−2) = 0"),
        ("sulfur", "SO₃²⁻", 4, "S + 3(−2) = −2"),
        ("sulfur", "H₂S", -2, "2(+1) + S = 0"),
        ("chlorine", "ClO₃⁻", 5, "Cl + 3(−2) = −1"),
        ("chlorine", "NaClO", 1, "+1 + Cl − 2 = 0"),
        ("chlorine", "ClO₄⁻", 7, "Cl + 4(−2) = −1"),
        ("nitrogen", "NO₃⁻", 5, "N + 3(−2) = −1"),
        ("nitrogen", "NH₄⁺", -3, "N + 4(+1) = +1"),
        ("nitrogen", "N₂O", 1, "2N − 2 = 0"),
        ("manganese", "MnO₄⁻", 7, "Mn + 4(−2) = −1"),
        ("manganese", "MnO₂", 4, "Mn + 2(−2) = 0"),
        ("chromium", "Cr₂O₇²⁻", 6, "2Cr + 7(−2) = −2"),
        ("vanadium", "VO₂⁺", 5, "V + 2(−2) = +1"),
        ("vanadium", "VO²⁺", 4, "V − 2 = +2"),
        ("oxygen", "H₂O₂", -1, "2(+1) + 2O = 0: peroxides are an exception"),
        ("hydrogen", "NaH", -1, "+1 + H = 0: metal hydrides are an exception"),
        ("cobalt", "[Co(NH₃)₅Cl]²⁺", 3, "ammonia is neutral, so Co − 1 = +2"),
        ("iron", "[Fe(CN)₆]⁴⁻", 2, "Fe + 6(−1) = −4"),
        ("carbon", "C₂O₄²⁻", 3, "2C + 4(−2) = −2"),
        ("phosphorus", "P₄O₁₀", 5, "4P + 10(−2) = 0"),
    ]);
    q(1, f!("What is the oxidation state of @el in @sp?", el, sp)).int("Oxidation state", v).step(f!("The oxidation states add up to the charge: @why. So it is @v.", why, v = signed(v as f64)))
}

fn halves(r: &mut Rng) -> Question {
    // (from, to, H+, e-, water, charge on the left, charge on the right)
    let (a, b, h, e, w, cl, cr) = r.pick(&[
        ("MnO₄⁻", "Mn²⁺", 8, 5, 4, -1, 2),
        ("Cr₂O₇²⁻", "2Cr³⁺", 14, 6, 7, -2, 6),
        ("VO₂⁺", "VO²⁺", 2, 1, 1, 1, 2),
        ("VO²⁺", "V³⁺", 2, 1, 1, 2, 3),
        ("SO₄²⁻", "H₂S", 10, 8, 4, -2, 0),
        ("SO₄²⁻", "SO₂", 4, 2, 2, -2, 0),
        ("SO₄²⁻", "S", 8, 6, 4, -2, 0),
        ("NO₃⁻", "NO", 4, 3, 2, -1, 0),
        ("NO₃⁻", "NH₄⁺", 10, 8, 3, -1, 1),
        ("MnO₂", "Mn²⁺", 4, 2, 2, 0, 2),
        ("H₂O₂", "2H₂O", 2, 2, 0, 0, 0),
    ]);
    debug_assert_eq!(cl + h - e, cr);
    let water = match w { 0 => String::new(), 1 => " + H₂O".into(), n => format!(" + {n}H₂O") };
    let el = if e == 1 { "e⁻".to_string() } else { format!("{e}e⁻") };
    q(2, f!("Balance the half-equation for the reduction of @a to @b in acidic solution. How many H⁺ ions and how many electrons are on the left?", a, b = b.trim_start_matches('2')))
        .int("H⁺ ions", h)
        .int("Electrons", e)
        .step("Balance the main element, then add water to balance oxygen, H⁺ to balance hydrogen, and electrons to balance charge.")
        .step(f!("@a + @{h}H⁺ + @el → @b@water", a, h, el, b, water))
        .step(f!("Check the charge: the left is @l and the right is @r.", l = signed_int(cl + h - e), r = signed_int(cr)))
}

fn signed_int(v: i64) -> String {
    if v == 0 { "0".into() } else { signed(v as f64) }
}

const ONE: &[(&str, i64, i64)] = &[("Li", 159, 520), ("Na", 107, 496), ("K", 89, 419), ("Rb", 81, 403)];
const HAL: &[(&str, i64, i64)] = &[("F", 79, -328), ("Cl", 121, -349), ("Br", 112, -325), ("I", 107, -295)];
const FORM: [[i64; 4]; 4] = [[-616, -409, -351, -270], [-574, -411, -361, -288], [-567, -437, -394, -328], [-558, -435, -395, -334]];

fn born(r: &mut Rng) -> Question {
    if r.coin() {
        let (i, j) = (r.int(0, 3) as usize, r.int(0, 3) as usize);
        let ((m, am, ie), (x, ax, ea), f) = (ONE[i], HAL[j], FORM[i][j]);
        let v = f - am - ie - ax - ea;
        return q(3, f!("Find the enthalpy of lattice formation of @m@x from these values, in kJ mol⁻¹. Atomisation of @m: +@am. First ionisation energy of @m: +@ie. Atomisation of @x: +@ax. Electron affinity of @x: −@e. Formation of @m@x: −@f.", m, x, am, ie, ax, e = -ea, f = -f))
            .int("Lattice formation / kJ mol⁻¹", v)
            .step(r"Going round the cycle, $\Delta_fH$ is the sum of all the other steps.")
            .step(f!(r"$@f = @am + @ie + @ax - @e + \Delta_LH$.", f, am, ie, ax, e = -ea))
            .step(f!(r"$\Delta_LH = @v$ kJ mol⁻¹. (The enthalpy of lattice dissociation is the same size but positive.)", v));
    }
    let (m, am, i1, i2, fc, fb) = r.pick(&[("Mg", 148, 738, 1451, -641, -524), ("Ca", 178, 590, 1145, -796, -683), ("Sr", 164, 550, 1064, -829, -718), ("Ba", 180, 503, 965, -859, -757)]);
    let ((x, ax, ea), f) = if r.coin() { (HAL[1], fc) } else { (HAL[2], fb) };
    let v = f - am - i1 - i2 - 2 * ax - 2 * ea;
    q(4, f!("Find the enthalpy of lattice formation of @m@{x}₂ from these values, in kJ mol⁻¹. Atomisation of @m: +@am. Ionisation energies of @m: +@i1 and +@i2. Atomisation of @x: +@ax. Electron affinity of @x: −@e. Formation of @m@{x}₂: −@f.", m, x, am, i1, i2, ax, e = -ea, f = -f))
        .int("Lattice formation / kJ mol⁻¹", v)
        .step(f!("There are two @x⁻ ions, so double both the atomisation and the electron affinity of @x. Use both ionisation energies of @m.", x, m).replace("@x⁻", x))
        .step(f!(r"$@f = @am + @i1 + @i2 + 2(@ax) + 2(@ea) + \Delta_LH$.", f, am, i1, i2, ax, ea))
        .step(f!(r"$\Delta_LH = @v$ kJ mol⁻¹.", v))
}

fn solution(r: &mut Rng) -> Question {
    let hyd = [-519, -406, -322];
    let hx = [-506, -364, -335];
    let (i, j) = (r.int(0, 2) as usize, r.int(0, 2) as usize);
    let ((m, am, ie), (x, ax, ea)) = (ONE[i], HAL[j]);
    let lat = am + ie + ax + ea - FORM[i][j];
    let v = lat + hyd[i] + hx[j];
    q(2, f!("Find the enthalpy of solution of @m@x from these values, in kJ mol⁻¹. Lattice dissociation of @m@x: +@lat. Hydration of @m⁺: −@a. Hydration of @x⁻: −@b.", m, x, lat, a = -hyd[i], b = -hx[j]))
        .int("Enthalpy of solution / kJ mol⁻¹", v)
        .step("First separate the ions (lattice dissociation, endothermic), then hydrate them (exothermic).")
        .step(f!(r"$\Delta_{sol}H = @lat - @a - @b = @v$ kJ mol⁻¹.", lat, a = -hyd[i], b = -hx[j], v))
}

fn gibbs(r: &mut Rng) -> Question {
    let (eq, h, ds) = r.pick(&[
        ("CaCO₃(s) → CaO(s) + CO₂(g)", 178.0, 161.0),
        ("MgCO₃(s) → MgO(s) + CO₂(g)", 101.0, 175.0),
        ("BaCO₃(s) → BaO(s) + CO₂(g)", 269.0, 172.0),
        ("C(s) + H₂O(g) → CO(g) + H₂(g)", 131.0, 134.0),
        ("CH₄(g) + H₂O(g) → CO(g) + 3H₂(g)", 206.0, 215.0),
        ("NH₄Cl(s) → NH₃(g) + HCl(g)", 176.0, 285.0),
        ("N₂O₄(g) → 2NO₂(g)", 57.0, 176.0),
    ]);
    let t = r.int(6, 24) as f64 * 50.0;
    let g = h - t * ds / 1000.0;
    q(4, f!("@eq\nΔH = +@h kJ mol⁻¹ and ΔS = +@s J K⁻¹ mol⁻¹. Find ΔG at @t K, and the lowest temperature at which the reaction is feasible.", eq, h = plain(h), s = plain(ds), t = plain(t)))
        .num("ΔG", "kJ mol⁻¹", g)
        .num("Lowest temperature", "K", h * 1000.0 / ds)
        .step(f!(r"Change the entropy to kJ: $@s \div 1000 = @k$ kJ K⁻¹ mol⁻¹.", s = plain(ds), k = plain(ds / 1000.0)))
        .step(f!(r"$\Delta G = \Delta H - T\Delta S = @h - @t \times @k = @g$ kJ mol⁻¹, so it is @w at this temperature.", h = plain(h), t = plain(t), k = plain(ds / 1000.0), g = s3(g), w = if g <= 0.0 { "feasible" } else { "not feasible" }))
        .step(f!(r"It becomes feasible when $\Delta G = 0$: $T = \frac{\Delta H}{\Delta S} = \frac{@h}{@k} = @x$ K.", h = plain(h), k = plain(ds / 1000.0), x = s3(h * 1000.0 / ds)))
}

fn k_units(n: i64) -> &'static str {
    ["mol dm⁻³ s⁻¹", "s⁻¹", "mol⁻¹ dm³ s⁻¹", "mol⁻² dm⁶ s⁻¹", "mol⁻³ dm⁹ s⁻¹"][n as usize]
}

fn orders(r: &mut Rng) -> Question {
    let (m, n) = r.pick(&[(1, 1), (2, 1), (1, 2), (1, 0), (2, 0), (0, 1), (0, 2)]);
    let (a, b, k) = (r.int(2, 9) as f64 / 100.0, r.int(2, 9) as f64 / 100.0, r.step(0.2, 6.0, 0.1));
    let (u, w) = (r.pick(&[2.0, 3.0]), r.pick(&[2.0, 3.0, 4.0]));
    let rate = |x: f64, y: f64| round_sf(k * x.powi(m) * y.powi(n), 3);
    let row = |i: &str, x: f64, y: f64| vec![i.to_string(), plain(x), plain(y), format!("${}$", s3(rate(x, y)))];
    let k1 = rate(a, b) / a.powi(m) / b.powi(n);
    let times = |f: f64, p: i32| if p == 0 { "doesn't change".to_string() } else { format!("is multiplied by {}", plain(f.powi(p))) };
    let un = k_units((m + n) as i64);
    q(5, "The table shows initial rates for the reaction between A and B. Find the order with respect to each, and the rate constant.")
        .fig(Figure::Table { header: true, rows: vec![vec!["Experiment".into(), "[A] / mol dm⁻³".into(), "[B] / mol dm⁻³".into(), "Rate / mol dm⁻³ s⁻¹".into()], row("1", a, b), row("2", a * u, b), row("3", a * u, b * w)] })
        .int("Order for A", m as i64)
        .int("Order for B", n as i64)
        .num("Rate constant", un, k1)
        .step(f!("Experiments 1 and 2: [A] is multiplied by @u and the rate @t, so the order for A is @m.", u = plain(u), t = times(u, m), m))
        .step(f!("Experiments 2 and 3: [B] is multiplied by @u and the rate @t, so the order for B is @n.", u = plain(w), t = times(w, n), n))
        .step(f!(r"Put experiment 1 into rate = k[A]^@m[B]^@n: $k = @k$ @un.", m, n, k = s3(k1), un).replace("[A]^0", "").replace("[B]^0", "").replace("^1", "").replace("^2", "²"))
}

fn rate_units(r: &mut Rng) -> Question {
    let (a, b) = r.pick(&[("[A]", 1), ("[A]²", 2), ("[A][B]", 2), ("[A]²[B]", 3), ("[A][B]²", 3), ("[A][B][C]", 3), ("[H⁺][CH₃COCH₃]", 2), ("[NO]²[O₂]", 3), ("[N₂O₅]", 1), ("[S₂O₈²⁻][I⁻]", 2), ("[NO]²[H₂]²", 4)]);
    let o: Vec<&str> = (0..5).map(k_units).collect();
    q(1, f!("A reaction has the rate equation rate = k@a. What are the units of k?", a))
        .choice("Units", &o, b as usize)
        .step(f!(r"The overall order is @b. $k = \frac{\text{rate}}{\text{concentration}^@b}$, so the units are mol dm⁻³ s⁻¹ ÷ (mol dm⁻³)^@b = @u.", b, u = k_units(b)).replace(")^1", ")").replace(")^2", ")²").replace(")^3", ")³").replace(")^4", ")⁴"))
}

fn arrhenius(r: &mut Rng) -> Question {
    let (ea, t1, d) = (r.int(45, 120) as f64, r.int(29, 60) as f64 * 10.0, r.pick(&[10.0, 20.0, 30.0, 40.0]));
    let t2 = t1 + d;
    let k1 = round_sf(r.step(1.1, 9.5, 0.1) * 10f64.powi(-(r.int(3, 6) as i32)), 3);
    let k2 = round_sf(k1 * (ea * 1000.0 / R * (1.0 / t1 - 1.0 / t2)).exp(), 3);
    let v = (k2 / k1).ln() * R / (1.0 / t1 - 1.0 / t2) / 1000.0;
    let g = (k1.ln() - k2.ln()) / (1.0 / t1 - 1.0 / t2);
    q(5, f!(r"A rate constant is $@a$ s⁻¹ at @t1 K and $@b$ s⁻¹ at @t2 K. Find the gradient of a graph of $\ln k$ against $\frac{1}{T}$, and the activation energy. (R = 8.31 J K⁻¹ mol⁻¹)", a = s3(k1), b = s3(k2), t1 = plain(t1), t2 = plain(t2)))
        .num_tol("Gradient", "K", g, Tol::Sf(2), format!("${}$", s3(g)))
        .num_tol("Activation energy", "kJ mol⁻¹", v, Tol::Sf(2), format!("${}$", s3(v)))
        .step(r"$\ln k = -\frac{E_a}{RT} + \ln A$, so the graph is a straight line with gradient $-\frac{E_a}{R}$.")
        .step(f!(r"$\ln k$ goes from $@a$ to $@b$ while $\frac{1}{T}$ goes from $@c$ to $@d$ K⁻¹. Keep plenty of figures.", a = format!("{:.3}", k1.ln()), b = format!("{:.3}", k2.ln()), c = sf(1.0 / t1, 4), d = sf(1.0 / t2, 4)))
        .step(f!(r"Gradient $= @g$ K, so $E_a = -(@g) \times 8.31 = @j$ J mol⁻¹, which is $@v$ kJ mol⁻¹.", g = s3(g), j = s3(-g * R), v = s3(v)))
}

const ELECTRODE: &[(&str, &str, &str, f64)] = &[
    ("Mg²⁺ + 2e⁻ ⇌ Mg", "Mg²⁺", "Mg", -2.37),
    ("Al³⁺ + 3e⁻ ⇌ Al", "Al³⁺", "Al", -1.66),
    ("Zn²⁺ + 2e⁻ ⇌ Zn", "Zn²⁺", "Zn", -0.76),
    ("Fe²⁺ + 2e⁻ ⇌ Fe", "Fe²⁺", "Fe", -0.44),
    ("Ni²⁺ + 2e⁻ ⇌ Ni", "Ni²⁺", "Ni", -0.25),
    ("Pb²⁺ + 2e⁻ ⇌ Pb", "Pb²⁺", "Pb", -0.13),
    ("Cu²⁺ + 2e⁻ ⇌ Cu", "Cu²⁺", "Cu", 0.34),
    ("I₂ + 2e⁻ ⇌ 2I⁻", "I₂", "I⁻", 0.54),
    ("Fe³⁺ + e⁻ ⇌ Fe²⁺", "Fe³⁺", "Fe²⁺", 0.77),
    ("Ag⁺ + e⁻ ⇌ Ag", "Ag⁺", "Ag", 0.80),
    ("Br₂ + 2e⁻ ⇌ 2Br⁻", "Br₂", "Br⁻", 1.07),
    ("Cl₂ + 2e⁻ ⇌ 2Cl⁻", "Cl₂", "Cl⁻", 1.36),
];

fn volts(v: f64) -> String {
    format!("{}{:.2}", if v < 0.0 { "−" } else { "+" }, v.abs())
}

fn emf(r: &mut Rng) -> Question {
    let v = r.distinct(2, 0, ELECTRODE.len() as i64 - 1);
    let (x, y) = (ELECTRODE[v[0] as usize], ELECTRODE[v[1] as usize]);
    let i = (y.3 > x.3) as usize;
    let (hi, lo) = if i == 0 { (x, y) } else { (y, x) };
    q(3, f!("A cell is made from these two standard half-cells. Find its EMF and say which half-cell is the positive electrode.\n@a   E° = @p V\n@b   E° = @q V", a = x.0, b = y.0, p = volts(x.3), q = volts(y.3)))
        .num_tol("EMF", "V", hi.3 - lo.3, Tol::Abs(0.0051), dp2(hi.3 - lo.3))
        .choice("Positive electrode", &[&format!("{}/{}", x.1, x.2), &format!("{}/{}", y.1, y.2)], i)
        .step("The half-cell with the more positive E° is reduced, and it is the positive electrode.")
        .step(f!("EMF = more positive − less positive = (@a) − (@b) = @c V.", a = volts(hi.3), b = volts(lo.3), c = volts(hi.3 - lo.3)))
        .step(f!("So @a is reduced and @b is oxidised.", a = hi.1, b = lo.2))
}

fn agents(r: &mut Rng) -> Question {
    let mut v = r.distinct(4, 0, ELECTRODE.len() as i64 - 1);
    r.shuffle(&mut v);
    let e: Vec<_> = v.iter().map(|i| ELECTRODE[*i as usize]).collect();
    let best = (0..4).max_by(|a, b| e[*a].3.total_cmp(&e[*b].3)).unwrap();
    let worst = (0..4).min_by(|a, b| e[*a].3.total_cmp(&e[*b].3)).unwrap();
    let ox: Vec<&str> = e.iter().map(|x| x.1).collect();
    let red: Vec<&str> = e.iter().map(|x| x.2).collect();
    q(2, "Use these standard electrode potentials to pick the strongest oxidising agent and the strongest reducing agent.")
        .fig(Figure::Table { header: true, rows: std::iter::once(vec!["Half-equation".to_string(), "E° / V".to_string()]).chain(e.iter().map(|x| vec![x.0.to_string(), volts(x.3)])).collect() })
        .choice("Strongest oxidising agent", &ox, best)
        .choice("Strongest reducing agent", &red, worst)
        .step(f!("An oxidising agent is reduced, so it is on the left of the most positive half-equation: @x.", x = ox[best]))
        .step(f!("A reducing agent is oxidised, so it is on the right of the most negative half-equation: @x.", x = red[worst]))
}

fn strong(r: &mut Rng) -> Question {
    let c = r.step(0.01, 0.25, 0.005);
    if r.coin() {
        let (acid, k) = r.pick(&[("hydrochloric acid, HCl", 1.0), ("sulfuric acid, H₂SO₄ (treat it as giving two H⁺ ions)", 2.0), ("nitric acid, HNO₃", 1.0)]);
        let ph = -(c * k).log10();
        return q(2, f!("Find the pH, to 2 decimal places, of @c mol dm⁻³ @acid.", c = plain(c), acid))
            .num_tol("pH", "", ph, DP, dp2(ph))
            .step(f!(r"It is a strong acid, so $[H^+] = @h$ mol dm⁻³.", h = plain(c * k)))
            .step(f!(r"$pH = -\log_{10}(@h) = @p$.", h = plain(c * k), p = dp2(ph)));
    }
    let (base, k) = r.pick(&[("sodium hydroxide, NaOH", 1.0), ("potassium hydroxide, KOH", 1.0), ("barium hydroxide, Ba(OH)₂", 2.0), ("strontium hydroxide, Sr(OH)₂", 2.0)]);
    let h = 1e-14 / (c * k);
    q(3, f!(r"Find the pH, to 2 decimal places, of @c mol dm⁻³ @base at 298 K. ($K_w = 1.00 \times 10^{-14}$ mol² dm⁻⁶)", c = plain(c), base))
        .num_tol("pH", "", -h.log10(), DP, dp2(-h.log10()))
        .step(f!(r"$[OH^-] = @o$ mol dm⁻³.", o = plain(c * k)))
        .step(f!(r"$[H^+] = \frac{K_w}{[OH^-]} = @h$ mol dm⁻³.", h = s3(h)))
        .step(f!(r"$pH = -\log_{10}[H^+] = @p$.", p = dp2(-h.log10())))
}

const WEAK: &[(&str, f64)] = &[("ethanoic acid", 1.74e-5), ("propanoic acid", 1.35e-5), ("methanoic acid", 1.78e-4), ("butanoic acid", 1.51e-5), ("benzoic acid", 6.31e-5)];

fn weak(r: &mut Rng) -> Question {
    let ((name, ka), c) = (r.pick(WEAK), r.step(0.05, 0.5, 0.01));
    if r.coin() {
        let h = (ka * c).sqrt();
        return q(3, f!(r"Find the pH, to 2 decimal places, of @c mol dm⁻³ @name ($K_a = @k$ mol dm⁻³).", c = plain(c), name, k = s3(ka)))
            .num_tol("pH", "", -h.log10(), DP, dp2(-h.log10()))
            .step(r"For a weak acid on its own $[H^+] = [A^-]$, and $[HA]$ is almost the starting concentration, so $K_a = \frac{[H^+]^2}{[HA]}$.")
            .step(f!(r"$[H^+] = \sqrt{@k \times @c} = @h$ mol dm⁻³.", k = s3(ka), c = plain(c), h = s3(h)))
            .step(f!(r"$pH = @p$.", p = dp2(-h.log10())));
    }
    let ph = (-(ka * c).sqrt().log10() * 100.0).round() / 100.0;
    let h = 10f64.powf(-ph);
    let k = h * h / c;
    q(3, f!(r"A @c mol dm⁻³ solution of a weak acid HA has a pH of @p. Find $K_a$ and $pK_a$.", c = plain(c), p = dp2(ph)))
        .num("Ka", "mol dm⁻³", k)
        .num_tol("pKa", "", -k.log10(), DP, dp2(-k.log10()))
        .step(f!(r"$[H^+] = 10^{-@p} = @h$ mol dm⁻³.", p = dp2(ph), h = s3(h)))
        .step(f!(r"$K_a = \frac{[H^+]^2}{[HA]} = \frac{(@h)^2}{@c} = @k$ mol dm⁻³.", h = s3(h), c = plain(c), k = s3(k)))
        .step(f!(r"$pK_a = -\log_{10}K_a = @x$.", x = dp2(-k.log10())))
}

fn buffer(r: &mut Rng) -> Question {
    let (name, ka) = r.pick(WEAK);
    let (v1, c1) = (r.int(4, 10) as f64 * 25.0, r.step(0.2, 0.6, 0.05));
    let acid = v1 * c1 / 1000.0;
    if r.coin() {
        let salt = (acid * r.step(0.4, 1.6, 0.1) * 1000.0).round() / 1000.0;
        let h = ka * acid / salt;
        return q(3, f!(r"A buffer is made by dissolving @s mol of the sodium salt of @name in @v cm³ of @c mol dm⁻³ @name ($K_a = @k$ mol dm⁻³). Find its pH to 2 decimal places.", s = plain(salt), name, v = plain(v1), c = plain(c1), k = s3(ka)))
            .num_tol("pH", "", -h.log10(), DP, dp2(-h.log10()))
            .step(f!(r"Moles of acid: $@a$. Moles of $A^-$: $@s$. Both are in the same volume, so moles can be used in place of concentrations.", a = s3(acid), s = plain(salt)))
            .step(f!(r"$[H^+] = K_a \times \frac{[HA]}{[A^-]} = @k \times \frac{@a}{@s} = @h$.", k = s3(ka), a = s3(acid), s = plain(salt), h = s3(h)))
            .step(f!(r"$pH = @p$.", p = dp2(-h.log10())));
    }
    let base = (acid * r.step(0.3, 0.7, 0.02) * 1000.0).round() / 1000.0;
    let left = acid - base;
    let h = ka * left / base;
    q(5, f!(r"@b mol of solid sodium hydroxide is added to @v cm³ of @c mol dm⁻³ @name ($K_a = @k$ mol dm⁻³). Find the pH of the buffer formed, to 2 decimal places.", b = plain(base), v = plain(v1), c = plain(c1), name, k = s3(ka)))
        .num_tol("pH", "", -h.log10(), DP, dp2(-h.log10()))
        .step(f!(r"Moles of acid at the start: $@a$. The hydroxide reacts with @b mol of it and makes @b mol of $A^-$.", a = s3(acid), b = plain(base)))
        .step(f!(r"Acid left: $@a - @b = @l$ mol.", a = s3(acid), b = plain(base), l = s3(left)))
        .step(f!(r"$[H^+] = @k \times \frac{@l}{@b} = @h$, so $pH = @p$.", k = s3(ka), l = s3(left), b = plain(base), h = s3(h), p = dp2(-h.log10())))
}

fn mixing(r: &mut Rng) -> Question {
    let (va, vb) = (r.int(4, 10) as f64 * 5.0, r.int(4, 10) as f64 * 5.0);
    let (ca, mut cb) = (r.step(0.1, 0.3, 0.02), r.step(0.1, 0.3, 0.02));
    // keep well away from exact neutralisation
    if (ca * va - cb * vb).abs() < 0.8 {
        cb += 0.1;
    }
    let (na, nb) = (ca * va / 1000.0, cb * vb / 1000.0);
    let v = (va + vb) / 1000.0;
    let acid = na > nb;
    let c = (na - nb).abs() / v;
    let h = if acid { c } else { 1e-14 / c };
    let mut a = q(5, f!(r"@va cm³ of @ca mol dm⁻³ hydrochloric acid is mixed with @vb cm³ of @cb mol dm⁻³ sodium hydroxide at 298 K. Find the pH of the mixture to 2 decimal places. ($K_w = 1.00 \times 10^{-14}$ mol² dm⁻⁶)", va = plain(va), ca = dp2(ca), vb = plain(vb), cb = dp2(cb)))
        .num_tol("pH", "", -h.log10(), DP, dp2(-h.log10()))
        .step(f!(r"Moles of H⁺: $@a$. Moles of OH⁻: $@b$. So @x is in excess by $@d$ mol.", a = s3(na), b = s3(nb), x = if acid { "H⁺" } else { "OH⁻" }, d = s3((na - nb).abs())))
        .step(f!(r"The total volume is @v cm³, so its concentration is $@c$ mol dm⁻³.", v = plain(va + vb), c = s3(c)));
    if !acid {
        a = a.step(f!(r"$[H^+] = \frac{K_w}{[OH^-]} = @h$ mol dm⁻³.", h = s3(h)));
    }
    a.step(f!(r"$pH = -\log_{10}[H^+] = @p$.", p = dp2(-h.log10())))
}

fn oxides(r: &mut Rng) -> Question {
    table(r, 1, "Result", "What happens when {} is added to water?", &[
        ("sodium oxide (Na₂O)", "It forms a strongly alkaline solution, pH about 14", "Na₂O + H₂O → 2NaOH. It is ionic, and the oxide ion reacts with water to give hydroxide ions."),
        ("magnesium oxide (MgO)", "It reacts a little, giving pH about 10", "MgO + H₂O → Mg(OH)₂, which is only slightly soluble."),
        ("aluminium oxide (Al₂O₃)", "It doesn't react and doesn't dissolve, pH 7", "Its ionic lattice with covalent character is too strong for water to break up."),
        ("silicon dioxide (SiO₂)", "It doesn't react and doesn't dissolve, pH 7", "It is macromolecular with strong covalent bonds, and water can't break it up."),
        ("phosphorus(V) oxide (P₄O₁₀)", "It forms a strongly acidic solution of H₃PO₄, pH about 0", "P₄O₁₀ + 6H₂O → 4H₃PO₄."),
        ("sulfur dioxide (SO₂)", "It forms a weakly acidic solution of H₂SO₃, pH about 3", "SO₂ + H₂O ⇌ H₂SO₃, a weak acid."),
        ("sulfur trioxide (SO₃)", "It forms a strongly acidic solution of H₂SO₄, pH about 0", "SO₃ + H₂O → H₂SO₄, a strong acid."),
    ])
}

fn melting(r: &mut Rng) -> Question {
    table(r, 1, "Structure", "Which type of structure explains the melting point of {}?", &[
        ("sodium", "Metallic: ions attracted to delocalised electrons", "Each atom gives one electron, so its melting point is lower than magnesium's or aluminium's."),
        ("aluminium", "Metallic: ions attracted to delocalised electrons", "Al³⁺ ions are small and highly charged, with three delocalised electrons each, so its melting point is higher than sodium's."),
        ("silicon", "Macromolecular: many strong covalent bonds", "Silicon has the highest melting point in Period 3 because covalent bonds have to be broken."),
        ("silicon dioxide", "Macromolecular: many strong covalent bonds", "Strong covalent bonds between silicon and oxygen run all the way through."),
        ("white phosphorus", "Simple molecular: van der Waals forces between molecules", "P₄ molecules are smaller than S₈, so its melting point is lower than sulfur's."),
        ("sulfur", "Simple molecular: van der Waals forces between molecules", "S₈ molecules have more electrons than P₄ or Cl₂, so the forces between them are stronger."),
        ("sulfur trioxide", "Simple molecular: van der Waals forces between molecules", "SO₃ is a molecule, so little energy is needed to separate one from another."),
        ("magnesium oxide", "Ionic: strong attraction between oppositely charged ions", "Mg²⁺ and O²⁻ are small and doubly charged, so the attraction is very strong."),
        ("sodium oxide", "Ionic: strong attraction between oppositely charged ions", "Na⁺ and O²⁻ ions attract strongly, but less than Mg²⁺ and O²⁻."),
    ])
}

fn silver(r: &mut Rng) -> Question {
    let (cl, br, io, fl) = ("White precipitate that dissolves in dilute ammonia", "Cream precipitate that dissolves only in concentrated ammonia", "Yellow precipitate that doesn't dissolve in ammonia", "No precipitate");
    table(r, 2, "Observation", "Dilute nitric acid and silver nitrate solution are added to a solution of {}, and then ammonia solution. What is seen?", &[
        ("sodium chloride", cl, "Ag⁺ + Cl⁻ → AgCl. The nitric acid first removes ions such as carbonate, which would also give a precipitate."),
        ("magnesium chloride", cl, "Ag⁺ + Cl⁻ → AgCl. Silver chloride is the most soluble of the three in ammonia."),
        ("potassium bromide", br, "Ag⁺ + Br⁻ → AgBr."),
        ("calcium bromide", br, "Ag⁺ + Br⁻ → AgBr."),
        ("sodium iodide", io, "Ag⁺ + I⁻ → AgI."),
        ("potassium iodide", io, "Ag⁺ + I⁻ → AgI."),
        ("sodium fluoride", fl, "Silver fluoride is soluble in water."),
    ])
}

fn sulfuric(r: &mut Rng) -> Question {
    let one = "The hydrogen halide only";
    table(r, 2, "Gases and other products", "Solid {} is warmed with concentrated sulfuric acid. Which products (besides the sodium or potassium salt and water) can form?", &[
        ("sodium fluoride", one, "F⁻ is too weak a reducing agent to reduce sulfuric acid, so only an acid–base reaction happens."),
        ("sodium chloride", one, "Cl⁻ is too weak a reducing agent to reduce sulfuric acid, so only HCl forms: steamy white fumes."),
        ("potassium chloride", one, "Cl⁻ is too weak a reducing agent to reduce sulfuric acid, so only HCl forms: steamy white fumes."),
        ("sodium bromide", "The hydrogen halide, the halogen and SO₂", "Br⁻ reduces sulfur from +6 to +4. You see steamy fumes and brown fumes of bromine."),
        ("potassium bromide", "The hydrogen halide, the halogen and SO₂", "Br⁻ reduces sulfur from +6 to +4. You see steamy fumes and brown fumes of bromine."),
        ("sodium iodide", "The hydrogen halide, the halogen, SO₂, S and H₂S", "I⁻ is the strongest reducing agent of these. It reduces sulfur from +6 to +4, 0 and −2."),
        ("potassium iodide", "The hydrogen halide, the halogen, SO₂, S and H₂S", "I⁻ is the strongest reducing agent of these. It reduces sulfur from +6 to +4, 0 and −2."),
    ])
}

fn group_two(r: &mut Rng) -> Question {
    table(r, 1, "Substance", "Which substance is used {}?", &[
        ("to relieve indigestion", "Magnesium hydroxide", "It is a base that is hardly soluble, so it neutralises stomach acid gently."),
        ("to neutralise acidic soil", "Calcium hydroxide", "It is called slaked lime, and it is a cheap base."),
        ("by patients before an X-ray of the gut", "Barium sulfate", "Barium ions are toxic, but barium sulfate is insoluble so it isn't absorbed."),
        ("to extract titanium from titanium(IV) chloride", "Magnesium", "TiCl₄ + 2Mg → Ti + 2MgCl₂. Magnesium is the reducing agent."),
        ("to remove sulfur dioxide from flue gases", "Calcium oxide", "CaO + SO₂ → CaSO₃. Calcium carbonate works too."),
        ("with dilute hydrochloric acid to test for sulfate ions", "Barium chloride", "Ba²⁺ + SO₄²⁻ → BaSO₄, a white precipitate. The acid removes carbonate ions, which would also give one."),
    ])
}

fn complexes(r: &mut Rng) -> Question {
    table(r, 1, "Shape", "What shape is {}?", &[
        ("[Cu(H₂O)₆]²⁺", "Octahedral", "Six small ligands each make one co-ordinate bond."),
        ("[Co(NH₃)₆]²⁺", "Octahedral", "Six small ligands each make one co-ordinate bond."),
        ("[Cu(NH₃)₄(H₂O)₂]²⁺", "Octahedral", "Four ammonia and two water ligands make six co-ordinate bonds."),
        ("[Cr(H₂NCH₂CH₂NH₂)₃]³⁺", "Octahedral", "Each ligand is bidentate, so three of them make six bonds. It has optical isomers."),
        ("[Cu(EDTA)]²⁻", "Octahedral", "EDTA⁴⁻ is multidentate and makes all six bonds."),
        ("[CuCl₄]²⁻", "Tetrahedral", "Chloride ions are larger than water or ammonia, so only four fit."),
        ("[CoCl₄]²⁻", "Tetrahedral", "Chloride ions are larger than water or ammonia, so only four fit."),
        ("[FeCl₄]⁻", "Tetrahedral", "Chloride ions are larger than water or ammonia, so only four fit."),
        ("[Pt(NH₃)₂Cl₂]", "Square planar", "The cis isomer is cisplatin, an anti-cancer drug."),
        ("[Ni(CN)₄]²⁻", "Square planar", "Like the platinum(II) complexes, it has four ligands in a flat square."),
        ("[Ag(NH₃)₂]⁺", "Linear", "This is the ion in Tollens' reagent."),
    ])
}

fn colour(r: &mut Rng) -> Question {
    let nm = r.int(41, 70) as f64 * 10.0;
    let e = 6.63e-34 * 3.00e8 / (nm * 1e-9);
    q(3, f!(r"A complex absorbs light of wavelength @w nm. Find the energy difference between its split d orbitals in J, and in kJ mol⁻¹. ($h = 6.63 \times 10^{-34}$ J s, $c = 3.00 \times 10^8$ m s⁻¹, $L = 6.022 \times 10^{23}$ mol⁻¹)", w = plain(nm)))
        .num("Energy for one electron", "J", e)
        .num("Energy for one mole", "kJ mol⁻¹", e * L / 1000.0)
        .step(f!(r"$\Delta E = \frac{hc}{\lambda} = \frac{6.63 \times 10^{-34} \times 3.00 \times 10^8}{@w \times 10^{-9}} = @e$ J.", w = plain(nm), e = s3(e)))
        .step(f!(r"Multiply by $L$ and divide by 1000: $@x$ kJ mol⁻¹.", x = s3(e * L / 1000.0)))
        .step("The colour you see is made of the wavelengths that aren't absorbed.")
}

fn manganate(r: &mut Rng) -> Question {
    let (g, pc, c) = (r.step(1.8, 3.2, 0.05), r.step(12.0, 24.0, 0.1), 0.02);
    // iron in the whole 250 cm³, then a 25 cm³ portion
    let v = (g * pc / 100.0 / 55.8 / 10.0 / 5.0 / c * 1000.0 / 0.05).round() * 0.05;
    let n = c * v / 1000.0;
    let fe = n * 5.0 * 10.0 * 55.8;
    q(5, f!("A @g g iron tablet is dissolved in acid and made up to 250 cm³. A 25.0 cm³ portion needs @v cm³ of 0.0200 mol dm⁻³ potassium manganate(VII) solution.\nMnO₄⁻ + 8H⁺ + 5Fe²⁺ → Mn²⁺ + 4H₂O + 5Fe³⁺\nFind the percentage of iron (Ar = 55.8) in the tablet.", g = dp2(g), v = dp2(v)))
        .num("Percentage of iron", "%", fe / g * 100.0)
        .step(f!(r"Moles of MnO₄⁻ $= 0.0200 \times \frac{@v}{1000} = @n$.", v = dp2(v), n = s3(n)))
        .step(f!(r"Moles of Fe²⁺ in 25.0 cm³ $= 5 \times @n = @f$, so 250 cm³ contains $@t$ mol.", n = s3(n), f = s3(n * 5.0), t = s3(n * 50.0)))
        .step(f!(r"Mass of iron $= @t \times 55.8 = @m$ g, which is $\frac{@m}{@g} \times 100 = @p$%.", t = s3(n * 50.0), m = s3(fe), g = dp2(g), p = s3(fe / g * 100.0)))
        .step("No indicator is needed: the first drop in excess turns the solution pale pink.")
}

fn ions(r: &mut Rng) -> Question {
    table(r, 2, "Observation", "What is seen when {}?", &[
        ("sodium hydroxide solution is added to copper(II) sulfate solution", "Blue precipitate", "[Cu(H₂O)₆]²⁺ + 2OH⁻ → Cu(H₂O)₄(OH)₂ + 2H₂O. It doesn't dissolve in excess sodium hydroxide."),
        ("excess ammonia solution is added to copper(II) sulfate solution", "Deep blue solution", "A blue precipitate forms first, then dissolves to give [Cu(NH₃)₄(H₂O)₂]²⁺."),
        ("sodium carbonate solution is added to copper(II) sulfate solution", "Blue-green precipitate and no bubbles", "CuCO₃ forms. A 2+ ion isn't acidic enough to give carbon dioxide."),
        ("sodium hydroxide solution is added to iron(II) sulfate solution", "Green precipitate that slowly turns brown on top", "Fe(H₂O)₄(OH)₂ forms, and air oxidises it to iron(III)."),
        ("ammonia solution is added to iron(II) sulfate solution", "Green precipitate that slowly turns brown on top", "Ammonia acts as a base here. The precipitate doesn't dissolve in excess."),
        ("sodium hydroxide solution is added to iron(III) chloride solution", "Brown precipitate and no bubbles", "Fe(H₂O)₃(OH)₃ forms. It doesn't dissolve in excess."),
        ("sodium carbonate solution is added to iron(III) chloride solution", "Brown precipitate and bubbles", "[Fe(H₂O)₆]³⁺ is acidic enough to react with carbonate, so carbon dioxide forms with Fe(H₂O)₃(OH)₃."),
        ("sodium carbonate solution is added to aluminium chloride solution", "White precipitate and bubbles", "[Al(H₂O)₆]³⁺ is acidic enough to give carbon dioxide, leaving Al(H₂O)₃(OH)₃."),
        ("excess sodium hydroxide solution is added to aluminium chloride solution", "Colourless solution, after a white precipitate dissolves", "Aluminium hydroxide is amphoteric, so excess hydroxide dissolves it to give [Al(OH)₄]⁻."),
        ("excess ammonia solution is added to aluminium chloride solution", "White precipitate that stays", "Ammonia is too weak a base to dissolve aluminium hydroxide."),
        ("concentrated hydrochloric acid is added to copper(II) sulfate solution", "Yellow-green solution", "Chloride ions replace the water: [CuCl₄]²⁻ forms."),
    ])
}

fn naming(r: &mut Rng) -> Question {
    table(r, 1, "Name", "What is the IUPAC name of {}?", &[
        ("CH₃CH(OH)CH₂CH₃", "butan-2-ol", "The longest chain has four carbons and the OH is on carbon 2, counting from the nearer end."),
        ("(CH₃)₃COH", "2-methylpropan-2-ol", "The longest chain has three carbons, with a methyl group and the OH both on carbon 2."),
        ("CH₃CH₂CHO", "propanal", "The CHO carbon counts as carbon 1."),
        ("CH₃COCH₂CH₂CH₃", "pentan-2-one", "Five carbons, with the C=O on carbon 2."),
        ("CH₃CH₂COCH₂CH₃", "pentan-3-one", "Five carbons, with the C=O in the middle."),
        ("(CH₃)₂CHCOOH", "2-methylpropanoic acid", "The COOH carbon is carbon 1, so the chain has three carbons."),
        ("CH₃CH₂CH₂COOH", "butanoic acid", "The COOH carbon is part of the chain."),
        ("CH₃COOCH₂CH₃", "ethyl ethanoate", "The alcohol part comes first, then the acid part (the one with C=O)."),
        ("CH₃CH₂COOCH₃", "methyl propanoate", "The alcohol part comes first, then the acid part (the one with C=O)."),
        ("CH₃CH₂CH₂CN", "butanenitrile", "The carbon in the CN group is counted in the chain."),
        ("CH₃CH(OH)CN", "2-hydroxypropanenitrile", "The nitrile carbon is carbon 1, so the OH is on carbon 2."),
        ("CH₃CONH₂", "ethanamide", "An amide has C=O joined to nitrogen."),
        ("CH₃CONHCH₃", "N-methylethanamide", "N- shows that the methyl group is on the nitrogen."),
        ("CH₃CHBrCHClCH₃", "2-bromo-3-chlorobutane", "Prefixes go in alphabetical order, with the lowest set of numbers."),
        ("CH₃CH(NH₂)COOH", "2-aminopropanoic acid", "The COOH carbon is carbon 1. This is alanine."),
    ])
}

fn stereo(r: &mut Rng) -> Question {
    let ez = r.coin();
    let (yes, no): (&[(&str, &str)], &[&str]) = if ez {
        (&[("but-2-ene", "Each C of the C=C has an H and a CH₃."), ("pent-2-ene", "One end has H and CH₃, the other H and C₂H₅."), ("1,2-dichloroethene", "Each C of the C=C has an H and a Cl."), ("3-methylpent-2-ene", "One end has H and CH₃, the other CH₃ and C₂H₅."), ("hex-3-ene", "Each C of the C=C has an H and a C₂H₅.")],
         &["but-1-ene", "2-methylpropene", "2-methylbut-2-ene", "1,1-dichloroethene", "propene", "2,3-dimethylbut-2-ene", "pent-1-ene"])
    } else {
        (&[("butan-2-ol", "Carbon 2 has H, OH, CH₃ and C₂H₅."), ("2-bromobutane", "Carbon 2 has H, Br, CH₃ and C₂H₅."), ("2-hydroxypropanoic acid", "Carbon 2 has H, OH, CH₃ and COOH."), ("3-methylhexane", "Carbon 3 has H, CH₃, C₂H₅ and C₃H₇."), ("2-aminopropanoic acid", "Carbon 2 has H, NH₂, CH₃ and COOH.")],
         &["propan-2-ol", "1-bromobutane", "2-methylbutane", "butan-1-ol", "pentan-3-ol", "aminoethanoic acid", "2-methylpropan-2-ol"])
    };
    let (y, why) = r.pick(yes);
    let v = r.distinct(3, 0, no.len() as i64 - 1);
    let i = r.int(0, 3) as usize;
    let mut o: Vec<&str> = v.iter().map(|k| no[*k as usize]).collect();
    o.insert(i, y);
    q(1, if ez { f!("Which of these shows E–Z isomerism: @o?", o = o.join(", ")) } else { f!("Which of these shows optical isomerism: @o?", o = o.join(", ")) })
        .choice("Compound", &o, i)
        .step(if ez { "E–Z isomers need a C=C, which can't rotate, with two different groups on each of its carbons." } else { "Optical isomers need a carbon with four different groups, called a chiral centre." })
        .step(why)
}

fn burning(r: &mut Rng) -> Question {
    let n = r.int(1, 8);
    let name = ["methane", "ethane", "propane", "butane", "pentane", "hexane", "heptane", "octane"][n as usize - 1];
    let v = r.int(2, 9) as f64 * 5.0;
    let k = (3 * n + 1) as f64 / 2.0;
    q(3, f!("@v cm³ of gaseous @name burns completely. Find the volume of oxygen it needs, and the volume of carbon dioxide made, with all gases measured under the same conditions.", v = plain(v), name))
        .num("Oxygen", "cm³", v * k)
        .num("Carbon dioxide", "cm³", v * n as f64)
        .step(f!("The formula is @x. Each molecule makes @n CO₂ and @w H₂O.", x = ["CH₄", "C₂H₆", "C₃H₈", "C₄H₁₀", "C₅H₁₂", "C₆H₁₄", "C₇H₁₆", "C₈H₁₈"][n as usize - 1], n, w = n + 1))
        .step(f!(r"Oxygen atoms needed: $2 \times @n + @w = @t$, which is @k O₂ molecules.", n, w = n + 1, t = 3 * n + 1, k = plain(k)))
        .step(f!("Equal volumes of gases contain equal numbers of moles: @v × @k = @a cm³ of oxygen and @v × @n = @b cm³ of CO₂.", v = plain(v), k = plain(k), a = plain(v * k), n, b = plain(v * n as f64)))
}

fn halo(r: &mut Rng) -> Question {
    table(r, 1, "Main organic product", "What is the main organic product when 2-bromopropane is {}?", &[
        ("warmed with aqueous sodium hydroxide", "Propan-2-ol", "Hydroxide acts as a nucleophile: nucleophilic substitution."),
        ("heated with ethanolic potassium hydroxide", "Propene", "In ethanol, hot hydroxide acts as a base: elimination."),
        ("warmed with potassium cyanide in aqueous ethanol", "2-methylpropanenitrile", "CN⁻ replaces Br⁻ and adds a carbon to the chain."),
        ("heated in a sealed tube with excess ethanolic ammonia", "Propan-2-amine", "Excess ammonia makes further substitution less likely: nucleophilic substitution."),
        ("used in large excess with ammonia", "A quaternary ammonium salt", "The amine is itself a nucleophile, so it keeps reacting until nitrogen has four alkyl groups."),
    ])
}

fn alkene(r: &mut Rng) -> Question {
    table(r, 1, "Main product", "What is the main product when {}?", &[
        ("propene reacts with hydrogen bromide", "2-bromopropane", "The secondary carbocation is more stable than the primary one, because two alkyl groups release electrons towards it."),
        ("but-1-ene reacts with hydrogen bromide", "2-bromobutane", "It goes through the more stable secondary carbocation."),
        ("2-methylpropene reacts with hydrogen bromide", "2-bromo-2-methylpropane", "It goes through a tertiary carbocation, the most stable kind."),
        ("2-methylbut-2-ene reacts with hydrogen bromide", "2-bromo-2-methylbutane", "It goes through a tertiary carbocation, the most stable kind."),
        ("propene reacts with bromine", "1,2-dibromopropane", "Electrophilic addition: one bromine atom on each carbon of the double bond."),
        ("but-2-ene reacts with bromine", "2,3-dibromobutane", "Electrophilic addition: one bromine atom on each carbon of the double bond."),
        ("propene reacts with cold concentrated sulfuric acid and then water", "propan-2-ol", "An alkyl hydrogensulfate forms first, and water turns it into the alcohol."),
        ("propene reacts with hydrogen and a nickel catalyst", "propane", "Hydrogen adds across the double bond."),
    ])
}

fn alcohol(r: &mut Rng) -> Question {
    table(r, 1, "Organic product", "What forms when {}?", &[
        ("propan-1-ol is warmed with acidified potassium dichromate(VI) and the product is distilled off straight away", "Propanal", "Distilling removes the aldehyde before it can be oxidised further. The solution goes from orange to green."),
        ("propan-1-ol is refluxed with excess acidified potassium dichromate(VI)", "Propanoic acid", "Refluxing keeps the aldehyde in the flask, so it is oxidised to the acid."),
        ("propan-2-ol is refluxed with acidified potassium dichromate(VI)", "Propanone", "A secondary alcohol gives a ketone, which isn't oxidised further."),
        ("2-methylpropan-2-ol is refluxed with acidified potassium dichromate(VI)", "No reaction: the mixture stays orange", "It is a tertiary alcohol, with no hydrogen on the carbon that carries the OH."),
        ("propan-2-ol is heated with concentrated sulfuric acid", "Propene", "The acid is a catalyst for elimination of water (dehydration)."),
        ("propan-1-ol is warmed with propanoic acid and a little concentrated sulfuric acid", "Propyl propanoate", "An acid and an alcohol make an ester."),
        ("propan-1-ol is heated with concentrated phosphoric acid", "Propene", "The acid is a catalyst for elimination of water (dehydration)."),
    ])
}

fn ferment(r: &mut Rng) -> Question {
    let (g, y) = (r.int(5, 60) as f64 * 10.0, r.int(35, 90) as f64);
    let n = g / 180.0;
    let m = 2.0 * n * 46.0 * y / 100.0;
    q(3, f!("@g g of glucose (Mr = 180.0) is fermented.\nC₆H₁₂O₆ → 2C₂H₅OH + 2CO₂\nThe yield is @y%. Find the mass of ethanol (Mr = 46.0) made.", g = plain(g), y = plain(y)))
        .num("Mass of ethanol", "g", m)
        .step(f!(r"Moles of glucose $= \frac{@g}{180.0} = @n$. That can make $@t$ mol of ethanol.", g = plain(g), n = s3(n), t = s3(2.0 * n)))
        .step(f!(r"$@t \times 46.0 \times @y = @m$ g.", t = s3(2.0 * n), y = plain(y / 100.0), m = s3(m)))
        .step("Fermentation needs yeast, about 35 °C and no air. Too hot and the enzymes stop working; too cold and it is slow; air would oxidise the ethanol.")
}

fn carbonyl(r: &mut Rng) -> Question {
    table(r, 1, "Organic product", "What is the organic product when {}?", &[
        ("propanal is reduced with NaBH₄", "Propan-1-ol", "NaBH₄ supplies H⁻: nucleophilic addition. An aldehyde gives a primary alcohol."),
        ("propanone is reduced with NaBH₄", "Propan-2-ol", "NaBH₄ supplies H⁻: nucleophilic addition. A ketone gives a secondary alcohol."),
        ("propanone reacts with KCN and then dilute acid", "2-hydroxy-2-methylpropanenitrile", "CN⁻ adds to the δ+ carbon, then the oxygen gains H⁺. The nitrile carbon counts in the chain."),
        ("ethanal reacts with KCN and then dilute acid", "2-hydroxypropanenitrile", "CN⁻ can attack the flat C=O from either side equally, so a racemic mixture forms."),
        ("propanal is warmed with Tollens' reagent", "A salt of propanoic acid", "The aldehyde is oxidised and silver ions are reduced to a silver mirror. The mixture is alkaline, so a salt forms."),
        ("ethanoyl chloride reacts with water", "Ethanoic acid", "Nucleophilic addition–elimination, giving steamy fumes of HCl."),
        ("ethanoyl chloride reacts with ethanol", "Ethyl ethanoate", "Nucleophilic addition–elimination. It is quick and goes to completion, unlike using the acid."),
        ("ethanoyl chloride reacts with ammonia", "Ethanamide", "Nucleophilic addition–elimination, with C=O joined to NH₂."),
        ("ethanoic anhydride reacts with methylamine", "N-methylethanamide", "The amine's nitrogen joins the C=O carbon. Ethanoic acid is the other product."),
    ])
}

fn aromatic(r: &mut Rng) -> Question {
    table(r, 1, "Answer", "{}", &[
        ("Which species attacks benzene when it is nitrated?", "NO₂⁺", "HNO₃ + 2H₂SO₄ → NO₂⁺ + 2HSO₄⁻ + H₃O⁺. It is an electrophile."),
        ("Which species attacks benzene in its reaction with CH₃COCl and AlCl₃?", "CH₃CO⁺", "CH₃COCl + AlCl₃ → CH₃CO⁺ + AlCl₄⁻."),
        ("Which species attacks benzene in its reaction with CH₃CH₂COCl and AlCl₃?", "CH₃CH₂CO⁺", "The acyl chloride loses Cl⁻ to AlCl₃."),
        ("What is the role of AlCl₃ in the acylation of benzene?", "Catalyst", "It is reformed at the end: AlCl₄⁻ + H⁺ → AlCl₃ + HCl."),
        ("What turns nitrobenzene into phenylamine?", "Tin and concentrated HCl, then NaOH", "This is a reduction: C₆H₅NO₂ + 6[H] → C₆H₅NH₂ + 2H₂O. The alkali frees the amine from its salt."),
        ("What type of mechanism is the nitration of benzene?", "Electrophilic substitution", "The delocalised electrons attract an electrophile, and losing H⁺ restores the stable ring."),
        ("What is the organic product of benzene with CH₃COCl and AlCl₃?", "Phenylethanone", "An acyl group replaces a hydrogen, giving a ketone."),
    ])
}

fn stability(r: &mut Rng) -> Question {
    let (one, got) = (r.int(117, 123), r.int(203, 212));
    q(3, f!("The enthalpy of hydrogenation of cyclohexene is −@a kJ mol⁻¹. For benzene it is −@b kJ mol⁻¹. Find the value expected for cyclohexa-1,3,5-triene with three separate double bonds, and how much more stable benzene is.", a = one, b = got))
        .int("Expected value / kJ mol⁻¹", -3 * one)
        .int("Benzene is more stable by / kJ mol⁻¹", 3 * one - got)
        .step(f!(r"Three double bonds: $3 \times (-@a) = -@b$ kJ mol⁻¹.", a = one, b = 3 * one))
        .step(f!(r"Benzene gives out $@b - @c = @d$ kJ mol⁻¹ less, so it starts at a lower energy.", b = 3 * one, c = got, d = 3 * one - got))
        .step("The extra stability comes from its delocalised electrons. All its C–C bonds are the same length, between a single and a double bond.")
}

fn amine(r: &mut Rng) -> Question {
    let t = [
        (["phenylamine", "ammonia", "ethylamine", "diethylamine"], "The more alkyl groups, the more electron density is pushed onto nitrogen, so its lone pair accepts H⁺ more easily. Benzene draws the lone pair into the ring."),
        (["phenylamine", "ammonia", "methylamine", "dimethylamine"], "The more alkyl groups, the more electron density is pushed onto nitrogen, so its lone pair accepts H⁺ more easily. Benzene draws the lone pair into the ring."),
        (["phenylamine", "ammonia", "propylamine", "dipropylamine"], "Alkyl groups release electrons towards nitrogen. In phenylamine the lone pair is partly delocalised into the ring, so it is less available."),
    ];
    let (o, why) = r.pick(&t);
    let most = r.coin();
    let i = if most { 3 } else { 0 };
    let mut k = vec![0usize, 1, 2, 3];
    r.shuffle(&mut k);
    let v: Vec<&str> = k.iter().map(|j| o[*j]).collect();
    q(2, f!("Which is the @w base: @l?", w = if most { "strongest" } else { "weakest" }, l = v.join(", ")))
        .choice("Base", &v, k.iter().position(|j| *j == i).unwrap())
        .step(why)
        .step(f!("From weakest to strongest: @o.", o = o.join(", ")))
}

fn dna(r: &mut Rng) -> Question {
    let n = r.int(6, 10);
    let b: Vec<char> = (0..n).map(|_| r.pick(&['A', 'T', 'C', 'G'])).collect();
    let gc = b.iter().filter(|c| "GC".contains(**c)).count() as i64;
    let strand: String = b.iter().collect();
    let pair: String = b.iter().map(|c| match c { 'A' => 'T', 'T' => 'A', 'C' => 'G', _ => 'C' }).collect();
    q(2, f!("One strand of a piece of DNA has the bases @s. Write the bases on the matching strand in the same order, and find how many hydrogen bonds hold the two strands together.", s = strand))
        .text("Matching bases", &[&pair])
        .int("Hydrogen bonds", 2 * (n - gc) + 3 * gc)
        .step(f!("A pairs with T, and C pairs with G: @p.", p = pair))
        .step(f!("A–T has 2 hydrogen bonds and C–G has 3: 2 × @a + 3 × @b = @t.", a = n - gc, b = gc, t = 2 * (n - gc) + 3 * gc))
}

fn polymer(r: &mut Rng) -> Question {
    let n = r.int(3, 40);
    if r.coin() {
        let (name, m) = r.pick(&[("glycine", 75), ("alanine", 89), ("serine", 105), ("valine", 117)]);
        return q(2, f!("A polypeptide chain is made from @n molecules of @name (Mr = @m). Find how many water molecules are lost, and the Mr of the chain.", n, name, m))
            .int("Water molecules", n - 1)
            .int("Mr of the chain", n * m - 18 * (n - 1))
            .step(f!("Each peptide link loses one water, and @n amino acids have @k links between them.", n, k = n - 1))
            .step(f!(r"$@n \times @m - @k \times 18 = @v$.", n, m, k = n - 1, v = n * m - 18 * (n - 1)));
    }
    let (name, a, b, ma, mb) = r.pick(&[("nylon-6,6", "1,6-diaminohexane", "hexanedioic acid", 116, 146), ("Terylene", "ethane-1,2-diol", "benzene-1,4-dicarboxylic acid", 62, 166), ("Kevlar", "benzene-1,4-diamine", "benzene-1,4-dicarboxylic acid", 108, 166)]);
    let unit = ma + mb - 36;
    q(2, f!("@name is made from @a (Mr = @ma) and @b (Mr = @mb). Find the Mr of its repeating unit, and of a section with @n repeating units.", name, a, ma, b, mb, n))
        .int("Repeating unit", unit)
        .int("Section", unit * n)
        .step("Making one repeating unit forms two new links, so two water molecules are lost.")
        .step(f!(r"$@ma + @mb - 2 \times 18 = @u$. Then $@u \times @n = @t$.", ma, mb, u = unit, n, t = unit * n))
}

fn synthesis(r: &mut Rng) -> Question {
    table(r, 1, "Reagents and conditions", "What is needed to turn {}?", &[
        ("a halogenoalkane into an alcohol", "Warm aqueous NaOH", "Nucleophilic substitution by OH⁻."),
        ("a halogenoalkane into an alkene", "Hot ethanolic KOH", "Elimination, with OH⁻ acting as a base."),
        ("a halogenoalkane into a nitrile", "KCN in aqueous ethanol, heated", "Nucleophilic substitution by CN⁻. It adds a carbon."),
        ("a nitrile into a primary amine", "H₂ with a nickel catalyst", "Reduction. No secondary amine forms, unlike the route from a halogenoalkane."),
        ("a nitrile into a carboxylic acid", "Dilute HCl, refluxed", "Hydrolysis of the C≡N group."),
        ("an aldehyde into a primary alcohol", "NaBH₄ in aqueous solution", "Reduction by nucleophilic addition of H⁻."),
        ("a secondary alcohol into a ketone", "Acidified K₂Cr₂O₇, heated", "Oxidation. The colour goes from orange to green."),
        ("an alcohol into an alkene", "Hot concentrated H₂SO₄", "Elimination of water, with the acid as a catalyst."),
        ("benzene into nitrobenzene", "Concentrated HNO₃ and concentrated H₂SO₄ at about 50 °C", "Electrophilic substitution by NO₂⁺."),
        ("nitrobenzene into phenylamine", "Sn and concentrated HCl, then NaOH", "Reduction of the nitro group."),
        ("benzene into a phenyl ketone", "An acyl chloride and AlCl₃", "Friedel–Crafts acylation."),
        ("an alkene into an alkane", "H₂ with a nickel catalyst", "Hydrogen adds across the double bond."),
    ])
}

fn tubes(r: &mut Rng) -> Question {
    table(r, 2, "Test and result", "Which test, with its result, shows that a liquid is {}?", &[
        ("an alkene", "Add bromine water: orange to colourless", "Bromine adds across the C=C."),
        ("an aldehyde and not a ketone", "Warm with Tollens' reagent: silver mirror", "The aldehyde is oxidised and Ag⁺ is reduced to silver. Fehling's solution, blue to a red precipitate, works too."),
        ("a carboxylic acid", "Add sodium carbonate: bubbles that turn limewater cloudy", "The acid releases carbon dioxide."),
        ("a secondary alcohol and not a tertiary one", "Warm with acidified potassium dichromate(VI): orange to green", "Tertiary alcohols aren't oxidised."),
        ("a primary alcohol and not a tertiary one", "Warm with acidified potassium dichromate(VI): orange to green", "Tertiary alcohols aren't oxidised."),
        ("a bromoalkane", "Warm with NaOH(aq), then add HNO₃ and AgNO₃: cream precipitate", "Hydrolysis frees Br⁻ ions, the acid removes OH⁻, and AgBr forms."),
        ("an iodoalkane", "Warm with NaOH(aq), then add HNO₃ and AgNO₃: yellow precipitate", "Hydrolysis frees I⁻ ions, the acid removes OH⁻, and AgI forms."),
        ("an acyl chloride", "Add water: steamy white fumes at once", "Hydrogen chloride gas is given off."),
    ])
}

fn carbon(r: &mut Rng) -> Question {
    let (name, n, why) = r.pick(&[
        ("propanone", 2, "The two CH₃ groups are equivalent, and C=O is different."),
        ("butanone", 4, "No two carbons are equivalent."),
        ("pentan-3-one", 3, "The molecule is symmetrical about the C=O."),
        ("propan-1-ol", 3, "No two carbons are equivalent."),
        ("propan-2-ol", 2, "The two CH₃ groups are equivalent."),
        ("2-methylpropan-2-ol", 2, "All three CH₃ groups are equivalent."),
        ("ethyl ethanoate", 4, "No two carbons are equivalent."),
        ("cyclohexane", 1, "Every carbon is equivalent."),
        ("benzene", 1, "Every carbon is equivalent."),
        ("methylbenzene", 5, "The CH₃, the carbon it joins, and three kinds of ring carbon."),
        ("1,4-dimethylbenzene", 3, "The CH₃ groups, the carbons they join, and the other four ring carbons."),
        ("1,3-dimethylbenzene", 5, "One kind of CH₃ and four kinds of ring carbon."),
        ("1,2-dimethylbenzene", 4, "One kind of CH₃ and three kinds of ring carbon."),
        ("2-methylbutane", 4, "The two CH₃ groups on carbon 2 are equivalent."),
        ("2,2-dimethylpropane", 2, "The four CH₃ groups are equivalent."),
    ]);
    q(1, f!("How many peaks are there in the ¹³C NMR spectrum of @name?", name)).int("Peaks", n).step("There is one peak for each different carbon environment. Look for symmetry.").step(why)
}

fn splitting(r: &mut Rng) -> Question {
    table(r, 1, "Splitting", "In the ¹H NMR spectrum of {}, how is the peak for the protons shown in brackets split?", &[
        ("ethyl ethanoate, CH₃COOCH₂(CH₃)", "Triplet", "There are two protons on the next carbon, so n + 1 = 3."),
        ("ethyl ethanoate, CH₃COO(CH₂)CH₃", "Quartet", "There are three protons on the next carbon, so n + 1 = 4."),
        ("ethyl ethanoate, (CH₃)COOCH₂CH₃", "Singlet", "The next carbon has no protons, so n + 1 = 1."),
        ("butanone, CH₃CO(CH₂)CH₃", "Quartet", "There are three protons on the next carbon, so n + 1 = 4."),
        ("butanone, (CH₃)COCH₂CH₃", "Singlet", "The next carbon has no protons, so n + 1 = 1."),
        ("butanone, CH₃COCH₂(CH₃)", "Triplet", "There are two protons on the next carbon, so n + 1 = 3."),
        ("2-chloropropanoic acid, (CH₃)CHClCOOH", "Doublet", "There is one proton on the next carbon, so n + 1 = 2."),
        ("2-chloropropanoic acid, CH₃(CH)ClCOOH", "Quartet", "There are three protons on the next carbon, so n + 1 = 4."),
        ("1,1,2-trichloroethane, CHCl₂(CH₂)Cl", "Doublet", "There is one proton on the next carbon, so n + 1 = 2."),
        ("1,1,2-trichloroethane, (CH)Cl₂CH₂Cl", "Triplet", "There are two protons on the next carbon, so n + 1 = 3."),
        ("propanoic acid, CH₃(CH₂)COOH", "Quartet", "There are three protons on the next carbon, so n + 1 = 4."),
    ])
}

fn infrared(r: &mut Rng) -> Question {
    table(r, 1, "Compound", "An infrared spectrum has {}. Which of these could it be?", &[
        ("a broad absorption at 3230–3550 cm⁻¹ and none at 1680–1750 cm⁻¹", "Propan-1-ol", "The broad peak is O–H in an alcohol, and there is no C=O."),
        ("a strong absorption at 1680–1750 cm⁻¹, but no broad one at 2500–3000 cm⁻¹ or 3230–3550 cm⁻¹", "Propanone", "The strong peak is C=O, and there is no O–H."),
        ("a very broad absorption at 2500–3000 cm⁻¹ and a strong one at 1680–1750 cm⁻¹", "Propanoic acid", "The very broad peak is O–H in an acid, and the strong one is C=O."),
        ("a sharp absorption at 2220–2260 cm⁻¹", "Propanenitrile", "Only C≡N absorbs there."),
        ("an absorption at 1620–1680 cm⁻¹ and none at 1680–1750 cm⁻¹ or 3230–3550 cm⁻¹", "Hex-1-ene", "C=C absorbs there, and there is no C=O or O–H."),
        ("two absorptions at 3300–3500 cm⁻¹ and none at 1680–1750 cm⁻¹", "Propylamine", "Those are N–H bonds, and there is no C=O."),
    ])
}

fn uncertainty(r: &mut Rng) -> Question {
    match r.int(0, 2) {
        0 => {
            let v = r.step(12.0, 34.0, 0.05);
            q(2, f!("Each burette reading has an uncertainty of ±0.05 cm³. Find the percentage uncertainty in a titre of @v cm³.", v = dp2(v)))
                .num("Percentage uncertainty", "%", 0.1 / v * 100.0)
                .step("A titre is the difference between two readings, so its uncertainty is 2 × 0.05 = 0.10 cm³.")
                .step(f!(r"$\frac{0.10}{@v} \times 100 = @p$%.", v = dp2(v), p = s3(0.1 / v * 100.0)))
                .step("Making the titre bigger, for example with a more dilute solution in the burette, makes this smaller.")
        }
        1 => {
            let (u, m) = (r.pick(&[0.001, 0.005, 0.01]), r.step(0.4, 3.0, 0.02));
            q(2, f!("A solid is weighed by difference on a balance with an uncertainty of ±@u g in each reading. The mass is @m g. Find the percentage uncertainty.", u = plain(u), m = dp2(m)))
                .num("Percentage uncertainty", "%", 2.0 * u / m * 100.0)
                .step(f!("Two readings are taken, so the uncertainty is 2 × @u = @t g.", u = plain(u), t = plain(2.0 * u)))
                .step(f!(r"$\frac{@t}{@m} \times 100 = @p$%.", t = plain(2.0 * u), m = dp2(m), p = s3(2.0 * u / m * 100.0)))
        }
        _ => {
            let (u, t) = (r.pick(&[0.1, 0.2, 0.5]), r.step(4.0, 28.0, 0.5));
            q(2, f!("Each thermometer reading has an uncertainty of ±@u °C. Find the percentage uncertainty in a temperature rise of @t °C.", u = plain(u), t = format!("{t:.1}")))
                .num("Percentage uncertainty", "%", 2.0 * u / t * 100.0)
                .step(f!("A rise needs two readings, so the uncertainty is 2 × @u = @d °C.", u = plain(u), d = plain(2.0 * u)))
                .step(f!(r"$\frac{@d}{@t} \times 100 = @p$%.", d = plain(2.0 * u), t = plain(t), p = s3(2.0 * u / t * 100.0)))
        }
    }
}

fn reasons(r: &mut Rng) -> Question {
    table(r, 1, "Reason", "Why {}?", &[
        ("are anti-bumping granules added before a liquid is boiled", "So that small bubbles form and it boils smoothly", "They give bubbles a rough surface to form on, which stops sudden violent boiling."),
        ("is anhydrous magnesium sulfate added to an organic liquid", "To remove water from it", "It is a drying agent. The liquid goes from cloudy to clear, and the solid is then filtered off."),
        ("is an organic layer shaken with sodium hydrogencarbonate solution", "To remove acid from it", "Carbon dioxide forms, so open the tap now and then to let out the pressure."),
        ("is a pipette rinsed with the solution it will measure", "So that water left inside doesn't dilute the solution", "Rinse a burette in the same way. The conical flask is rinsed with water only."),
        ("is a mixture heated under reflux", "So that vapours condense and return, and nothing is lost", "It lets a volatile mixture be heated for a long time."),
        ("is the smallest possible amount of hot solvent used in recrystallisation", "So that the solution is saturated and more solid comes out on cooling", "More solvent would keep more of the product dissolved."),
        ("are crystals washed with a little cold solvent", "To rinse off soluble impurities without dissolving much product", "Cold solvent dissolves less of the product."),
        ("is a sample taken from a reaction put straight into ice-cold water", "To stop the reaction so its composition doesn't change", "This is called quenching. Cooling and diluting both slow the reaction."),
        ("is a melting point measured at the end", "To check how pure the product is", "A pure solid melts sharply at the data book value. Impurities lower it and spread it out."),
        ("does a salt bridge connect two half-cells", "To let ions move and complete the circuit", "It must not react with either solution. Potassium nitrate on filter paper is usual."),
    ])
}

fn rf(r: &mut Rng) -> Question {
    let f = r.step(6.0, 11.0, 0.1);
    let d = (f * r.step(0.2, 0.9, 0.01) * 10.0).round() / 10.0;
    q(2, f!("On a thin-layer chromatogram the solvent front moves @f cm from the start line and an amino acid spot moves @d cm. Find its Rf value.", f = format!("{f:.1}"), d = format!("{d:.1}")))
        .num_tol("Rf", "", d / f, Tol::Abs(0.0101), dp2(d / f))
        .step(f!(r"$R_f = \frac{\text{distance moved by spot}}{\text{distance moved by solvent}} = \frac{@d}{@f} = @v$.", d = plain(d), f = plain(f), v = dp2(d / f)))
        .step("It has no units and is never more than 1. Amino acids are colourless, so spray with ninhydrin or use ultraviolet light to see them.")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_wrong_option_is_also_right() {
        let mut met = std::collections::HashSet::new();
        for make in [tubes as fn(&mut Rng) -> Question, synthesis, group_two] {
            for seed in 0..600 {
                let q = make(&mut Rng::new(seed));
                let Answer::Choice { options, .. } = &q.fields[0].answer else { panic!() };
                assert_eq!(options.len(), 4, "{}", q.text);
                for (a, b) in ALSO.iter().filter(|x| q.text.contains(x.0)) {
                    met.insert((a, b));
                    assert!(!options.iter().any(|o| o.starts_with(b)), "{} {options:?}", q.text);
                }
            }
        }
        assert_eq!(met.len(), ALSO.len(), "some rows in ALSO don't match a question");
    }
}
