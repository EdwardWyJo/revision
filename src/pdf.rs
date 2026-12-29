//! Fetches and draws PDF pages. All of it happens on one background thread, so
//! turning pages never freezes the window.

use eframe::egui::{ColorImage, Context, Vec2};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use hayro::hayro_interpret::InterpreterSettings;
use hayro::hayro_syntax::Pdf;
use hayro::vello_cpu::color::palette::css::WHITE;
use hayro::{PixmapSettings, RenderCache, RenderSettings};
use windows::Win32::System::Com::Urlmon::URLDownloadToFileW;
use windows::core::HSTRING;

pub enum Reply {
    /// The size of every page, in points.
    Opened(PathBuf, Result<Vec<Vec2>, String>),
    Fetched(PathBuf, Result<(), String>),
    Page { path: PathBuf, page: usize, width: u32, image: Option<ColorImage> },
}

enum Job {
    Fetch(&'static str, PathBuf),
    Open(PathBuf),
    Page(PathBuf, usize, u32),
}

pub struct Reader {
    jobs: Sender<Job>,
    pub replies: Receiver<Reply>,
}

impl Reader {
    pub fn new(ctx: Context) -> Reader {
        let (jobs, todo) = channel();
        let (tx, replies) = channel();
        std::thread::spawn(move || work(todo, tx, ctx));
        Reader { jobs, replies }
    }
    pub fn open(&self, path: &Path) {
        let _ = self.jobs.send(Job::Open(path.into()));
    }
    pub fn fetch(&self, url: &'static str, path: &Path) {
        let _ = self.jobs.send(Job::Fetch(url, path.into()));
    }
    pub fn page(&self, path: &Path, page: usize, width: u32) {
        let _ = self.jobs.send(Job::Page(path.into(), page, width));
    }
}

fn work(todo: Receiver<Job>, tx: Sender<Reply>, ctx: Context) {
    let mut docs: Vec<(PathBuf, Pdf)> = vec![];
    let mut waiting: Vec<Job> = vec![];
    loop {
        if waiting.is_empty() {
            match todo.recv() {
                Ok(j) => waiting.push(j),
                Err(_) => return,
            }
        }
        waiting.extend(todo.try_iter());
        // the page asked for last is the one being looked at
        let reply = match waiting.pop() {
            Some(Job::Open(path)) => {
                let r = load(&path).and_then(|d| Ok((sizes(&d)?, d)));
                let r = match r {
                    Ok((s, d)) => {
                        docs.retain(|x| x.0 != path);
                        docs.push((path.clone(), d));
                        Ok(s)
                    }
                    Err(e) => Err(e.to_string()),
                };
                Reply::Opened(path, r)
            }
            Some(Job::Fetch(url, path)) => {
                let r = fetch(url, &path).map_err(|e| e.to_string());
                Reply::Fetched(path, r)
            }
            Some(Job::Page(path, page, width)) => {
                let image = docs.iter().find(|d| d.0 == path).and_then(|d| render(&d.1, page, width));
                Reply::Page { path, page, width, image }
            }
            None => continue,
        };
        if tx.send(reply).is_err() {
            return;
        }
        ctx.request_repaint();
    }
}

type Res<T> = Result<T, Box<dyn std::error::Error>>;

/// Downloads a booklet, keeping it only if it really is a PDF.
fn fetch(url: &str, path: &Path) -> Res<()> {
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d)?;
    }
    let part = path.with_extension("part");
    unsafe { URLDownloadToFileW(None, &HSTRING::from(url), &HSTRING::from(part.as_path()), 0, None)? };
    if !std::fs::read(&part)?.starts_with(b"%PDF") {
        let _ = std::fs::remove_file(&part);
        return Err("the website didn’t send a PDF".into());
    }
    Ok(std::fs::rename(part, path)?)
}

fn load(path: &Path) -> Res<Pdf> {
    Pdf::new(std::fs::read(path)?).map_err(|e| format!("{e:?}").into())
}

fn sizes(d: &Pdf) -> Res<Vec<Vec2>> {
    let s: Vec<Vec2> = d.pages().iter().map(|p| Vec2::from(p.render_dimensions())).collect();
    if s.is_empty() || s.iter().any(|s| s.x < 1.0 || s.y < 1.0) { Err("it has no pages".into()) } else { Ok(s) }
}

fn render(d: &Pdf, page: usize, width: u32) -> Option<ColorImage> {
    let p = d.pages().get(page)?;
    let scale = width as f32 / p.render_dimensions().0;
    let to = PixmapSettings { x_scale: scale, y_scale: scale, bg_color: WHITE };
    let m = hayro::render(p, &RenderCache::new(), &InterpreterSettings::default(), &RenderSettings::default(), &to);
    Some(ColorImage::from_rgba_premultiplied([m.width() as usize, m.height() as usize], m.data_as_u8_slice()))
}

#[cfg(test)]
mod sheet {
    use super::*;
    /// Draws every page of a file side by side, for looking at by eye.
    #[test]
    #[ignore]
    fn contact_sheet() {
        let (src, dst) = (std::env::var("SHEET_IN").unwrap(), std::env::var("SHEET_OUT").unwrap());
        let (from, to): (usize, usize) = (std::env::var("SHEET_FROM").unwrap().parse().unwrap(), std::env::var("SHEET_TO").unwrap().parse().unwrap());
        let pdf = Pdf::new(std::fs::read(src).unwrap()).unwrap();
        let (cache, set) = (RenderCache::new(), InterpreterSettings::default());
        let pages: Vec<_> = pdf.pages().iter().take(to).skip(from).map(|p| {
            let k = 420.0 / p.render_dimensions().0;
            hayro::render(p, &cache, &set, &RenderSettings::default(), &PixmapSettings { x_scale: k, y_scale: k, bg_color: WHITE })
        }).collect();
        let (cols, h) = (4, pages.iter().map(|p| p.height() as usize).max().unwrap());
        let (w, rows) = (420 * cols, pages.len().div_ceil(cols));
        let mut out = vec![255u8; w * h * rows * 3];
        for (i, p) in pages.iter().enumerate() {
            let data = p.data_as_u8_slice();
            for y in 0..p.height() as usize {
                for x in 0..(p.width() as usize).min(420) {
                    let o = ((i / cols * h + y) * w + i % cols * 420 + x) * 3;
                    out[o..o + 3].copy_from_slice(&data[(y * p.width() as usize + x) * 4..][..3]);
                }
            }
        }
        let mut e = png::Encoder::new(std::fs::File::create(dst).unwrap(), w as u32, (h * rows) as u32);
        e.set_color(png::ColorType::Rgb);
        e.write_header().unwrap().write_image_data(&out).unwrap();
    }

    /// Cuts every question out of every paper on this computer, and draws some to look at.
    #[test]
    #[ignore]
    fn all_questions() {
        let want: Vec<String> = std::env::var("CROP_IDS").unwrap_or_default().split(',').map(String::from).collect();
        let dir = std::env::var("CROP_OUT").unwrap_or_default();
        let set = InterpreterSettings::default();
        for p in crate::papers::all().iter().filter(|p| want.iter().any(|w| p.id().starts_with(w.split(':').next().unwrap()))) {
            let Ok(bytes) = std::fs::read(format!("papers/{}-q.pdf", p.id())) else { continue };
            let pdf = Pdf::new(bytes).unwrap();
            let cache = RenderCache::new();
            let page = |n: usize| {
                let g = &pdf.pages()[n - 1];
                let k = 700.0 / g.render_dimensions().0;
                let m = hayro::render(g, &cache, &set, &RenderSettings::default(), &PixmapSettings { x_scale: k, y_scale: k, bg_color: WHITE });
                crate::crop::Image { w: m.width() as usize, h: m.height() as usize, px: m.data_as_u8_slice().to_vec(), ..Default::default() }
            };
            let mut line = format!("{}:", p.id());
            let mut dropped = vec![];
            for (i, part) in p.parts.iter().enumerate() {
                let end = p.span(i, pdf.pages().len()).1;
                let (top, bottom) = (part.top, p.bottom(i, pdf.pages().len()));
                let bits: Vec<_> = (part.page..end).filter_map(|n| crate::crop::question(&page(n), n == part.page || n == part.last, if n == part.page { top } else { 0.0 }, if n + 1 == end { bottom } else { 1.0 }).or_else(|| { dropped.push(n); None })).collect();
                let used = bits.len();
                let q = crate::crop::stack(bits);
                line += &format!(" {}={}x{}/{}of{}", part.label, q.w, q.h, used, end - part.page);
                if want.contains(&format!("{}:{}", p.id(), part.label)) {
                    let f = std::fs::File::create(format!("{dir}/{}-{}.png", p.id(), part.label)).unwrap();
                    let mut e = png::Encoder::new(f, q.w as u32, q.h as u32);
                    e.set_color(png::ColorType::Rgba);
                    e.write_header().unwrap().write_image_data(&q.px).unwrap();
                }
            }
            println!("{line}");
            println!("DROPPED {} {dropped:?}", p.id());
        }
    }
}

#[cfg(test)]
mod rows {
    use hayro::hayro_interpret::InterpreterSettings;
    use hayro::hayro_syntax::Pdf;
    use hayro::vello_cpu::color::palette::css::WHITE;
    use hayro::{PixmapSettings, RenderCache, RenderSettings};

    /// Prints how far down each page there is ink in the strip where AQA prints question numbers.
    #[test]
    #[ignore]
    fn number_rows() {
        let set = InterpreterSettings::default();
        let want = std::env::var("ROWS").unwrap_or_default();
        let mut files: Vec<_> = std::fs::read_dir("papers").unwrap().flatten().map(|f| f.path()).filter(|p| {
            let n = p.file_name().unwrap().to_string_lossy().to_string();
            n.starts_with(&want) && n.ends_with("-q.pdf")
        }).collect();
        files.sort();
        std::thread::scope(|s| {
            for part in files.chunks(files.len().div_ceil(6).max(1)) {
                let set = &set;
                s.spawn(move || for f in part {
                    let pdf = Pdf::new(std::fs::read(f).unwrap()).unwrap();
                    let cache = RenderCache::new();
                    for (i, g) in pdf.pages().iter().enumerate().skip(1) {
                        let k = 600.0 / g.render_dimensions().0;
                        let m = hayro::render(g, &cache, set, &RenderSettings::default(), &PixmapSettings { x_scale: k, y_scale: k, bg_color: WHITE });
                        let (w, h, px) = (m.width() as usize, m.height() as usize, m.data_as_u8_slice());
                        let ink = |y: usize| (w * 78 / 1000..w * 118 / 1000).any(|x| px[(y * w + x) * 4] < 110);
                        let (mut out, mut from) = (vec![], None);
                        for y in h * 4 / 100..h * 94 / 100 {
                            match (ink(y), from) {
                                (true, None) => from = Some(y),
                                (false, Some(a)) => { out.push(format!("{:.1}-{:.1}", a as f32 * 100.0 / h as f32, y as f32 * 100.0 / h as f32)); from = None }
                                _ => {}
                            }
                        }
                        println!("ROW {} {} {}", f.file_stem().unwrap().to_string_lossy(), i + 1, out.join(" "));
                    }
                });
            }
        });
    }
}
