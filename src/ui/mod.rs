//! The window: fonts, colours, the sidebar and which page is showing.

mod booklet;
mod keypad;
mod pages;
mod practice;
mod study;
mod widgets;

#[cfg(debug_assertions)]
pub mod shots;

use crate::rich::semibold;
use crate::store::{Score, Store, card_key, today};
use crate::syllabus::Subject;
use eframe::egui::{
    self, CentralPanel, Color32, FontData, FontDefinitions, FontFamily, FontId, Frame, Margin, Panel, RichText, ScrollArea, Sense, Stroke,
    TextStyle, Ui, vec2,
};
use std::sync::Arc;
use widgets::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Page {
    Today,
    Practice,
    Cards,
    Written,
    Test,
    Papers,
    Formulae,
    Topics,
    Mistakes,
    Settings,
}

const NAV: [(Page, &str); 10] = [
    (Page::Today, "Today"),
    (Page::Practice, "Practice"),
    (Page::Cards, "Flashcards"),
    (Page::Written, "Written questions"),
    (Page::Test, "Timed test"),
    (Page::Papers, "Past papers"),
    (Page::Formulae, "Formulae"),
    (Page::Mistakes, "Mistakes"),
    (Page::Topics, "Topics"),
    (Page::Settings, "Settings"),
];

pub struct App {
    pub store: Store,
    pub page: Page,
    subject: Option<Subject>,
    search: String,
    practice: Option<practice::Session>,
    cards: Option<study::CardRun>,
    new_card: study::NewCard,
    writing: study::Writing,
    open_topic: Option<&'static str>,
    open_mistake: Option<(u64, &'static str)>,
    learn_only: bool,
    all_exams: bool,
    test_paper: &'static str,
    test_minutes: u32,
    score: Score,
    booklet: booklet::Booklet,
}

/// Windows' own fonts, falling back to the built-in ones if any is missing.
fn fonts() -> FontDefinitions {
    let mut f = FontDefinitions::default();
    let dir = std::env::var_os("WINDIR").map_or("C:\\Windows".into(), std::path::PathBuf::from).join("Fonts");
    let mut have = |name: &str, file: &str, index: u32| {
        let Ok(bytes) = std::fs::read(dir.join(file)) else { return false };
        let mut d = FontData::from_owned(bytes);
        d.index = index;
        f.font_data.insert(name.into(), Arc::new(d));
        true
    };
    let ui = have("segoe", "segoeui.ttf", 0);
    let semi = have("segoe-semi", "seguisb.ttf", 0);
    let sym = have("symbols", "seguisym.ttf", 0);
    let mono = have("consolas", "consola.ttf", 0);
    let math = have("cambria-math", "cambria.ttc", 1);
    let italic = have("cambria-italic", "cambriai.ttf", 0);
    let bold = have("cambria-bold", "cambriab.ttf", 0);
    let base = f.families[&FontFamily::Proportional].clone();
    let with = |first: &[(bool, &str)]| -> Vec<String> {
        first.iter().filter(|x| x.0).map(|x| x.1.to_owned()).chain(base.iter().cloned()).collect()
    };
    let prop = with(&[(ui, "segoe"), (math, "cambria-math"), (sym, "symbols")]);
    let mut code = with(&[(mono, "consolas"), (sym, "symbols")]);
    if !mono {
        code = f.families[&FontFamily::Monospace].clone();
    }
    f.families.insert(FontFamily::Proportional, prop);
    f.families.insert(FontFamily::Monospace, code);
    f.families.insert(semibold(), with(&[(semi, "segoe-semi"), (ui, "segoe"), (math, "cambria-math"), (sym, "symbols")]));
    f.families.insert(crate::rich::math_family(), with(&[(math, "cambria-math"), (sym, "symbols")]));
    f.families.insert(crate::rich::italic_family(), with(&[(italic, "cambria-italic"), (math, "cambria-math"), (sym, "symbols")]));
    f.families.insert(crate::rich::math_bold_family(), with(&[(bold, "cambria-bold"), (math, "cambria-math"), (sym, "symbols")]));
    f
}

impl App {
    pub fn new(ctx: &egui::Context, store: Store) -> App {
        ctx.set_fonts(fonts());
        let app = App {
            store,
            page: Page::Today,
            subject: None,
            search: String::new(),
            practice: None,
            cards: None,
            new_card: Default::default(),
            writing: Default::default(),
            open_topic: None,
            open_mistake: None,
            learn_only: false,
            all_exams: false,
            test_paper: "ma1",
            test_minutes: 30,
            score: Score { paper: "ma1".into(), series: String::new(), day: today(), marks: 0, out_of: 100, lost_on: String::new() },
            booklet: booklet::Booklet::new(crate::store::booklets_dir()),
        };
        app.apply_settings(ctx);
        app
    }

    pub fn apply_settings(&self, ctx: &egui::Context) {
        let s = &self.store.state.settings;
        let p = palette(s.dark);
        ctx.set_theme(if s.dark { egui::Theme::Dark } else { egui::Theme::Light });
        ctx.set_zoom_factor(s.zoom.clamp(0.7, 1.6));
        ctx.all_styles_mut(|st| {
            st.text_styles = [
                (TextStyle::Heading, FontId::new(24.0, semibold())),
                (TextStyle::Body, FontId::proportional(16.0)),
                (TextStyle::Button, FontId::proportional(15.0)),
                (TextStyle::Small, FontId::proportional(13.0)),
                (TextStyle::Monospace, FontId::monospace(15.0)),
            ]
            .into();
            st.spacing.item_spacing = vec2(8.0, 6.0);
            st.spacing.interact_size.y = 34.0;
            st.spacing.button_padding = vec2(10.0, 6.0);
            st.spacing.icon_width = 20.0;
            st.spacing.icon_width_inner = 12.0;
            let v = &mut st.visuals;
            v.override_text_color = Some(p.text);
            v.panel_fill = p.bg;
            v.window_fill = p.surface;
            v.window_stroke = Stroke::new(1.0, p.line);
            v.extreme_bg_color = mix(p.surface, p.bg, 0.6);
            v.text_edit_bg_color = Some(mix(p.surface, p.bg, 0.6));
            v.faint_bg_color = mix(p.surface, p.muted, 0.13);
            v.hyperlink_color = p.accent;
            v.selection.bg_fill = mix(p.surface, p.accent, 0.28);
            v.selection.stroke = Stroke::new(1.5, p.accent);
            let w = &mut v.widgets;
            for (x, fill, line) in [
                (&mut w.noninteractive, p.surface, p.line),
                (&mut w.inactive, p.surface, mix(p.line, p.muted, 0.35)),
                (&mut w.hovered, mix(p.surface, p.muted, 0.10), p.muted),
                (&mut w.active, mix(p.surface, p.muted, 0.18), p.accent),
                (&mut w.open, p.surface, p.accent),
            ] {
                x.bg_fill = fill;
                x.weak_bg_fill = fill;
                x.bg_stroke = Stroke::new(1.0, line);
                x.fg_stroke = Stroke::new(1.5, p.text);
                x.corner_radius = 6.0.into();
                x.expansion = 0.0;
            }
        });
    }

    fn sidebar(&mut self, ui: &mut Ui) {
        let p = pal(ui);
        let now = today();
        ui.add_space(6.0);
        ui.label(RichText::new("Revision").font(FontId::new(20.0, semibold())));
        ui.add_space(10.0);
        ui.spacing_mut().item_spacing.y = 2.0;
        let st = &self.store.state;
        let due = st.card_queue(None, now).iter().filter(|c| st.items.contains_key(&card_key(&c.id))).count();
        let wrong = st.mistakes.iter().filter(|m| !m.fixed).count();
        let testing = self.practice.as_ref().is_some_and(|s| s.test.is_some());
        let current = if testing && self.page == Page::Practice { Page::Test } else { self.page };
        for (page, name) in NAV {
            let on = current == page;
            let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 36.0), Sense::click());
            resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, name));
            let fill = if on { mix(p.side, p.accent, 0.18) } else if resp.hovered() { mix(p.side, p.muted, 0.12) } else { Color32::TRANSPARENT };
            ui.painter().rect_filled(r, 6.0, fill);
            if resp.has_focus() {
                ui.painter().rect_stroke(r, 6.0, Stroke::new(2.0, p.accent), egui::StrokeKind::Inside);
            }
            let font = if on { FontId::new(15.5, semibold()) } else { FontId::proportional(15.5) };
            ui.painter().text(r.left_center() + vec2(12.0, 0.0), egui::Align2::LEFT_CENTER, name, font, p.text);
            let count = match page {
                Page::Cards => due,
                Page::Mistakes => wrong,
                _ => 0,
            };
            if count > 0 {
                ui.painter().text(r.right_center() - vec2(12.0, 0.0), egui::Align2::RIGHT_CENTER, count, FontId::proportional(14.0), p.muted);
            }
            if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                // a test in progress is reopened, not replaced
                self.page = if testing && page == Page::Test { Page::Practice } else { page };
                self.search.clear();
            }
        }
        ui.add_space(14.0);
        let text = if self.booklet.open { "Hide formula booklet" } else { "Formula booklet" };
        if button(ui, text).on_hover_text("F1").clicked() {
            self.booklet.toggle();
        }
    }

    pub fn draw(&mut self, ui: &mut Ui) {
        let p = pal(ui);
        Panel::left("nav")
            .exact_size(208.0)
            .resizable(false)
            .show_separator_line(false)
            .frame(Frame::new().fill(p.side).inner_margin(Margin::symmetric(12, 14)))
            .show(ui, |ui| self.sidebar(ui));
        if ui.input(|i| i.key_pressed(egui::Key::F1)) {
            self.booklet.toggle();
        }
        if self.booklet.open {
            // always leave room to work in
            let most = (ui.available_width() - 380.0).max(240.0);
            Panel::right("booklet")
                .resizable(true)
                .default_size(470.0)
                .size_range(240.0..=most)
                .frame(Frame::new().fill(p.surface).inner_margin(Margin::symmetric(12, 14)))
                .show(ui, |ui| self.booklet_panel(ui));
        }
        CentralPanel::default().frame(Frame::new().fill(p.bg)).show(ui, |ui| {
            // each page, and each question, keeps its own scroll position
            let place = (self.page, self.practice.as_ref().map(|s| s.at), self.cards.as_ref().map(|c| c.run.at), self.writing.id.clone());
            ScrollArea::vertical().id_salt(place).auto_shrink([false, false]).show(ui, |ui| {
                let w = (ui.available_width() - 64.0).min(900.0);
                let side = ((ui.available_width() - w) / 2.0).max(32.0);
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    ui.add_space(side);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                        ui.set_width(w);
                        ui.add_space(26.0);
                        self.notice(ui);
                        match self.page {
                            Page::Today => self.today_page(ui),
                            Page::Practice => self.practice_page(ui),
                            Page::Cards => self.cards_page(ui),
                            Page::Written => self.written_page(ui),
                            Page::Test => self.test_page(ui),
                            Page::Papers => self.papers_page(ui),
                            Page::Formulae => self.formulae_page(ui),
                            Page::Topics => self.topics_page(ui),
                            Page::Mistakes => self.mistakes_page(ui),
                            Page::Settings => self.settings_page(ui),
                        }
                        ui.add_space(40.0);
                    });
                });
            });
        });
    }

    fn notice(&mut self, ui: &mut Ui) {
        if let Some(n) = self.store.notice.clone() {
            note(ui, pal(ui).warn, &n);
            if small(ui, "OK").clicked() {
                self.store.notice = None;
            }
            ui.add_space(10.0);
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        self.draw(ui);
        #[cfg(debug_assertions)]
        shots::step(self, ui.ctx());
    }
    fn on_exit(&mut self) {
        self.store.save();
    }
}

/// Address, file name, number of pages and hidden edges of each booklet.
#[cfg(test)]
pub fn booklet_sources() -> [(&'static str, &'static str, usize, [f32; 4]); 2] {
    use booklet::Book::*;
    [(Maths, 48), (Physics, 8)].map(|(b, n)| (b.source().unwrap().1, b.file().unwrap(), n, b.trim()))
}
