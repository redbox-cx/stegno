//! Puts everything together: hide, peek and reveal.

use crate::Result;
use crate::carrier::Carrier;
use crate::format::{Content, Header, Mode};

/// The settings the user chooses when hiding content.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HideOptions {
    /// `None` or an empty password means: hidden, but not encrypted.
    pub password: Option<String>,
    /// Strength: bits per colour value, 1 to 4.
    pub bits: u8,
    /// Sequential or scattered.
    pub mode: Mode,
}

/// Hides the content and returns the changed image. `cover` stays untouched.
pub fn hide(_cover: &Carrier, _content: &Content, _options: &HideOptions) -> Result<Carrier> {
    todo!()
}

/// Reads only the header, for example to find out if a password is needed.
pub fn peek(_stego: &Carrier) -> Result<Header> {
    todo!()
}

/// Reads the hidden content. The password is only needed if it is encrypted.
pub fn reveal(_stego: &Carrier, _password: Option<&str>) -> Result<Content> {
    todo!()
}
