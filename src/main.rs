#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod calc;
mod content;
mod expr;
mod crop;
mod fmt;
mod fsrs;
mod grades;
mod merge;
mod model;
mod mol;
mod papers;
mod pdf;
mod questions;
mod reference;
mod rich;
mod rng;
mod session;
mod state;
mod store;
mod syllabus;
mod tex;
mod ui;

use eframe::egui::{ViewportBuilder, vec2};

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default().with_title("Revision").with_inner_size(vec2(1180.0, 820.0)).with_min_inner_size(vec2(860.0, 560.0)),
        centered: true,
        ..Default::default()
    };
    eframe::run_native("Revision", options, Box::new(|cc| Ok(Box::new(ui::App::new(&cc.egui_ctx, store::Store::open(store::data_dir()))))))
}
