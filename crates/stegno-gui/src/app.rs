//! The main app: remembers which tab is open and shows the tab bar.

use eframe::egui;

use crate::{tab_analysis, tab_experiment, tab_hide, tab_reveal};

/// The four tabs of Stegno.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
enum Tab {
    #[default]
    Hide,
    Reveal,
    Analysis,
    Experiment,
}

/// Everything the app has to remember between two frames.
/// TODO: add the state of each tab here (loaded image, password, ...).
#[derive(Default)]
pub struct StegnoApp {
    current_tab: Tab,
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
                ui.selectable_value(&mut self.current_tab, Tab::Experiment, "Experiment");
            });
        });

        egui::CentralPanel::default_margins().show(ui, |ui| match self.current_tab {
            Tab::Hide => tab_hide::show(ui),
            Tab::Reveal => tab_reveal::show(ui),
            Tab::Analysis => tab_analysis::show(ui),
            Tab::Experiment => tab_experiment::show(ui),
        });
    }
}
