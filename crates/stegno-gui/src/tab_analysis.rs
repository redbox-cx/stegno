//! Tab "Analysis": measure how visible and how detectable a change is.

use eframe::egui;

/// Everything this tab has to remember between two frames.
#[derive(Default)]
pub struct AnalysisTab {}

impl AnalysisTab {
    /// Draws the tab.
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Analysis");
        ui.label("Not built yet.");
    }
}
