//! Contents of the formula booklets, shared by both versions.

/// A heading in a booklet: its name, its page (from 1) and the topics it helps with.
pub type Section = (&'static str, usize, &'static [&'static str]);

pub const MATHS: &[Section] = &[
    ("AS Maths", 7, &[]),
    ("Maths: series, logs", 9, &["m.seq", "m.exp"]),
    ("Maths: trig, differentiation", 10, &["m.trig", "m.diff"]),
    ("Maths: integration, numerical, probability", 11, &["m.int", "m.num", "s.prob"]),
    ("Maths: statistics, kinematics", 12, &["s.data", "s.dist", "k.kin", "k.proj"]),
    ("AS Further Maths", 13, &[]),
    ("Further: sums, matrices, polar, complex", 21, &["f.alg", "f.matrix", "f.polar", "f.complex"]),
    ("Further: Maclaurin, vectors", 22, &["f.vec"]),
    ("Further: hyperbolics, conics", 23, &["f.hyp"]),
    ("Further: differentiation", 24, &[]),
    ("Further: integration", 25, &["f.calc"]),
    ("Further stats: distributions, PGFs", 27, &["fs.disc", "fs.pois", "fs.geo", "fs.pgf"]),
    ("Further stats: correlation, regression", 28, &[]),
    ("Further stats: sampling", 29, &["fs.clt"]),
    ("Further stats: chi-squared", 30, &["fs.chi"]),
    ("Further mechanics", 31, &[]),
    ("Table: binomial", 33, &["s.hyp"]),
    ("Table: normal", 38, &[]),
    ("Table: Poisson", 39, &["fs.hyp", "fs.qual"]),
    ("Table: chi-squared", 40, &[]),
    ("Table: correlation", 41, &[]),
    ("Random numbers", 42, &[]),
    ("Table: t", 43, &[]),
    ("Table: F", 44, &[]),
];
pub const CHEMISTRY: &[Section] = &[
    ("Periodic table", 2, &["ch.atom", "ch.mole", "ch.period"]),
    ("Infrared and NMR", 3, &["ch.anal"]),
    ("Sugars, bases, amino acids, haem", 4, &["ch.poly", "ch.metal"]),
];
pub const PHYSICS: &[Section] = &[
    ("Constants and geometry", 1, &["p.meas"]),
    ("Particles, quantum, waves, mechanics, materials", 2, &["p.part", "p.quant", "p.wave", "p.mech", "p.mat"]),
    ("Electricity, circular, thermal, fields", 3, &["p.elec", "p.circ", "p.therm", "p.grav", "p.efield", "p.cap"]),
    ("Magnetic, nuclear, astrophysics", 4, &["p.mag", "p.nuc", "a.tel", "a.star", "a.cos"]),
    ("Other options", 5, &[]),
];

/// The booklet's pages that are worth showing: no covers, notices or blank pages.
pub fn pages(key: &str) -> Vec<usize> {
    match key {
        "maths-book" => (7..=44).filter(|p| ![20, 32].contains(p)).collect(),
        "chemistry-book" => (2..=4).collect(),
        _ => (1..=5).collect(),
    }
}

/// Each booklet's name here, its board and where the board keeps it.
pub const BOOKS: [(&str, &str, &str); 3] = [
    ("maths-book", "Pearson", "https://qualifications.pearson.com/content/dam/pdf/A%20Level/Mathematics/2017/specification-and-sample-assesment/pearson-edexcel-a-level-gce-in-mathematics-formulae-book.pdf"),
    ("physics-book", "AQA", "https://www.aqa.org.uk/files/fHDU1dLPgDwvQhfFoKkMzz/ed28d77381e7a4fb02c252226c5fd628639400d8.pdf"),
    ("chemistry-book", "AQA", "https://cdn.sanity.io/files/p28bar15/green/c377382dce3e6e48f76466560b6d28246da8f824.pdf"),
];
