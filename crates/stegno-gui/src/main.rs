//! Stegno desktop app (egui / eframe).
//!
//! This file only opens the window. The app itself is in `app.rs`,
//! every tab has its own file.

mod app;
mod tab_analysis;
mod tab_hide;
mod tab_reveal;
mod theme;
mod widgets;
mod worker;

use eframe::egui;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Stegno")
            .with_inner_size([1280.0, 800.0]),
        ..Default::default()
    };

    // Opens the window, then calls `StegnoApp::ui` for every frame
    // until the window is closed.
    eframe::run_native(
        "Stegno",
        options,
        Box::new(|_creation_context| Ok(Box::new(app::StegnoApp::default()))),
    )
}
