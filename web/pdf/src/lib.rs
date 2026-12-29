//! Draws one page of a PDF at a time into memory the page can copy from.

use hayro::hayro_interpret::InterpreterSettings;
use hayro::hayro_syntax::Pdf;
use hayro::vello_cpu::color::palette::css::WHITE;
use hayro::{PixmapSettings, RenderCache, RenderSettings};
use std::cell::RefCell;

thread_local! {
    static DOC: RefCell<Option<Pdf>> = const { RefCell::new(None) };
    static OUT: RefCell<(Vec<u8>, u32, u32)> = const { RefCell::new((vec![], 0, 0)) };
    static LEFTS: RefCell<Vec<(usize, usize)>> = const { RefCell::new(vec![]) };
    static STRIPS: RefCell<Vec<f32>> = const { RefCell::new(vec![]) };
}

#[unsafe(no_mangle)]
pub extern "C" fn alloc(len: usize) -> *mut u8 {
    let mut v = Vec::<u8>::with_capacity(len);
    let p = v.as_mut_ptr();
    std::mem::forget(v);
    p
}

/// The number of pages, or 0 if it can't be read.
///
/// # Safety
/// `ptr` must come from `alloc(len)`, filled with `len` bytes, and is freed here.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn open(ptr: *mut u8, len: usize) -> usize {
    let data = unsafe { Vec::from_raw_parts(ptr, len, len) };
    let doc = Pdf::new(data).ok();
    let n = doc.as_ref().map_or(0, |d| d.pages().len());
    DOC.set(doc);
    n
}

/// Height divided by width.
#[unsafe(no_mangle)]
pub extern "C" fn shape(page: usize) -> f32 {
    DOC.with_borrow(|d| d.as_ref().and_then(|d| d.pages().get(page).map(|p| p.render_dimensions())).map_or(1.414, |(w, h)| h / w.max(1.0)))
}

#[unsafe(no_mangle)]
pub extern "C" fn draw(page: usize, width: u32) -> *const u8 {
    DOC.with_borrow(|d| {
        let Some(p) = d.as_ref().and_then(|d| d.pages().get(page)) else { return std::ptr::null() };
        let k = width as f32 / p.render_dimensions().0.max(1.0);
        let m = hayro::render(p, &RenderCache::new(), &InterpreterSettings::default(), &RenderSettings::default(), &PixmapSettings { x_scale: k, y_scale: k, bg_color: WHITE });
        OUT.with_borrow_mut(|o| {
            *o = (m.data_as_u8_slice().to_vec(), m.width() as u32, m.height() as u32);
            o.0.as_ptr()
        })
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn width() -> u32 {
    OUT.with_borrow(|o| o.1)
}
#[unsafe(no_mangle)]
pub extern "C" fn height() -> u32 {
    OUT.with_borrow(|o| o.2)
}

#[path = "../../../src/crop.rs"]
mod crop;

/// Just the question from pages `from` up to but not including `to`, one after the other.
/// The first page and `last` are kept however little is on them. `top` and `bottom`
/// are how far down the first and final pages it starts and ends, from 0 to 1.
#[unsafe(no_mangle)]
pub extern "C" fn question(from: usize, to: usize, last: usize, width: u32, top: f32, bottom: f32) -> *const u8 {
    let mut parts = vec![];
    LEFTS.set(vec![]);
    for n in from..to {
        if draw(n, width).is_null() {
            continue;
        }
        let page = OUT.with_borrow_mut(|o| crop::Image { w: o.1 as usize, h: o.2 as usize, px: std::mem::take(&mut o.0), ..Default::default() });
        parts.extend(crop::question(&page, n == from || n == last, if n == from { top } else { 0.0 }, if n + 1 == to { bottom } else { 1.0 }).map(|mut q| {
            q.strips.iter_mut().for_each(|s| s[0] = n);
            // each page can lose a different amount from its left
            LEFTS.with_borrow_mut(|l| l.push((n, q.left)));
            q
        }));
    }
    let q = crop::stack(parts);
    let k = 1.0 / width.max(1) as f32;
    STRIPS.set(LEFTS.with_borrow(|l| q.strips.iter().flat_map(|s| {
        let left = l.iter().find(|x| x.0 == s[0]).map_or(0, |x| x.1);
        [s[0] as f32 + 1.0, left as f32 * k, s[1] as f32 * k, s[2] as f32 * k, s[3] as f32 * k]
    }).collect()));
    if q.h == 0 {
        return std::ptr::null();
    }
    OUT.with_borrow_mut(|o| {
        *o = (q.px, q.w as u32, q.h as u32);
        o.0.as_ptr()
    })
}

/// Where the strips of the last question came from, five numbers each: the page from 1, then how
/// far left it was cut, its top here, its top on the page and its height, as parts of the page's width.
#[unsafe(no_mangle)]
pub extern "C" fn strips() -> *const f32 {
    STRIPS.with_borrow(|s| s.as_ptr())
}
#[unsafe(no_mangle)]
pub extern "C" fn strip_count() -> usize {
    STRIPS.with_borrow(|s| s.len() / 5)
}
