//! The Little Man Computer: an assembler, and a machine that keeps every step.

use std::collections::BTreeMap;

pub struct Line { pub at: usize, pub label: String, pub code: String, pub value: i64, pub to: Option<usize> }
/// One instruction done: where it was, what it left in the accumulator, and what it changed.
pub struct Step { pub at: usize, pub acc: i64, pub store: Option<(usize, i64)>, pub out: Option<i64>, pub took: Option<i64>, pub next: usize }
pub struct Out { pub lines: Vec<Line>, pub memory: Vec<i64>, pub steps: Vec<Step>, pub asks: bool, pub bad: Option<(usize, String)>, pub names: BTreeMap<usize, String> }

const CODES: [(&str, i64); 14] = [("LDA", 500), ("STA", 300), ("STO", 300), ("ADD", 100), ("SUB", 200), ("INP", 901), ("OUT", 902), ("BRA", 600), ("BRZ", 700), ("BRP", 800), ("HLT", 0), ("COB", 0), ("DAT", -1), ("OTC", 922)];
fn code(w: &str) -> Option<i64> { CODES.iter().find(|c| c.0.eq_ignore_ascii_case(w)).map(|c| c.1) }

pub fn run(src: &str, inputs: &[i64]) -> Out {
    let mut o = Out { lines: vec![], memory: vec![0; 100], steps: vec![], asks: false, bad: None, names: BTreeMap::new() };
    let mut labels: BTreeMap<String, usize> = BTreeMap::new();
    let mut rows: Vec<(usize, String, i64, Option<String>)> = vec![];
    for (n, l) in src.lines().enumerate() {
        let n = n + 1;
        let l = l.split("//").next().unwrap_or("").split(['#', ';']).next().unwrap_or("");
        let mut w: Vec<&str> = l.split_whitespace().collect();
        if w.is_empty() { continue }
        let mut label = String::new();
        if code(w[0]).is_none() || w.len() > 1 && code(w[1]).is_some() && code(w[0]).is_none() {
            label = w.remove(0).trim_end_matches(':').to_string();
            if w.is_empty() || code(w[0]).is_none() { o.bad = Some((n, if w.is_empty() { format!("“{label}” isn’t an instruction") } else { format!("Neither “{label}” nor “{}” is an instruction", w[0]) })); return o }
            if labels.insert(label.to_lowercase(), rows.len()).is_some() { o.bad = Some((n, format!("The label {label} is used twice"))); return o }
        }
        let c = code(w[0]).unwrap_or(0);
        let name = if w[0].eq_ignore_ascii_case("STO") { "STA".into() } else if w[0].eq_ignore_ascii_case("COB") { "HLT".into() } else { w[0].to_uppercase() };
        let wants = (100..=800).contains(&c);
        if w.len() > 2 { o.bad = Some((n, "An instruction has only one operand".into())); return o }
        if wants && w.len() < 2 { o.bad = Some((n, format!("{name} needs a label or an address after it"))); return o }
        if !wants && c != -1 && w.len() > 1 { o.bad = Some((n, format!("{name} doesn’t take an operand"))); return o }
        if rows.len() >= 100 { o.bad = Some((n, "The Little Man has only 100 mailboxes".into())); return o }
        if !label.is_empty() { o.names.insert(rows.len(), label.clone()); }
        o.lines.push(Line { at: n, label, code: name, value: 0, to: None });
        rows.push((n, w[0].into(), c, w.get(1).map(|s| s.to_string())));
    }
    for (i, (n, _, c, arg)) in rows.iter().enumerate() {
        let v = match arg {
            None => 0,
            Some(a) => match (a.parse::<i64>(), labels.get(&a.to_lowercase())) {
                (Ok(v), _) if *c == -1 && (-999..=999).contains(&v) || (0..100).contains(&v) => v,
                (Ok(v), _) => { o.bad = Some((*n, if *c == -1 { format!("{v} is too big. A mailbox holds −999 to 999") } else { format!("There’s no mailbox {v}. They go from 0 to 99") })); return o }
                (_, Some(l)) => { o.lines[i].to = Some(*l); *l as i64 }
                _ => { o.bad = Some((*n, format!("There’s no label called {a}. If it’s a variable, add a line: {a} DAT"))); return o }
            },
        };
        if (100..=800).contains(c) { o.lines[i].to = Some(v as usize) }
        o.memory[i] = if *c == -1 { v } else { c + v };
        o.lines[i].value = o.memory[i];
    }
    if rows.is_empty() { return o }
    let mut m = o.memory.clone();
    let (mut pc, mut acc, mut used) = (0usize, 0i64, 0usize);
    loop {
        let line = rows.get(pc).map_or(rows.last().map_or(1, |r| r.0), |r| r.0);
        if o.steps.len() >= 5000 { o.bad = Some((line, "It has done 5000 instructions, so it was stopped. Check the loop ends".into())); break }
        if pc >= 100 { o.bad = Some((line, "It ran past the last mailbox. The program needs HLT".into())); break }
        if rows.get(pc).is_none_or(|r| r.2 == -1) { o.bad = Some((line, "It ran into data, not an instruction. Is there an HLT missing?".into())); break }
        let i = m[pc];
        let (op, a) = (i / 100, (i % 100) as usize);
        let mut s = Step { at: pc, acc, store: None, out: None, took: None, next: pc + 1 };
        match (op, i) {
            (1, _) => acc += m[a],
            (2, _) => acc -= m[a],
            (3, _) => { m[a] = acc; s.store = Some((a, acc)) }
            (5, _) => acc = m[a],
            (6, _) => s.next = a,
            (7, _) => if acc == 0 { s.next = a },
            (8, _) => if acc >= 0 { s.next = a },
            (_, 901) => { let Some(v) = inputs.get(used) else { o.asks = true; break }; used += 1; acc = *v; s.took = Some(*v) }
            (_, 902 | 922) => s.out = Some(acc),
            (_, 0) => { s.next = pc; o.steps.push(s); break }
            _ => { o.bad = Some((line, format!("Mailbox {pc} holds {i}, which isn’t an instruction"))); break }
        }
        if !(-999..=999).contains(&acc) { o.bad = Some((line, format!("The answer {acc} is too big for the accumulator, which holds −999 to 999"))); break }
        s.acc = acc;
        pc = s.next;
        o.steps.push(s);
    }
    o
}
pub fn outputs(o: &Out) -> Vec<i64> { o.steps.iter().filter_map(|s| s.out).collect() }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn programs_run() {
        let max = "INP\nSTA first\nINP\nSTA second\nSUB first\nBRP big\nLDA first\nOUT\nHLT\nbig LDA second\nOUT\nHLT\nfirst DAT\nsecond DAT";
        assert_eq!(outputs(&run(max, &[3, 8])), [8]);
        assert_eq!(outputs(&run(max, &[9, 2])), [9]);
        let r = run(max, &[3]);
        assert!(r.asks && r.steps.len() == 2);
        let count = "LDA n\nloop OUT\nSUB one\nBRP loop\nHLT\nn DAT 3\none DAT 1";
        let r = run(count, &[]);
        assert_eq!(outputs(&r), [3, 2, 1, 0]);
        assert_eq!((r.memory[0], r.memory[5], r.lines[0].to), (505, 3, Some(5)));
        for (src, line, say) in [("LDA x\nHLT", 1, "no label called x"), ("INP\nOUT", 2, "ran into data"), ("loop BRA loop", 1, "5000"), ("FOO", 1, "isn’t an instruction"), ("ADD", 1, "needs a label"), ("OUT 3", 1, "doesn’t take"), ("INP\nADD 0\nHLT", 2, "")] {
            let b = run(src, &[900]).bad.map_or((line, String::new()), |b| b);
            assert!(b.0 == line && b.1.contains(say), "{src}: {b:?}");
        }
    }
}
