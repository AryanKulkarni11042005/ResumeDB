// Hides the extra console window on Windows (release builds only)
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod cosine;
mod db;
mod glove;
mod text;
mod tfidf;

use eframe::egui;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("ResumeDB")
            .with_inner_size([900.0, 650.0]),
        ..Default::default()
    };

    eframe::run_native(
        "ResumeDB",
        options,
        Box::new(|_cc| Ok(Box::new(app::ResumeApp::new()))),
    )
}
