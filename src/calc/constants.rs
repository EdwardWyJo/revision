//! Physical constants, to the precision of the AQA data booklet.

pub struct Constant {
    pub token: &'static str,
    pub latex: &'static str,
    pub value: f64,
    pub name: &'static str,
    pub unit: &'static str,
}

const fn k(token: &'static str, latex: &'static str, value: f64, name: &'static str, unit: &'static str) -> Constant {
    Constant { token, latex, value, name, unit }
}

pub const CONSTANTS: &[Constant] = &[
    k("k.c", "c", 3.00e8, "Speed of light in a vacuum", "m s^{-1}"),
    k("k.mu0", "\\mu_0", 1.256_637_061_435_917e-6, "Permeability of free space", "H m^{-1}"),
    k("k.eps0", "\\epsilon_0", 8.85e-12, "Permittivity of free space", "F m^{-1}"),
    k("k.e", "e_0", 1.60e-19, "Size of the charge on an electron", "C"),
    k("k.h", "h", 6.63e-34, "Planck constant", "J s"),
    k("k.G", "G", 6.67e-11, "Gravitational constant", "N m^{2} kg^{-2}"),
    k("k.NA", "N_A", 6.02e23, "Avogadro constant", "mol^{-1}"),
    k("k.R", "R", 8.31, "Molar gas constant", "J K^{-1} mol^{-1}"),
    k("k.k", "k", 1.38e-23, "Boltzmann constant", "J K^{-1}"),
    k("k.sigma", "\\sigma", 5.67e-8, "Stefan constant", "W m^{-2} K^{-4}"),
    k("k.alpha", "\\alpha", 2.90e-3, "Wien constant", "m K"),
    k("k.me", "m_e", 9.11e-31, "Electron rest mass", "kg"),
    k("k.mp", "m_p", 1.67e-27, "Proton rest mass", "kg"),
    k("k.mn", "m_n", 1.67e-27, "Neutron rest mass", "kg"),
    k("k.g", "g", 9.81, "Gravitational field strength", "N kg^{-1}"),
    k("k.u", "u", 1.661e-27, "Atomic mass unit", "kg"),
];
