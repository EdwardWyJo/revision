//! Draws one page of a PDF at a time into memory the page can copy from.

use hayro::hayro_interpret::InterpreterSettings;
use hayro::hayro_syntax::Pdf;
use hayro::vello_cpu::color::palette::css::WHITE;
use hayro::{PixmapSettings, RenderCache, RenderSettings};
use std::cell::RefCell;

thread_local! {
    static DOC: RefCell<Option<Pdf>> = const { RefCell::new(None) };
    static OUT: RefCell<(Vec<u8>, u32, u32)> = const { RefCell::new((vec![], 0, 0)) };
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
