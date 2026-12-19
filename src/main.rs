// Prevent console window on Windows in release builds
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod audio;
mod config;
mod contest;
mod cty;
mod export;
mod messages;
mod state;
mod station;
mod stats;
mod ui;

use app::ContestApp;

fn main() -> Result<(), eframe::Error> {
    let version = env!("CARGO_PKG_VERSION").replace('+', ".");
    let title = format!("CW Contest Trainer {version}");
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([800.0, 480.0])
            .with_min_inner_size([620.0, 430.0]),
        ..Default::default()
    };

    eframe::run_native(
        &title,
        options,
        Box::new(|cc| Ok(Box::new(ContestApp::new(cc)))),
    )
}
