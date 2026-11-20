//! Tab "Analysis": the maths part.
//!
//! TODO:
//! - PSNR and MSE between original and stego image, with rating
//!   (below 30 dB rather low quality, from 40 dB high quality, after Cheddad).
//! - Visual attack: bit plane per colour channel.
//! - Chi-square attack on any image: plot of p over 0..100 % of the image
//!   (`egui_plot`), calculated in a background thread.
//! - Optional: histogram of the value pairs 2i / 2i+1 before and after.

use eframe::egui;

pub fn show(ui: &mut egui::Ui) {
    ui.heading("Analysis");
    ui.label("Not built yet.");
}
