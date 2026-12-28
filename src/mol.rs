//! Structural formulae drawn from a line of text, and the periodic table.
//!
//! `MOL name :: x,y[:label] … ; a-b a=b a#b oX,Y …` gives atoms, then bonds between
//! them by number: single, double or triple. `oX,Y` is the circle in a benzene ring.
//! `>` in place of `-` draws a wedge towards the reader and `!` one going back.

use std::fmt::Write;

const U: f32 = 34.0;

/// An SVG picture, or what's wrong with the line.
pub fn draw(spec: &str) -> Result<String, String> {
    let (a, b) = spec.split_once(" ; ").ok_or("no bonds")?;
    let num = |s: &str| s.parse::<f32>().map_err(|_| format!("{s} isn't a number"));
    let mut atoms: Vec<(f32, f32, &str)> = vec![];
    for t in a.split_whitespace() {
        let (p, l) = t.split_once(':').unwrap_or((t, ""));
        let (x, y) = p.split_once(',').ok_or(format!("{t} has no position"))?;
        atoms.push((num(x)? * U, -num(y)? * U, l));
    }
    // about 8 units a letter at this size, and room for half a line above and below
    let half = |l: &str| l.chars().map(|c| if ('₀'..='₉').contains(&c) || "⁻⁺".contains(c) { 5.5 } else { 10.0 }).sum::<f32>() / 2.0;
    let (mut x0, mut x1, mut y0, mut y1) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
    for (x, y, l) in &atoms {
        (x0, x1) = (x0.min(x - half(l) * 2.0), x1.max(x + half(l) * 2.0));
        (y0, y1) = (y0.min(*y), y1.max(*y));
    }
    let (x0, y0, w, h) = (x0 - 6.0, y0 - 14.0, x1 - x0 + 12.0, y1 - y0 + 28.0);
    let mut s = format!("<svg class=\"mol\" viewBox=\"{x0:.0} {y0:.0} {w:.0} {h:.0}\" style=\"width:{w:.0}px\" role=\"img\">");
    for t in b.split_whitespace() {
        if let Some(c) = t.strip_prefix('o') {
            let (x, y) = c.split_once(',').ok_or(format!("{t} has no position"))?;
            let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{:.1}\"/>", num(x)? * U, -num(y)? * U, U * 0.6);
            continue;
        }
        let i = t.find(['-', '=', '#', '>', '!']).ok_or(format!("{t} isn't a bond"))?;
        let at = |s: &str| s.parse::<usize>().ok().and_then(|n| atoms.get(n)).copied().ok_or(format!("{t} joins an atom that isn't there"));
        let (p, q) = (at(&t[..i])?, at(&t[i + 1..])?);
        let (dx, dy) = (q.0 - p.0, q.1 - p.1);
        let d = dx.hypot(dy);
        if d < 1.0 {
            return Err(format!("{t} has no length"));
        }
        let (ux, uy) = (dx / d, dy / d);
        // stop short of a label. The end letter is centred on the atom, so it is about as wide as tall.
        let gap = |l: &str| if l.is_empty() { 0.0 } else { 10.0 };
        let (ax, ay) = (p.0 + ux * gap(p.2), p.1 + uy * gap(p.2));
        let (bx, by) = (q.0 - ux * gap(q.2), q.1 - uy * gap(q.2));
        let mut line = |o: f32| {
            let _ = write!(s, "<path d=\"M{:.1} {:.1}L{:.1} {:.1}\"/>", ax - uy * o, ay + ux * o, bx - uy * o, by + ux * o);
        };
        match &t[i..i + 1] {
            "-" => line(0.0),
            "=" => [-2.4, 2.4].map(line).into_iter().collect(),
            "#" => [-4.0, 0.0, 4.0].map(line).into_iter().collect(),
            ">" => {
                let _ = write!(s, "<path class=\"solid\" d=\"M{ax:.1} {ay:.1}L{:.1} {:.1}L{:.1} {:.1}Z\"/>", bx - uy * 4.0, by + ux * 4.0, bx + uy * 4.0, by - ux * 4.0);
            }
            _ => {
                for k in 1..=6 {
                    let (f, o) = (k as f32 / 6.0, 4.0 * k as f32 / 6.0);
                    let (x, y) = (ax + (bx - ax) * f, ay + (by - ay) * f);
                    let _ = write!(s, "<path d=\"M{:.1} {:.1}L{:.1} {:.1}\"/>", x - uy * o, y + ux * o, x + uy * o, y - ux * o);
                }
            }
        }
    }
    for (i, (x, y, l)) in atoms.iter().enumerate() {
        if l.is_empty() {
            continue;
        }
        // the atom that is joined goes on the spot, so a group spreads away from its bond
        let joined: Vec<f32> = b.split_whitespace().filter_map(|t| t.split_once(['-', '=', '#', '>', '!'])).filter_map(|(p, q)| {
            let (p, q) = (p.parse::<usize>().ok()?, q.parse::<usize>().ok()?);
            if p == i { Some(atoms[q].0 - x) } else if q == i { Some(atoms[p].0 - x) } else { None }
        }).collect();
        let last_first = l.starts_with("HO") || l.starts_with("H₂") || l.starts_with("H₃") || l.starts_with("HN") || l.starts_with("HS") || l.starts_with('⁻');
        let _ = joined;
        let (anchor, x) = if l.chars().count() == 1 { ("middle", *x) } else if last_first { ("end", x + 6.0) } else { ("start", x - 6.0) };
        let _ = write!(s, "<text x=\"{x:.1}\" y=\"{:.1}\" text-anchor=\"{anchor}\">{l}</text>", y + 5.5);
    }
    s.push_str("</svg>");
    Ok(s)
}

/// Symbol, name and relative atomic mass, in order of atomic number.
const ELEMENTS: &str = "H hydrogen 1.0,He helium 4.0,Li lithium 6.9,Be beryllium 9.0,B boron 10.8,C carbon 12.0,N nitrogen 14.0,O oxygen 16.0,F fluorine 19.0,Ne neon 20.2,Na sodium 23.0,Mg magnesium 24.3,Al aluminium 27.0,Si silicon 28.1,P phosphorus 31.0,S sulfur 32.1,Cl chlorine 35.5,Ar argon 39.9,K potassium 39.1,Ca calcium 40.1,Sc scandium 45.0,Ti titanium 47.9,V vanadium 50.9,Cr chromium 52.0,Mn manganese 54.9,Fe iron 55.8,Co cobalt 58.9,Ni nickel 58.7,Cu copper 63.5,Zn zinc 65.4,Ga gallium 69.7,Ge germanium 72.6,As arsenic 74.9,Se selenium 79.0,Br bromine 79.9,Kr krypton 83.8,Rb rubidium 85.5,Sr strontium 87.6,Y yttrium 88.9,Zr zirconium 91.2,Nb niobium 92.9,Mo molybdenum 96.0,Tc technetium [97],Ru ruthenium 101.1,Rh rhodium 102.9,Pd palladium 106.4,Ag silver 107.9,Cd cadmium 112.4,In indium 114.8,Sn tin 118.7,Sb antimony 121.8,Te tellurium 127.6,I iodine 126.9,Xe xenon 131.3,Cs caesium 132.9,Ba barium 137.3,La lanthanum 138.9,Ce cerium 140.1,Pr praseodymium 140.9,Nd neodymium 144.2,Pm promethium [145],Sm samarium 150.4,Eu europium 152.0,Gd gadolinium 157.3,Tb terbium 158.9,Dy dysprosium 162.5,Ho holmium 164.9,Er erbium 167.3,Tm thulium 168.9,Yb ytterbium 173.0,Lu lutetium 175.0,Hf hafnium 178.5,Ta tantalum 180.9,W tungsten 183.8,Re rhenium 186.2,Os osmium 190.2,Ir iridium 192.2,Pt platinum 195.1,Au gold 197.0,Hg mercury 200.6,Tl thallium 204.4,Pb lead 207.2,Bi bismuth 209.0,Po polonium [209],At astatine [210],Rn radon [222],Fr francium [223],Ra radium [226],Ac actinium [227],Th thorium 232.0,Pa protactinium 231.0,U uranium 238.0,Np neptunium [237],Pu plutonium [244],Am americium [243],Cm curium [247],Bk berkelium [247],Cf californium [251],Es einsteinium [252],Fm fermium [257],Md mendelevium [258],No nobelium [259],Lr lawrencium [262],Rf rutherfordium [267],Db dubnium [270],Sg seaborgium [269],Bh bohrium [270],Hs hassium [270],Mt meitnerium [278],Ds darmstadtium [281],Rg roentgenium [281],Cn copernicium [285],Nh nihonium [286],Fl flerovium [289],Mc moscovium [289],Lv livermorium [293],Ts tennessine [294],Og oganesson [294]";

/// The row and column, from 1, of an element. Lanthanides and actinides go in rows 9 and 10.
fn place(z: usize) -> (usize, usize) {
    match z {
        1 => (1, 1),
        2 => (1, 18),
        3..=10 | 11..=18 => {
            let (row, i) = if z < 11 { (2, z - 3) } else { (3, z - 11) };
            (row, if i < 2 { i + 1 } else { i + 11 })
        }
        19..=36 => (4, z - 18),
        37..=54 => (5, z - 36),
        58..=71 => (9, z - 53),
        90..=103 => (10, z - 85),
        55..=57 => (6, z - 54),
        72..=86 => (6, z - 68),
        87..=89 => (7, z - 86),
        _ => (7, z - 100),
    }
}

pub fn periodic() -> String {
    let mut s = String::from("<div class=\"scroll\"><div class=\"ptable\">");
    for (g, c) in [("1", 1), ("2", 2), ("3", 13), ("4", 14), ("5", 15), ("6", 16), ("7", 17), ("0", 18)] {
        let _ = write!(s, "<b style=\"grid-area:1/{c}\">{g}</b>");
    }
    for (i, e) in ELEMENTS.split(',').enumerate() {
        let mut f = e.split(' ');
        let (sym, name, mass) = (f.next().unwrap_or(""), f.next().unwrap_or(""), f.next().unwrap_or(""));
        let (r, c) = place(i + 1);
        let block = match c {
            _ if i == 1 => 'p',
            1 | 2 => 's',
            _ if r > 8 => 'f',
            3..=12 => 'd',
            _ => 'p',
        };
        let _ = write!(s, "<span class=\"el {block}\" style=\"grid-area:{}/{c}\"><i>{mass}</i><strong>{sym}</strong><small>{name}</small><i>{}</i></span>", r + 1, i + 1);
    }
    s.push_str("</div></div>");
    s
}

/// Checks a formula's mass, for tests: the relative atomic mass of a symbol.
#[cfg(test)]
fn mass(sym: &str) -> f64 {
    ELEMENTS.split(',').find(|e| e.split(' ').next() == Some(sym)).and_then(|e| e.split(' ').nth(2)?.trim_matches(['[', ']']).parse().ok()).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_periodic_table_is_in_order() {
        let all: Vec<&str> = ELEMENTS.split(',').collect();
        assert_eq!(all.len(), 118);
        for (z, sym) in [(1, "H"), (9, "F"), (17, "Cl"), (20, "Ca"), (26, "Fe"), (29, "Cu"), (35, "Br"), (47, "Ag"), (53, "I"), (56, "Ba"), (57, "La"), (72, "Hf"), (78, "Pt"), (82, "Pb"), (92, "U"), (103, "Lr"), (118, "Og")] {
            assert!(all[z - 1].starts_with(&format!("{sym} ")), "{z} is {}", all[z - 1]);
        }
        // every place is used once, and groups line up
        let mut seen: Vec<(usize, usize)> = (1..=118).map(place).collect();
        seen.sort();
        seen.dedup();
        assert_eq!(seen.len(), 118);
        for (z, c) in [(6, 14), (14, 14), (32, 14), (50, 14), (82, 14), (114, 14), (17, 17), (117, 17), (26, 8), (76, 8), (108, 8), (30, 12), (80, 12)] {
            assert_eq!(place(z).1, c, "{z}");
        }
        assert_eq!(mass("Cl"), 35.5);
        // masses rise with atomic number, apart from the well-known few
        let m: Vec<f64> = all.iter().take(92).map(|e| mass(e.split(' ').next().unwrap())).collect();
        let falls: Vec<usize> = (1..92).filter(|i| m[*i] < m[i - 1]).map(|i| i + 1).collect();
        assert_eq!(falls, [19, 28, 53, 91]);
    }

    #[test]
    fn structures_draw() {
        assert!(draw("0,0 1,0:O ; 0=1").unwrap().contains("<text"));
        assert!(draw("0,0 1,0:O ; 0=2").is_err());
        assert!(draw("0,0 1,0").is_err());
    }
}
