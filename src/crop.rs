//! Cuts an exam page down to the question: no border, margins, answer lines or
//! empty space. Tables, graphs and diagrams are left as they are.

/// A page as RGBA, four bytes for each dot.
#[derive(Clone, Default)]
pub struct Image {
    pub w: usize,
    pub h: usize,
    pub px: Vec<u8>,
    /// How much of the page's left side was cut off.
    pub left: usize,
    /// Where each strip came from: its page, its top here, its top on the page, and its height.
    pub strips: Vec<[usize; 4]>,
}

/// Lighter than the pale grey the answer lines are drawn in.
const INK: u8 = 238;

struct Dots {
    w: usize,
    h: usize,
    ink: Vec<bool>,
}

impl Dots {
    fn at(&self, x: usize, y: usize) -> bool {
        x < self.w && y < self.h && self.ink[y * self.w + x]
    }
    fn row(&self, y: usize, x0: usize, x1: usize) -> usize {
        self.ink[y * self.w + x0..y * self.w + x1].iter().filter(|b| **b).count()
    }
}

/// Where the longest nearly unbroken run of ink starts and ends.
fn run(n: usize, slack: usize, ink: impl Fn(usize) -> bool) -> (usize, usize) {
    let (mut best, mut start, mut last) = ((0, 0), None, 0);
    for i in 0..n {
        if ink(i) {
            let s = *start.get_or_insert(i);
            last = i;
            if i + 1 - s > best.1 - best.0 {
                best = (s, i + 1);
            }
        } else if i > last + slack {
            start = None;
        }
    }
    best
}

/// The inside of the printed border, or of the usual margins if there isn't one.
fn inside(d: &Dots) -> (usize, usize, usize, usize, bool) {
    let side = |xs: &mut dyn Iterator<Item = usize>| {
        xs.map(|x| (x, run(d.h, 2, |y| d.at(x, y)))).find(|(_, r)| r.1 - r.0 > d.h * 6 / 10)
    };
    let edge = d.w / 200 + 2;
    let l = side(&mut (d.w * 8 / 100..d.w / 2).rev().chain((d.w / 50..d.w * 8 / 100).rev()).filter(|x| *x < d.w * 14 / 100));
    let r = side(&mut (d.w * 80 / 100..d.w * 985 / 1000));
    match (l, r) {
        (Some((x0, a)), Some((x1, b))) if x1 > x0 + d.w / 2 => {
            // past the curve of a rounded corner
            let (y0, y1) = (a.0.min(b.0), a.1.max(b.1));
            (x0 + edge, x1 - edge, y0 + edge, y1.saturating_sub(edge), false)
        }
        _ => {
            // OCR's copies have nothing down the side and start near the top of the page
            let bare = (0..d.h).all(|y| d.row(y, d.w / 200, d.w * 4 / 100) == 0);
            let (x0, x1, y0) = if bare { (d.w * 3 / 100, d.w * 98 / 100, d.h / 100) } else { (d.w * 5 / 100, d.w * 95 / 100, d.h * 5 / 100) };
            // never through the middle of a line of text
            let y1 = d.h * 93 / 100;
            (x0, x1, y0, (y1 - d.h / 30..=y1).rev().find(|y| d.row(*y, x0, x1) == 0).unwrap_or(y1), bare)
        }
    }
}

/// The question on a page, or nothing if the page only has room for working.
/// `first` keeps a page however little is on it. Anything above `top` or below
/// `bottom`, from 0 to 1 down the page, belongs to another question.
pub fn question(page: &Image, first: bool, top: f32, bottom: f32) -> Option<Image> {
    let (w, h) = (page.w, page.h);
    if w < 100 || h < 100 {
        return None;
    }
    let mut d = Dots { w, h, ink: page.px.chunks_exact(4).map(|p| p[0].min(p[1]).min(p[2]) < INK).collect() };
    let (x0, x1, y0, y1, bare) = inside(&d);
    let down = |f: f32| (f * h as f32) as usize;
    let (y0, y1) = (y0.max(down(top)), y1.min(down(bottom)));
    if y0 >= y1 {
        return None;
    }
    let wide = x1 - x0;
    let stroke = w / 50;
    let mut gone = vec![];
    let mut y = y0;
    while y < y1 {
        let long = |y: usize| {
            let r = run(wide, w / 200, |x| d.at(x0 + x, y));
            (r.1 - r.0 > wide * 78 / 100).then_some(r)
        };
        let Some(r) = long(y) else {
            y += 1;
            continue;
        };
        let top = y;
        while y < y1 && long(y).is_some() {
            y += 1;
        }
        // a table's or a graph's lines have others joined to them
        let joined = (x0 + r.0..x0 + r.1).any(|x| {
            (1..=stroke).all(|k| top >= k && d.at(x, top - k)) || (0..stroke).all(|k| d.at(x, y + k))
        });
        if y - top <= w / 150 + 2 && !joined {
            // the faint edges of the line go too
            gone.push((top.saturating_sub(1), (y + 1).min(h)));
        }
    }
    for (a, b) in &gone {
        for y in *a..*b {
            // a letter hanging onto the line stays
            for x in x0..x1 {
                let tail = *a > 0 && d.at(x, a - 1) && !(*a..*b).all(|y| !d.at(x, y)) && y < a + 1;
                if !tail {
                    d.ink[y * w + x] = false;
                }
            }
        }
    }
    // rows with something on them, joined into bands of print
    let near = w / 160 + 1;
    let mut bands: Vec<(usize, usize)> = vec![];
    for y in y0..y1 {
        if d.row(y, x0, x1) == 0 {
            continue;
        }
        match bands.last_mut() {
            Some(b) if y <= b.1 + near => b.1 = y + 1,
            _ => bands.push((y, y + 1)),
        }
    }
    bands.retain(|b| b.1 - b.0 > w / 400 + 1);
    // rows of dots for writing on
    bands.retain(|b| {
        let mut across = vec![false; wide];
        (b.0..b.1).for_each(|y| across.iter_mut().enumerate().for_each(|(x, a)| *a |= d.at(x0 + x, y)));
        let r = run(wide, w / 60, |x| across[x]);
        b.1 - b.0 > w / 130 || r.1 - r.0 < wide * 6 / 10
    });
    let tall = |b: &(usize, usize)| b.1 - b.0;
    // a line drawn from corner to corner means nothing is asked on this page
    let crossed = bands.iter().any(|b| tall(b) > (y1 - y0) * 95 / 100 && (b.0..b.1).step_by(5).filter(|y| d.row(*y, x0, x1) < wide / 40).count() * 5 > tall(b) * 7 / 10);
    let print: usize = bands.iter().map(tall).sum();
    // on OCR's copies one short line can be a whole question, but a mark on the right isn't
    let asks = bare && bands.iter().any(|b| (b.0..b.1).any(|y| d.row(y, x0, w * 85 / 100) > 0));
    if bands.is_empty() || !first && (crossed || bands.len() <= 2 && print < w * 7 / 100 && !asks) {
        return None;
    }
    let (mut l, mut r) = (x1, x0);
    for (a, b) in &bands {
        for y in *a..*b {
            for x in x0..x1 {
                if d.at(x, y) {
                    l = l.min(x);
                    r = r.max(x + 1);
                }
            }
        }
    }
    let pad = w / 60;
    let (l, r) = (l.saturating_sub(pad).max(x0), (r + pad).min(x1));
    let most = w * 3 / 100;
    let mut out = Image { w: r - l, left: l, ..Default::default() };
    let mut blank = |out: &mut Image, n: usize| {
        out.px.extend(std::iter::repeat_n(255, n * out.w * 4));
        out.h += n;
    };
    blank(&mut out, pad);
    let mut from = bands[0].0;
    for (a, b) in &bands {
        blank(&mut out, (a - from).min(most));
        out.strips.push([0, out.h, *a, b - a]);
        for y in *a..*b {
            let removed = gone.iter().any(|g| y >= g.0 && y < g.1);
            for x in l..r {
                let p = (y * w + x) * 4;
                if removed && !d.at(x, y) { out.px.extend([255; 4]) } else { out.px.extend(&page.px[p..p + 4]) }
            }
            out.h += 1;
        }
        from = *b;
    }
    blank(&mut out, pad);
    Some(out)
}

/// One under the other, on white, all at the first one's scale.
pub fn stack(parts: Vec<Image>) -> Image {
    let w = parts.iter().map(|p| p.w).max().unwrap_or(0);
    let mut out = Image { w, left: parts.first().map_or(0, |p| p.left), ..Default::default() };
    for p in parts {
        out.strips.extend(p.strips.iter().map(|s| [s[0], s[1] + out.h, s[2], s[3]]));
        for row in p.px.chunks_exact(p.w * 4) {
            out.px.extend(row);
            out.px.extend(std::iter::repeat_n(255, (w - p.w) * 4));
        }
        out.h += p.h;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Page(Image);
    impl Page {
        fn new() -> Page {
            let mut p = Page(Image { w: 800, h: 1130, px: vec![255; 800 * 1130 * 4], ..Default::default() });
            // the border
            for (x, y, w, h) in [(50, 50, 700, 2), (50, 1050, 700, 2), (50, 50, 2, 1000), (748, 50, 2, 1000)] {
                p.fill(x, y, w, h, 120);
            }
            // a barcode and page number outside it
            p.fill(200, 1080, 300, 30, 0);
            p
        }
        fn fill(&mut self, x: usize, y: usize, w: usize, h: usize, v: u8) {
            for j in y..y + h {
                for i in x..x + w {
                    let k = (j * self.0.w + i) * 4;
                    self.0.px[k..k + 3].fill(v);
                }
            }
        }
        fn text(&mut self, y: usize) {
            for i in 0..20 {
                self.fill(80 + i * 22, y, 9, 14, 0);
            }
        }
    }
    fn dark(i: &Image) -> usize {
        i.px.chunks_exact(4).filter(|p| p[0] < 200).count()
    }

    #[test]
    fn answer_lines_go_and_tables_stay() {
        let mut p = Page::new();
        p.text(90);
        p.text(120);
        p.text(150);
        let words = 60 * 9 * 14;
        for i in 0..30 {
            p.fill(62, 220 + i * 26, 676, 1, 205);
        }
        let q = question(&p.0, true, 0.0, 1.0).unwrap();
        assert_eq!(dark(&q), words, "only the words are left");
        // every strip says truly where it came from
        assert!(q.strips.len() >= 3);
        for s in &q.strips { for y in 0..s[3] { for x in 0..q.w { assert_eq!(q.px[((s[1] + y) * q.w + x) * 4], p.0.px[((s[2] + y) * 800 + x + q.left) * 4]) } } }
        assert!(q.h < 130 && q.px.chunks_exact(4).all(|p| p[0] < 100 || p[0] == 255), "{}", q.h);
        // a table as wide as the page
        let mut t = Page::new();
        for y in [200, 240, 280] {
            t.fill(70, y, 660, 2, 90);
        }
        for x in [70, 400, 728] {
            t.fill(x, 200, 2, 82, 90);
        }
        assert_eq!(dark(&question(&t.0, true, 0.0, 1.0).unwrap()), 660 * 2 * 3 + (82 - 6) * 2 * 3);
    }

    #[test]
    fn dotted_lines_go() {
        let mut p = Page::new();
        p.text(90);
        for y in [140, 170, 200] {
            for i in 0..100 {
                p.fill(70 + i * 6, y, 2, 2, 0);
            }
        }
        assert_eq!(dark(&question(&p.0, true, 0.0, 1.0).unwrap()), 20 * 9 * 14);
    }

    #[test]
    fn empty_pages_are_skipped() {
        let mut p = Page::new();
        p.text(90);
        for i in 0..30 {
            p.fill(62, 130 + i * 26, 676, 1, 205);
        }
        assert!(question(&p.0, false, 0.0, 1.0).is_none(), "only says the question continues");
        assert!(question(&p.0, true, 0.0, 1.0).is_some());
        p.text(125);
        p.text(160);
        assert!(question(&p.0, false, 0.0, 1.0).is_some());
        let mut x = Page::new();
        for i in 0..990 {
            x.fill(54 + i * 69 / 99, 54 + i, 2, 1, 0);
        }
        assert!(question(&x.0, false, 0.0, 1.0).is_none(), "crossed out");
    }
}
