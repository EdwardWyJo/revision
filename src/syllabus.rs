//! Subjects, papers and specification topics.

thread_local! {
    static ALFIE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
/// Alfie Mode: Chemistry instead of Physics.
pub fn alfie() -> bool {
    ALFIE.get()
}
pub fn set_alfie(on: bool) {
    ALFIE.set(on);
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Subject {
    Maths,
    Further,
    Physics,
    Computing,
    Chemistry,
}

impl Subject {
    /// The four being studied. Alfie Mode has Chemistry where Physics would be.
    pub fn all() -> [Subject; 4] {
        [Subject::Maths, Subject::Further, if alfie() { Subject::Chemistry } else { Subject::Physics }, Subject::Computing]
    }
    /// Its place among the four, from 0. The sciences share one, as only one is studied.
    pub fn slot(self) -> usize {
        match self {
            Subject::Chemistry => 2,
            s => s as usize,
        }
    }
    pub fn studied(self) -> bool {
        Subject::all().contains(&self)
    }
    pub fn name(self) -> &'static str {
        match self {
            Subject::Maths => "Maths",
            Subject::Further => "Further Maths",
            Subject::Physics => "Physics",
            Subject::Chemistry => "Chemistry",
            Subject::Computing => "Computer Science",
        }
    }
    /// Whether the exams allow a calculator. OCR bans them in both Computer
    /// Science papers, so it is never offered there.
    pub fn calculator(self) -> bool {
        self != Subject::Computing
    }
    pub fn spec(self) -> &'static str {
        match self {
            Subject::Maths => "Pearson Edexcel 9MA0",
            Subject::Further => "Pearson Edexcel 9FM0, with Further Statistics 1 and Decision Mathematics 1",
            Subject::Physics => "AQA 7408, with Astrophysics",
            Subject::Chemistry => "AQA 7405",
            Subject::Computing => "OCR H446",
        }
    }
}

pub struct Paper {
    pub id: &'static str,
    pub subject: Subject,
    pub name: &'static str,
    pub code: &'static str,
    pub marks: u32,
    pub minutes: u32,
    /// Default date for the summer 2027 series, and whether it is a morning paper.
    pub date: &'static str,
    pub am: bool,
}

use Subject::*;

pub const PAPERS: &[Paper] = &[
    Paper { id: "ma1", subject: Maths, name: "Pure Mathematics 1", code: "9MA0/01", marks: 100, minutes: 120, date: "2027-05-26", am: false },
    Paper { id: "ma2", subject: Maths, name: "Pure Mathematics 2", code: "9MA0/02", marks: 100, minutes: 120, date: "2027-06-09", am: false },
    Paper { id: "ma3", subject: Maths, name: "Statistics and Mechanics", code: "9MA0/03", marks: 100, minutes: 120, date: "2027-06-16", am: false },
    Paper { id: "fm1", subject: Further, name: "Core Pure 1", code: "9FM0/01", marks: 75, minutes: 90, date: "2027-05-12", am: false },
    Paper { id: "fm2", subject: Further, name: "Core Pure 2", code: "9FM0/02", marks: 75, minutes: 90, date: "2027-05-20", am: false },
    Paper { id: "fs1", subject: Further, name: "Further Statistics 1", code: "9FM0/3B", marks: 75, minutes: 90, date: "2027-06-10", am: false },
    Paper { id: "d1", subject: Further, name: "Decision Mathematics 1", code: "9FM0/3D", marks: 75, minutes: 90, date: "2027-06-15", am: false },
    Paper { id: "ph1", subject: Physics, name: "Physics Paper 1", code: "7408/1", marks: 85, minutes: 120, date: "2027-05-21", am: true },
    Paper { id: "ph2", subject: Physics, name: "Physics Paper 2", code: "7408/2", marks: 85, minutes: 120, date: "2027-05-27", am: false },
    Paper { id: "ph3", subject: Physics, name: "Physics Paper 3 (practical and astrophysics)", code: "7408/3", marks: 80, minutes: 120, date: "2027-06-08", am: true },
    Paper { id: "ch1", subject: Chemistry, name: "Inorganic and Physical Chemistry", code: "7405/1", marks: 105, minutes: 120, date: "2027-05-28", am: true },
    Paper { id: "ch2", subject: Chemistry, name: "Organic and Physical Chemistry", code: "7405/2", marks: 105, minutes: 120, date: "2027-06-10", am: true },
    Paper { id: "ch3", subject: Chemistry, name: "Chemistry Paper 3 (any topic, and practical skills)", code: "7405/3", marks: 90, minutes: 120, date: "2027-06-17", am: true },
    Paper { id: "cs1", subject: Computing, name: "Computer Systems", code: "H446/01", marks: 140, minutes: 150, date: "2027-06-07", am: false },
    Paper { id: "cs2", subject: Computing, name: "Algorithms and Programming", code: "H446/02", marks: 140, minutes: 150, date: "2027-06-15", am: true },
];

pub struct Topic {
    pub id: &'static str,
    pub subject: Subject,
    /// Papers it can appear on. The first is used for scheduling.
    pub papers: &'static [&'static str],
    pub name: &'static str,
    pub covers: &'static str,
}

const fn t(id: &'static str, subject: Subject, papers: &'static [&'static str], name: &'static str, covers: &'static str) -> Topic {
    Topic { id, subject, papers, name, covers }
}

const PURE: &[&str] = &["ma1", "ma2"];
const S: &[&str] = &["ma3"];
const CP: &[&str] = &["fm1", "fm2"];
const FS: &[&str] = &["fs1"];
const D: &[&str] = &["d1"];
const P1: &[&str] = &["ph1"];
const P2: &[&str] = &["ph2"];
const P3: &[&str] = &["ph3"];
const H1: &[&str] = &["ch1", "ch3"];
const H2: &[&str] = &["ch2", "ch3"];
const H12: &[&str] = &["ch1", "ch2", "ch3"];
const H3: &[&str] = &["ch3"];
const C1: &[&str] = &["cs1"];
const C2: &[&str] = &["cs2"];

pub const TOPICS: &[Topic] = &[
    t("m.proof", Maths, PURE, "Proof", "Deduction, exhaustion, counter-example, contradiction"),
    t("m.alg", Maths, PURE, "Algebra and functions", "Quadratics, inequalities, factor theorem, modulus, inverse and composite functions, partial fractions"),
    t("m.coord", Maths, PURE, "Coordinate geometry", "Lines, circles, parametric equations"),
    t("m.seq", Maths, PURE, "Sequences and series", "Arithmetic, geometric, binomial expansion, sigma notation"),
    t("m.trig", Maths, PURE, "Trigonometry", "Radians, identities, equations, R-alpha form, small angles"),
    t("m.exp", Maths, PURE, "Exponentials and logarithms", "Log laws, growth and decay, log graphs"),
    t("m.diff", Maths, PURE, "Differentiation", "Rules, stationary points, implicit, parametric, rates of change"),
    t("m.int", Maths, PURE, "Integration", "Substitution, parts, partial fractions, areas, differential equations"),
    t("m.num", Maths, PURE, "Numerical methods", "Sign change, iteration, Newton-Raphson, trapezium rule"),
    t("m.vec", Maths, PURE, "Vectors", "2D and 3D vectors, magnitude, position vectors"),
    t("s.data", Maths, S, "Data and sampling", "Sampling, averages, spread, outliers, the large data set"),
    t("s.prob", Maths, S, "Probability", "Venn and tree diagrams, conditional probability, independence"),
    t("s.dist", Maths, S, "Statistical distributions", "Binomial, normal, normal approximation"),
    t("s.hyp", Maths, S, "Hypothesis testing", "Binomial tests, normal mean, correlation"),
    t("k.kin", Maths, S, "Kinematics", "suvat, graphs, variable acceleration, vectors"),
    t("k.proj", Maths, S, "Projectiles", "Range, height, time of flight"),
    t("k.force", Maths, S, "Forces and Newton's laws", "Friction, slopes, connected particles, statics"),
    t("k.mom", Maths, S, "Moments", "Beams, ladders, equilibrium"),
    t("f.proof", Further, CP, "Proof by induction", "Series, divisibility, matrices"),
    t("f.complex", Further, CP, "Complex numbers", "Argand diagrams, loci, de Moivre, roots of unity"),
    t("f.matrix", Further, CP, "Matrices", "Determinants, inverses, transformations, systems of planes"),
    t("f.alg", Further, CP, "Roots and series", "Roots of polynomials, sums of series, differences, Maclaurin"),
    t("f.calc", Further, CP, "Further calculus", "Volumes, improper integrals, mean values, inverse trig"),
    t("f.vec", Further, CP, "Further vectors", "Lines, planes, scalar product, distances"),
    t("f.polar", Further, CP, "Polar coordinates", "Conversion, sketching, areas, tangents"),
    t("f.hyp", Further, CP, "Hyperbolic functions", "Definitions, identities, inverses, calculus"),
    t("f.de", Further, CP, "Differential equations", "Integrating factor, second order, SHM and damping, coupled"),
    t("fs.disc", Further, FS, "Discrete random variables", "Expectation and variance, E(g(X))"),
    t("fs.pois", Further, FS, "Poisson and binomial", "Modelling, adding, approximating the binomial"),
    t("fs.geo", Further, FS, "Geometric and negative binomial", "Probabilities, mean, variance"),
    t("fs.hyp", Further, FS, "Tests for Poisson and geometric", "Hypotheses, critical regions"),
    t("fs.clt", Further, FS, "Central limit theorem", "Distribution of the sample mean"),
    t("fs.chi", Further, FS, "Chi-squared tests", "Goodness of fit, contingency tables, degrees of freedom"),
    t("fs.pgf", Further, FS, "Probability generating functions", "Deriving, mean and variance, sums"),
    t("fs.qual", Further, FS, "Quality of tests", "Type I and II errors, size, power"),
    t("d.algo", Further, D, "Algorithms", "Bin packing, bubble sort, quick sort, order"),
    t("d.graph", Further, D, "Graph theory", "Eulerian graphs, planarity, terminology"),
    t("d.net", Further, D, "Spanning trees and shortest paths", "Prim, Kruskal, Dijkstra, Floyd"),
    t("d.route", Further, D, "Route inspection", "Pairing odd nodes"),
    t("d.tsp", Further, D, "Travelling salesman", "Upper and lower bounds, nearest neighbour"),
    t("d.cpa", Further, D, "Critical path analysis", "Event times, floats, Gantt charts, scheduling"),
    t("d.lp", Further, D, "Linear programming", "Formulation, graphical solution, simplex, big-M, two-stage"),
    t("p.meas", Physics, P1, "Measurements and errors", "SI units, uncertainties, estimation"),
    t("p.part", Physics, P1, "Particles", "Nuclei, quarks, leptons, conservation laws, exchange particles"),
    t("p.quant", Physics, P1, "Radiation and quantum phenomena", "Photoelectric effect, energy levels, de Broglie"),
    t("p.wave", Physics, P1, "Waves", "Stationary waves, interference, diffraction, refraction"),
    t("p.mech", Physics, P1, "Mechanics", "Moments, motion, forces, momentum, energy"),
    t("p.mat", Physics, P1, "Materials", "Density, springs, Young modulus"),
    t("p.elec", Physics, P1, "Electricity", "Resistivity, circuits, potential dividers, emf"),
    t("p.circ", Physics, P1, "Circular motion and SHM", "Centripetal force, SHM, resonance"),
    t("p.therm", Physics, P2, "Thermal physics", "Heat capacity, ideal gases, kinetic theory"),
    t("p.grav", Physics, P2, "Gravitational fields", "Field strength, potential, orbits"),
    t("p.efield", Physics, P2, "Electric fields", "Coulomb's law, field strength, potential"),
    t("p.cap", Physics, P2, "Capacitance", "Dielectrics, energy, charge and discharge"),
    t("p.mag", Physics, P2, "Magnetic fields", "Forces, flux, induction, ac, transformers"),
    t("p.nuc", Physics, P2, "Nuclear physics", "Decay, radius, binding energy, fission and fusion"),
    t("p.prac", Physics, P3, "Practical skills", "Required practicals, graphs, uncertainty in data"),
    t("a.tel", Physics, P3, "Telescopes", "Refractors, Cassegrain, resolution, CCDs"),
    t("a.star", Physics, P3, "Classification of stars", "Magnitudes, spectra, HR diagram, black holes, supernovae"),
    t("a.cos", Physics, P3, "Cosmology", "Doppler effect, Hubble's law, quasars, exoplanets"),
    t("ch.atom", Chemistry, H1, "Atomic structure", "3.1.1: isotopes, mass spectrometry, electron configuration, ionisation energies"),
    t("ch.mole", Chemistry, H12, "Amount of substance", "3.1.2: moles, ideal gases, empirical formulae, yield, titrations"),
    t("ch.bond", Chemistry, H12, "Bonding", "3.1.3: structures, shapes, polarity, forces between molecules"),
    t("ch.energy", Chemistry, H12, "Energetics", "3.1.4: calorimetry, Hess's law, bond enthalpies"),
    t("ch.kin", Chemistry, H2, "Kinetics", "3.1.5: collision theory, Maxwell-Boltzmann, catalysts"),
    t("ch.equil", Chemistry, H12, "Equilibria", "3.1.6 and 3.1.10: Le Chatelier, Kc and Kp"),
    t("ch.redox", Chemistry, H1, "Oxidation and reduction", "3.1.7: oxidation states, half-equations"),
    t("ch.thermo", Chemistry, H1, "Thermodynamics", "3.1.8: Born-Haber cycles, entropy, Gibbs free energy"),
    t("ch.rate", Chemistry, H2, "Rate equations", "3.1.9: orders, rate constants, Arrhenius, mechanisms"),
    t("ch.cell", Chemistry, H1, "Electrode potentials", "3.1.11: standard electrodes, cells, fuel cells"),
    t("ch.acid", Chemistry, H1, "Acids and bases", "3.1.12: pH, Kw, Ka, titration curves, buffers"),
    t("ch.period", Chemistry, H1, "Periodicity and Period 3", "3.2.1 and 3.2.4: trends, Period 3 elements and their oxides"),
    t("ch.group", Chemistry, H1, "Groups 2 and 7", "3.2.2-3.2.3: solubility, halogens, halide ions, chlorine"),
    t("ch.metal", Chemistry, H1, "Transition metals", "3.2.5: complexes, shapes, colour, oxidation states, catalysts"),
    t("ch.ions", Chemistry, H1, "Metal ions in solution", "3.2.6: hexaaqua ions, their acidity, reactions with bases"),
    t("ch.org", Chemistry, H2, "Organic basics, isomers and alkanes", "3.3.1, 3.3.2 and 3.3.7: naming, isomerism, cracking, optical isomers"),
    t("ch.halo", Chemistry, H2, "Halogenoalkanes", "3.3.3: nucleophilic substitution, elimination, ozone"),
    t("ch.alkene", Chemistry, H2, "Alkenes", "3.3.4: electrophilic addition, addition polymers"),
    t("ch.alcohol", Chemistry, H2, "Alcohols", "3.3.5: fermentation, hydration, oxidation, elimination"),
    t("ch.carb", Chemistry, H2, "Carbonyls, acids and esters", "3.3.8-3.3.9: aldehydes, ketones, carboxylic acids, acylation"),
    t("ch.arom", Chemistry, H2, "Aromatic chemistry", "3.3.10: benzene's structure, nitration, acylation"),
    t("ch.amine", Chemistry, H2, "Amines", "3.3.11: preparation, basicity, nucleophilic reactions"),
    t("ch.poly", Chemistry, H2, "Polymers, proteins and DNA", "3.3.12-3.3.13: condensation polymers, amino acids, enzymes, cisplatin"),
    t("ch.synth", Chemistry, H2, "Organic synthesis", "3.3.14: planning routes between functional groups"),
    t("ch.anal", Chemistry, H2, "Analysis", "3.3.6 and 3.3.15-3.3.16: tests, IR, mass spectra, NMR, chromatography"),
    t("ch.prac", Chemistry, H3, "Practical skills", "Required practicals 1-12, uncertainty, improving methods"),
    t("c.cpu", Computing, C1, "Processors and hardware", "1.1: registers, fetch-decode-execute, pipelining, GPUs, storage"),
    t("c.os", Computing, C1, "Systems software", "1.2.1: memory management, interrupts, scheduling, virtual machines"),
    t("c.dev", Computing, C1, "Software and translators", "1.2.2-1.2.3: compilers, linkers, methodologies"),
    t("c.lang", Computing, C1, "Programming languages", "1.2.4: paradigms, LMC, addressing modes, OOP"),
    t("c.comp", Computing, C1, "Compression, encryption, hashing", "1.3.1"),
    t("c.db", Computing, C1, "Databases", "1.3.2: normalisation, SQL, transactions, ACID"),
    t("c.net", Computing, C1, "Networks and the web", "1.3.3-1.3.4: TCP/IP, switching, HTML, CSS, JavaScript, PageRank"),
    t("c.data", Computing, C1, "Data types", "1.4.1: binary, hex, floating point, masks, character sets"),
    t("c.struct", Computing, C1, "Data structures", "1.4.2: stacks, queues, trees, graphs, linked lists, hash tables"),
    t("c.bool", Computing, C1, "Boolean algebra", "1.4.3: Karnaugh maps, laws, adders, flip-flops"),
    t("c.law", Computing, C1, "Legal, moral and ethical issues", "1.5: the Acts, and wider discussion"),
    t("c.think", Computing, C2, "Computational thinking", "2.1: abstraction, thinking ahead, decomposition, concurrency"),
    t("c.prog", Computing, C2, "Programming and problem solving", "2.2: recursion, scope, parameters, backtracking, heuristics"),
    t("c.algo", Computing, C2, "Algorithms", "2.3: complexity, sorting, searching, path finding, traversals"),
];

pub fn topic(id: &str) -> Option<&'static Topic> {
    TOPICS.iter().find(|t| t.id == id)
}
pub fn paper(id: &str) -> Option<&'static Paper> {
    PAPERS.iter().find(|p| p.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn consistent() {
        let mut ids: Vec<_> = TOPICS.iter().map(|t| t.id).collect();
        ids.sort();
        let n = ids.len();
        ids.dedup();
        assert_eq!(n, ids.len());
        for t in TOPICS {
            assert!(t.papers.iter().all(|p| paper(p).is_some_and(|p| p.subject == t.subject)), "{}", t.id);
        }
    }
}

#[cfg(test)]
mod calculator_rule {
    use super::*;
    #[test]
    fn only_computer_science_bans_it() {
        for p in PAPERS {
            assert_eq!(p.subject.calculator(), p.subject.spec() != Subject::Computing.spec(), "{}", p.name);
        }
        assert!(!Subject::Computing.calculator() && Subject::Maths.calculator() && Subject::Further.calculator() && Subject::Physics.calculator());
    }
}
