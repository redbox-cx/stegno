//! Tab "Reveal": read a hidden message from an image.
//!
//! TODO:
//! - Load stego image, enter password (only if the header says "encrypted").
//! - k and mode come from the header, not from the user.
//! - Wrong password or no message: clear error message, never a crash.
//! - Argon2 takes ~1 s: run it in a background thread.

use eframe::egui;

pub fn show(ui: &mut egui::Ui) {
    ui.heading("Reveal a message");
    ui.label("Not built yet.");
}
