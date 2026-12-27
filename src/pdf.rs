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
mod tests {
    use super::*;
    use std::time::Duration;
    /// Pages of the maths booklet that are meant to be empty.
    const BLANK: [usize; 4] = [44, 45, 46, 47];

    /// Goes online: run with `cargo test fetches -- --ignored`.
    #[test]
    #[ignore]
    fn fetches_and_draws_every_page() {
        let dir = std::env::temp_dir().join(format!("revision-pdf-{}", std::process::id()));
        let r = Reader::new(Context::default());
        let next = || r.replies.recv_timeout(Duration::from_secs(40)).unwrap();
        let mut cut = vec![];
        for (url, name, pages, trim) in crate::ui::booklet_sources() {
            let path = dir.join(name);
            r.fetch(url, &path);
            assert!(matches!(next(), Reply::Fetched(_, Ok(()))), "{name}");
            r.open(&path);
            let Reply::Opened(_, Ok(s)) = next() else { panic!("{name} didn’t open") };
            assert_eq!(s.len(), pages, "{name} has changed: check the contents list");
            for n in 0..s.len() {
                r.page(&path, n, 500);
                let Reply::Page { image: Some(i), .. } = next() else { panic!("{name} page {n}") };
                assert!(i.resolution()[0].abs_diff(500) < 2);
                // only blue chapter tabs may be hidden at the sides, never text
                let [w, h] = i.resolution();
                for (k, c) in i.pixels().iter().enumerate() {
                    let (x, y) = ((k % w) as f32 / w as f32, (k / w) as f32 / h as f32);
                    if n > 0 && c.b() < 128 && (0.1..0.9).contains(&y) && (x < trim[0] || x > 1.0 - trim[2]) {
                        cut.push(format!("{name} page {} at {x:.3}, {y:.3}", n + 1));
                    }
                }
                assert!(i.as_raw().iter().any(|b| *b < 90) || BLANK.contains(&n), "{name} page {n} is empty");
            }
        }
        let _ = std::fs::remove_dir_all(dir);
        assert!(cut.is_empty(), "{} points hidden: {:?}", cut.len(), cut.iter().step_by(cut.len() / 12 + 1).collect::<Vec<_>>());
    }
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
}
