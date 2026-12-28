//! Runs OCR's exam reference language.
//!
//! A program that wants input it hasn't been given stops and asks. It's then run
//! again from the start with one more answer, so nothing has to be kept in between.

use crate::rng::Rng;
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;

#[derive(Clone, Debug, PartialEq)]
enum Tok { Int(i64), Real(f64), Str(String), Id(String), Op(&'static str), End }

#[derive(Debug)]
pub struct Bad { pub line: usize, pub say: String }
type Res<T> = Result<T, Bad>;
fn bad<T>(line: usize, say: impl Into<String>) -> Res<T> { Err(Bad { line, say: say.into() }) }

const OPS: [&str; 24] = ["==", "!=", "<=", ">=", "<", ">", "=", "+", "-", "*", "/", "^", "(", ")", "[", "]", ",", ".", ":", "MOD", "DIV", "AND", "OR", "NOT"];

fn lex(src: &str) -> Res<Vec<(Tok, usize)>> {
    let mut out = vec![];
    for (n, l) in src.lines().enumerate() {
        let n = n + 1;
        let c: Vec<char> = l.chars().map(|c| match c { '“' | '”' => '"', '‘' | '’' => '\'', '−' | '–' => '-', '≠' => '≠', c => c }).collect();
        let mut i = 0;
        let was = out.len();
        while i < c.len() {
            if c[i].is_whitespace() { i += 1; continue }
            if c[i] == '/' && c.get(i + 1) == Some(&'/') { break }
            if c[i].is_ascii_digit() || c[i] == '.' && c.get(i + 1).is_some_and(|d| d.is_ascii_digit()) && !matches!(out.last(), Some((Tok::Id(_) | Tok::Op(")" | "]"), _))) {
                let from = i;
                while i < c.len() && (c[i].is_ascii_digit() || c[i] == '.' && c.get(i + 1).is_some_and(|d| d.is_ascii_digit())) { i += 1 }
                let t: String = c[from..i].iter().collect();
                out.push((match t.parse::<i64>() { Ok(v) => Tok::Int(v), _ => match t.parse() { Ok(v) => Tok::Real(v), _ => return bad(n, format!("“{t}” isn’t a number")) } }, n));
                continue;
            }
            if c[i] == '"' || c[i] == '\'' {
                let q = c[i];
                let Some(e) = c[i + 1..].iter().position(|x| *x == q) else { return bad(n, "This string has no closing quotation mark") };
                out.push((Tok::Str(c[i + 1..i + 1 + e].iter().collect()), n));
                i += e + 2;
                continue;
            }
            if c[i].is_alphabetic() || c[i] == '_' {
                let from = i;
                while i < c.len() && (c[i].is_alphanumeric() || c[i] == '_') { i += 1 }
                let t: String = c[from..i].iter().collect();
                let up = t.to_uppercase();
                out.push((match OPS.iter().find(|o| **o == up) { Some(o) => Tok::Op(o), _ => Tok::Id(t) }, n));
                continue;
            }
            if c[i] == '≠' { out.push((Tok::Op("!="), n)); i += 1; continue }
            let rest: String = c[i..].iter().take(2).collect();
            let Some(o) = OPS.iter().find(|o| rest.starts_with(**o)) else { return bad(n, format!("“{}” isn’t used in the reference language", c[i])) };
            out.push((Tok::Op(o), n));
            i += o.len();
        }
        if out.len() > was { out.push((Tok::End, n)) }
    }
    Ok(out)
}

#[derive(Debug, Clone)]
enum Ex {
    Lit(Value), Var(String), List(Vec<Ex>),
    Un(&'static str, Box<Ex>), Bin(&'static str, Box<Ex>, Box<Ex>),
    At(Box<Ex>, Vec<Ex>), Dot(Box<Ex>, String), Call(Box<Ex>, Vec<Ex>), New(String, Vec<Ex>),
}
#[derive(Debug)]
enum Do {
    Set(Ex, Ex), Global(String, Ex), Const(String, Ex), Array(String, Vec<Ex>), Run(Ex),
    If(Vec<(usize, Ex, Vec<St>)>, Vec<St>),
    For(String, Ex, Ex, Ex, Vec<St>), While(Ex, Vec<St>), Until(Vec<St>, Ex, usize),
    Switch(Ex, Vec<(Ex, Vec<St>)>, Vec<St>), Return(Option<Ex>),
}
#[derive(Debug)]
struct St(usize, Do);
#[derive(Debug)]
struct Sub { name: String, args: Vec<(String, bool)>, body: Vec<St>, gives: bool, private: bool }
#[derive(Debug, Default)]
struct Class { parent: Option<String>, fields: Vec<(String, bool, usize)>, subs: HashMap<String, Rc<Sub>> }

struct Parse { t: Vec<(Tok, usize)>, i: usize, deep: usize, subs: HashMap<String, Rc<Sub>>, classes: HashMap<String, Class> }

const WORDS: [&str; 30] = ["if", "then", "else", "elseif", "endif", "for", "to", "step", "next", "while", "endwhile", "do", "until", "switch", "case", "default", "endswitch", "function", "endfunction", "procedure", "endprocedure", "return", "class", "endclass", "global", "array", "const", "new", "public", "private"];

impl Parse {
    fn peek(&self) -> &Tok { self.t.get(self.i).map_or(&Tok::End, |t| &t.0) }
    fn line(&self) -> usize { self.t.get(self.i).or(self.t.last()).map_or(1, |t| t.1) }
    fn op(&mut self, o: &str) -> bool { let y = matches!(self.peek(), Tok::Op(x) if *x == o); if y { self.i += 1 } y }
    fn word(&self) -> String { if let Tok::Id(w) = self.peek() { w.to_lowercase() } else { String::new() } }
    fn eat(&mut self, w: &str) -> bool { let y = self.word() == w; if y { self.i += 1 } y }
    fn need(&mut self, o: &str, why: &str) -> Res<()> { if self.op(o) { Ok(()) } else { bad(self.line(), why) } }
    fn end(&mut self) -> Res<()> {
        if self.i >= self.t.len() || *self.peek() == Tok::End { self.i += 1; return Ok(()) }
        let what = match self.peek() { Tok::Op("=") => "Use == to compare two values, and = to store one".into(), Tok::Id(w) => format!("“{w}” isn’t expected here"), Tok::Op(o) => format!("“{o}” isn’t expected here"), Tok::Str(s) => format!("The string “{s}” isn’t expected here"), Tok::Int(v) => format!("{v} isn’t expected here"), _ => "This line has something extra at the end".into() };
        bad(self.line(), what)
    }
    fn name(&mut self, of: &str) -> Res<String> {
        let line = self.line();
        match self.peek().clone() {
            Tok::Id(n) if WORDS.contains(&n.to_lowercase().as_str()) => bad(line, format!("“{n}” is a word of the language, so it can’t be the name of {of}")),
            Tok::Id(n) => { self.i += 1; Ok(n) }
            _ => bad(line, format!("The name of {of} is missing")),
        }
    }

    /// Statements up to one of the words given, which isn't used up.
    fn block(&mut self, until: &[&str], opened: (usize, &str)) -> Res<Vec<St>> {
        let mut out = vec![];
        loop {
            while self.i < self.t.len() && *self.peek() == Tok::End { self.i += 1 }
            if self.i >= self.t.len() {
                return if until.is_empty() { Ok(out) } else { bad(opened.0, format!("This {} is never closed. It needs {}", opened.1, until.iter().rev().find(|u| u.starts_with("end") || ["next", "until"].contains(u)).unwrap_or(&until[0]))) };
            }
            let w = self.word();
            if until.contains(&w.as_str()) { return Ok(out) }
            if let Some(s) = self.statement()? { out.push(s) }
        }
    }

    fn sub(&mut self, private: bool) -> Res<Sub> {
        let line = self.line();
        let gives = self.word() == "function";
        self.i += 1;
        let name = if self.word() == "new" { self.i += 1; "new".into() } else { self.name(if gives { "a function" } else { "a procedure" })? };
        self.need("(", "A subroutine needs brackets after its name, even with nothing in them")?;
        let mut args = vec![];
        while !self.op(")") {
            let n = self.name("a parameter")?;
            let by = if self.op(":") { let w = self.word(); self.i += 1; if w != "byref" && w != "byval" { return bad(line, "Use :byVal or :byRef after a parameter") } w == "byref" } else { false };
            args.push((n, by));
            if !self.op(",") { self.need(")", "Put a comma between parameters, and close the bracket")?; break }
        }
        self.end()?;
        let close = if gives { "endfunction" } else { "endprocedure" };
        let body = self.block(&[close], (line, if gives { "function" } else { "procedure" }))?;
        self.i += 1;
        self.end()?;
        Ok(Sub { name, args, body, gives, private })
    }

    fn statement(&mut self) -> Res<Option<St>> { self.inside(|p| p.one()) }
    fn one(&mut self) -> Res<Option<St>> {
        let line = self.line();
        let w = self.word();
        // a variable may share its name with something like "step", so check what follows
        let set = matches!(self.t.get(self.i + 1), Some((Tok::Op("=" | "." | "["), _)));
        let d = match w.as_str() {
            _ if set && !matches!(w.as_str(), "case" | "return" | "switch") => return self.plain(line).map(Some),
            "function" | "procedure" => {
                let s = self.sub(false)?;
                if self.subs.insert(s.name.clone(), Rc::new(s)).is_some() { return bad(line, "There’s already a subroutine with this name") }
                return Ok(None);
            }
            "class" => {
                self.i += 1;
                let name = self.name("a class")?;
                let mut c = Class::default();
                if self.eat("inherits") { c.parent = Some(self.name("the class it inherits from")?) }
                self.end()?;
                loop {
                    while self.i < self.t.len() && *self.peek() == Tok::End { self.i += 1 }
                    if self.i >= self.t.len() { return bad(line, "This class is never closed. It needs endclass") }
                    if self.eat("endclass") { self.end()?; break }
                    let private = self.word() == "private";
                    if private || self.word() == "public" { self.i += 1 }
                    if matches!(self.word().as_str(), "function" | "procedure") {
                        let s = self.sub(private)?;
                        c.subs.insert(s.name.clone(), Rc::new(s));
                    } else {
                        loop {
                            let l = self.line();
                            let n = self.name("an attribute")?;
                            c.fields.push((n, private, l));
                            if !self.op(",") { break }
                        }
                        self.end()?;
                    }
                }
                self.classes.insert(name, c);
                return Ok(None);
            }
            "if" => {
                let mut arms = vec![];
                let mut other = vec![];
                self.i += 1;
                let mut at = line;
                loop {
                    let c = self.ex()?;
                    if !self.eat("then") { return if matches!(self.peek(), Tok::Op("=")) { bad(at, "Use == to compare two values, and = to store one") } else { bad(at, "This needs “then” at the end") } }
                    self.end()?;
                    arms.push((at, c, self.block(&["elseif", "else", "endif"], (line, "if"))?));
                    at = self.line();
                    if self.eat("elseif") { continue }
                    if self.eat("else") {
                        if self.word() == "if" { return bad(at, "Write elseif as one word") }
                        self.end()?;
                        other = self.block(&["endif"], (line, "if"))?;
                    }
                    self.i += 1;
                    break;
                }
                Do::If(arms, other)
            }
            "for" => {
                self.i += 1;
                let v = self.name("the loop’s variable")?;
                self.need("=", "A for loop starts like this: for i = 0 to 9")?;
                let a = self.ex()?;
                if !self.eat("to") { return bad(line, "A for loop needs “to”, like this: for i = 0 to 9") }
                let b = self.ex()?;
                let by = if self.eat("step") { self.ex()? } else { Ex::Lit(Value::Int(1)) };
                self.end()?;
                let body = self.block(&["next"], (line, "for loop"))?;
                let at = self.line();
                self.i += 1;
                if *self.peek() != Tok::End { let n = self.name("the loop’s variable")?; if n != v { return bad(at, format!("This closes the loop for {n}, but the loop that’s open is for {v}")) } }
                Do::For(v, a, b, by, body)
            }
            "while" => {
                self.i += 1;
                let c = self.ex()?;
                self.end()?;
                let body = self.block(&["endwhile"], (line, "while loop"))?;
                self.i += 1;
                Do::While(c, body)
            }
            "do" => {
                self.i += 1;
                self.end()?;
                let body = self.block(&["until"], (line, "do loop"))?;
                let at = self.line();
                self.i += 1;
                Do::Until(body, self.ex()?, at)
            }
            "switch" => {
                self.i += 1;
                let v = self.ex()?;
                self.op(":");
                self.end()?;
                self.block(&["case", "default", "endswitch"], (line, "switch"))?;
                let (mut arms, mut other) = (vec![], vec![]);
                loop {
                    if self.eat("case") { let c = self.ex()?; self.need(":", "A case ends with a colon")?; if *self.peek() == Tok::End { self.end()? } arms.push((c, self.block(&["case", "default", "endswitch"], (line, "switch"))?)); }
                    else if self.eat("default") { self.need(":", "default ends with a colon")?; if *self.peek() == Tok::End { self.end()? } other = self.block(&["case", "default", "endswitch"], (line, "switch"))?; }
                    else { self.i += 1; break }
                }
                Do::Switch(v, arms, other)
            }
            "return" => { self.i += 1; Do::Return(if *self.peek() == Tok::End { None } else { Some(self.ex()?) }) }
            "global" | "const" => {
                self.i += 1;
                let n = self.name(if w == "global" { "the global variable" } else { "the constant" })?;
                self.need("=", "Give it a value, like this: global total = 0")?;
                if w == "global" { Do::Global(n, self.ex()?) } else { Do::Const(n, self.ex()?) }
            }
            "array" => {
                self.i += 1;
                let n = self.name("the array")?;
                if self.op("=") { Do::Set(Ex::Var(n), self.ex()?) }
                else {
                    self.need("[", "Give the array’s size, like this: array names[5]")?;
                    let d = self.list("]")?;
                    if self.op("=") { Do::Set(Ex::Var(n), self.ex()?) } else { Do::Array(n, d) }
                }
            }
            w if ["then", "else", "elseif", "endif", "next", "endwhile", "until", "case", "default", "endswitch", "endfunction", "endprocedure", "endclass"].contains(&w) => return bad(line, format!("There’s nothing open for this “{w}” to go with")),
            _ => return self.plain(line).map(Some),
        };
        self.end()?;
        Ok(Some(St(line, d)))
    }

    fn plain(&mut self, line: usize) -> Res<St> {
        let e = self.post()?;
        let d = if self.op("=") {
            if !matches!(e, Ex::Var(_) | Ex::At(..) | Ex::Dot(..)) { return bad(line, "Only a variable can be on the left of =") }
            Do::Set(e, self.ex()?)
        } else if matches!(e, Ex::Call(..)) { Do::Run(e) } else {
            return bad(line, match (&e, self.peek()) {
                (Ex::Var(n), _) if n.eq_ignore_ascii_case("print") || n.eq_ignore_ascii_case("input") => format!("{n} needs brackets, like this: {n}(\"Hello\")"),
                (_, Tok::Op("==")) => "Use = to store a value, and == only to compare".into(),
                _ => "This line doesn’t do anything. To store a value, use =".into(),
            });
        };
        self.end()?;
        Ok(St(line, d))
    }

    fn list(&mut self, close: &str) -> Res<Vec<Ex>> {
        let mut v = vec![];
        if self.op(close) { return Ok(v) }
        loop {
            while close == "]" && *self.peek() == Tok::End && self.i < self.t.len() { self.i += 1 }
            v.push(self.ex()?);
            while close == "]" && *self.peek() == Tok::End && self.i < self.t.len() { self.i += 1 }
            if self.op(",") { continue }
            return if self.op(close) { Ok(v) } else { bad(self.line(), format!("There’s a “{close}” missing")) };
        }
    }
    /// Goes one level further in, up to a limit no real program meets.
    fn inside<T>(&mut self, f: impl FnOnce(&mut Self) -> Res<T>) -> Res<T> {
        self.deep += 1;
        if self.deep > 40 { return bad(self.line(), "Too many things are inside each other here") }
        let r = f(self);
        self.deep -= 1;
        r
    }
    fn ex(&mut self) -> Res<Ex> { self.inside(|p| p.bin(0)) }
    fn bin(&mut self, level: usize) -> Res<Ex> {
        const LEVELS: [&[&str]; 6] = [&["OR"], &["AND"], &["==", "!=", "<=", ">=", "<", ">"], &["+", "-"], &["*", "/", "MOD", "DIV"], &["^"]];
        if level == 2 && self.op("NOT") { return Ok(Ex::Un("NOT", Box::new(self.inside(|p| p.bin(2))?))) }
        if level == 5 && self.op("-") { return Ok(Ex::Un("-", Box::new(self.inside(|p| p.bin(5))?))) }
        let mut a = if level == 5 { self.post()? } else { self.bin(level + 1)? };
        while let Tok::Op(o) = self.peek().clone() {
            if !LEVELS[level].contains(&o) { break }
            self.i += 1;
            // powers group from the right, and may be negative
            let b = if level == 5 { self.inside(|p| p.bin(5))? } else { self.bin(level + 1)? };
            a = Ex::Bin(o, Box::new(a), Box::new(b));
        }
        Ok(a)
    }
    fn post(&mut self) -> Res<Ex> {
        let mut e = self.atom()?;
        loop {
            if self.op("(") { e = Ex::Call(Box::new(e), self.list(")")?) }
            else if self.op("[") { let v = self.list("]")?; e = Ex::At(Box::new(e), v) }
            else if self.op(".") {
                let Tok::Id(n) = self.peek().clone() else { return bad(self.line(), "There should be a name after the dot") };
                self.i += 1;
                e = Ex::Dot(Box::new(e), n);
            } else { return Ok(e) }
        }
    }
    fn atom(&mut self) -> Res<Ex> {
        let line = self.line();
        let t = self.peek().clone();
        self.i += 1;
        Ok(match t {
            Tok::Int(v) => Ex::Lit(Value::Int(v)),
            Tok::Real(v) => Ex::Lit(Value::Real(v)),
            Tok::Str(s) => Ex::Lit(Value::Str(s.into())),
            Tok::Op("(") => { let e = self.ex()?; self.need(")", "There’s a “)” missing")?; e }
            Tok::Op("[") => Ex::List(self.list("]")?),
            Tok::Op("NOT") => Ex::Un("NOT", Box::new(self.inside(|p| p.bin(2))?)),
            Tok::Op("-") => Ex::Un("-", Box::new(self.inside(|p| p.bin(5))?)),
            Tok::Id(w) => match w.to_lowercase().as_str() {
                "true" => Ex::Lit(Value::Bool(true)),
                "false" => Ex::Lit(Value::Bool(false)),
                "null" => Ex::Lit(Value::Null),
                "new" => { let n = self.name("a class")?; self.need("(", "Put brackets after the class’s name")?; Ex::New(n, self.list(")")?) }
                l if WORDS.contains(&l) => return bad(line, format!("“{w}” isn’t expected here")),
                _ => Ex::Var(w),
            },
            Tok::End => return bad(line, "This line stops too soon"),
            Tok::Op(o) => return bad(line, format!("“{o}” isn’t expected here")),
        })
    }
}

type Slot = Rc<RefCell<Value>>;
#[derive(Clone, Debug)]
pub enum Value { Null, Int(i64), Real(f64), Bool(bool), Str(Rc<str>), Arr(Rc<RefCell<Vec<Value>>>), Obj(Rc<Obj>), File(Rc<File>) }
#[derive(Debug)]
pub struct Obj { class: String, fields: BTreeMap<String, (Slot, bool)> }
#[derive(Debug)]
pub struct File { name: String, at: Cell<usize>, writes: bool, open: Cell<bool> }

fn real(x: f64) -> String {
    if x == x.trunc() && x.abs() < 1e15 { return format!("{}", x as i64) }
    let t = format!("{x:.10}");
    t.trim_end_matches('0').trim_end_matches('.').into()
}
impl Value {
    fn show(&self) -> String {
        match self {
            Value::Null => "null".into(),
            Value::Int(i) => i.to_string(),
            Value::Real(x) => real(*x),
            Value::Bool(b) => if *b { "True" } else { "False" }.into(),
            Value::Str(s) => s.to_string(),
            Value::Arr(a) => format!("[{}]", a.borrow().iter().map(|v| if let Value::Str(s) = v { format!("\"{s}\"") } else { v.show() }).collect::<Vec<_>>().join(", ")),
            Value::Obj(o) => format!("a {}", o.class),
            Value::File(f) => f.name.clone(),
        }
    }
    fn kind(&self) -> &'static str {
        match self { Value::Null => "nothing", Value::Int(_) => "an integer", Value::Real(_) => "a real number", Value::Bool(_) => "a Boolean", Value::Str(_) => "a string", Value::Arr(_) => "an array", Value::Obj(_) => "an object", Value::File(_) => "a file" }
    }
    fn num(&self) -> Option<f64> { match self { Value::Int(i) => Some(*i as f64), Value::Real(x) => Some(*x), _ => None } }
    /// A copy that shares nothing, for passing an array by value.
    fn copy(&self) -> Value { if let Value::Arr(a) = self { Value::Arr(Rc::new(RefCell::new(a.borrow().iter().map(|v| v.copy()).collect()))) } else { self.clone() } }
    /// How many arrays deep it goes.
    fn levels(&self) -> usize { if let Value::Arr(a) = self { 1 + a.borrow().iter().map(|v| v.levels()).max().unwrap_or(0) } else { 0 } }
    fn same(&self, o: &Value) -> bool {
        match (self, o) {
            (Value::Str(a), Value::Str(b)) => a == b,
            (Value::Bool(a), Value::Bool(b)) => a == b,
            (Value::Null, Value::Null) => true,
            (Value::Arr(a), Value::Arr(b)) => a.borrow().len() == b.borrow().len() && a.borrow().iter().zip(b.borrow().iter()).all(|(x, y)| x.same(y)),
            (Value::Obj(a), Value::Obj(b)) => Rc::ptr_eq(a, b),
            _ => self.num().is_some() && self.num() == o.num(),
        }
    }
}

/// One line of a trace table: the line run, what changed, and what was printed.
pub struct Step { pub line: usize, pub set: Vec<(String, String)>, pub out: Option<String> }
pub struct Out { pub lines: Vec<String>, pub asks: Option<String>, pub bad: Option<Bad>, pub trace: Vec<Step>, pub files: BTreeMap<String, Vec<String>> }

enum Stop { Bad(Bad), Ask(String) }
impl From<Bad> for Stop { fn from(b: Bad) -> Stop { Stop::Bad(b) } }
type Go<T> = Result<T, Stop>;
fn fail<T>(line: usize, say: impl Into<String>) -> Go<T> { Err(Stop::Bad(Bad { line, say: say.into() })) }

#[derive(Default)]
struct Frame { vars: HashMap<String, Slot>, me: Option<(Rc<Obj>, String)>, main: bool }

struct Run<'a> {
    subs: HashMap<String, Rc<Sub>>, classes: HashMap<String, Class>,
    main: HashMap<String, Slot>, globals: HashMap<String, Slot>, consts: Vec<String>,
    inputs: &'a [String], used: usize, out: Vec<String>, trace: Vec<Step>, files: BTreeMap<String, Vec<String>>,
    steps: usize, depth: usize, line: usize, rng: Rng,
}

const STEPS: usize = 400_000;
enum Flow { On, Back(Value) }

impl Run<'_> {
    fn note(&mut self, name: &str, v: &Value) {
        if self.trace.len() < 400 {
            let (n, v) = (name.to_string(), v.show());
            let line = self.line;
            match self.trace.last_mut() { Some(t) if t.line == line && t.out.is_none() && !t.set.iter().any(|s| s.0 == n) => t.set.push((n, v)), _ => self.trace.push(Step { line, set: vec![(n, v)], out: None }) }
        }
    }
    fn say(&mut self, t: String) -> Go<()> {
        if self.out.len() >= 2000 { return fail(self.line, "It has printed 2000 lines, so it was stopped. Check the loop ends") }
        if self.trace.len() < 400 { self.trace.push(Step { line: self.line, set: vec![], out: Some(t.clone()) }) }
        self.out.push(t);
        Ok(())
    }
    fn slot(&self, f: &Frame, n: &str) -> Option<Slot> {
        f.vars.get(n).or_else(|| f.me.as_ref().and_then(|(o, _)| o.fields.get(n).map(|x| &x.0))).or_else(|| self.globals.get(n)).or_else(|| self.main.get(n)).cloned()
    }
    fn block(&mut self, b: &[St], f: &mut Frame) -> Go<Flow> {
        for s in b { if let Flow::Back(v) = self.one(s, f)? { return Ok(Flow::Back(v)) } }
        Ok(Flow::On)
    }
    fn test(&mut self, e: &Ex, f: &mut Frame, line: usize) -> Go<bool> {
        match self.ev(e, f)? { Value::Bool(b) => Ok(b), v => fail(line, format!("This needs to be true or false, but it’s {}", v.kind())) }
    }
    fn tick(&mut self, line: usize) -> Go<()> {
        self.line = line;
        self.steps += 1;
        if self.steps > STEPS { return fail(line, "It ran for too long, so it was stopped. Check that every loop ends") }
        Ok(())
    }
    fn put(&mut self, f: &mut Frame, n: &str, v: Value) -> Go<()> {
        if self.consts.iter().any(|c| c == n) { return fail(self.line, format!("{n} is a constant, so it can’t change")) }
        self.note(n, &v);
        // main program variables can be read in a subroutine, but only globals can be changed there
        let own = f.vars.get(n).or_else(|| f.me.as_ref().and_then(|(o, _)| o.fields.get(n).map(|x| &x.0))).or_else(|| self.globals.get(n));
        if let Some(s) = own { *s.borrow_mut() = v; return Ok(()) }
        if f.main { if let Some(s) = self.main.get(n) { *s.borrow_mut() = v; return Ok(()) } self.main.insert(n.into(), Rc::new(RefCell::new(v))); } else { f.vars.insert(n.into(), Rc::new(RefCell::new(v))); }
        Ok(())
    }
    fn index(&mut self, a: &Value, at: &[Value]) -> Go<(Rc<RefCell<Vec<Value>>>, usize)> {
        let line = self.line;
        let Value::Arr(arr) = a else { return fail(line, format!("This is {}, not an array, so it has no positions", a.kind())) };
        let i = match &at[0] { Value::Int(i) => *i, Value::Real(x) if *x == x.trunc() => *x as i64, v => return fail(line, format!("A position in an array must be an integer, but this is {}", v.kind())) };
        let n = arr.borrow().len();
        if i < 0 || i as usize >= n { return fail(line, format!("Position {i} is outside the array. It has {n} item{}, numbered from 0 to {}", if n == 1 { "" } else { "s" }, n as i64 - 1)) }
        if at.len() == 1 { return Ok((arr.clone(), i as usize)) }
        let inner = arr.borrow()[i as usize].clone();
        self.index(&inner, &at[1..])
    }
    fn one(&mut self, s: &St, f: &mut Frame) -> Go<Flow> {
        self.tick(s.0)?;
        match &s.1 {
            Do::Set(to, e) => {
                let v = self.ev(e, f)?;
                self.line = s.0;
                match to {
                    Ex::Var(n) => self.put(f, n, v)?,
                    Ex::At(a, i) => {
                        let arr = self.ev(a, f)?;
                        let at = i.iter().map(|x| self.ev(x, f)).collect::<Go<Vec<_>>>()?;
                        if at.is_empty() { return fail(s.0, "Say which position, like this: names[0]") }
                        let v = v.copy();
                        if v.levels() + at.len() > 4 { return fail(s.0, "An array can go four levels deep here, and no further") }
                        let (arr, i) = self.index(&arr, &at)?;
                        self.note(&format!("{}[{}]", name_of(a), at.iter().map(|v| v.show()).collect::<Vec<_>>().join(", ")), &v);
                        arr.borrow_mut()[i] = v;
                    }
                    Ex::Dot(o, n) => {
                        let Value::Obj(o) = self.ev(o, f)? else { return fail(s.0, format!("Only an object has attributes like .{n}")) };
                        let Some((slot, private)) = o.fields.get(n) else { return fail(s.0, format!("{} has no attribute called {n}", o.class)) };
                        if *private && f.me.is_none() { return fail(s.0, format!("{n} is private. Change it with one of the class’s own methods")) }
                        self.note(n, &v);
                        *slot.borrow_mut() = v;
                    }
                    _ => {}
                }
            }
            Do::Global(n, e) => { let v = self.ev(e, f)?; self.note(n, &v); self.main.remove(n); self.globals.insert(n.clone(), Rc::new(RefCell::new(v))); }
            Do::Const(n, e) => { let v = self.ev(e, f)?; self.note(n, &v); self.globals.insert(n.clone(), Rc::new(RefCell::new(v))); self.consts.push(n.clone()); }
            Do::Array(n, d) => {
                let mut dims = vec![];
                for x in d { match self.ev(x, f)? { Value::Int(i) if (1..=10_000).contains(&i) => dims.push(i as usize), _ => return fail(s.0, "An array’s size must be a whole number, 1 or more") } }
                if dims.is_empty() || dims.iter().product::<usize>() > 100_000 { return fail(s.0, "That isn’t a sensible size for an array") }
                fn make(d: &[usize]) -> Value { if d.is_empty() { Value::Null } else { Value::Arr(Rc::new(RefCell::new((0..d[0]).map(|_| make(&d[1..])).collect()))) } }
                // no note: an empty array isn't a value for a trace table
                let slot = Rc::new(RefCell::new(make(&dims)));
                if f.main { self.main.insert(n.clone(), slot); } else { f.vars.insert(n.clone(), slot); }
            }
            Do::Run(e) => { if let Ex::Call(c, a) = e { self.call(c, a, f, false)?; } }
            Do::If(arms, other) => {
                for (l, c, b) in arms { self.tick(*l)?; if self.test(c, f, *l)? { return self.block(b, f) } }
                return self.block(other, f);
            }
            Do::For(v, a, b, by, body) => {
                let (a, b, by) = (self.ev(a, f)?, self.ev(b, f)?, self.ev(by, f)?);
                let (Some(x), Some(y), Some(k)) = (a.num(), b.num(), by.num()) else { return fail(s.0, "A for loop counts with numbers") };
                if k == 0.0 { return fail(s.0, "A step of 0 would never end") }
                let whole = matches!((&a, &by), (Value::Int(_), Value::Int(_)));
                let mut n = 0.0;
                loop {
                    let now = x + n * k;
                    if k > 0.0 && now > y + 1e-9 || k < 0.0 && now < y - 1e-9 { break }
                    self.tick(s.0)?;
                    self.put(f, v, if whole { Value::Int(now as i64) } else { Value::Real(now) })?;
                    if let Flow::Back(r) = self.block(body, f)? { return Ok(Flow::Back(r)) }
                    n += 1.0;
                }
            }
            Do::While(c, body) => loop {
                self.tick(s.0)?;
                if !self.test(c, f, s.0)? { break }
                if let Flow::Back(r) = self.block(body, f)? { return Ok(Flow::Back(r)) }
            },
            Do::Until(body, c, l) => loop {
                if let Flow::Back(r) = self.block(body, f)? { return Ok(Flow::Back(r)) }
                self.tick(*l)?;
                if self.test(c, f, *l)? { break }
            },
            Do::Switch(v, arms, other) => {
                let v = self.ev(v, f)?;
                for (c, b) in arms { if self.ev(c, f)?.same(&v) { return self.block(b, f) } }
                return self.block(other, f);
            }
            Do::Return(e) => {
                if f.main { return fail(s.0, "return only belongs inside a function") }
                return Ok(Flow::Back(match e { Some(e) => self.ev(e, f)?, _ => Value::Null }));
            }
        }
        Ok(Flow::On)
    }

    fn ev(&mut self, e: &Ex, f: &mut Frame) -> Go<Value> {
        let line = self.line;
        Ok(match e {
            Ex::Lit(v) => v.clone(),
            Ex::Var(n) => match self.slot(f, n) {
                Some(s) => s.borrow().clone(),
                _ => {
                    let near = self.main.keys().chain(self.globals.keys()).chain(f.vars.keys()).find(|k| k.eq_ignore_ascii_case(n));
                    return fail(line, match near { Some(k) => format!("There’s no variable called {n}. Did you mean {k}? Capital letters matter"), _ if self.subs.contains_key(n) => format!("{n} is a subroutine, so it needs brackets"), _ => format!("{n} hasn’t been given a value yet") });
                }
            },
            Ex::List(v) => { let a = Value::Arr(Rc::new(RefCell::new(v.iter().map(|x| self.ev(x, f)).collect::<Go<Vec<_>>>()?))); if a.levels() > 4 { return fail(line, "An array can go four levels deep here, and no further") } a }
            Ex::Un("NOT", a) => match self.ev(a, f)? { Value::Bool(b) => Value::Bool(!b), v => return fail(line, format!("NOT works on true or false, not {}", v.kind())) },
            Ex::Un(_, a) => match self.ev(a, f)? { Value::Int(i) => Value::Int(-i), Value::Real(x) => Value::Real(-x), v => return fail(line, format!("You can’t make {} negative", v.kind())) },
            Ex::Bin(o @ ("AND" | "OR"), a, b) => {
                let x = match self.ev(a, f)? { Value::Bool(b) => b, v => return fail(line, format!("{o} joins two things that are true or false, but the left one is {}", v.kind())) };
                if x == (*o == "OR") { return Ok(Value::Bool(x)) }
                match self.ev(b, f)? { Value::Bool(b) => Value::Bool(b), v => return fail(line, format!("{o} joins two things that are true or false, but the right one is {}. Write the whole comparison each time, like x == 1 {o} x == 2", v.kind())) }
            }
            Ex::Bin(o, a, b) => { let (a, b) = (self.ev(a, f)?, self.ev(b, f)?); self.sum(o, a, b)? }
            Ex::At(a, i) => {
                let a = self.ev(a, f)?;
                let at = i.iter().map(|x| self.ev(x, f)).collect::<Go<Vec<_>>>()?;
                if at.is_empty() { return fail(line, "Say which position, like this: names[0]") }
                if let (Value::Str(s), Value::Int(i)) = (&a, &at[0]) { return match s.chars().nth((*i).max(0) as usize).filter(|_| *i >= 0) { Some(c) => Ok(Value::Str(c.to_string().into())), _ => fail(line, format!("Position {i} is outside the string")) } }
                let (arr, i) = self.index(&a, &at)?;
                let v = arr.borrow()[i].clone();
                v
            }
            Ex::Dot(a, n) => match self.ev(a, f)? {
                Value::Str(s) if n == "length" => Value::Int(s.chars().count() as i64),
                Value::Str(s) if n == "upper" => Value::Str(s.to_uppercase().into()),
                Value::Str(s) if n == "lower" => Value::Str(s.to_lowercase().into()),
                Value::Arr(a) if n == "length" => Value::Int(a.borrow().len() as i64),
                Value::Obj(o) => match o.fields.get(n) {
                    Some((_, true)) if f.me.is_none() => return fail(line, format!("{n} is private. Use one of the class’s own methods to get it")),
                    Some((s, _)) => s.borrow().clone(),
                    _ => return fail(line, format!("{} has no attribute called {n}. If it’s a method, it needs brackets", o.class)),
                },
                v => return fail(line, format!("{} doesn’t have .{n}", v.kind())),
            },
            Ex::Call(c, a) => self.call(c, a, f, true)?,
            Ex::New(n, a) => {
                let (mut fields, mut at, mut seen) = (BTreeMap::new(), Some(n.clone()), 0);
                while let Some(k) = at {
                    let Some(c) = self.classes.get(&k) else { return fail(line, format!("There’s no class called {k}")) };
                    for (x, p, _) in &c.fields { fields.entry(x.clone()).or_insert((Rc::new(RefCell::new(Value::Null)), *p)); }
                    at = c.parent.clone();
                    seen += 1;
                    if seen > 50 { return fail(line, "These classes inherit from each other in a circle") }
                }
                self.steps += 200; // so that a loop can't make them without end
                let o = Rc::new(Obj { class: n.clone(), fields });
                if self.method(n, "new").is_some() || !a.is_empty() { self.send(&o, n, "new", a, f, false)?; }
                Value::Obj(o)
            }
        })
    }

    fn sum(&self, o: &str, a: Value, b: Value) -> Go<Value> {
        let line = self.line;
        if o == "==" || o == "!=" {
            if a.num().is_some() && matches!(b, Value::Str(_)) || b.num().is_some() && matches!(a, Value::Str(_)) { return fail(line, "This compares a number with a string, so they can never match. Use int() or str() first") }
            return Ok(Value::Bool(a.same(&b) == (o == "==")));
        }
        if let (Value::Str(x), Value::Str(y)) = (&a, &b) {
            return Ok(match o { "+" if x.len() + y.len() > 20_000 => return fail(line, "This string has grown too long, so it was stopped"), "+" => Value::Str(format!("{x}{y}").into()), "<" => Value::Bool(x < y), ">" => Value::Bool(x > y), "<=" => Value::Bool(x <= y), ">=" => Value::Bool(x >= y), _ => return fail(line, format!("You can’t use {o} on two strings. Use int() or float() to turn them into numbers")) });
        }
        let (Some(x), Some(y)) = (a.num(), b.num()) else {
            let has = |f: fn(&Value) -> bool| f(&a) || f(&b);
            return fail(line, if o == "+" && has(|v| matches!(v, Value::Str(_))) && has(|v| v.num().is_some()) { "You can’t join a string and a number. Use str() on the number first".into() } else if has(|v| matches!(v, Value::Str(_))) && has(|v| v.num().is_some()) { "One of these is a string. Input is always a string, so use int() or float() on it".into() } else { format!("You can’t use {o} with {} and {}", a.kind(), b.kind()) });
        };
        let ints = if let (Value::Int(x), Value::Int(y)) = (&a, &b) { Some((*x, *y)) } else { None };
        let give = |i: Option<i64>, r: f64| i.map_or(Value::Real(r), Value::Int);
        Ok(match o {
            "+" => give(ints.and_then(|(x, y)| x.checked_add(y)), x + y),
            "-" => give(ints.and_then(|(x, y)| x.checked_sub(y)), x - y),
            "*" => give(ints.and_then(|(x, y)| x.checked_mul(y)), x * y),
            "/" | "MOD" | "DIV" if y == 0.0 => return fail(line, "You can’t divide by zero"),
            "/" => Value::Real(x / y),
            "MOD" => give(ints.and_then(|(x, y)| x.checked_rem_euclid(y)), x.rem_euclid(y)),
            "DIV" => { let q = (x / y).floor(); Value::Int(q as i64) }
            "^" => give(ints.filter(|(_, y)| (0..64).contains(y)).and_then(|(x, y)| x.checked_pow(y as u32)), x.powf(y)),
            "<" => Value::Bool(x < y), ">" => Value::Bool(x > y), "<=" => Value::Bool(x <= y), _ => Value::Bool(x >= y),
        })
    }

    /// The class a method belongs to, looking up through what it inherits from.
    fn method(&self, class: &str, n: &str) -> Option<(String, Rc<Sub>)> {
        let mut at = Some(class.to_string());
        for _ in 0..50 { let k = at?; let c = self.classes.get(&k)?; if let Some(s) = c.subs.get(n) { return Some((k, s.clone())) } at = c.parent.clone(); }
        None
    }
    fn send(&mut self, o: &Rc<Obj>, class: &str, n: &str, a: &[Ex], f: &mut Frame, want: bool) -> Go<Value> {
        let line = self.line;
        let Some((k, s)) = self.method(class, n) else { return fail(line, format!("{} has no method called {n}", o.class)) };
        if s.private && f.me.is_none() { return fail(line, format!("{n} is private, so it can only be used inside the class")) }
        self.enter(&s, a, f, Some((o.clone(), k)), want)
    }
    fn enter(&mut self, s: &Rc<Sub>, a: &[Ex], f: &mut Frame, me: Option<(Rc<Obj>, String)>, want: bool) -> Go<Value> {
        let line = self.line;
        if a.len() != s.args.len() { return fail(line, format!("{} takes {} value{}, but it was given {}", s.name, s.args.len(), if s.args.len() == 1 { "" } else { "s" }, a.len())) }
        if want && !s.gives { return fail(line, format!("{} is a procedure, so it doesn’t give a value back. Use a function", s.name)) }
        if self.depth > 180 { return fail(line, "It called itself too many times. Check the base case is reached") }
        let mut g = Frame { me, ..Default::default() };
        for (x, (n, by)) in a.iter().zip(&s.args) {
            let slot = if *by {
                let Ex::Var(v) = x else { return fail(line, format!("{n} is passed by reference, so it needs a variable")) };
                match self.slot(f, v) { Some(s) => s, _ => return fail(line, format!("{v} hasn’t been given a value yet")) }
            } else { Rc::new(RefCell::new(self.ev(x, f)?.copy())) };
            let v = slot.borrow().clone();
            self.note(n, &v);
            g.vars.insert(n.clone(), slot);
        }
        self.depth += 1;
        let r = self.block(&s.body, &mut g)?;
        self.depth -= 1;
        self.line = line;
        match r { Flow::Back(v) => Ok(v), _ if want => fail(line, format!("{} finished without returning anything", s.name)), _ => Ok(Value::Null) }
    }

    fn call(&mut self, c: &Ex, a: &[Ex], f: &mut Frame, want: bool) -> Go<Value> {
        let line = self.line;
        if let Ex::Dot(o, n) = c {
            if let Ex::Var(s) = &**o { if s == "super" {
                let Some((me, k)) = f.me.clone() else { return fail(line, "super only works inside a class") };
                let Some(p) = self.classes.get(&k).and_then(|c| c.parent.clone()) else { return fail(line, format!("{k} doesn’t inherit from anything")) };
                return self.send(&me, &p, n, a, f, want);
            } }
            let on = self.ev(o, f)?;
            if let Value::Obj(o) = &on { return self.send(o, &o.class.clone(), n, a, f, want) }
            let v = a.iter().map(|x| self.ev(x, f)).collect::<Go<Vec<_>>>()?;
            return self.on(&on, n, &v);
        }
        let Ex::Var(n) = c else { return fail(line, "This isn’t something that can be called") };
        if let Some(me) = f.me.clone() { if let Some((k, s)) = self.method(&me.0.class, n) { return self.enter(&s, a, f, Some((me.0, k)), want) } }
        if let Some(s) = self.subs.get(n).cloned() { return self.enter(&s, a, f, None, want) }
        let v = a.iter().map(|x| self.ev(x, f)).collect::<Go<Vec<_>>>()?;
        self.line = line;
        self.built(n, &v)
    }

    fn built(&mut self, n: &str, v: &[Value]) -> Go<Value> {
        let line = self.line;
        let str_ = |s: String| Value::Str(s.into());
        Ok(match (n.to_lowercase().as_str(), v) {
            ("print", v) => { self.say(v.iter().map(|x| x.show()).collect::<Vec<_>>().join(" "))?; Value::Null }
            ("input", v) => {
                let Some(t) = self.inputs.get(self.used) else { return Err(Stop::Ask(v.first().map_or(String::new(), |v| v.show()))) };
                self.used += 1;
                str_(t.clone())
            }
            ("str" | "string", [x]) => str_(x.show()),
            ("int" | "integer", [x]) => match x { Value::Int(_) => x.clone(), Value::Real(r) => Value::Int(r.trunc() as i64), Value::Str(s) => match s.trim().parse() { Ok(i) => Value::Int(i), _ => return fail(line, format!("“{s}” can’t be turned into an integer")) }, _ => return fail(line, format!("You can’t turn {} into an integer", x.kind())) },
            ("float" | "real", [x]) => match x { Value::Str(s) => match s.trim().parse::<f64>() { Ok(r) if r.is_finite() => Value::Real(r), _ => return fail(line, format!("“{s}” can’t be turned into a real number")) }, _ => match x.num() { Some(r) => Value::Real(r), _ => return fail(line, format!("You can’t turn {} into a real number", x.kind())) } },
            ("bool" | "boolean", [Value::Str(s)]) => Value::Bool(s.eq_ignore_ascii_case("true")),
            ("asc", [Value::Str(s)]) if !s.is_empty() => Value::Int(s.chars().next().map_or(0, |c| c as i64)),
            ("chr", [Value::Int(i)]) => str_(char::from_u32(*i as u32).unwrap_or('?').to_string()),
            ("random", [Value::Int(a), Value::Int(b)]) if a <= b => Value::Int(self.rng.int(*a, *b)),
            ("random", [a, b]) if a.num().is_some() && b.num().is_some() => { let (a, b) = (a.num().unwrap_or(0.0), b.num().unwrap_or(0.0)); Value::Real(a + (b - a) * self.rng.int(0, 1_000_000) as f64 / 1e6) }
            ("round", [x]) if x.num().is_some() => Value::Int(x.num().unwrap_or(0.0).round() as i64),
            ("round", [x, Value::Int(d)]) if x.num().is_some() => { let k = 10f64.powi((*d).clamp(0, 10) as i32); Value::Real((x.num().unwrap_or(0.0) * k).round() / k) }
            ("sqrt", [x]) if x.num().is_some_and(|x| x >= 0.0) => Value::Real(x.num().unwrap_or(0.0).sqrt()),
            ("newfile", [Value::Str(s)]) => { self.files.insert(s.to_string(), vec![]); Value::Null }
            ("openread" | "openwrite" | "open", [Value::Str(s)]) => {
                let writes = n.eq_ignore_ascii_case("openwrite");
                if writes { self.files.insert(s.to_string(), vec![]); }
                else if !self.files.contains_key(&**s) { return fail(line, format!("There’s no file called {s}. The ones here are {}", self.files.keys().cloned().collect::<Vec<_>>().join(" and "))) }
                Value::File(Rc::new(File { name: s.to_string(), at: Cell::new(0), writes: writes || n.eq_ignore_ascii_case("open"), open: Cell::new(true) }))
            }
            ("len" | "length", [_]) => return fail(line, "In the reference language, write name.length"),
            (w, v) if ["str", "int", "float", "real", "bool", "asc", "chr", "random", "round", "sqrt", "openread", "openwrite", "open"].contains(&w) => return fail(line, format!("{n} can’t be used with {}", if v.is_empty() { "nothing in its brackets".into() } else { v.iter().map(|v| v.kind()).collect::<Vec<_>>().join(" and ") })),
            _ => return fail(line, match self.subs.keys().find(|k| k.eq_ignore_ascii_case(n)) { Some(k) => format!("There’s no subroutine called {n}. Did you mean {k}?"), _ => format!("There’s no subroutine called {n}") }),
        })
    }

    fn on(&mut self, o: &Value, n: &str, v: &[Value]) -> Go<Value> {
        let line = self.line;
        let whole = |v: &Value| if let Value::Int(i) = v { Some(*i) } else { None };
        match o {
            Value::Str(s) => {
                let c: Vec<char> = s.chars().collect();
                let cut = |from: i64, len: i64| if from < 0 || len < 0 || from + len > c.len() as i64 { None } else { Some(Value::Str(c[from as usize..(from + len) as usize].iter().collect::<String>().into())) };
                let got = match (n.to_lowercase().as_str(), v) {
                    ("substring", [a, b]) => cut(whole(a).unwrap_or(-1), whole(b).unwrap_or(-1)),
                    ("left", [a]) => cut(0, whole(a).unwrap_or(-1)),
                    ("right", [a]) => { let k = whole(a).unwrap_or(-1); cut(c.len() as i64 - k, k) }
                    ("upper", []) => Some(Value::Str(s.to_uppercase().into())),
                    ("lower", []) => Some(Value::Str(s.to_lowercase().into())),
                    ("length", []) => Some(Value::Int(c.len() as i64)),
                    _ => return fail(line, format!("Strings have no .{n}. They have .length, .upper, .lower, .left(n), .right(n) and .subString(start, n)")),
                };
                got.map_or_else(|| fail(line, format!("That goes past the end of the string, which has {} characters, numbered from 0", c.len())), Ok)
            }
            Value::File(f) => {
                if !f.open.get() { return fail(line, "This file has been closed") }
                let lines = self.files.get(&f.name).cloned().unwrap_or_default();
                Ok(match (n.to_lowercase().as_str(), v) {
                    ("readline", []) => { let Some(l) = lines.get(f.at.get()) else { return fail(line, "There’s nothing left to read. Check endOfFile() first") }; f.at.set(f.at.get() + 1); Value::Str(l.clone().into()) }
                    ("endoffile", []) => Value::Bool(f.at.get() >= lines.len()),
                    ("writeline", [x]) => { if !f.writes { return fail(line, "This file is open for reading. Use openWrite to write to it") } self.files.entry(f.name.clone()).or_default().push(x.show()); Value::Null }
                    ("close", []) => { f.open.set(false); Value::Null }
                    _ => return fail(line, format!("Files have no .{n}. They have .readLine(), .writeLine(text), .endOfFile() and .close()")),
                })
            }
            Value::Arr(a) if n == "length" && v.is_empty() => Ok(Value::Int(a.borrow().len() as i64)),
            Value::Arr(_) => fail(line, format!("Arrays have no .{n}. An array’s size can’t change")),
            o => fail(line, format!("{} doesn’t have .{n}", o.kind())),
        }
    }
}
fn name_of(e: &Ex) -> String { match e { Ex::Var(n) => n.clone(), Ex::Dot(_, n) => n.clone(), Ex::At(a, _) => name_of(a), _ => "array".into() } }

/// A function may call itself 180 times, which takes more room than a test has by default.
#[cfg(test)]
pub fn run(src: &str, inputs: &[String], seed: u64) -> Out {
    std::thread::scope(|s| std::thread::Builder::new().stack_size(32 << 20).spawn_scoped(s, || go(src, inputs, seed)).unwrap().join().unwrap())
}
#[cfg(not(test))]
pub fn run(src: &str, inputs: &[String], seed: u64) -> Out { go(src, inputs, seed) }
fn go(src: &str, inputs: &[String], seed: u64) -> Out {
    let files: BTreeMap<String, Vec<String>> = [("scores.txt", "Ada\n72\nAlan\n65\nGrace\n88\nTim\n54"), ("words.txt", "stack\nqueue\ntree\ngraph\nlist")].map(|(n, t)| (n.to_string(), t.lines().map(String::from).collect())).into();
    let mut p = match lex(src) { Ok(t) => Parse { t, i: 0, deep: 0, subs: HashMap::new(), classes: HashMap::new() }, Err(b) => return Out { lines: vec![], asks: None, bad: Some(b), trace: vec![], files } };
    let body = match p.block(&[], (1, "program")) { Ok(b) => b, Err(b) => return Out { lines: vec![], asks: None, bad: Some(b), trace: vec![], files } };
    let mut r = Run { subs: p.subs, classes: p.classes, main: HashMap::new(), globals: HashMap::new(), consts: vec![], inputs, used: 0, out: vec![], trace: vec![], files, steps: 0, depth: 0, line: 1, rng: Rng::new(seed) };
    let got = r.block(&body, &mut Frame { main: true, ..Default::default() });
    let (asks, bad) = match got { Err(Stop::Ask(p)) => (Some(p), None), Err(Stop::Bad(b)) => (None, Some(b)), _ => (None, None) };
    Out { lines: r.out, asks, bad, trace: r.trace, files: r.files }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn out(src: &str, i: &[&str]) -> String {
        let r = run(src, &i.iter().map(|s| s.to_string()).collect::<Vec<_>>(), 1);
        match (r.bad, r.asks) { (Some(b), _) => format!("line {}: {}", b.line, b.say), (_, Some(a)) => format!("{}?{a}", r.lines.join("|")), _ => r.lines.join("|") }
    }

    #[test]
    fn everything_in_the_guide_works() {
        for (src, want) in [
            ("x = 3\nname = \"Bob\"\nprint(x)\nprint(name + \"!\")", "3|Bob!"),
            ("for i=0 to 7\nprint(\"Hello\")\nnext i", "Hello|Hello|Hello|Hello|Hello|Hello|Hello|Hello"),
            ("for i = 10 to 0 step -5\nprint(i)\nnext i", "10|5|0"),
            ("for i = 1 to 0\nprint(i)\nnext i\nprint(\"end\")", "end"),
            ("x = 0\nwhile x < 3\n x = x + 1\nendwhile\nprint(x)", "3"),
            ("x = 5\ndo\n x = x + 1\nuntil x > 2\nprint(x)", "6"),
            ("print(17 MOD 5)\nprint(17 DIV 5)\nprint(7 / 2)\nprint(2 ^ 10)\nprint(6 / 2)", "2|3|3.5|1024|3"),
            ("print(2 + 3 * 4 ^ 2)\nprint(-2 ^ 2)\nprint(2 ^ -1)\nprint(10 - 3 - 2)", "50|-4|0.5|5"),
            ("e = \"b\"\nif e == \"a\" then\nprint(1)\nelseif e == \"b\" then\nprint(2)\nelse\nprint(3)\nendif", "2"),
            ("e = \"C\"\nswitch e:\ncase \"A\":\nprint(\"a\")\ncase \"B\":\nprint(\"b\")\ndefault:\nprint(\"none\")\nendswitch", "none"),
            ("s = \"Computer Science\"\nprint(s.length)\nprint(s.subString(3,3))\nprint(s.left(4))\nprint(s.right(3))\nprint(s.upper)", "16|put|Comp|nce|COMPUTER SCIENCE"),
            ("function triple(number)\nreturn number * 3\nendfunction\ny = triple(7)\nprint(y)", "21"),
            ("procedure greet(name)\nprint(\"hello \" + name)\nendprocedure\ngreet(\"Hamish\")", "hello Hamish"),
            ("procedure p(x:byVal, y:byRef)\nx = 9\ny = 9\nendprocedure\na = 1\nb = 1\np(a, b)\nprint(a)\nprint(b)", "1|9"),
            ("array names[3]\nnames[0] = \"Ahmad\"\nnames[2] = \"Cat\"\nprint(names[2])\nprint(names.length)", "Cat|3"),
            ("array board[8,8]\nboard[0,1] = \"rook\"\nprint(board[0,1])\nprint(board[0][1])", "rook|rook"),
            ("array n = [3, 1, 2]\nprint(n)\nprint(n[1] + n[2])", "[3, 1, 2]|3"),
            ("f = openRead(\"words.txt\")\nwhile NOT f.endOfFile()\nprint(f.readLine())\nendwhile\nf.close()", "stack|queue|tree|graph|list"),
            ("f = openWrite(\"a.txt\")\nf.writeLine(\"Hi\")\nf.close()\ng = openRead(\"a.txt\")\nprint(g.readLine())", "Hi"),
            ("function fact(n)\nif n <= 1 then\nreturn 1\nelse\nreturn n * fact(n - 1)\nendif\nendfunction\nprint(fact(10))", "3628800"),
            ("print(ASC(\"A\"))\nprint(CHR(66))\nprint(int(\"3\") + 1)\nprint(float(\"3.5\") * 2)\nprint(str(3) + \"4\")", "65|B|4|7|34"),
            ("if 3 > 2 AND NOT (1 == 2) OR false then // yes\nprint(\"y\")\nendif", "y"),
            ("global t = 5\nprocedure add()\nt = t + 1\nendprocedure\nadd()\nprint(t)", "6"),
            ("t = 5\nprocedure add()\nt = 9\nendprocedure\nadd()\nprint(t)", "5"),
            ("class Pet\nprivate name\npublic procedure new(givenName)\nname = givenName\nendprocedure\npublic function getName()\nreturn name\nendfunction\nendclass\nclass Dog inherits Pet\nprivate breed\npublic procedure new(givenName, givenBreed)\nsuper.new(givenName)\nbreed = givenBreed\nendprocedure\npublic function about()\nreturn getName() + \" \" + breed\nendfunction\nendclass\nd = new Dog(\"Fido\", \"Scottie\")\nprint(d.getName())\nprint(d.about())", "Fido|Fido Scottie"),
        ] {
            assert_eq!(out(src, &[]), want, "{src}");
        }
        assert_eq!(out("n = int(input(\"Age\"))\nprint(n + 1)\nm = input(\"Name\")\nprint(m)", &["16"]), "17?Name");
        assert_eq!(out("n = int(input(\"Age\"))\nprint(n + 1)", &["16"]), "17");
    }

    #[test]
    fn mistakes_are_explained() {
        for (src, want) in [
            ("x = 3\nif x = 3 then\nprint(x)\nendif", "line 2: Use == to compare"),
            ("if 1 == 1\nprint(1)\nendif", "line 1: This needs “then”"),
            ("while true\nprint(1)", "line 1: This while loop is never closed. It needs endwhile"),
            ("while true\nx = 1\nendwhile", "line 2: It ran for too long"),
            ("print(\"a\" + 3)", "line 1: You can’t join a string and a number"),
            ("array a[3]\na[3] = 1", "line 2: Position 3 is outside the array"),
            ("print(total)", "line 1: total hasn’t been given a value"),
            ("Total = 1\nprint(total)", "line 2: There’s no variable called total. Did you mean Total?"),
            ("function f(n)\nreturn f(n)\nendfunction\nprint(f(1))", "line 2: It called itself too many"),
            ("print(1 / 0)", "line 1: You can’t divide by zero"),
            ("print(\"hi)", "line 1: This string has no closing"),
            ("endif", "line 1: There’s nothing open"),
            ("class A\nprivate x\nendclass\na = new A()\nprint(a.x)", "line 5: x is private"),
            ("x = input(\"n\")\nprint(x * 2)", "line 2: One of these is a string"),
            ("const p = 3\np = 4", "line 2: p is a constant"),
            ("a = 1\nwhile true\na = [a]\nendwhile", "line 3: An array can go four"),
            ("a = [1]\na[0] = a\nprint(a)\na[0] = a\na[0] = a\na[0] = a", "line 6: An array can go four"),
            ("s = \"abcd\"\nwhile true\ns = s + s\nendwhile", "line 3: This string has grown"),
            ("print \"hi\"", "line 1: print needs brackets"),
            ("x == 3", "line 1: Use = to store"),
        ] {
            let got = out(src, &["4"]);
            assert!(got.starts_with(want), "{src}\n{got}");
        }
    }

    #[test]
    fn nonsense_never_breaks_it() {
        let words = ["if", "then", "x", "=", "==", "(", ")", "[", "]", "\n", "\n", "endif", "for", "to", "next", "1", "\"a\"", "+", "-", "^", ".", "print", "function", "endfunction", "class", "endclass", "new", "array", ",", "NOT", "return", "do", "until", "switch", "case", ":", "0", "super", "inherits", "9999999999", "length"];
        for c in ["(", "[", "NOT ", "-", "2 ^ ", "f(", "if 1 == 1 then\n", "while true\n"] { run(&format!("x = 1\nx = {}", c.repeat(9000)), &[], 1); run(&c.repeat(9000), &[], 1); }
        let mut r = Rng::new(5);
        for _ in 0..6000 {
            let src: String = (0..r.int(1, 24)).map(|_| format!("{} ", words[r.int(0, words.len() as i64 - 1) as usize])).collect();
            let o = run(&src, &[], 1);
            if let Some(b) = o.bad { assert!(b.line >= 1 && !b.say.is_empty()) }
        }
    }
}
