//! Tab "Hide": hide a text or file in an image.

use eframe::egui;

/// Everything this tab has to remember between two frames.
#[derive(Default)]
pub struct HideTab {}

impl HideTab {
    /// Draws the tab.
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Hide a message");
        ui.label("Not built yet.");
    }
}
