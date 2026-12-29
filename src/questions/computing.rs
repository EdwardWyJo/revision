use super::{Skill, s};
use crate::f;
use crate::fmt::*;
use crate::model::*;
use crate::rng::Rng;

pub const SKILLS: &[Skill] = &[
    s("c.data.convert", "c.data", "Binary, denary and hexadecimal", convert),
    s("c.data.twos", "c.data", "Two's complement and subtraction", twos),
    s("c.data.float", "c.data", "Reading floating point numbers", float_read),
    s("c.data.norm", "c.data", "Writing normalised floating point", float_write),
    s("c.data.shift", "c.data", "Shifts and masks", masks),
    s("c.data.size", "c.data", "Image and sound file sizes", sizes),
    s("c.bool.simplify", "c.bool", "Simplifying Boolean expressions", simplify),
    s("c.bool.table", "c.bool", "Truth tables", truth),
    s("c.bool.kmap", "c.bool", "Karnaugh maps", kmap),
    s("c.bool.adder", "c.bool", "Adders and flip-flops", adder),
    s("c.struct.rpn", "c.struct", "Reverse Polish with a stack", rpn),
    s("c.struct.tree", "c.struct", "Binary search tree traversals", bst),
    s("c.struct.queue", "c.struct", "Circular queues", queue),
    s("c.struct.stack", "c.struct", "Stack operations", stack),
    s("c.struct.linked", "c.struct", "Linked lists", linked),
    s("c.algo.trace", "c.algo", "Tracing binary search", bin_search),
    s("c.algo.sorts", "c.algo", "Insertion and merge sort passes", sorts),
    s("c.algo.bigo", "c.algo", "Big O of code", big_o),
    s("c.algo.astar", "c.algo", "A* search values", astar),
    s("c.algo.graph", "c.algo", "Breadth-first and depth-first search", traverse),
    s("c.prog.recursion", "c.prog", "Tracing recursion", recursion),
    s("c.prog.loop", "c.prog", "Tracing loops", loops),
    s("c.prog.param", "c.prog", "By value and by reference", params),
    s("c.think.time", "c.think", "Concurrency and pipelining time", pipe_time),
    s("c.lang.lmc", "c.lang", "Little Man Computer", lmc),
    s("c.lang.address", "c.lang", "Addressing modes", address),
    s("c.os.sched", "c.os", "Scheduling algorithms", sched),
    s("c.db.sql", "c.db", "Reading SQL", sql),
    s("c.db.normal", "c.db", "Normal forms", normal_form),
    s("c.comp.rle", "c.comp", "Run length encoding", rle),
    s("c.comp.cipher", "c.comp", "Ciphers and hashing", cipher),
    s("c.net.rank", "c.net", "PageRank", pagerank),
    s("c.cpu.fde", "c.cpu", "Registers in the fetch stage", fde),
    s("c.dev.stages", "c.dev", "Stages of compilation", stages),
];

fn bin(v: i64, w: usize) -> String {
    format!("{:0w$b}", v & ((1 << w) - 1))
}

fn convert(r: &mut Rng) -> Question {
    let v = r.int(40, 254);
    let (b, h) = (bin(v, 8), format!("{v:X}"));
    match r.int(0, 2) {
        0 => q(2, f!("Convert the denary number **@v** to 8-bit binary and to hexadecimal.", v))
            .text("Binary", &[&b])
            .text("Hexadecimal", &[&h])
            .step("Place values: 128, 64, 32, 16, 8, 4, 2, 1. Take away the largest that fits each time.")
            .step(f!("Binary `@b`. Split into nibbles `@x` and `@y`, which are `@h` in hex.", b, x = &b[..4], y = &b[4..], h)),
        1 => q(2, f!("Convert the unsigned binary number **@b** to denary and to hexadecimal.", b))
            .int("Denary", v)
            .text("Hexadecimal", &[&h])
            .step(f!("Add the place values of the 1s: @s.", s = (0..8).rev().filter(|i| v >> i & 1 == 1).map(|i| (1 << i).to_string()).collect::<Vec<_>>().join(" + ")))
            .step(f!("That is @v. Each nibble is one hex digit: `@h`.", v, h)),
        _ => q(2, f!("Convert the hexadecimal number **@h** to denary and to 8-bit binary.", h))
            .int("Denary", v)
            .text("Binary", &[&b])
            .step(f!(r"$16 \times @a + @b = @v$.", a = v / 16, b = v % 16, v))
            .step(f!("Write each hex digit as 4 bits: `@b`.", b)),
    }
}

fn twos(r: &mut Rng) -> Question {
    let (a, b) = (r.int(20, 100), r.int(20, 120));
    let d = a - b;
    q(4, f!("Using 8-bit two's complement, write **−@b** in binary, then work out **@a − @b** in binary.", a, b))
        .text(&f!("−@b", b), &[&bin(-b, 8)])
        .text(&f!("@a − @b", a, b), &[&bin(d, 8)])
        .step(f!("+@b is `@x`. Flip the bits and add 1: `@y`.", b, x = bin(b, 8), y = bin(-b, 8)))
        .step(f!("Subtracting is adding the negative: `@x` + `@y`.", x = bin(a, 8), y = bin(-b, 8)))
        .step(f!("The result is `@z`, ignoring any carry out of the 8th bit. Check: this is @d. The most significant bit is worth −128.", z = bin(d, 8), d = if d < 0 { format!("−{}", -d) } else { d.to_string() }))
}

/// Mantissa of `m` bits and exponent of `e` bits, both two's complement.
fn float_read(r: &mut Rng) -> Question {
    let e = r.int(-3, 4);
    let neg = r.coin();
    let m = if neg { -r.int(65, 128) } else { r.int(64, 127) };
    let v = m as f64 / 128.0 * 2f64.powi(e as i32);
    let ms = bin(m, 8);
    q(3, f!("A floating point number has an 8-bit mantissa and a 4-bit exponent, both in two's complement. Convert it to denary.\nMantissa `@a`  exponent `@b`", a = ms, b = bin(e, 4)))
        .num_tol("Value", "", v, Tol::Exact, format!("${}$", plain(v)))
        .step(f!("The exponent `@b` is @e, and the binary point starts after the first mantissa bit: `@c.@d`.", b = bin(e, 4), e, c = &ms[..1], d = &ms[1..]))
        .step(f!(r"The mantissa bits are worth $-1, \frac{1}{2}, \frac{1}{4}, \frac{1}{8}$ and so on, which gives $@m$.", m = plain(m as f64 / 128.0)))
        .step(f!(r"$@m \times 2^{@e} = @v$. This is the same as moving the point @n places to the @d.", m = plain(m as f64 / 128.0), e, v = plain(v), n = e.abs(), d = if e < 0 { "left" } else { "right" }))
}

fn float_write(r: &mut Rng) -> Question {
    let neg = r.coin();
    let k = r.int(5, 60);
    let v = if neg { -k } else { k } as f64 / 4.0;
    // normalise: 0.5 <= m < 1 or -1 <= m < -0.5
    let mut e = 0i32;
    let mut m = v;
    while !((0.5..1.0).contains(&m) || (-1.0..-0.5).contains(&m)) {
        if m.abs() >= 1.0 { m /= 2.0; e += 1 } else { m *= 2.0; e -= 1 }
    }
    let ms = bin((m * 128.0) as i64, 8);
    q(4, f!("Write **@v** as a normalised floating point number with an 8-bit mantissa and a 4-bit exponent, both in two's complement.", v = plain(v)))
        .text("Mantissa", &[&ms])
        .text("Exponent", &[&bin(e as i64, 4)])
        .step(f!(r"Write $@v = @m \times 2^{@e}$, with the mantissa between 0.5 and 1 (or $-1$ and $-0.5$).", v = plain(v), m = plain(m), e))
        .step(f!("Mantissa `@a`, exponent `@b`.", a = ms, b = bin(e as i64, 4)))
        .step("Check: a normalised positive number starts `01` and a normalised negative number starts `10`. Normalising gives the most precision for the number of bits.")
}

fn masks(r: &mut Rng) -> Question {
    let (a, m) = (r.int(17, 254), r.int(17, 254));
    if r.coin() {
        let i = r.int(0, 2) as usize;
        let v = [a & m, a | m, a ^ m][i];
        let n = ["AND", "OR", "XOR"][i];
        q(2, f!("Work out the result of this bitwise operation.\n`@a` @n `@b`", a = bin(a, 8), n, b = bin(m, 8)))
            .text("Result", &[&bin(v, 8)])
            .step(["AND gives 1 only where both bits are 1. It is used to check or clear bits.", "OR gives 1 where either bit is 1. It is used to set bits.", "XOR gives 1 where the bits differ. It is used to toggle bits."][i])
            .step(f!("Result: `@v`.", v = bin(v, 8)))
    } else {
        let a = r.int(5, 31);
        let k = r.int(1, 3);
        q(2, f!("The 8-bit unsigned number `@a` is shifted left by @k place@s. Give the result in binary and in denary.", a = bin(a, 8), k, s = if k == 1 { "" } else { "s" }))
            .text("Binary", &[&bin(a << k, 8)])
            .int("Denary", a << k)
            .step("Move every bit left and fill with 0s on the right.")
            .step(f!(r"A left shift by $@k$ multiplies by $2^@k$: $@a \times @p = @v$. A right shift divides, losing any remainder.", k, a, p = 1 << k, v = a << k))
    }
}

fn sizes(r: &mut Rng) -> Question {
    if r.coin() {
        let (w, h, c) = (r.pick(&[400, 600, 800, 1000]), r.pick(&[200, 300, 500]), r.pick(&[4, 16, 256]));
        let d = (c as f64).log2() as i64;
        let v = w * h * d / 8;
        q(3, f!(r"An uncompressed image is $@w \times @h$ pixels and uses @c different colours. Find the colour depth in bits and the size of the pixel data in bytes.", w, h, c))
            .int("Colour depth", d)
            .int("Size in bytes", v)
            .step(f!(r"$2^@d = @c$, so each pixel needs $@d$ bits.", d, c))
            .step(f!(r"$@w \times @h \times @d \div 8 = @v$ bytes. Metadata would add to this.", w, h, d, v))
    } else {
        let (f_, b, t) = (r.pick(&[8000, 22050, 44100, 48000]), r.pick(&[8, 16, 24]), r.int(5, 60));
        let v = f_ * b * t / 8;
        q(3, f!(r"A mono sound is sampled at $@f$ Hz with a bit depth of $@b$ for $@t$ s. Find its size in bytes without compression.", f = f_, b, t))
            .int("Size in bytes", v)
            .step("Size in bits = sample rate × bit depth × duration (× channels).")
            .step(f!(r"$@f \times @b \times @t \div 8 = @v$ bytes.", f = f_, b, t, v))
    }
}

fn simplify(r: &mut Rng) -> Question {
    let p = { let mut v = ["A", "B", "C", "D"]; r.shuffle(&mut v); v };
    let (a, b, c) = (p[0], p[1], p[2]);
    let t: [(String, String, [String; 3], String); 8] = [
        (f!(r"@a \land (@a \lor @b)", a, b), f!("$@a$", a), [f!("$@b$", b), f!(r"$@a \land @b$", a, b), f!(r"$@a \lor @b$", a, b)], "Absorption: X ∧ (X ∨ Y) = X.".into()),
        (f!(r"(@a \land @b) \lor (@a \land \neg @b)", a, b), f!("$@a$", a), [f!("$@b$", b), "$1$".into(), f!(r"$@a \lor @b$", a, b)], f!(r"Take out the common factor: $@a \land (@b \lor \neg @b) = @a \land 1 = @a$.", a, b)),
        (f!(r"\neg(\neg @a \land @b)", a, b), f!(r"$@a \lor \neg @b$", a, b), [f!(r"$@a \land \neg @b$", a, b), f!(r"$\neg @a \lor \neg @b$", a, b), f!(r"$@a \lor @b$", a, b)], f!(r"De Morgan: change the operator and negate each part. $\neg\neg @a = @a$.", a)),
        (f!(r"@a \lor (\neg @a \land @b)", a, b), f!(r"$@a \lor @b$", a, b), [f!("$@a$", a), f!(r"$\neg @a \lor @b$", a, b), f!(r"$@a \land @b$", a, b)], f!(r"Distribute: $(@a \lor \neg @a) \land (@a \lor @b) = 1 \land (@a \lor @b)$.", a, b)),
        (f!(r"\neg(\neg @a \lor \neg @b)", a, b), f!(r"$@a \land @b$", a, b), [f!(r"$@a \lor @b$", a, b), f!(r"$\neg @a \land \neg @b$", a, b), f!(r"$\neg(@a \land @b)$", a, b)], "De Morgan, then double negation.".into()),
        (f!(r"(@a \lor @b) \land (@a \lor @c)", a, b, c), f!(r"$@a \lor (@b \land @c)$", a, b, c), [f!(r"$@a \land (@b \lor @c)$", a, b, c), f!(r"$@a \lor @b \lor @c$", a, b, c), f!(r"$@b \land @c$", b, c)], "Distribution, used backwards.".into()),
        (f!(r"@a \land (\neg @a \lor @b)", a, b), f!(r"$@a \land @b$", a, b), [f!("$@a$", a), f!("$@b$", b), "$0$".into()], f!(r"Distribute: $(@a \land \neg @a) \lor (@a \land @b) = 0 \lor (@a \land @b)$.", a, b)),
        (f!(r"(@a \land @b \land @c) \lor (@a \land @b \land \neg @c) \lor (@a \land \neg @b)", a, b, c), f!("$@a$", a), [f!(r"$@a \land @b$", a, b), f!(r"$@a \lor @b$", a, b), f!(r"$@a \land @c$", a, c)], f!(r"The first two terms give $@a \land @b$. Then $(@a \land @b) \lor (@a \land \neg @b) = @a$.", a, b)),
    ];
    let (e, right, wrong, why) = &t[r.int(0, 7) as usize];
    let mut o = vec![right.clone(), wrong[0].clone(), wrong[1].clone(), wrong[2].clone()];
    r.shuffle(&mut o);
    let i = o.iter().position(|x| x == right).unwrap();
    let os: Vec<&str> = o.iter().map(|s| s.as_str()).collect();
    q(2, f!("Simplify $@e$.", e)).choice("Simplest form", &os, i).step(why.clone()).step("In the exam, name the law you use on every line.")
}

fn truth(r: &mut Rng) -> Question {
    type G = (&'static str, fn(bool, bool) -> bool);
    let gates: [G; 3] = [(r"\land", |a, b| a && b), (r"\lor", |a, b| a || b), (r"\oplus", |a, b| a ^ b)];
    let (g, h) = (r.pick(&gates), r.pick(&gates));
    let (na, nc) = (r.coin(), r.coin());
    let e = format!(r"({}A {} B) {} {}C", if na { r"\neg " } else { "" }, g.0, h.0, if nc { r"\neg " } else { "" });
    let col: String = (0..8).map(|i| { let (a, b, c) = (i & 4 != 0, i & 2 != 0, i & 1 != 0); if h.1(g.1(a ^ na, b), c ^ nc) { '1' } else { '0' } }).collect();
    q(3, f!("Complete the truth table for $Q = @e$. Type the eight values of $Q$ in order, for $ABC$ = 000, 001, 010, … 111. ($\\oplus$ means XOR.)", e))
        .text("Q column", &[&col])
        .step("Add a working column for the bracket first, then combine it with the last term.")
        .step(f!("Bracket: @m.", m = (0..8).map(|i| if g.1((i & 4 != 0) ^ na, i & 2 != 0) { "1" } else { "0" }).collect::<Vec<_>>().join(" ")))
        .step(f!("Q: @c.", c = col.chars().map(|c| c.to_string()).collect::<Vec<_>>().join(" ")))
}

fn kmap(r: &mut Rng) -> Question {
    // columns AB = 00,01,11,10 ; rows CD = 00,01,11,10
    let g = [0usize, 1, 3, 2];
    // implicants as (mask, value) on bits A=8 B=4 C=2 D=1
    let opts: [(i64, i64, &str); 12] = [
        (8, 8, "A"), (8, 0, r"\neg A"), (4, 4, "B"), (4, 0, r"\neg B"), (2, 2, "C"), (1, 0, r"\neg D"),
        (12, 12, r"A \land B"), (10, 8, r"A \land \neg C"), (5, 0, r"\neg B \land \neg D"), (3, 3, r"C \land D"), (6, 4, r"B \land \neg C"), (9, 1, r"\neg A \land D"),
    ];
    let i = r.int(6, 11) as usize;
    let j = r.int(0, 11) as usize;
    let (x, y) = (opts[i], opts[j]);
    let cover = |t: &(i64, i64, &str), v: i64| v & t.0 == t.1;
    let set = |a: &(i64, i64, &str), b: &(i64, i64, &str)| (0..16).map(|v| cover(a, v) || cover(b, v)).collect::<Vec<bool>>();
    let s1 = set(&x, &y);
    // neither may contain the other, and the pair must be the minimal form
    let sub = |a: &(i64, i64, &str), b: &(i64, i64, &str)| (0..16).all(|v| !cover(a, v) || cover(b, v));
    let n = s1.iter().filter(|b| **b).count();
    let grown = [x, y].iter().any(|t| (0..4).any(|b| { let m = 1 << b; t.0 & m != 0 && (0..16).all(|v| v & (t.0 & !m) != t.1 & !m || s1[v as usize]) }));
    if i == j || sub(&x, &y) || sub(&y, &x) || n > 12 || grown {
        return kmap(r);
    }
    let name = |a: &(i64, i64, &str), b: &(i64, i64, &str)| { let w = |t: &str| if t.contains("land") { format!("({t})") } else { t.to_string() }; let mut v = [w(a.2), w(b.2)]; v.sort(); format!(r"${} \lor {}$", v[0], v[1]) };
    let right = name(&x, &y);
    let mut o = vec![right.clone()];
    while o.len() < 4 {
        let (a, b) = (opts[r.int(0, 11) as usize], if r.coin() { x } else { y });
        let nm = name(&a, &b);
        if a.2 != b.2 && set(&a, &b) != s1 && !o.contains(&nm) {
            o.push(nm);
        }
    }
    r.shuffle(&mut o);
    let k = o.iter().position(|t| *t == right).unwrap();
    let lab = ["00", "01", "11", "10"];
    let mut rows = vec![vec![r"$CD \,\backslash\, AB$".to_string().replace(r"\backslash", "|"), "00".into(), "01".into(), "11".into(), "10".into()]];
    for (ri, c) in g.iter().enumerate() {
        rows.push(std::iter::once(lab[ri].to_string()).chain(g.iter().map(|a| if s1[a * 4 + c] { "1".into() } else { "0".into() })).collect());
    }
    let os: Vec<&str> = o.iter().map(|s| s.as_str()).collect();
    q(3, "Use this Karnaugh map to find the simplest expression. The columns are $AB$ and the rows are $CD$.")
        .fig(Figure::Table { rows, header: true })
        .choice("Expression", &os, k)
        .step("Cover all the 1s with the fewest, largest rectangles of size 1, 2, 4, 8 or 16. They may overlap and wrap around the edges.")
        .step(f!("One group is $@a$ and the other is $@b$. In each group, keep only the variables that do not change.", a = x.2, b = y.2))
        .step(f!("Join the groups with OR: @e.", e = right))
}

fn adder(r: &mut Rng) -> Question {
    match r.int(0, 2) {
        0 => {
            let (a, b, c) = (r.int(0, 1), r.int(0, 1), r.int(0, 1));
            let t = a + b + c;
            q(2, f!("A full adder has inputs $A = @a$, $B = @b$ and carry in $= @c$. Give the sum bit and the carry out.", a, b, c))
                .int("Sum", t % 2)
                .int("Carry out", t / 2)
                .step(r"$S = A \oplus B \oplus C_{in}$.")
                .step(r"$C_{out} = (A \land B) \lor (C_{in} \land (A \oplus B))$.")
                .step(f!(r"$@a + @b + @c = @t$, which is `@v` in binary.", a, b, c, t, v = bin(t, 2)))
        }
        1 => {
            let n = r.int(4, 16);
            q(1, f!("How many full adders are chained together to add two $@n$-bit numbers, if every stage including the first is a full adder? What are the outputs of a half adder with both inputs 1?", n))
                .int("Full adders", n)
                .int("Half adder sum", 0)
                .int("Half adder carry", 1)
                .step("One full adder per bit, with each carry out feeding the next carry in.")
                .step(r"A half adder has $S = A \oplus B = 0$ and $C = A \land B = 1$.")
        }
        _ => {
            let d: Vec<i64> = (0..6).map(|_| r.int(0, 1)).collect();
            let up: String = d.iter().map(|x| x.to_string()).collect();
            let show = d.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(", ");
            let mid = d.iter().map(|x| (1 - x).to_string()).collect::<Vec<_>>().join(", ");
            q(2, f!("At six successive rising clock edges, the input of a D-type flip-flop is @d. Between edges the input changes to the opposite value (@m). Write the value of $Q$ after each rising edge.", d = show, m = mid))
                .text("Q", &[&up])
                .step("A D-type flip-flop copies its input to $Q$ only on the rising edge of the clock.")
                .step("Changes between edges are ignored: that is how it stores one bit.")
        }
    }
}

fn rpn(r: &mut Rng) -> Question {
    let v: Vec<i64> = (0..4).map(|_| r.int(2, 9)).collect();
    let (a, b, c, d) = (v[0], v[1], v[2], v[3]);
    let t = [
        (f!("(@a + @b) × (@c − @d)", a, b, c, d), f!("@a @b + @c @d - *", a, b, c, d), (a + b) * (c - d)),
        (f!("@a + @b × @c − @d", a, b, c, d), f!("@a @b @c * + @d -", a, b, c, d), a + b * c - d),
        (f!("@a × (@b + @c) + @d", a, b, c, d), f!("@a @b @c + * @d +", a, b, c, d), a * (b + c) + d),
        (f!("@a × @b − (@c + @d)", a, b, c, d), f!("@a @b * @c @d + -", a, b, c, d), a * b - (c + d)),
    ];
    let (i, p, x) = r.pick(&t);
    if r.coin() {
        q(3, f!("Evaluate this reverse Polish expression using a stack. How many items are on the stack at its fullest?\n`@p`", p))
            .int("Value", x)
            .int("Most items on the stack", { let mut n: i64 = 0; let mut m = 0; for t in p.split(' ') { if t.parse::<i64>().is_ok() { n += 1 } else { n -= 1 } m = m.max(n) } m })
            .step("Push numbers. At an operator, pop two values, apply it (second popped goes on the left), and push the result.")
            .step(f!("It is the same as @i = @x.", i, x))
    } else {
        // spaces matter only for the reader
        let star = p.replace('*', "×");
        q(3, f!("Convert this expression to reverse Polish notation, keeping the numbers in the same order. Use * for multiply.\n@i", i))
            .text("Reverse Polish", &[&p.replace('-', "−"), &p.replace('-', "−").replace('*', "x"), &star])
            .step("Put each operator directly after its two operands, working from the innermost bracket or highest precedence outwards.")
            .step(f!("`@p`. No brackets are needed, which is why it suits a stack.", p))
    }
}

fn bst(r: &mut Rng) -> Question {
    let v = r.distinct(7, 10, 99);
    #[derive(Default)]
    struct T(Vec<(i64, Option<usize>, Option<usize>)>);
    let mut t = T::default();
    for &x in &v {
        let id = t.0.len();
        t.0.push((x, None, None));
        let mut c = 0;
        while id > 0 {
            let go = if x < t.0[c].0 { &mut t.0[c].1 } else { &mut t.0[c].2 };
            match go {
                Some(n) => c = *n,
                None => { *go = Some(id); break; }
            }
        }
    }
    fn walk(t: &[(i64, Option<usize>, Option<usize>)], i: Option<usize>, d: usize, k: i64, out: &mut Vec<i64>, deep: &mut usize) {
        let Some(i) = i else { return };
        *deep = (*deep).max(d);
        if k == 0 { out.push(t[i].0) }
        walk(t, t[i].1, d + 1, k, out, deep);
        if k == 1 { out.push(t[i].0) }
        walk(t, t[i].2, d + 1, k, out, deep);
        if k == 2 { out.push(t[i].0) }
    }
    let k = r.pick(&[0, 2, 1]);
    let (mut out, mut deep) = (vec![], 0);
    walk(&t.0, Some(0), 1, k, &mut out, &mut deep);
    if deep > 5 {
        return bst(r);
    }
    let show = |v: &[i64]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(", ");
    let n = ["pre-order", "in-order", "post-order"][k as usize];
    q(3, f!("These numbers are inserted into an empty binary search tree in this order:\n**@v**\nWrite the @n traversal of the tree.", v = show(&v), n))
        .text("Traversal", &[&show(&out)])
        .step(f!("The root is @a. Smaller values go left and larger values go right at every node.", a = v[0]))
        .step(["Pre-order: visit the node, then its left subtree, then its right subtree.", "In-order: left subtree, node, right subtree. For a binary search tree this always gives sorted order.", "Post-order: left subtree, right subtree, then the node."][k as usize])
        .step(f!("@o.", o = show(&out)))
}

fn queue(r: &mut Rng) -> Question {
    let n = r.int(5, 7);
    let (mut front, mut size) = (r.int(1, n - 1), r.int(2, 3));
    let (f0, s0) = (front, size);
    let mut ops = vec![];
    for _ in 0..r.int(4, 6) {
        if (r.coin() || size <= 1) && size < n {
            ops.push("enQueue");
            size += 1;
        } else {
            ops.push("deQueue");
            size -= 1;
            front = (front + 1) % n;
        }
    }
    q(3, f!("A circular queue uses an array with indexes 0 to @m. At the moment `front` is @a (the index of the first item) and `rear` is @b (the index of the last item). These operations are then carried out:\n@o\nGive the new values of `front` and `rear`, and the number of items in the queue.", m = n - 1, a = f0, b = (f0 + s0 - 1) % n, o = ops.join(", ")))
        .int("front", front)
        .int("rear", (front + size - 1) % n)
        .int("Items", size)
        .step(f!("There are @s items to begin with.", s = s0))
        .step(f!("enQueue moves rear on and deQueue moves front on, both using `(pointer + 1) MOD @n`, so they wrap round to 0.", n))
        .step("Reusing the space at the start is the advantage over a linear queue.")
}

fn stack(r: &mut Rng) -> Question {
    let names = ["ant", "bee", "cat", "dog", "eel", "fox"];
    let mut v = names.to_vec();
    r.shuffle(&mut v);
    let mut st: Vec<&str> = vec![];
    let (mut ops, mut it, mut last) = (vec![], v.into_iter(), "");
    for _ in 0..8 {
        if st.len() >= 2 && r.int(0, 2) == 0 {
            last = st.pop().unwrap();
            ops.push("pop()".to_string());
        } else if let Some(x) = it.next() {
            st.push(x);
            ops.push(format!("push(\"{x}\")"));
        }
    }
    if last.is_empty() || st.is_empty() {
        return stack(r);
    }
    q(2, f!("These operations are carried out on an empty stack, in order:\n```\n@o\n```\nWhat does the last pop() return, and what does peek() return at the end?", o = ops.join("\n")))
        .text("Last pop()", &[last])
        .text("peek()", &[st.last().unwrap()])
        .step("A stack is last in, first out. pop() removes and returns the top item; peek() returns it without removing it.")
        .step(f!("At the end, from bottom to top, the stack holds: @s.", s = st.join(", ")))
}

fn linked(r: &mut Rng) -> Question {
    let mut names = ["Ada", "Bob", "Cat", "Dan", "Eve", "Fay", "Gus", "Hal"].to_vec();
    r.shuffle(&mut names);
    let mut four: Vec<&str> = names[..5].to_vec();
    let new = four.pop().unwrap();
    let mut idx = vec![0, 1, 2, 3];
    r.shuffle(&mut idx);
    let mut sorted = four.clone();
    sorted.sort();
    let at = |n: &str| idx[four.iter().position(|x| *x == n).unwrap()];
    let mut rows = vec![vec!["Index".to_string(), "Data".into(), "Pointer".into()]];
    for i in 0..4 {
        let n = four[idx.iter().position(|x| *x == i).unwrap()];
        let p = sorted.iter().position(|x| *x == n).unwrap();
        rows.push(vec![i.to_string(), n.into(), if p == 3 { "null".into() } else { at(sorted[p + 1]).to_string() }]);
    }
    let pos = sorted.iter().filter(|x| **x < new).count();
    if pos == 0 || pos == 4 {
        return linked(r);
    }
    q(3, f!("This linked list is in alphabetical order. The start pointer is @s. **@n** is to be inserted at index 4, keeping the order. What pointer does @n get, and whose pointer changes?", s = at(sorted[0]), n = new))
        .fig(Figure::Table { rows, header: true })
        .int(&f!("Pointer of @n", n = new), at(sorted[pos]))
        .text("Item whose pointer changes", &[sorted[pos - 1]])
        .step(f!("Follow the pointers: @o.", o = sorted.join(" → ")))
        .step(f!("@n goes between @a and @b. Set @n's pointer to @b (index @i) **first**, then change @a's pointer to 4.", n = new, a = sorted[pos - 1], b = sorted[pos], i = at(sorted[pos])))
        .step("No other items move. That is the advantage over inserting into an array.")
}

fn bin_search(r: &mut Rng) -> Question {
    let n = r.int(9, 14) as usize;
    let mut v = r.distinct(n, 10, 99);
    v.sort();
    let t = r.pick(&v);
    let (mut lo, mut hi) = (0i64, n as i64 - 1);
    let mut seen = vec![];
    while lo <= hi {
        let m = (lo + hi) / 2;
        seen.push(v[m as usize]);
        if v[m as usize] == t { break } else if v[m as usize] < t { lo = m + 1 } else { hi = m - 1 }
    }
    if seen.len() < 2 {
        return bin_search(r);
    }
    let show = |v: &[i64]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(", ");
    q(3, f!("A binary search looks for **@t** in this list (indexes start at 0):\n**@v**\nThe midpoint is `(low + high) DIV 2`. List the items compared, in order. What is the largest number of comparisons needed for any item in a list this long?", t, v = show(&v)))
        .text("Items compared", &[&show(&seen)])
        .int("Largest number of comparisons", (n as f64).log2().floor() as i64 + 1)
        .step(f!("The first midpoint is index @m, which is @x.", m = (n - 1) / 2, x = seen[0]))
        .step(f!("Throw away the half that cannot contain @t each time: @s.", t, s = show(&seen)))
        .step(f!(r"Each comparison halves the list, so at most $\lfloor\log_2 @n\rfloor + 1 = @k$. This is why it is $O(\log n)$. The list must be sorted.", n, k = (n as f64).log2().floor() as i64 + 1).replace(r"\lfloor", "(").replace(r"\rfloor", ")").replace(r"$(\log_2", r"$\text{int}(\log_2"))
}

fn sorts(r: &mut Rng) -> Question {
    let len = if r.coin() { 8 } else { 7 };
    let mut v = r.distinct(len, 10, 99);
    let show = |v: &[i64]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(", ");
    if v.len() == 7 {
        let k = r.int(3, 5) as usize;
        let orig = v.clone();
        let mut a = v.clone();
        a[..=k].sort();
        if a == v || a[k] == v[k] {
            return sorts(r);
        }
        let mut prev = v.clone();
        prev[..k].sort();
        q(2, f!("An insertion sort is sorting this list into ascending order. The first item counts as already sorted. Write the whole list after @k passes.\n**@v**", k, v = show(&orig)))
            .text("List", &[&show(&a)])
            .step("Each pass takes the next unsorted item and slides it left into its place among the sorted ones.")
            .step(f!("After @j passes: @p. Pass @k inserts @x: @a.", j = k - 1, p = show(&prev), k, x = v[k], a = show(&a)))
            .step(r"Worst case $O(n^2)$, best case $O(n)$ on a sorted list, and $O(1)$ extra memory.")
    } else {
        let orig = v.clone();
        v.chunks_mut(2).for_each(|c| c.sort());
        let two = v.clone();
        v.chunks_mut(4).for_each(|c| c.sort());
        q(3, f!("A merge sort is sorting this list. Write the list after pairs have been merged, and after groups of four have been merged.\n**@v**", v = show(&orig)))
            .text("Groups of 2", &[&show(&two)])
            .text("Groups of 4", &[&show(&v)])
            .step("The list is split until every sublist has one item. Then neighbouring sublists are merged in order.")
            .step(f!("Pairs: @a. Fours: @b.", a = show(&two), b = show(&v)))
            .step(r"$O(n\log n)$ in every case, but it needs $O(n)$ extra memory.")
    }
}

fn big_o(r: &mut Rng) -> Question {
    let t = [
        ("for i = 0 to n - 1\n    print(a[i])\nnext i", 2, "One loop that runs n times."),
        ("for i = 0 to n - 1\n    for j = 0 to n - 1\n        total = total + a[i, j]\n    next j\nnext i", 4, "A loop inside a loop: n × n."),
        ("while n > 1\n    n = n DIV 2\n    count = count + 1\nendwhile", 1, "n halves each time, so the loop runs about log₂n times."),
        ("print(a[0])\nprint(a[n - 1])", 0, "Two steps, however large n is."),
        ("for i = 0 to n - 1\n    print(a[i])\nnext i\nfor j = 0 to n - 1\n    print(b[j])\nnext j", 2, "Loops one after another add: 2n, and constants are dropped."),
        ("for i = 0 to n - 1\n    j = n\n    while j > 1\n        j = j DIV 2\n    endwhile\nnext i", 3, "A logarithmic loop inside a linear loop: n × log n."),
        ("function f(n)\n    if n <= 1 then\n        return 1\n    endif\n    return f(n - 1) + f(n - 2)\nendfunction", 5, "Each call makes two more, so the number of calls grows exponentially (an upper bound of 2ⁿ)."),
        ("for i = 0 to n - 1\n    for j = i to n - 1\n        print(i * j)\n    next j\nnext i", 4, "n + (n − 1) + … + 1 = ½n(n + 1). Keep the largest term and drop the constant."),
        ("for i = 1 to 100\n    print(n * i)\nnext i", 0, "It always runs 100 times. n does not affect the number of steps."),
    ];
    let (c, i, why) = r.pick(&t);
    q(2, f!("What is the time complexity of this code in terms of n?\n```\n@c\n```", c))
        .choice("Complexity", &["$O(1)$", r"$O(\log n)$", "$O(n)$", r"$O(n\log n)$", "$O(n^2)$", "$O(2^n)$"], i)
        .step(why)
        .step("Method: count how many times the innermost statement runs, keep the fastest-growing term, and drop constants.")
}

fn astar(r: &mut Rng) -> Question {
    let names = ["P", "Q", "R", "S"];
    let g: Vec<i64> = (0..4).map(|_| r.int(3, 20)).collect();
    let h: Vec<i64> = (0..4).map(|_| r.int(2, 20)).collect();
    let fs: Vec<i64> = g.iter().zip(&h).map(|(a, b)| a + b).collect();
    let m = *fs.iter().min().unwrap();
    if fs.iter().filter(|x| **x == m).count() > 1 {
        return astar(r);
    }
    let i = fs.iter().position(|x| *x == m).unwrap();
    let gm = *g.iter().min().unwrap();
    if g.iter().filter(|x| **x == gm).count() > 1 {
        return astar(r);
    }
    let di = g.iter().position(|x| *x == gm).unwrap();
    let mut rows = vec![vec!["Open node".to_string(), "Distance from start".into(), "Heuristic".into()]];
    for k in 0..4 {
        rows.push(vec![names[k].into(), g[k].to_string(), h[k].to_string()]);
    }
    q(3, "These nodes are waiting to be visited. Which node would A* visit next, and what is its $f$ value? Which would Dijkstra's algorithm visit next?")
        .fig(Figure::Table { rows, header: true })
        .text("A* visits", &[names[i]])
        .int("Its $f$ value", m)
        .text("Dijkstra visits", &[names[di]])
        .step(f!("$f = g + h$: @l.", l = (0..4).map(|k| format!("{} = {}", names[k], fs[k])).collect::<Vec<_>>().join(", ")))
        .step("A* picks the lowest $f$. Dijkstra's algorithm uses only the distance from the start.")
        .step("The heuristic steers A* towards the goal, so it usually visits fewer nodes. It must never overestimate, or the route may not be the shortest.")
}

fn traverse(r: &mut Rng) -> Question {
    let names = ["A", "B", "C", "D", "E", "F", "G"];
    let pos = [(0.08, 0.5), (0.32, 0.08), (0.32, 0.92), (0.55, 0.35), (0.62, 0.9), (0.85, 0.12), (0.95, 0.65)];
    let all = [(0, 1), (0, 2), (1, 3), (2, 3), (2, 4), (3, 5), (1, 5), (4, 6), (3, 6), (5, 6)];
    let drop = r.distinct(3, 0, 9);
    let e: Vec<(usize, usize)> = all.iter().enumerate().filter(|(i, _)| !drop.contains(&(*i as i64))).map(|(_, e)| *e).collect();
    let adj = |u: usize| { let mut v: Vec<usize> = e.iter().filter_map(|(a, b)| if *a == u { Some(*b) } else if *b == u { Some(*a) } else { None }).collect(); v.sort(); v };
    let mut bfs = vec![0];
    let mut i = 0;
    while i < bfs.len() {
        for v in adj(bfs[i]) {
            if !bfs.contains(&v) { bfs.push(v) }
        }
        i += 1;
    }
    fn go(u: usize, adj: &dyn Fn(usize) -> Vec<usize>, out: &mut Vec<usize>) {
        out.push(u);
        for v in adj(u) {
            if !out.contains(&v) { go(v, adj, out) }
        }
    }
    let mut dfs = vec![];
    go(0, &adj, &mut dfs);
    if bfs.len() < 7 || bfs == dfs {
        return traverse(r);
    }
    let show = |v: &[usize]| v.iter().map(|i| names[*i]).collect::<Vec<_>>().join(" ");
    q(4, "Write the order in which the nodes are visited, starting at A, by a breadth-first and a depth-first traversal. When there is a choice, take nodes in alphabetical order.")
        .fig(Figure::Network { nodes: names.iter().zip(pos).map(|(n, p)| (n.to_string(), p.0, p.1)).collect(), edges: e.iter().map(|(a, b)| (*a, *b, String::new())).collect(), directed: false })
        .text("Breadth-first", &[&show(&bfs)])
        .text("Depth-first", &[&show(&dfs)])
        .step(f!("Breadth-first uses a **queue**: visit all the neighbours of a node before going further. @o.", o = show(&bfs)))
        .step(f!("Depth-first uses a **stack** (or recursion): go as far as possible, then backtrack. @o.", o = show(&dfs)))
}

fn recursion(r: &mut Rng) -> Question {
    let (a, b) = (r.int(5, 9), r.int(2, 4));
    let t: [(String, i64, i64, String); 4] = [
        (f!("function f(n)\n    if n <= 1 then\n        return @b\n    else\n        return n + f(n - 1)\n    endif\nendfunction", b), a * (a + 1) / 2 - 1 + b, a, f!("f(@a) = @l + f(1), and f(1) = @b.", a, l = (2..=a).rev().map(|x| x.to_string()).collect::<Vec<_>>().join(" + "), b)),
        (f!("function f(n)\n    if n < @b then\n        return n\n    else\n        return f(n DIV @b) + f(n MOD @b)\n    endif\nendfunction", b), { let mut s = 0; let mut n = a * 7; while n > 0 { s += n % b; n /= b } s }, { fn c(n: i64, b: i64) -> i64 { if n < b { 1 } else { 1 + c(n / b, b) + c(n % b, b) } } c(a * 7, b) }, f!("It adds up the digits of n written in base @b.", b)),
        (f!("function f(n)\n    if n == 0 then\n        return 1\n    else\n        return @b * f(n - 1)\n    endif\nendfunction", b), b.pow(a as u32 - 3), a - 2, f!("Each call multiplies by @b, so it works out @b to the power n.", b)),
        ("function f(n)\n    if n <= 2 then\n        return 1\n    else\n        return f(n - 1) + f(n - 2)\n    endif\nendfunction".into(), { let (mut x, mut y) = (1, 1); for _ in 2..a { (x, y) = (y, x + y) } y }, { fn c(n: i64) -> i64 { if n <= 2 { 1 } else { 1 + c(n - 1) + c(n - 2) } } c(a) }, "This is the Fibonacci sequence. Many calls repeat the same work.".into()),
    ];
    let i = r.int(0, 3) as usize;
    let arg = [a, a * 7, a - 3, a][i];
    let (c, v, n, why) = &t[i];
    q(3, f!("What does f(@g) return? How many times is f called altogether, including the first call?\n```\n@c\n```", g = arg, c))
        .int("Value", *v)
        .int("Number of calls", *n)
        .step("Write each call on its own line, indented under the one that made it. Stop at the base case, then work back up.")
        .step(why.clone())
        .step(f!("f(@g) = @v, after @n calls. Each call puts a stack frame on the call stack, so very deep recursion can cause a stack overflow.", g = arg, v, n))
}

fn loops(r: &mut Rng) -> Question {
    let (a, b, k) = (r.int(20, 90), r.int(3, 9), r.int(2, 4));
    match r.int(0, 2) {
        0 => {
            let (mut x, mut t, mut n) = (a, 0, 0);
            while x > 0 { t += x % 10; x /= 10; n += 1 }
            let x0 = a * 37 + 5;
            let (mut x, mut t2, mut n2) = (x0, 0, 0);
            while x > 0 { t2 += x % 10; x /= 10; n2 += 1 }
            let _ = (t, n);
            q(3, f!("Trace this algorithm. What are `total` and `count` at the end?\n```\nx = @x\ntotal = 0\ncount = 0\nwhile x > 0\n    total = total + (x MOD 10)\n    x = x DIV 10\n    count = count + 1\nendwhile\n```", x = x0))
                .int("total", t2).int("count", n2)
                .step("MOD 10 takes the last digit and DIV 10 removes it.")
                .step(f!("So it adds the digits of @x: total = @t after @n loops.", x = x0, t = t2, n = n2))
        }
        1 => {
            let (mut p, mut w) = (a, b);
            let mut l = vec![];
            while w != 0 { l.push(format!("({p}, {w})")); (p, w) = (w, p % w) }
            let n = l.len() as i64;
            q(3, f!("Trace this algorithm. What is `a` at the end, and how many times does the loop run?\n```\na = @a\nb = @b\nwhile b != 0\n    temp = a MOD b\n    a = b\n    b = temp\nendwhile\n```", a, b))
                .int("a", p).int("Loops", n)
                .step(f!("Values of (a, b) at the start of each loop: @l.", l = l.join(", ")))
                .step(f!("It stops when b is 0, with a = @p. This is Euclid's algorithm for the highest common factor.", p))
        }
        _ => {
            let n = r.int(4, 7);
            let (mut t, mut c) = (0, 0);
            for i in 1..=n { for j in 1..=i { if (i + j) % k == 0 { t += j; c += 1 } } }
            q(3, f!("Trace this algorithm. What are `t` and `c` at the end?\n```\nt = 0\nc = 0\nfor i = 1 to @n\n    for j = 1 to i\n        if (i + j) MOD @k == 0 then\n            t = t + j\n            c = c + 1\n        endif\n    next j\nnext i\n```", n, k))
                .int("t", t).int("c", c)
                .step(f!("Make a trace table with columns i, j, (i + j) MOD @k, t and c. In OCR pseudocode, `for i = 1 to n` includes n.", k))
                .step(f!("The condition is true @c times, for (i, j) = @l.", c, l = (1..=n).flat_map(|i| (1..=i).map(move |j| (i, j))).filter(|(i, j)| (i + j) % k == 0).map(|(i, j)| format!("({i}, {j})")).collect::<Vec<_>>().join(", ")))
        }
    }
}

fn params(r: &mut Rng) -> Question {
    let (x, y, k) = (r.int(2, 12), r.int(2, 12), r.int(2, 5));
    q(2, f!("What does this program print?\n```\nprocedure change(a:byVal, b:byRef)\n    a = a * @k\n    b = b + a\nendprocedure\n\nx = @x\ny = @y\nchange(x, y)\nprint(x)\nprint(y)\n```", k, x, y))
        .int("First line", x)
        .int("Second line", y + x * k)
        .step("`byVal` passes a copy, so changing `a` leaves `x` alone. `byRef` passes the address, so changing `b` changes `y`.")
        .step(f!(r"Inside: $a = @x \times @k = @p$, then $b = @y + @p = @t$. So x is still @x, and y is @t.", x, k, p = x * k, y, t = y + x * k))
}

fn pipe_time(r: &mut Rng) -> Question {
    let (n, s_) = (r.int(5, 40), r.int(3, 6));
    q(3, f!(r"Each instruction passes through $@s$ stages of one clock cycle each. How many cycles do $@n$ instructions take without pipelining, and with pipelining (assuming no hazards or branches)?", s = s_, n))
        .int("Without pipelining", n * s_)
        .int("With pipelining", s_ + n - 1)
        .step(f!(r"Without: $@n \times @s = @t$.", n, s = s_, t = n * s_))
        .step(f!(r"With: the first instruction takes $@s$ cycles, then one more finishes every cycle: $@s + (@n - 1) = @t$.", s = s_, n, t = s_ + n - 1))
        .step("A branch can mean the wrong instructions were fetched. The pipeline is then flushed, which wastes cycles.")
}

fn lmc(r: &mut Rng) -> Question {
    let (a, b) = (r.int(3, 9), r.int(2, 6));
    match r.int(0, 2) {
        0 => q(4, f!("This Little Man Computer program is given the inputs @a and @b. What does it output, and how many times is the instruction labelled `loop` carried out?\n```\n      INP\n      STA num\n      INP\n      STA count\nloop  LDA count\n      BRZ end\n      SUB one\n      STA count\n      LDA total\n      ADD num\n      STA total\n      BRA loop\nend   LDA total\n      OUT\n      HLT\nnum   DAT\ncount DAT\ntotal DAT 0\none   DAT 1\n```", a, b))
            .int("Output", a * b)
            .int("Times `loop` runs", b + 1)
            .step("Each time round, count goes down by 1 and num is added to total.")
            .step(f!(r"It multiplies by repeated addition: $@a \times @b = @v$.", a, b, v = a * b))
            .step(f!("`loop` runs once for each value of count from @b down to 0, which is @n times.", b, n = b + 1)),
        1 => {
            let x = r.int(20, 60);
            q(4, f!("This Little Man Computer program is given the inputs @x and @a. What are its two outputs?\n```\n      INP\n      STA x\n      INP\n      STA y\nloop  LDA x\n      SUB y\n      BRP go\n      LDA q\n      OUT\n      LDA x\n      OUT\n      HLT\ngo    STA x\n      LDA q\n      ADD one\n      STA q\n      BRA loop\nx     DAT\ny     DAT\nq     DAT 0\none   DAT 1\n```", x, a))
                .int("First output", x / a)
                .int("Second output", x % a)
                .step("BRP branches when the accumulator is zero or positive, so it keeps taking y away while it can.")
                .step(f!("It outputs the quotient and then the remainder: @x DIV @a = @p and @x MOD @a = @m.", x, a, p = x / a, m = x % a))
        }
        _ => q(3, f!("This Little Man Computer program is given the inputs @a and @b. What does it output?\n```\n      INP\n      STA a\n      INP\n      STA b\n      SUB a\n      BRP big\n      LDA a\n      OUT\n      HLT\nbig   LDA b\n      OUT\n      HLT\na     DAT\nb     DAT\n```", a, b))
            .int("Output", a.max(b))
            .step(f!("The accumulator holds b − a = @d.", d = b - a))
            .step(if b >= a { "It is zero or positive, so the program branches to `big` and outputs b." } else { "It is negative, so there is no branch and the program outputs a." })
            .step("The program outputs the larger input."),
    }
}

fn address(r: &mut Rng) -> Question {
    let base = 20;
    let op = r.int(20, 23);
    let mut mem: Vec<i64> = (0..8).map(|_| r.int(30, 99)).collect();
    let i = (op - base) as usize;
    mem[i] = r.int(24, 27);
    let x = r.int(1, 4);
    let rows = vec![
        std::iter::once("Address".to_string()).chain((0..8).map(|k| (base + k).to_string())).collect(),
        std::iter::once("Contents".to_string()).chain(mem.iter().map(|v| v.to_string())).collect(),
    ];
    q(4, f!("The instruction LOAD has the operand **@p**. The index register holds @x. What value is loaded with each addressing mode?", p = op, x))
        .fig(Figure::Table { rows, header: true })
        .int("Immediate", op)
        .int("Direct", mem[i])
        .int("Indirect", mem[(mem[i] - base) as usize])
        .int("Indexed", mem[i + x as usize])
        .step(f!("Immediate: the operand is the value, @p. Direct: the operand is the address, so @d.", p = op, d = mem[i]))
        .step(f!("Indirect: address @p holds another address, @d, which contains @v.", p = op, d = mem[i], v = mem[(mem[i] - base) as usize]))
        .step(f!("Indexed: add the index register, @p + @x = @s, which contains @v. Good for stepping through arrays.", p = op, x, s = op + x, v = mem[i + x as usize]))
}

fn sched(r: &mut Rng) -> Question {
    let n = ["A", "B", "C", "D"];
    let t: Vec<i64> = r.distinct(4, 2, 12);
    if t.is_sorted() {
        return sched(r); // too easy: every method gives ABCD
    }
    let rows = vec![std::iter::once("Job".to_string()).chain(n.iter().map(|s| s.to_string())).collect(), std::iter::once("Time needed / ms".to_string()).chain(t.iter().map(|x| x.to_string())).collect()];
    let mut o: Vec<usize> = (0..4).collect();
    o.sort_by_key(|i| t[*i]);
    let sjf: String = o.iter().map(|i| n[*i]).collect();
    // round robin
    let sl = r.int(2, 4);
    let mut left = t.clone();
    let mut fin = vec![];
    while left.iter().any(|x| *x > 0) {
        for i in 0..4 {
            if left[i] > 0 {
                left[i] -= sl;
                if left[i] <= 0 { fin.push(n[i]) }
            }
        }
    }
    let rr = fin.join("");
    let wait = |ord: &[usize]| { let (mut c, mut w) = (0, 0); for i in ord { w += c; c += t[*i] } w as f64 / 4.0 };
    q(4, f!("Four jobs arrive together, queued in the order A, B, C, D. In what order do they **finish** with shortest job first, and with round robin using a time slice of @s ms? What is the average waiting time with shortest job first?", s = sl))
        .fig(Figure::Table { rows, header: true })
        .text("Shortest job first", &[&sjf])
        .text("Round robin", &[&rr])
        .num_tol("Average wait", "ms", wait(&o), Tol::Exact, format!("${}$", plain(wait(&o))))
        .step(f!("Shortest job first: @o. This gives the lowest average wait, but long jobs can starve.", o = sjf))
        .step(f!("Round robin: each job gets up to @s ms in turn, until it is done. The finishing order is @o.", s = sl, o = rr))
        .step(f!("Waits are the sums of the earlier jobs' times, and average @w ms. (First come first served would average @f ms.)", w = plain(wait(&o)), f = plain(wait(&[0, 1, 2, 3]))))
}

fn sql(r: &mut Rng) -> Question {
    let mut names = ["Ali", "Beth", "Carl", "Dina", "Ed", "Faye", "Gita"].to_vec();
    r.shuffle(&mut names);
    let rows: Vec<(&str, i64, &str)> = (0..5).map(|i| (names[i], r.int(30, 98), ["Maths", "Physics"][r.int(0, 1) as usize])).collect();
    let cut = r.pick(&[50, 60, 70]);
    let (w, f_): (String, Box<dyn Fn(&(&str, i64, &str)) -> bool>) = match r.int(0, 2) {
        0 => (f!("Score > @c AND Subject = 'Maths'", c = cut), Box::new(move |x| x.1 > cut && x.2 == "Maths")),
        1 => (f!("Score < @c OR Subject = 'Physics'", c = cut), Box::new(move |x| x.1 < cut || x.2 == "Physics")),
        _ => (r"Name LIKE '%a%'".into(), Box::new(|x| x.0.to_lowercase().contains('a'))),
    };
    let desc = r.coin();
    let mut out: Vec<_> = rows.iter().filter(|x| f_(x)).collect();
    out.sort_by_key(|x| if desc { -x.1 } else { x.1 });
    let mut sc: Vec<i64> = rows.iter().map(|x| x.1).collect();
    sc.sort();
    sc.dedup();
    if out.len() < 2 || out.len() > 4 || sc.len() < 5 || w.contains("LIKE") && rows.iter().any(|x| x.0.starts_with('A')) {
        return sql(r);
    }
    let mut t = vec![vec!["Name".to_string(), "Score".into(), "Subject".into()]];
    t.extend(rows.iter().map(|x| vec![x.0.to_string(), x.1.to_string(), x.2.to_string()]));
    let ans = out.iter().map(|x| x.0).collect::<Vec<_>>().join(", ");
    q(3, f!("The table is called Results. List the names this query returns, in order.\n```\nSELECT Name\nFROM Results\nWHERE @w\nORDER BY Score @d\n```", w, d = if desc { "DESC" } else { "ASC" }))
        .fig(Figure::Table { rows: t, header: true })
        .text("Names in order", &[&ans])
        .step("Apply WHERE to each row first. AND needs both conditions; OR needs at least one; % in LIKE matches any characters.")
        .step(f!("Then sort by score, @d: @a.", d = if desc { "highest first" } else { "lowest first" }, a = ans))
}

fn normal_form(r: &mut Rng) -> Question {
    let t = [
        ("Order(__OrderID__, CustomerName, Item1, Item2, Item3)", 0, "Item1, Item2, Item3 is a repeating group, so it is not even in 1NF."),
        ("Enrolment(__StudentID__, __CourseID__, CourseName, Grade)", 1, "CourseName depends only on CourseID, which is part of the key: a partial dependency. So it is in 1NF but not 2NF."),
        ("Employee(__EmployeeID__, Name, DepartmentID, DepartmentName)", 2, "DepartmentName depends on DepartmentID, which is not the key: a transitive dependency. So it is in 2NF but not 3NF."),
        ("Loan(__LoanID__, BookID, MemberID, DateDue)", 3, "Every non-key field depends on the key, the whole key and nothing but the key: 3NF."),
        ("Stock(__WarehouseID__, __ProductID__, ProductPrice, Quantity)", 1, "ProductPrice depends only on ProductID: a partial dependency."),
        ("Appointment(__AppointmentID__, PatientID, Date, Time)", 3, "All fields depend only on AppointmentID, so it is in 3NF."),
        ("Car(__Registration__, ModelID, ManufacturerName, Colour)", 2, "ManufacturerName depends on ModelID, a non-key field: a transitive dependency."),
        ("Pupil(__PupilID__, Name, Clubs) where Clubs holds values such as “Chess, Drama”", 0, "Clubs is not atomic, so it breaks 1NF."),
        ("Showing(__FilmID__, __ScreenID__, __StartTime__, TicketsSold)", 3, "TicketsSold depends on the whole composite key, so it is in 3NF."),
    ];
    let (s_, i, why) = r.pick(&t);
    // key fields are shown in bold
    let shown = s_.replace("__", "**");
    q(2, f!("Primary key fields are in bold. What is the highest normal form this table is in?\n@s", s = shown))
        .choice("Highest form", &["Not in 1NF", "1NF", "2NF", "3NF"], i)
        .step("1NF: atomic values and no repeating groups. 2NF: no partial dependencies. 3NF: no transitive dependencies.")
        .step(why)
}

fn rle(r: &mut Rng) -> Question {
    let mut s_ = String::new();
    let mut enc = String::new();
    let mut last = ' ';
    for _ in 0..r.int(4, 6) {
        let c = loop { let c = r.pick(&['A', 'B', 'C', 'D']); if c != last { break c; } };
        last = c;
        let n = r.int(1, 7);
        s_.push_str(&c.to_string().repeat(n as usize));
        enc.push_str(&format!("{n}{c}"));
    }
    if s_.len() == enc.len() {
        return rle(r);
    }
    q(3, f!("Use run length encoding on this string, writing each run as its length and then the character (so AAAB becomes 3A1B). Each character or digit takes 1 byte. How many bytes are saved? Use a negative number if it gets bigger.\n`@s`", s = s_))
        .text("Encoded", &[&enc])
        .int("Bytes saved", s_.len() as i64 - enc.len() as i64)
        .step(f!("`@e`", e = enc))
        .step(f!("@a bytes before and @b after.", a = s_.len(), b = enc.len()))
        .step("Run length encoding is lossless. It works well for long runs, such as simple images, and can make other data bigger. Dictionary coding suits text better.")
}

fn cipher(r: &mut Rng) -> Question {
    if r.coin() {
        let w = r.pick(&["STACK", "QUEUE", "CACHE", "PIXEL", "TOKEN", "ROUTER", "KERNEL"]);
        let k = r.int(2, 9);
        let e: String = w.bytes().map(|b| ((b - b'A' + k as u8) % 26 + b'A') as char).collect();
        q(2, f!("A Caesar cipher with a shift of **@k** forwards was used to encrypt a word. The ciphertext is **@e**. What was the word?", k, e))
            .text("Plaintext", &[w])
            .step(f!("Move each letter back @k places, wrapping round from A to Z.", k))
            .step("This is symmetric encryption: the same key encrypts and decrypts. With only 25 keys it is trivially broken by trying them all.")
    } else {
        let n = r.pick(&[7, 11, 13]);
        let v = r.distinct(3, 20, 99);
        let a = v[0];
        let c = a + n * r.int(1, 3);
        let b = v[1];
        if b % n == a % n || b % n == (a + 1) % n || b == c {
            return cipher(r);
        }
        q(3, f!("A hash table has @n slots (0 to @m) and uses the hash `key MOD @n`. Collisions go to the next free slot. The keys @a, @b and @c are inserted in that order. Where does each one go?", n, m = n - 1, a, b, c))
            .int(&f!("Slot of @a", a), a % n)
            .int(&f!("Slot of @b", b), b % n)
            .int(&f!("Slot of @c", c), (a + 1) % n)
            .step(f!("@a MOD @n = @x and @b MOD @n = @y.", a, n, x = a % n, b, y = b % n))
            .step(f!("@c MOD @n = @x, which is taken, so it goes to the next slot, @z.", c, n, x = a % n, z = (a + 1) % n))
            .step("This is open addressing with linear probing. The alternative is chaining, where each slot points to a linked list.")
    }
}

fn pagerank(r: &mut Rng) -> Question {
    let (pa, pb) = (r.step(0.5, 2.0, 0.1), r.step(0.5, 2.0, 0.1));
    let (ca, cb) = (r.int(1, 5), r.int(1, 5));
    let d = 0.85;
    let v = (1.0 - d) + d * (pa / ca as f64 + pb / cb as f64);
    q(3, f!(r"Page X is linked to by page A (PageRank $@a$, with $@c$ outbound link@s) and page B (PageRank $@b$, with $@e$ outbound link@t). Use a damping factor of 0.85 to find the PageRank of X.", a = plain(pa), c = ca, b = plain(pb), e = cb, s = if ca == 1 { "" } else { "s" }, t = if cb == 1 { "" } else { "s" }))
        .num("PageRank of X", "", v)
        .step(r"$PR(X) = (1 - d) + d\left(\frac{PR(A)}{C(A)} + \frac{PR(B)}{C(B)}\right)$.")
        .step(f!(r"$= 0.15 + 0.85\left(\frac{@a}{@c} + \frac{@b}{@e}\right) = @v$.", a = plain(pa), c = ca, b = plain(pb), e = cb, v = s3(v)))
        .step("$d$ models the chance that a user keeps clicking links. A link is worth more if it comes from an important page with few outbound links.")
}

fn fde(r: &mut Rng) -> Question {
    let steps = [
        ("The address in the program counter is copied to the…", "MAR"),
        ("The contents of the addressed memory location arrive, along the data bus, in the…", "MDR"),
        ("Once fetched, the instruction is copied from the MDR to the…", "CIR"),
        ("After the address has been copied, 1 is added to the value in the…", "PC"),
        ("The result of a calculation in the ALU is stored in the…", "ACC"),
        ("When a branch instruction is executed, the operand is copied to the…", "PC"),
        ("During decode, the opcode and operand are split up in the…", "CIR"),
        ("Before a value is written to memory, the value is placed in the…", "MDR"),
    ];
    let (a, x) = r.pick(&steps);
    let o = ["ACC", "CIR", "MAR", "MDR", "PC"];
    let full = ["Accumulator", "Current instruction register", "Memory address register", "Memory data register", "Program counter"];
    let i = o.iter().position(|k| *k == x).unwrap();
    q(1, f!("Complete the sentence about the fetch-decode-execute cycle.\n@a", a))
        .choice("Register", &["Accumulator (ACC)", "Current instruction register (CIR)", "Memory address register (MAR)", "Memory data register (MDR)", "Program counter (PC)"], i)
        .step(f!("@n (@x).", n = full[i], x))
        .step("Fetch in order: PC → MAR; address bus and read signal; memory → data bus → MDR; MDR → CIR; PC + 1.")
}

fn stages(r: &mut Rng) -> Question {
    let t = [
        ("Comments and white space are removed, and a symbol table is created", 0), ("Keywords and identifiers are turned into tokens", 0),
        ("An abstract syntax tree is built from the tokens", 1), ("The code is checked against the rules (grammar) of the language", 1),
        ("The compiler reports that a bracket is missing", 1), ("The abstract syntax tree is converted into object code", 2),
        ("Code that can never be reached is removed", 3), ("Redundant instructions are replaced so that the program runs faster", 3),
    ];
    let (a, i) = r.pick(&t);
    q(1, f!("At which stage of compilation does this happen?\n@a.", a))
        .choice("Stage", &["Lexical analysis", "Syntax analysis", "Code generation", "Optimisation"], i)
        .step(["Lexical analysis turns the source code into a stream of tokens.", "Syntax analysis parses the tokens against the grammar and builds an abstract syntax tree. Syntax errors are reported here.", "Code generation produces the machine code (object code).", "Optimisation makes the code faster or smaller. It can make compiling slower."][i])
        .step("Order: lexical analysis, syntax analysis, code generation, optimisation.")
}
