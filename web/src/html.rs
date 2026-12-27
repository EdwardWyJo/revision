//! Turns the question bank's markup into HTML, with MathML for the maths.

use crate::model::Figure;
use crate::tex::{self, Accent, Class, Face, Node};

pub fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

pub fn math(src: &str, display: bool) -> String {
    let n = tex::parse(src, &mut vec![]);
    format!("<math{}>{}</math>", if display { " display=\"block\"" } else { "" }, node(&n, display))
}

/// Maths for the calculator's screen: large, upright letters, and never centred.
/// Safari centres display="block" whatever the page asks for.
pub fn lcd(src: &str) -> String {
    let n = tex::parse(src, &mut vec![]);
    upright(&format!("<math displaystyle=\"true\">{}</math>", node(&n, true)))
}
pub fn upright(html: &str) -> String {
    html.replace("<mi>", "<mi mathvariant=\"normal\">")
}

fn row(v: &[Node], display: bool) -> String {
    let mut out = String::from("<mrow>");
    // a minus sign after nothing, an operator or an open bracket belongs to what follows
    let mut open = true;
    for (i, n) in v.iter().enumerate() {
        let is_name = matches!(n, Node::Sym(_, _, Class::Op)) || matches!(n, Node::Script { base, .. } if matches!(**base, Node::Sym(_, _, Class::Op)));
        if is_name && !open {
            out += "<mspace width=\"0.17em\"/>";
        }
        match n {
            Node::Sym(s, _, Class::Bin) if open => out += &format!("<mo lspace=\"0\" rspace=\"0\">{}</mo>", esc(s)),
            _ => out += &node(n, display),
        }
        if is_name && v.get(i + 1).is_some_and(|x| !matches!(x, Node::Delim(..) | Node::Script { .. } | Node::Space(_)) && !matches!(x, Node::Sym(s, ..) if s == "(")) {
            out += "<mspace width=\"0.17em\"/>";
        }
        if !matches!(n, Node::Caret | Node::Space(_)) {
            open = match n {
                Node::Sym(s, _, k) => matches!(k, Class::Bin | Class::Rel | Class::Punct) || s == "(" || s == "[",
                _ => false,
            };
        }
    }
    out + "</mrow>"
}

fn node(n: &Node, display: bool) -> String {
    let boxed = |n: &Node| match n {
        Node::Row(_) => node(n, false),
        _ => format!("<mrow>{}</mrow>", node(n, false)),
    };
    match n {
        Node::Sym(s, face, class) => {
            let t = esc(s);
            match (class, face) {
                (Class::Op, _) => format!("<mi>{t}</mi>"),
                (Class::Bin | Class::Rel, _) => format!("<mo>{t}</mo>"),
                (Class::Punct, _) => format!("<mo separator=\"true\">{t}</mo>"),
                (_, Face::Bold) => format!("<mi mathvariant=\"normal\" class=\"b\">{t}</mi>"),
                (_, Face::Italic) => format!("<mi>{t}</mi>"),
                _ if s == "□" => "<mi class=\"blank\">□</mi>".into(),
                _ if s.starts_with(|c: char| c.is_ascii_digit() || c == '.') => format!("<mn>{t}</mn>"),
                _ if "()[]|!′".contains(s.as_str()) => format!("<mo stretchy=\"false\" lspace=\"0\" rspace=\"0\">{t}</mo>"),
                _ => format!("<mi mathvariant=\"normal\">{t}</mi>"),
            }
        }
        Node::Text(s) => format!("<mtext>{}</mtext>", esc(s).replace(' ', "\u{a0}")),
        Node::Row(v) => row(v, display),
        Node::Frac(a, b) => format!("<mfrac>{}{}</mfrac>", boxed(a), boxed(b)),
        Node::Stack(a, b) => format!("<mfrac linethickness=\"0\">{}{}</mfrac>", boxed(a), boxed(b)),
        Node::Sqrt(None, b) => format!("<msqrt>{}</msqrt>", boxed(b)),
        Node::Sqrt(Some(i), b) => format!("<mroot>{}{}</mroot>", boxed(b), boxed(i)),
        Node::Script { base, sub, sup } => {
            let limits = display && matches!(&**base, Node::Big('∑' | '∏')) || matches!(&**base, Node::Sym(s, _, Class::Op) if s == "lim");
            let (a, b, c) = if limits { ("munder", "mover", "munderover") } else { ("msub", "msup", "msubsup") };
            let base = node(base, display);
            match (sub, sup) {
                (Some(x), Some(y)) => format!("<{c}>{base}{}{}</{c}>", boxed(x), boxed(y)),
                (Some(x), None) => format!("<{a}>{base}{}</{a}>", boxed(x)),
                (None, Some(y)) => format!("<{b}>{base}{}</{b}>", boxed(y)),
                _ => base,
            }
        }
        Node::Big(c) => format!("<mo largeop=\"true\"{}>{c}</mo>", if *c == '∫' { " lspace=\"0.1em\" rspace=\"0.1em\"" } else { "" }),
        Node::Delim(l, r, b) => {
            let d = |c: char, f| if c == '.' { String::new() } else { format!("<mo stretchy=\"true\" fence=\"true\" form=\"{f}\">{}</mo>", esc(&c.to_string())) };
            format!("<mrow>{}{}{}</mrow>", d(*l, "prefix"), boxed(b), d(*r, "postfix"))
        }
        Node::Matrix(rows, left) => {
            let body: String = rows.iter().map(|r| format!("<mtr>{}</mtr>", r.iter().map(|c| format!("<mtd>{}</mtd>", node(c, false))).collect::<String>())).collect();
            format!("<mtable{}>{body}</mtable>", if *left { " class=\"left\"" } else { "" })
        }
        Node::Over(a, b) => {
            let c = match a {
                Accent::Bar => "¯",
                Accent::Hat => "^",
                Accent::Vec => "→",
                Accent::Dot => "˙",
                Accent::Ddot => "¨",
            };
            format!("<mover accent=\"true\">{}<mo stretchy=\"{}\">{c}</mo></mover>", boxed(b), matches!(a, Accent::Bar | Accent::Vec))
        }
        Node::Space(k) => format!("<mspace width=\"{k}em\"/>"),
        Node::Caret => "<mspace class=\"caret\" width=\"2px\" height=\"0.85em\" depth=\"0.2em\"/>".into(),
    }
}

fn curl(s: &str) -> String {
    let mut out = String::new();
    let mut prev = ' ';
    for c in s.chars() {
        let open = prev.is_whitespace() || "([“‘".contains(prev);
        out.push(match c {
            '"' if open => '“',
            '"' => '”',
            '\'' if open => '‘',
            '\'' => '’',
            c => c,
        });
        prev = c;
    }
    out
}

pub fn inline(line: &str) -> String {
    let mut out = String::new();
    let mut bold = false;
    let mut rest = line;
    while !rest.is_empty() {
        let next = rest.find(['$', '`']).into_iter().chain(rest.find("**")).min().unwrap_or(rest.len());
        out += &esc(&curl(&rest[..next]));
        rest = &rest[next..];
        if let Some(r) = rest.strip_prefix("**") {
            out += if bold { "</b>" } else { "<b>" };
            bold = !bold;
            rest = r;
        } else if let Some(c) = rest.chars().next() {
            let body = &rest[1..];
            let end = body.find(c).unwrap_or(body.len());
            out += &if c == '$' { math(&body[..end], false) } else { format!("<code>{}</code>", esc(&body[..end])) };
            rest = body.get(end + 1..).unwrap_or("");
        }
    }
    if bold { out + "</b>" } else { out }
}

/// Paragraphs, bullets, displayed maths and code.
pub fn rich(text: &str) -> String {
    let mut out = String::new();
    let mut code: Option<String> = None;
    let mut list = false;
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            match code.take() {
                Some(c) => out += &format!("<pre>{}</pre>", esc(c.trim_end_matches('\n'))),
                None => code = Some(String::new()),
            }
            continue;
        }
        if let Some(c) = &mut code {
            *c += line;
            c.push('\n');
            continue;
        }
        let t = line.trim();
        let bullet = t.strip_prefix("- ");
        if list != bullet.is_some() {
            out += if list { "</ul>" } else { "<ul>" };
            list = !list;
        }
        if let Some(b) = bullet {
            out += &format!("<li>{}</li>", inline(b));
        } else if let Some(m) = t.strip_prefix("$$").and_then(|m| m.strip_suffix("$$")) {
            out += &format!("<div class=\"display\">{}</div>", math(m, true));
        } else if !t.is_empty() {
            out += &format!("<p>{}</p>", inline(t));
        }
    }
    if let Some(c) = code {
        out += &format!("<pre>{}</pre>", esc(&c));
    }
    if list { out + "</ul>" } else { out }
}

pub fn figure(f: &Figure) -> String {
    match f {
        Figure::Table { rows, header } => {
            let body: String = rows
                .iter()
                .enumerate()
                .map(|(i, r)| {
                    let t = if i == 0 && *header { "th" } else { "td" };
                    format!("<tr>{}</tr>", r.iter().map(|c| format!("<{t}>{}</{t}>", inline(c))).collect::<String>())
                })
                .collect();
            format!("<div class=\"scroll\"><table>{body}</table></div>")
        }
        Figure::Network { nodes, edges, directed } => {
            let at = |i: usize| (26.0 + nodes[i].1 * 288.0, 24.0 + nodes[i].2 * 172.0);
            let mut s = String::from("<svg class=\"net\" viewBox=\"0 0 340 220\"><defs><marker id=\"arr\" viewBox=\"0 0 10 10\" refX=\"9\" refY=\"5\" markerWidth=\"7\" markerHeight=\"7\" orient=\"auto\"><path d=\"M0 0L10 5L0 10z\"/></marker></defs>");
            for (a, b, label) in edges {
                let ((x1, y1), (x2, y2)) = (at(*a), at(*b));
                let len = (x2 - x1).hypot(y2 - y1).max(1.0);
                let (ux, uy) = ((x2 - x1) / len, (y2 - y1) / len);
                let (x2, y2) = if *directed { (x2 - ux * 13.0, y2 - uy * 13.0) } else { (x2, y2) };
                s += &format!("<line x1=\"{x1:.1}\" y1=\"{y1:.1}\" x2=\"{x2:.1}\" y2=\"{y2:.1}\"{}/>", if *directed { " marker-end=\"url(#arr)\"" } else { "" });
                // labels sit part of the way along, so crossing edges don't share a spot
                let (lx, ly) = (x1 + (x2 - x1) * 0.42, y1 + (y2 - y1) * 0.42);
                let label = label.replace('$', "");
                let w = 8.0 + 7.5 * label.chars().count() as f32;
                s += &format!("<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{w:.1}\" height=\"17\" rx=\"3\"/><text x=\"{lx:.1}\" y=\"{:.1}\">{}</text>", lx - w / 2.0, ly - 8.5, ly + 4.6, esc(&label));
            }
            for (i, n) in nodes.iter().enumerate() {
                let (x, y) = at(i);
                s += &format!("<circle cx=\"{x:.1}\" cy=\"{y:.1}\" r=\"12\"/><text class=\"n\" x=\"{x:.1}\" y=\"{:.1}\">{}</text>", y + 4.6, esc(&n.0.replace('$', "")));
            }
            s + "</svg>"
        }
    }
}
