//! Tab "Hide": hide a message in an image.
//!
//! TODO:
//! - Load image (file dialog with `rfd`, drag & drop), warning for JPEG input.
//! - Message and optional password; without password only sequential mode
//!   and a warning that the message is hidden but not encrypted.
//! - Slider "Strength" k = 1..=4, mode sequential / distributed.
//! - Live capacity "X of Y characters free", save button disabled if too long.
//! - Live preview: original, stego image, bit plane, amplified difference
//!   (preview ~1500 px wide, random bits instead of real encryption).
//! - Save as PNG (in a background thread).

use eframe::egui;

pub fn show(ui: &mut egui::Ui) {
    ui.heading("Hide a message");
    ui.label("Not built yet.");
}
