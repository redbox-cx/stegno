//! Stegno core library.
//!
//! All the logic of Stegno lives here: hiding and revealing content,
//! encryption and the analysis (PSNR, MSE, chi-square). This crate knows
//! nothing about the user interface. The GUI (`stegno-gui`) uses it, and
//! everything can be tested with `cargo test` without opening a window.
//!
//! The interface and the data format are defined in `SPEC.md`, sections 5 to 7.

pub mod analysis;
pub mod carrier;
pub mod chi_square;
pub mod crypto;
pub mod error;
pub mod format;
pub mod lsb;
pub mod stego;

// Lets other crates write `stegno_core::StegnoError`
// instead of `stegno_core::error::StegnoError`.
pub use error::{Result, StegnoError};
