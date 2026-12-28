//! Logic gates: expressions, truth tables, circuits, Karnaugh maps, and practice.

use crate::rng::Rng;
use serde_json::{Value, json};
use std::fmt::Write;

#[derive(Clone, Debug, PartialEq)]
pub enum L { Var(char), Is(bool), Not(Box<L>), And(Box<L>, Box<L>), Or(Box<L>, Box<L>), Xor(Box<L>, Box<L>) }
use L::*;
fn not(a: L) -> L { Not(Box::new(a)) }
fn and(a: L, b: L) -> L { And(Box::new(a), Box::new(b)) }
fn or(a: L, b: L) -> L { Or(Box::new(a), Box::new(b)) }
fn xor(a: L, b: L) -> L { Xor(Box::new(a), Box::new(b)) }

/// Reads ¬ ∧ ∨ ⊻, the words, or the signs people type instead.
pub fn read(s: &str) -> Result<L, String> {
    let mut t: Vec<char> = vec![];
    let c: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < c.len() {
        if c[i].is_whitespace() { i += 1; continue }
        if c[i].is_alphabetic() && c[i] != 'v' {
            let w: String = c[i..].iter().take_while(|x| x.is_alphabetic()).collect();
            let u = w.to_uppercase();
            let k = match u.as_str() { "NOT" => '¬', "AND" => '∧', "OR" => '∨', "XOR" => '⊻', "NAND" => '↑', "NOR" => '↓', _ if u.len() == 1 => u.chars().next().unwrap_or('A'), _ => return Err(format!("“{w}” isn’t a gate. Put a gate between each pair of letters")) };
            t.push(k);
            i += w.chars().count();
            continue;
        }
        t.push(match c[i] { '¬' | '~' | '!' => '¬', '∧' | '.' | '&' | '·' | '^' => '∧', '∨' | '+' | '|' | 'v' => '∨', '⊻' | '⊕' => '⊻', x @ ('(' | ')' | '0' | '1') => x, x => return Err(format!("“{x}” isn’t used here")) });
        i += 1;
    }
    struct P(Vec<char>, usize, usize);
    impl P {
        fn go(&mut self, level: usize) -> Result<L, String> {
            if level == 3 {
                let k = self.0.get(self.1).copied();
                self.1 += 1;
                self.2 += 1;
                if self.2 > 200 { return Err("That’s too long".into()) }
                return match k {
                    Some('¬') => Ok(not(self.go(3)?)),
                    Some('(') => { let e = self.go(0)?; if self.0.get(self.1) != Some(&')') { return Err("There’s a bracket missing".into()) } self.1 += 1; Ok(e) }
                    Some(b @ ('0' | '1')) => Ok(Is(b == '1')),
                    Some(v) if v.is_ascii_uppercase() => Ok(Var(v)),
                    None => Err("It stops too soon".into()),
                    Some(o) => Err(format!("There’s something missing before {o}")),
                };
            }
            let mut a = self.go(level + 1)?;
            loop {
                let k = self.0.get(self.1).copied();
                let ok = match level { 0 => matches!(k, Some('∨' | '↓')), 1 => k == Some('⊻'), _ => matches!(k, Some('∧' | '↑')) };
                if !ok { return Ok(a) }
                self.1 += 1;
                let b = self.go(level + 1)?;
                a = match k { Some('∨') => or(a, b), Some('↓') => not(or(a, b)), Some('⊻') => xor(a, b), Some('↑') => not(and(a, b)), _ => and(a, b) };
            }
        }
    }
    if t.is_empty() { return Err("Type an expression".into()) }
    let mut p = P(t, 0, 0);
    let e = p.go(0)?;
    if let Some(x) = p.0.get(p.1) { return Err(if *x == ')' { "There’s an extra bracket".into() } else { format!("There’s no gate before {x}") }) }
    if vars(&e).len() > 4 { return Err("Use four letters at most".into()) }
    Ok(e)
}
pub fn show(e: &L) -> String {
    fn rank(e: &L) -> u8 { match e { Var(_) | Is(_) | Not(_) => 3, And(..) => 2, Xor(..) => 1, Or(..) => 0 } }
    fn part(e: &L, top: &L) -> String { let s = show(e); if rank(e) < rank(top) || rank(e) != 3 && std::mem::discriminant(e) != std::mem::discriminant(top) { format!("({s})") } else { s } }
    match e {
        Var(c) => c.to_string(),
        Is(b) => (*b as u8).to_string(),
        Not(a) => if rank(a) == 3 { format!("¬{}", show(a)) } else { format!("¬({})", show(a)) },
        And(a, b) => format!("{} ∧ {}", part(a, e), part(b, e)),
        Or(a, b) => format!("{} ∨ {}", part(a, e), part(b, e)),
        Xor(a, b) => format!("{} ⊻ {}", part(a, e), part(b, e)),
    }
}
pub fn vars(e: &L) -> Vec<char> {
    fn go(e: &L, v: &mut Vec<char>) { match e { Var(c) => if !v.contains(c) { v.push(*c) }, Is(_) => {}, Not(a) => go(a, v), And(a, b) | Or(a, b) | Xor(a, b) => { go(a, v); go(b, v) } } }
    let mut v = vec![];
    go(e, &mut v);
    v.sort();
    v
}
fn at(e: &L, v: &[char], n: usize) -> bool {
    match e { Var(c) => v.iter().position(|x| x == c).is_some_and(|i| n >> (v.len() - 1 - i) & 1 == 1), Is(b) => *b, Not(a) => !at(a, v, n), And(a, b) => at(a, v, n) && at(b, v, n), Or(a, b) => at(a, v, n) || at(b, v, n), Xor(a, b) => at(a, v, n) != at(b, v, n) }
}
pub fn table(e: &L, v: &[char]) -> Vec<bool> { (0..1 << v.len()).map(|n| at(e, v, n)).collect() }
fn letters(e: &L) -> usize { match e { Var(_) | Is(_) => 1, Not(a) => letters(a), And(a, b) | Or(a, b) | Xor(a, b) => letters(a) + letters(b) } }
fn gates(e: &L) -> usize { match e { Var(_) | Is(_) => 0, Not(a) => 1 + gates(a), And(a, b) | Or(a, b) | Xor(a, b) => 1 + gates(a) + gates(b) } }

/// The fewest groups that cover a Karnaugh map, as (value, the inputs that don't matter).
pub fn groups(t: &[bool]) -> Vec<(usize, usize)> {
    let all = t.len() - 1;
    let inside = |v: usize, m: usize| (0..t.len()).filter(move |n| n & !m == v);
    let good: Vec<(usize, usize)> = (0..t.len()).flat_map(|m| (0..t.len()).filter(move |v| v & m == 0).map(move |v| (v, m))).filter(|(v, m)| inside(*v, *m).all(|n| t[n])).collect();
    let prime: Vec<(usize, usize)> = good.iter().filter(|(v, m)| !good.iter().any(|(w, k)| (w, k) != (v, m) && k & m == *m && v & !k == *w)).copied().collect();
    let need: u32 = (0..t.len()).filter(|n| t[*n]).map(|n| 1 << n).sum();
    let cover: Vec<u32> = prime.iter().map(|(v, m)| inside(*v, *m).map(|n| 1 << n).sum()).collect();
    let cost = |s: u32| (0..prime.len()).filter(|i| s >> i & 1 == 1).map(|i| 1 + (all & !prime[i].1).count_ones()).sum::<u32>();
    if prime.len() > 16 { return prime }
    let best = (0..1u32 << prime.len()).filter(|s| (0..prime.len()).filter(|i| s >> i & 1 == 1).fold(0, |a, i| a | cover[i]) == need).min_by_key(|s| (cost(*s), *s)).unwrap_or(0);
    (0..prime.len()).filter(|i| best >> i & 1 == 1).map(|i| prime[i]).collect()
}
fn term(g: (usize, usize), v: &[char]) -> L {
    (0..v.len()).filter(|i| g.1 >> (v.len() - 1 - i) & 1 == 0).map(|i| if g.0 >> (v.len() - 1 - i) & 1 == 1 { Var(v[i]) } else { not(Var(v[i])) }).reduce(and).unwrap_or(Is(true))
}
pub fn simplest(t: &[bool], v: &[char]) -> L { groups(t).into_iter().map(|g| term(g, v)).reduce(or).unwrap_or(Is(false)) }
/// The shortest form: joining groups of ones, or the opposite of groups of zeros. A
/// Karnaugh map is always answered with groups of ones.
fn shortest(kind: &str, t: &[bool], v: &[char]) -> L {
    let ones = simplest(t, v);
    if kind == "map" { return ones }
    let other: Vec<bool> = t.iter().map(|b| !b).collect();
    let zeros = simplest(&other, v);
    if letters(&zeros) < letters(&ones) { flip(&zeros) } else { ones }
}
fn flip(e: &L) -> L { match e { Not(a) => (**a).clone(), And(a, b) => or(flip(a), flip(b)), Or(a, b) => and(flip(a), flip(b)), Is(b) => Is(!b), e => not(e.clone()) } }

/// A circuit, with each wire coloured by whether it's on when inputs are given.
pub fn circuit(e: &L, on: Option<&[bool]>) -> String {
    let v = vars(e);
    let n = on.map(|o| o.iter().fold(0, |a, b| a * 2 + *b as usize));
    fn depth(e: &L) -> usize { match e { Var(_) | Is(_) => 0, Not(a) => 1 + match &**a { And(x, y) | Or(x, y) => depth(x).max(depth(y)), a => depth(a) }, And(a, b) | Or(a, b) | Xor(a, b) => 1 + depth(a).max(depth(b)) } }
    let (deep, leaves) = (depth(e).max(1), letters(e));
    let (col, row) = (72.0, 34.0);
    let (w, h) = (deep as f64 * col + 90.0, leaves as f64 * row + 14.0);
    struct D<'a> { s: String, next: usize, v: &'a [char], n: Option<usize>, deep: usize }
    fn go(d: &mut D, e: &L, me: usize) -> f64 {
        let lit = |d: &D, e: &L| match d.n { Some(n) if at(e, d.v, n) => "var(--good)", Some(_) => "var(--muted)", _ => "var(--text)" };
        let x = 34.0 + (me as f64 - 1.0) * 72.0;
        if let Var(_) | Is(_) = e {
            let y = 24.0 + d.next as f64 * 34.0;
            d.next += 1;
            let _ = write!(d.s, "<text x=\"14\" y=\"{:.1}\" text-anchor=\"middle\" font-weight=\"600\" fill=\"var(--text)\">{}</text><path d=\"M24 {y:.1}H{:.1}\" stroke=\"{}\" stroke-width=\"2\" fill=\"none\"/>", y + 4.5, show(e), 34.0 + me as f64 * 72.0, lit(d, e));
            return y;
        }
        let (kids, kind, bubble): (Vec<&L>, _, _) = match e {
            Not(a) => match &**a { And(x, y) => (vec![x, y], 'a', true), Or(x, y) => (vec![x, y], 'o', true), a => (vec![a], 'n', true) },
            And(a, b) => (vec![a, b], 'a', false), Or(a, b) => (vec![a, b], 'o', false), Xor(a, b) => (vec![a, b], 'x', false), _ => (vec![], 'n', false),
        };
        let ys: Vec<f64> = kids.iter().map(|k| {
            let under = depth(k);
            let y = go(d, k, if under == 0 { me - 1 } else { me - 1 });
            y
        }).collect();
        let y = ys.iter().sum::<f64>() / ys.len() as f64;
        let gx = x + 20.0;
        for (i, k) in kids.iter().enumerate() {
            let to = if kids.len() == 1 { y } else { y - 8.0 + 16.0 * i as f64 };
            // each wire turns at its own place, so two never lie on top of each other
            let turn = x + if i == 0 { 6.0 } else { 11.0 };
            let into = gx + match kind { 'o' => 3.5, 'x' => 3.5, _ => 0.0 };
            let _ = write!(d.s, "<path d=\"M{x:.1} {:.1}H{turn:.1}V{to:.1}H{into:.1}\" stroke=\"{}\" stroke-width=\"2\" fill=\"none\"/>", ys[i], lit(d, k));
        }
        let (t, b) = (y - 14.0, y + 14.0);
        let shape = match kind {
            'a' => format!("M{gx:.1} {t:.1}h12a14 14 0 0 1 0 28h-12z"),
            'n' => format!("M{gx:.1} {:.1}L{:.1} {y:.1}L{gx:.1} {:.1}z", y - 11.0, gx + 20.0, y + 11.0),
            _ => format!("M{gx:.1} {t:.1}q18 0 28 14q-10 14 -28 14q8 -14 0 -28z"),
        };
        let _ = write!(d.s, "<path d=\"{shape}\" fill=\"var(--surface)\" stroke=\"var(--text)\" stroke-width=\"1.8\" stroke-linejoin=\"round\"/>");
        if kind == 'x' { let _ = write!(d.s, "<path d=\"M{:.1} {t:.1}Q{:.1} {y:.1} {:.1} {b:.1}\" fill=\"none\" stroke=\"var(--text)\" stroke-width=\"1.8\"/>", gx - 5.0, gx + 3.0, gx - 5.0); }
        let mut end = gx + match kind { 'a' => 26.0, 'n' => 20.0, _ => 28.0 };
        if bubble { let _ = write!(d.s, "<circle cx=\"{:.1}\" cy=\"{y:.1}\" r=\"3.6\" fill=\"var(--surface)\" stroke=\"var(--text)\" stroke-width=\"1.8\"/>", end + 3.6); end += 7.2; }
        let last = me == d.deep;
        let to = if last { x + 90.0 } else { x + 72.0 };
        let _ = write!(d.s, "<path d=\"M{end:.1} {y:.1}H{to:.1}\" stroke=\"{}\" stroke-width=\"2\" fill=\"none\"/>", lit(d, e));
        if last { let _ = write!(d.s, "<text x=\"{:.1}\" y=\"{:.1}\" font-weight=\"600\" fill=\"var(--text)\">Q</text>", to + 5.0, y + 4.5); }
        y
    }
    let mut d = D { s: String::new(), next: 0, v: &v, n, deep };
    let y = go(&mut d, e, deep);
    if depth(e) == 0 { let _ = write!(d.s, "<text x=\"112\" y=\"{:.1}\" font-weight=\"600\" fill=\"var(--text)\">Q</text>", y + 4.5); }
    format!("<svg class=\"gates\" viewBox=\"0 0 {:.0} {h:.0}\" style=\"max-width:{:.0}px\" role=\"img\" aria-label=\"Logic circuit\">{}</svg>", w + 20.0, (w + 20.0) * 1.5, d.s)
}

/// The order round a side of a Karnaugh map.
fn gray(n: usize) -> Vec<usize> { if n == 0 { vec![0] } else if n == 1 { vec![0, 1] } else { vec![0, 1, 3, 2] } }
pub fn map(t: &[bool], v: &[char], rings: bool) -> String {
    let (across, down) = match v.len() { 1 => (1, 0), 2 => (1, 1), 3 => (2, 1), _ => (2, 2) };
    let (cols, rows) = (gray(across), gray(down));
    let (x0, y0, k) = (64.0, 44.0, 46.0);
    let (w, h) = (x0 + cols.len() as f64 * k + 8.0, y0 + rows.len() as f64 * k + 8.0);
    let name = |v: &[char]| v.iter().collect::<String>();
    let mut s = format!("<svg class=\"gates\" viewBox=\"0 0 {w:.0} {h:.0}\" style=\"max-width:{:.0}px\" role=\"img\" aria-label=\"Karnaugh map\"><g fill=\"var(--text)\" text-anchor=\"middle\"><text x=\"{:.1}\" y=\"14\" font-weight=\"600\">{}</text><text x=\"16\" y=\"{:.1}\" font-weight=\"600\">{}</text>", w * 1.15, x0 + cols.len() as f64 * k / 2.0, name(&v[..across]), y0 + rows.len() as f64 * k / 2.0 + 4.0, name(&v[across..]));
    for (i, c) in cols.iter().enumerate() { let _ = write!(s, "<text x=\"{:.1}\" y=\"34\">{c:0across$b}</text>", x0 + (i as f64 + 0.5) * k); }
    if down > 0 { for (i, r) in rows.iter().enumerate() { let _ = write!(s, "<text x=\"48\" y=\"{:.1}\">{r:0down$b}</text>", y0 + (i as f64 + 0.5) * k + 4.0); } }
    let cell = |c: usize, r: usize| cols[c] << down | rows[r];
    for r in 0..rows.len() { for c in 0..cols.len() {
        let (x, y) = (x0 + c as f64 * k, y0 + r as f64 * k);
        let _ = write!(s, "<rect x=\"{x:.1}\" y=\"{y:.1}\" width=\"{k}\" height=\"{k}\" fill=\"none\" stroke=\"var(--muted)\"/><text x=\"{:.1}\" y=\"{:.1}\" style=\"font-size:16px\">{}</text>", x + k / 2.0, y + k / 2.0 + 5.5, t[cell(c, r)] as u8);
    } }
    s.push_str("</g>");
    if rings {
        for (i, g) in groups(t).into_iter().enumerate() {
            let hit = |n: usize| n & !g.1 == g.0;
            let col = ["var(--s0)", "var(--s1)", "var(--s2)", "var(--s3)", "var(--bad)", "var(--accent)"][i % 6];
            let side = |m: usize, f: &dyn Fn(usize) -> bool| { // runs of cells, where one may go off the edge and come back
                let on: Vec<bool> = (0..m).map(f).collect();
                let mut runs = vec![];
                let mut a = 0;
                while a < m { if on[a] { let mut b = a; while b + 1 < m && on[b + 1] { b += 1 } runs.push((a, b)); a = b + 1 } a += 1 }
                runs
            };
            let xs = side(cols.len(), &|c| (0..rows.len()).any(|r| hit(cell(c, r))));
            let ys = side(rows.len(), &|r| (0..cols.len()).any(|c| hit(cell(c, r))));
            let inset = 4.0 + (i % 4) as f64 * 3.0;
            for (a, b) in &xs { for (c, d) in &ys {
                // open towards an edge it wraps round
                let (l, r) = (if xs.len() > 1 && *a == 0 { -8.0 } else { inset }, if xs.len() > 1 && *b + 1 == cols.len() { -5.0 } else { inset });
                let (u, o) = (if ys.len() > 1 && *c == 0 { -8.0 } else { inset }, if ys.len() > 1 && *d + 1 == rows.len() { -5.0 } else { inset });
                let _ = write!(s, "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"12\" fill=\"{col}\" fill-opacity=\".13\" stroke=\"{col}\" stroke-width=\"2.2\"/>", x0 + *a as f64 * k + l, y0 + *c as f64 * k + u, (b - a + 1) as f64 * k - l - r, (d - c + 1) as f64 * k - u - o);
            } }
        }
    }
    s + "</svg>"
}

/// Everything about an expression, for the explorer.
pub fn look(text: &str, on: &[bool]) -> Value {
    let e = match read(text) { Ok(e) => e, Err(b) => return json!({"error": b}) };
    let v = vars(&e);
    let t = table(&e, &v);
    let mut set = on.to_vec();
    set.resize(v.len(), false);
    json!({
        "shown": show(&e), "vars": v, "on": set, "q": at(&e, &v, set.iter().fold(0, |a, b| a * 2 + *b as usize)),
        "circuit": circuit(&e, Some(&set)), "table": t, "simple": show(&simplest(&t, &v)),
        "map": if v.len() > 1 { map(&t, &v, true) } else { String::new() },
        "groups": groups(&t).into_iter().map(|g| show(&term(g, &v))).collect::<Vec<_>>(),
        "gates": gates(&e), "fewer": gates(&simplest(&t, &v)),
    })
}

fn random(r: &mut Rng, v: &[char], size: usize) -> L {
    if size <= 1 { let x = Var(v[r.int(0, v.len() as i64 - 1) as usize]); return if r.int(0, 3) == 0 { not(x) } else { x } }
    let a = r.int(1, size as i64 - 1) as usize;
    let (x, y) = (random(r, v, a), random(r, v, size - a));
    let e = match r.int(0, 9) { 0..=3 => and(x, y), 4..=7 => or(x, y), _ => xor(x, y) };
    if r.int(0, 4) == 0 { not(e) } else { e }
}
/// A question to try. `level` is 0 to 2.
pub fn ask(kind: &str, level: usize, seed: u64) -> Value {
    let mut r = Rng::new(seed);
    let v: Vec<char> = "ABCD".chars().take(match (kind, level) { ("map", 0) => 2, ("map", 1) => 3, ("map", _) => 4, (_, 0) => 2, _ => 3 }).collect();
    for _ in 0..4000 {
        if kind == "map" {
            let t: Vec<bool> = (0..1 << v.len()).map(|_| r.int(0, 9) < 5).collect();
            let g = groups(&t);
            // worth grouping, and using every input
            if g.is_empty() || g.len() > 1 + level.max(1) || g.iter().all(|g| g.1 == 0) || vars(&simplest(&t, &v)).len() < v.len() { continue }
            return json!({"kind": kind, "say": "Write the simplest expression for this Karnaugh map.", "show": map(&t, &v, false), "vars": v, "key": t});
        }
        let e = random(&mut r, &v, 2 + level + (kind == "simplify") as usize);
        let t = table(&e, &v);
        if vars(&e) != v || t.iter().all(|x| *x) || t.iter().all(|x| !x) { continue }
        if kind == "simplify" && letters(&e) <= letters(&shortest(kind, &t, &v)) { continue }
        return match kind {
            "table" => json!({"kind": kind, "say": "Tap each output to fill in the truth table.", "text": show(&e), "vars": v, "key": t}),
            "circuit" => json!({"kind": kind, "say": "Write the expression for this circuit.", "show": circuit(&e, None), "vars": v, "key": t, "answer": show(&e)}),
            _ => json!({"kind": kind, "say": "Simplify this as far as you can.", "text": show(&e), "vars": v, "key": t}),
        };
    }
    json!({"error": "No question could be made"})
}
/// Marks an answer: 2 for right, 1 for right but not simplest, 0 for wrong.
pub fn mark(kind: &str, key: &[bool], v: &[char], answer: &str) -> Value {
    let short = shortest(kind, key, v);
    let best = show(&short);
    let e = match read(answer) { Ok(e) => e, Err(b) => return json!({"error": b}) };
    if let Some(x) = vars(&e).iter().find(|x| !v.contains(x)) { return json!({"error": format!("There’s no {x} in this question")}) }
    let t = table(&e, v);
    if let Some(n) = (0..key.len()).find(|n| key[*n] != t[*n]) {
        let set = v.iter().enumerate().map(|(i, c)| format!("{c} = {}", n >> (v.len() - 1 - i) & 1)).collect::<Vec<_>>().join(", ");
        return json!({"mark": 0, "say": format!("Not quite. When {set}, the output should be {}, but yours gives {}.", key[n] as u8, t[n] as u8), "best": best});
    }
    let simple = kind == "circuit" || letters(&e) <= letters(&short);
    json!({"mark": if simple { 2 } else { 1 }, "say": if simple { "That’s right." } else { "Yours always gives the right output, but it can be made simpler." }, "best": best})
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn expressions_read_and_show() {
        for (a, b) in [("A and b", "A ∧ B"), ("¬(A ∧ B)", "¬(A ∧ B)"), ("A + B.C", "A ∨ (B ∧ C)"), ("(A v B) ^ ~C", "(A ∨ B) ∧ ¬C"), ("A nand B", "¬(A ∧ B)"), ("A xor B xor C", "A ⊻ B ⊻ C"), ("NOT NOT A", "¬¬A")] {
            assert_eq!(show(&read(a).unwrap()), b, "{a}");
            assert_eq!(table(&read(a).unwrap(), &['A', 'B', 'C']), table(&read(b).unwrap(), &['A', 'B', 'C']));
        }
        for bad in ["", "A B", "A ∧", "(A", "A)", "∧ B", "AB", "A ∧ B ∧ C ∧ D ∧ E", "A = B"] { assert!(read(bad).is_err(), "{bad}") }
    }
    #[test]
    fn the_simplest_form_is_found() {
        for (a, b) in [("¬(¬A ∨ B) ∨ (A ∧ B)", "A"), ("A ∨ (¬A ∧ B)", "A ∨ B"), ("A ∧ ¬A", "0"), ("A ∨ ¬A", "1"), ("(A ∧ B) ∨ (A ∧ ¬B ∧ C)", "(A ∧ B) ∨ (A ∧ C)"), ("(¬B ∧ ¬D ∧ C) ∨ (¬B ∧ ¬D ∧ ¬C)", "¬B ∧ ¬D")] {
            let e = read(a).unwrap();
            let v = vars(&e);
            assert_eq!(show(&simplest(&table(&e, &v), &v)), show(&read(b).unwrap()), "{a}");
        }
        for n in 1..65535u32 { if n % 37 == 0 { let t: Vec<bool> = (0..16).map(|i| n >> i & 1 == 1).collect(); let v = ['A', 'B', 'C', 'D']; assert_eq!(table(&simplest(&t, &v), &v), t); assert!(!map(&t, &v, true).contains("NaN")) } }
    }
    #[test]
    fn questions_can_be_answered() {
        for kind in ["table", "circuit", "simplify", "map"] { for level in 0..3 { for seed in 1..60 {
            let q = ask(kind, level, seed * 7919);
            assert!(q["error"].is_null(), "{kind} {level}");
            let key: Vec<bool> = serde_json::from_value(q["key"].clone()).unwrap();
            let v: Vec<char> = serde_json::from_value(q["vars"].clone()).unwrap();
            let best = show(&shortest(kind, &key, &v));
            assert_eq!(mark(kind, &key, &v, &best)["mark"], 2, "{kind}: {best}");
            if kind == "simplify" { assert_eq!(mark(kind, &key, &v, q["text"].as_str().unwrap())["mark"], 1, "{q}") }
            if kind == "circuit" { assert_eq!(mark(kind, &key, &v, q["answer"].as_str().unwrap())["mark"], 2) }
            assert_eq!(mark(kind, &key, &v, &format!("¬({best})"))["mark"], 0);
        } } }
        assert_eq!(look("A ∧ B", &[true, true])["q"], true);
    }
}
