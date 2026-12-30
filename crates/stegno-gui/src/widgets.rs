//! Building blocks shared by all tabs, so they look and behave the same.

// Nothing calls this module yet. Remove this line once it is used.
#![allow(dead_code)]

use std::path::PathBuf;

use eframe::egui;

/// Decides colour and icon of a [`message`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageKind {
    Info,
    Success,
    Warning,
    Error,
}

/// Shows a short message to the user.
pub fn message(_ui: &mut egui::Ui, _kind: MessageKind, _text: &str) {
    todo!()
}

/// Shows how much of the capacity is used, both in bytes.
pub fn capacity_bar(_ui: &mut egui::Ui, _used: usize, _total: usize) {
    todo!()
}

/// Password input with a button to show or hide the characters.
pub fn password_field(_ui: &mut egui::Ui, _password: &mut String, _visible: &mut bool) {
    todo!()
}

/// Shows an image with a title, or a placeholder if there is no image yet.
pub fn image_tile(_ui: &mut egui::Ui, _title: &str, _texture: Option<&egui::TextureHandle>) {
    todo!()
}

/// Returns the files that were dropped onto the window in this frame.
pub fn dropped_paths(_ui: &egui::Ui) -> Vec<PathBuf> {
    todo!()
}
