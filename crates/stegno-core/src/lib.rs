//! Stegno core library.
//!
//! All the logic of Stegno lives here: hiding and revealing messages,
//! encryption and the analysis (PSNR, MSE, chi-square). This crate knows
//! nothing about the user interface. The GUI (`stegno-gui`) and the command
//! line tool (`stegno-cli`) both use it, and everything can be tested with
//! `cargo test` without opening a window.
//!
//! Every module below is still empty. Its doc comment describes what belongs
//! in it.

pub mod analysis;
pub mod chi_square;
pub mod crypto;
pub mod error;
pub mod experiment;
pub mod format;
pub mod lsb;

// Lets other crates write `stegno_core::StegnoError`
// instead of `stegno_core::error::StegnoError`.
pub use error::StegnoError;
