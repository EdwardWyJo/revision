//! Programs to write, each checked by running it. They're kept in content/code_tasks.txt.
use super::{erl, lmc};
use crate::html::{inline, rich};
use serde_json::{Value, json};

pub struct Task { pub lang: &'static str, pub id: &'static str, pub name: &'static str, pub level: &'static str, pub brief: String, pub tests: Vec<(Vec<String>, Vec<String>)>, pub start: String, pub answer: String }

pub fn all() -> Vec<Task> {
    let mut out: Vec<Task> = vec![];
    let mut on = 0;
    for l in include_str!("../../../content/code_tasks.txt").lines() {
        if let Some(h) = l.strip_prefix("# ") {
            let p: Vec<&'static str> = h.split(" | ").collect();
            if p.len() == 4 { out.push(Task { lang: p[0], id: p[1], name: p[2], level: p[3], brief: String::new(), tests: vec![], start: String::new(), answer: String::new() }) }
            on = 0;
            continue;
        }
        let Some(t) = out.last_mut() else { continue };
        if let Some(x) = l.strip_prefix("TEST ") {
            let (a, b) = x.split_once("->").unwrap_or((x, ""));
            let cut = |s: &str, c: char| if s.trim().is_empty() { vec![] } else { s.trim().split(c).map(|s| s.trim().to_string()).collect() };
            t.tests.push((cut(a, ','), cut(b, '|')));
        } else if l == "START" { on = 1 } else if l == "ANSWER" { on = 2 } else {
            let to = match on { 0 => &mut t.brief, 1 => &mut t.start, _ => &mut t.answer };
            to.push_str(l);
            to.push('\n');
        }
    }
    for t in &mut out { for s in [&mut t.brief, &mut t.start, &mut t.answer] { *s = s.trim_end().to_string() } }
    out
}
pub fn list(lang: &str, done: &dyn Fn(&str) -> bool) -> Value {
    json!(all().iter().filter(|t| t.lang == lang).map(|t| json!({"id": t.id, "name": t.name, "level": t.level, "done": done(t.id), "line": inline(t.brief.lines().next().unwrap_or(""))})).collect::<Vec<_>>())
}
pub fn open(id: &str) -> Value {
    all().iter().find(|t| t.id == id).map_or(Value::Null, |t| json!({"id": t.id, "lang": t.lang, "name": t.name, "brief": rich(&t.brief), "start": t.start, "answer": t.answer, "example": t.tests.first().map(|x| json!({"in": x.0, "out": x.1}))}))
}
/// What a program printed, or why it stopped.
fn does(lang: &str, src: &str, inputs: &[String]) -> Result<Vec<String>, String> {
    if lang == "lmc" {
        let n: Vec<i64> = inputs.iter().filter_map(|s| s.parse().ok()).collect();
        let o = lmc::run(src, &n);
        if let Some((l, b)) = o.bad { return Err(format!("Line {l}: {b}")) }
        if o.asks { return Err("It asks for more input than it should".into()) }
        return Ok(lmc::outputs(&o).iter().map(|v| v.to_string()).collect());
    }
    let o = erl::run(src, inputs, 7);
    if let Some(b) = o.bad { return Err(format!("Line {}: {}", b.line, b.say)) }
    if o.asks.is_some() { return Err("It asks for more input than it should".into()) }
    Ok(o.lines)
}
pub fn check(id: &str, src: &str) -> Value {
    let list = all();
    let Some(t) = list.iter().find(|t| t.id == id) else { return Value::Null };
    for (n, (i, want)) in t.tests.iter().enumerate() {
        let given = if i.is_empty() { String::new() } else { format!("With the input {}, ", i.join(", then ")) };
        let cap = |s: String| { let mut c = s.chars(); c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str()) };
        match does(t.lang, src, i) {
            Err(b) => return json!({"ok": false, "passed": n, "of": t.tests.len(), "say": cap(format!("{given}it stopped. {b}."))}),
            Ok(got) if got.iter().map(|s| s.trim().to_lowercase()).ne(want.iter().map(|s| s.to_lowercase())) => return json!({"ok": false, "passed": n, "of": t.tests.len(), "say": cap(format!("{given}it should print {}, but it printed {}.", want.join(", then "), if got.is_empty() { "nothing".into() } else { got.iter().take(12).cloned().collect::<Vec<_>>().join(", then ") }))}),
            _ => {}
        }
    }
    json!({"ok": true, "passed": t.tests.len(), "of": t.tests.len(), "say": "It passes every test."})
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_answer_passes() {
        let a = all();
        let mut ids: Vec<_> = a.iter().map(|t| t.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), a.len());
        assert!(a.iter().filter(|t| t.lang == "erl").count() >= 24 && a.iter().filter(|t| t.lang == "lmc").count() >= 12);
        for t in &a {
            assert!(t.tests.len() >= if t.tests.iter().any(|x| !x.0.is_empty()) { 2 } else { 1 } && ["Easy", "Medium", "Hard"].contains(&t.level) && !t.brief.is_empty(), "{}", t.id);
            let r = check(t.id, &t.answer);
            assert!(r["ok"] == true, "{}: {r}", t.id);
            assert!(check(t.id, &t.start)["ok"] == false, "{} is already done", t.id);
            assert!(crate::tex::problems(&t.brief).is_empty());
        }
    }
}
