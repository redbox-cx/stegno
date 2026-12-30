//! The main app: remembers which tab is open and shows the tab bar.

use eframe::egui;

use crate::tab_analysis::AnalysisTab;
use crate::tab_hide::HideTab;
use crate::tab_reveal::RevealTab;

/// The three tabs of Stegno.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
enum Tab {
    #[default]
    Hide,
    Reveal,
    Analysis,
}

/// Everything the app has to remember between two frames. Every tab keeps its
/// own state here, so nothing is lost when the user switches tabs.
#[derive(Default)]
pub struct StegnoApp {
    current_tab: Tab,
    hide: HideTab,
    reveal: RevealTab,
    analysis: AnalysisTab,
}

impl eframe::App for StegnoApp {
    /// Called for every frame. egui is "immediate mode": the whole interface
    /// is described again each time. A new frame is only drawn when something
    /// happens (mouse, keyboard), so the app uses almost no CPU while idle.
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::Panel::top("tab_bar").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.current_tab, Tab::Hide, "Hide");
                ui.selectable_value(&mut self.current_tab, Tab::Reveal, "Reveal");
                ui.selectable_value(&mut self.current_tab, Tab::Analysis, "Analysis");
            });
        });

        egui::CentralPanel::default_margins().show(ui, |ui| match self.current_tab {
            Tab::Hide => self.hide.ui(ui),
            Tab::Reveal => self.reveal.ui(ui),
            Tab::Analysis => self.analysis.ui(ui),
        });
    }
}
