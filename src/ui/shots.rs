//! Debug builds only: set REVISION_SHOTS to a folder to photograph every page.

use super::{App, Page};
use crate::model::Answer;
use crate::store::{Level, Score, today};
use crate::syllabus::TOPICS;
use chrono::Days;
use eframe::egui::{self, ScreenshotCallback, ViewportCommand};
use std::cell::Cell;
use std::io::BufWriter;
use std::sync::atomic::{AtomicUsize, Ordering};

type Scene = (&'static str, fn(&mut App));

fn ask(a: &mut App, skill: &'static str, seed: u64, page: Page) {
    a.start("Mixed practice", &[skill, "m.int.de", "p.cap.discharge", "c.bool.kmap"], page);
    let s = a.practice.as_mut().unwrap();
    s.items[0] = super::practice::Attempt::new(skill, seed).unwrap();
}

const SCENES: &[Scene] = &[
    ("01-first-run", |a| a.page = Page::Today),
    ("02-today", |a| {
        demo(a);
        a.page = Page::Today;
    }),
    ("03-question", |a| {
        ask(a, "m.diff.quotient", 4, Page::Today);
        a.practice.as_mut().unwrap().items[0].typed[0] = "(2x+1)/(x-3)^2".into();
    }),
    ("04-solution", |a| {
        ask(a, "p.quant.photo", 3, Page::Today);
        let s = a.practice.as_mut().unwrap();
        let q = &mut s.items[0];
        for (i, f) in q.q.fields.iter().enumerate() {
            q.typed[i] = if let Answer::Num { v, .. } = f.answer { format!("{:e}", crate::fmt::round_sf(v, 3)) } else { "0".into() };
        }
        s.check_current();
    }),
    ("05-network", |a| ask(a, "d.net.dijkstra", 5, Page::Today)),
    ("06-simplex", |a| ask(a, "d.lp.simplex", 2, Page::Today)),
    ("07-code", |a| ask(a, "c.prog.recursion", 2, Page::Today)),
    ("08-choice", |a| ask(a, "a.star.class", 2, Page::Today)),
    ("09-practice", |a| {
        a.practice = None;
        a.page = Page::Practice;
    }),
    ("10-card", |a| {
        let v: Vec<_> = a.store.state.all_cards().into_iter().filter(|c| c.topic.id == "f.de").collect();
        a.start_cards(v, Page::Cards);
        let c = a.cards.as_mut().unwrap();
        c.run.at = 1;
        c.run.shown = true;
    }),
    ("11-cards", |a| {
        a.cards = None;
        a.open_topic = Some("m.alg");
        a.page = Page::Cards;
    }),
    ("12-written", |a| a.page = Page::Written),
    ("13-marking", |a| {
        let id = crate::content::written().iter().find(|w| w.topic.id == "p.mag").unwrap().id.clone();
        a.open_written(&id);
        a.writing.text = "The moving magnet changes the flux through the copper, so an emf is induced. This drives eddy currents.".into();
        a.writing.marking = true;
        a.writing.ticks[0] = true;
        a.writing.ticks[1] = true;
    }),
    ("14-test-setup", |a| a.page = Page::Test),
    ("15-test", |a| {
        a.test_paper = "fs1";
        a.begin_test();
    }),
    ("16-test-marked", |a| a.practice.as_mut().unwrap().finish_test()),
    ("17-papers", |a| {
        a.practice = None;
        a.page = Page::Papers;
    }),
    ("18-formulae", |a| a.page = Page::Formulae),
    ("19-mistakes", |a| a.page = Page::Mistakes),
    ("20-topics", |a| a.page = Page::Topics),
    ("21-settings", |a| a.page = Page::Settings),
    ("24-booklet", |a| {
        ask(a, "m.diff.quotient", 4, Page::Today);
        a.booklet.open = true;
        a.booklet.go(3);
        a.practice.as_mut().unwrap().items[0].typed[0] = "(3x²√(x+1))/(2π)".into();
    }),
    ("25-booklet-physics", |a| ask(a, "p.quant.photo", 4, Page::Today)),
    ("26-booklet-cs", |a| ask(a, "c.data.float", 4, Page::Today)),
    ("30-written-keys", |a| {
        a.booklet.open = false;
        a.writing.marking = false;
        a.page = Page::Written;
    }),
    ("28-keys", |a| {
        a.booklet.open = false;
        ask(a, "f.complex.modarg", 7, Page::Today);
        a.practice.as_mut().unwrap().items[0].typed[0] = "7√2".into();
    }),
    ("29-booklet-table", |a| {
        ask(a, "fs.hyp.pois", 4, Page::Today);
        a.booklet.open = true;
    }),
    ("31-table", |a| a.booklet.go(99)),
    ("27-booklet-closed", |a| a.booklet.open = false),
    ("22-dark-today", |a| {
        a.store.state.settings.dark = true;
        a.page = Page::Today;
    }),
    ("23-dark-question", |a| ask(a, "f.matrix.det", 5, Page::Today)),
];

/// Made-up progress, used only in pictures and tests.
pub fn demo(a: &mut App) {
    use crate::fsrs::Grade::*;
    let now = today();
    let st = &mut a.store.state;
    let mut r = crate::rng::Rng::new(11);
    for (i, t) in TOPICS.iter().enumerate() {
        let l = [Level::Okay, Level::Strong, Level::Okay, Level::Weak, Level::Okay, Level::NotTaught][i % 6];
        st.levels.insert(t.id.into(), l);
    }
    for back in (0..26u64).rev().filter(|d| d % 6 != 5) {
        let day = now - Days::new(back);
        for _ in 0..r.int(4, 14) {
            let s = r.pick(crate::questions::all());
            let g = r.pick(&[Good, Good, Good, Hard, Again]);
            let out = s.question(1).marks as f32;
            let got = match g {
                Again => 0.0,
                Hard => out / 2.0,
                _ => out,
            };
            st.record(&crate::store::skill_key(s.id), crate::syllabus::topic(s.topic).unwrap(), g, got, out, r.int(90, 300) as u32, day);
            if g == Again && back < 9 {
                st.mistakes.push(crate::store::Mistake { skill: s.id.into(), seed: r.int(1, 999) as u64, day, typed: vec![], ..Default::default() });
            }
        }
        for c in st.card_queue(None, day) {
            st.record(&crate::store::card_key(&c.id), c.topic, r.pick(&[Good, Good, Hard, Again]), 1.0, 1.0, 9, day);
        }
    }
    for (p, y, m) in [("ma1", "June 2019", 58), ("ma2", "June 2019", 63), ("ma1", "June 2022", 61), ("ma2", "June 2022", 72), ("ma1", "June 2023", 78)] {
        st.scores.push(Score { paper: p.into(), series: y.into(), day: now, marks: m, out_of: 100, lost_on: "Integration by parts, one careless sign".into(), ..Default::default() });
    }
}

pub static WANT: AtomicUsize = AtomicUsize::new(0);
static TAKEN: AtomicUsize = AtomicUsize::new(0);
thread_local! {
    static FRAME: Cell<u32> = const { Cell::new(0) };
}

/// Sets up a scene, waits for it to settle, saves it and moves on.
pub fn step(app: &mut App, ctx: &egui::Context) {
    let Some(dir) = std::env::var_os("REVISION_SHOTS") else { return };
    // the scenes fill in made-up progress, which must never reach the real folder
    assert!(std::env::var_os("REVISION_DATA_DIR").is_some(), "set REVISION_DATA_DIR to a scratch folder too");
    ctx.request_repaint();
    let i = WANT.load(Ordering::SeqCst);
    let f = FRAME.get();
    FRAME.set(f + 1);
    if f == 0 {
        match SCENES.get(i) {
            Some(s) => (s.1)(app),
            None => return ctx.send_viewport_cmd(ViewportCommand::Close),
        }
        app.apply_settings(ctx);
    } else if f == 8 {
        let path = std::path::Path::new(&dir).join(format!("{}.png", SCENES[i].0));
        ctx.send_viewport_cmd(ViewportCommand::Screenshot(ScreenshotCallback::new(move |img| {
            let file = BufWriter::new(std::fs::File::create(path).unwrap());
            let mut e = png::Encoder::new(file, img.resolution()[0] as u32, img.resolution()[1] as u32);
            e.set_color(png::ColorType::Rgba);
            e.set_depth(png::BitDepth::Eight);
            e.write_header().unwrap().write_image_data(img.as_raw()).unwrap();
            TAKEN.fetch_add(1, Ordering::SeqCst);
        })));
    } else if TAKEN.load(Ordering::SeqCst) > i {
        WANT.store(i + 1, Ordering::SeqCst);
        FRAME.set(0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::Store;
    use eframe::egui::{Event, Key, Modifiers, RawInput, Rect, pos2};

    fn app(name: &str) -> (egui::Context, App) {
        let d = std::env::temp_dir().join(format!("revision-ui-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let ctx = egui::Context::default();
        let a = App::new(&ctx, Store::open(d));
        (ctx, a)
    }
    fn frame(ctx: &egui::Context, a: &mut App, events: Vec<Event>, w: f32) {
        let input = RawInput { screen_rect: Some(Rect::from_min_max(pos2(0.0, 0.0), pos2(w, 800.0))), events, ..Default::default() };
        let mut out = ctx.run_ui(input, |ui| a.draw(ui));
        out.textures_delta.clear();
    }
    fn key(key: Key) -> Vec<Event> {
        [true, false].map(|pressed| Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: Modifiers::NONE }).into()
    }

    #[test]
    fn every_page_draws_at_any_size() {
        let (ctx, mut a) = app("pages");
        for (_, set) in SCENES {
            set(&mut a);
            for w in [1200.0, 760.0, 1200.0] {
                frame(&ctx, &mut a, vec![], w);
            }
        }
        let _ = std::fs::remove_dir_all(&a.store.dir);
    }

    #[test]
    fn a_question_from_start_to_finish_by_keyboard() {
        let (ctx, mut a) = app("keys");
        a.start("t", &["m.quad.square", "p.mat.young"], Page::Today);
        frame(&ctx, &mut a, vec![], 1200.0);
        frame(&ctx, &mut a, vec![Event::Text("99".into())], 1200.0);
        assert_eq!(a.practice.as_ref().unwrap().items[0].typed[0], "99", "the first box has the cursor");
        let fields = a.practice.as_ref().unwrap().items[0].q.fields.clone();
        for t in &mut a.practice.as_mut().unwrap().items[0].typed {
            *t = "99".into();
        }
        frame(&ctx, &mut a, key(Key::Enter), 1200.0);
        assert!(!a.practice.as_ref().unwrap().items[0].done, "a second try is allowed");
        assert!(a.store.state.log.is_empty());
        for (i, f) in fields.iter().enumerate() {
            a.practice.as_mut().unwrap().items[0].typed[i] = f.model_answer();
        }
        frame(&ctx, &mut a, key(Key::Enter), 1200.0);
        let s = a.practice.as_ref().unwrap();
        assert!(s.items[0].done && s.at == 0);
        assert_eq!(s.items[0].got, 2.0, "half marks on the second try, rounded to a whole mark");
        assert_eq!(a.store.state.log.len(), 1);
        assert!(a.store.state.mistakes.is_empty());
        frame(&ctx, &mut a, key(Key::Enter), 1200.0);
        assert_eq!(a.practice.as_ref().unwrap().at, 1);
        // two wrong answers: saved as a mistake, and a similar one is added
        for _ in 0..2 {
            for t in &mut a.practice.as_mut().unwrap().items[1].typed {
                *t = "123456".into();
            }
            frame(&ctx, &mut a, key(Key::Enter), 1200.0);
        }
        assert_eq!(a.store.state.mistakes.len(), 1);
        frame(&ctx, &mut a, key(Key::Enter), 1200.0);
        assert_eq!(a.practice.as_ref().unwrap().items.len(), 3);
        assert_eq!(a.store.state.items.len(), 2);
        let _ = std::fs::remove_dir_all(&a.store.dir);
    }

    #[test]
    fn a_surd_by_the_keys() {
        let (ctx, mut a) = app("surd");
        a.start("t", &["f.complex.modarg"], Page::Today);
        a.practice.as_mut().unwrap().items[0] = super::super::practice::Attempt::new("f.complex.modarg", 7).unwrap();
        frame(&ctx, &mut a, vec![], 1200.0);
        frame(&ctx, &mut a, vec![Event::Text("7".into())], 1200.0);
        let id = ctx.memory(|m| m.focused()).unwrap();
        let key = super::super::keypad::NUMBER[0];
        super::super::keypad::press(&ctx, id, &mut a.practice.as_mut().unwrap().items[0].typed[0], &key);
        frame(&ctx, &mut a, vec![Event::Text("2".into())], 1200.0);
        let at = &a.practice.as_ref().unwrap().items[0];
        assert_eq!(at.typed[0], "7√(2)");
        assert_eq!(at.q.fields[0].check(&at.typed[0]), crate::model::Verdict::Right);
        for t in ["s", "q", "r", "t", "3"] {
            frame(&ctx, &mut a, vec![Event::Text(t.into())], 1200.0);
        }
        assert_eq!(a.practice.as_ref().unwrap().items[0].typed[0], "7√(2√3)");
        let _ = std::fs::remove_dir_all(&a.store.dir);
    }

    #[test]
    fn cards_by_keyboard() {
        let (ctx, mut a) = app("cards");
        let q = a.store.state.card_queue(None, today());
        let n = q.len();
        a.start_cards(q, Page::Today);
        for i in 0..n {
            frame(&ctx, &mut a, key(Key::Space), 1200.0);
            frame(&ctx, &mut a, key(if i == 0 { Key::Num1 } else { Key::Num3 }), 1200.0);
        }
        assert_eq!(a.store.state.items.len(), n);
        assert_eq!(a.cards.as_ref().unwrap().run.queue.len(), n + 1, "the forgotten card comes round again");
        frame(&ctx, &mut a, key(Key::Space), 1200.0);
        frame(&ctx, &mut a, key(Key::Num3), 1200.0);
        assert_eq!(a.store.state.log.len(), n);
        frame(&ctx, &mut a, vec![], 1200.0);
        frame(&ctx, &mut a, key(Key::Enter), 1200.0);
        assert!(a.cards.is_none() && a.page == Page::Today);
        let _ = std::fs::remove_dir_all(&a.store.dir);
    }

    #[test]
    fn a_test_is_marked_at_the_end() {
        let (ctx, mut a) = app("test");
        a.begin_test();
        let s = a.practice.as_mut().unwrap();
        for i in &mut s.items {
            i.typed = i.q.fields.iter().map(|f| f.model_answer()).collect();
        }
        s.finish_test();
        let (got, out) = s.marks();
        assert!((got - out as f32).abs() < 1e-3 && (20..=36).contains(&out), "{got} of {out}");
        frame(&ctx, &mut a, vec![], 1200.0);
        let _ = std::fs::remove_dir_all(&a.store.dir);
    }
}
