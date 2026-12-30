//! Runs slow calculations in the background, so the window never freezes.

// Nothing calls this module yet. Remove this line once it is used.
#![allow(dead_code)]

use std::sync::mpsc;

use eframe::egui;

/// A calculation in a background thread that will deliver one result.
pub struct Job<T> {
    receiver: mpsc::Receiver<T>,
}

impl<T: Send + 'static> Job<T> {
    /// Starts `work` in a new thread. `ctx` is needed to redraw the window
    /// when the result is ready, because egui does not redraw while idle.
    pub fn spawn(_ctx: &egui::Context, _work: impl FnOnce() -> T + Send + 'static) -> Self {
        todo!()
    }

    /// Returns the result exactly once when it is ready, otherwise `None`.
    /// Never waits, so it can be called in every frame.
    pub fn poll(&mut self) -> Option<T> {
        todo!()
    }
}
