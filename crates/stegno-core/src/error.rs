//! The error type of Stegno.
//!
//! Every function in stegno-core that can fail returns
//! `Result<T, StegnoError>`. The GUI shows the error as readable text
//! (`error.to_string()`), so the program never crashes because of a bad file
//! or a wrong password. Never use `unwrap()` on user input.

use std::fmt;

/// Everything that can go wrong in Stegno.
///
/// TODO: add a variant for every error case, for example:
/// - image could not be loaded or saved
/// - message too long for the image
/// - no valid content found or wrong password
#[derive(Debug)]
pub enum StegnoError {
    /// Example variant, replace or extend it.
    ImageLoad(String),
}

// `Display` decides which text the user sees for each error.
impl fmt::Display for StegnoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StegnoError::ImageLoad(reason) => write!(f, "Could not open image: {reason}"),
        }
    }
}

// Marks StegnoError as a normal Rust error type.
impl std::error::Error for StegnoError {}
