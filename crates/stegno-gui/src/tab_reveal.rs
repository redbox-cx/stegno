//! Tab "Reveal": read hidden content from an image.

use eframe::egui;

/// Everything this tab has to remember between two frames.
#[derive(Default)]
pub struct RevealTab {}

impl RevealTab {
    /// Draws the tab.
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Reveal a message");
        ui.label("Not built yet.");
    }
}
