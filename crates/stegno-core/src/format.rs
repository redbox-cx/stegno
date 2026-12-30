//! Layout of the hidden data: header, content and capacity.
//!
//! The byte layout is defined in `SPEC.md`, section 6. The header is always
//! written sequentially with 1 bit per colour value, so the receiver can read
//! the settings before knowing anything else.

use crate::Result;

/// Size of the header in bytes.
pub const HEADER_LEN: usize = 40;
/// Number of colour values the header occupies (1 bit each).
pub const HEADER_VALUES: usize = 320;
/// Size of the AES-GCM tag that is added to encrypted content, in bytes.
pub const TAG_LEN: usize = 16;

/// How the content is spread over the image, as stored in the header.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Sequential,
    Scattered,
}

/// The settings the receiver needs to read the content.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Header {
    /// Order of the content bits.
    pub mode: Mode,
    /// Bits per colour value, 1 to 4.
    pub bits: u8,
    /// Whether a password is needed.
    pub encrypted: bool,
    /// Always random. Makes keys and scatter pattern different for every image.
    pub salt: [u8; 16],
    /// Random for encrypted content, otherwise zero.
    pub nonce: [u8; 12],
    /// Length of the stored content in bytes, including the tag if encrypted.
    pub payload_len: u32,
}

impl Header {
    /// Converts the header to the bytes that are written into the image.
    pub fn to_bytes(&self) -> [u8; HEADER_LEN] {
        todo!()
    }

    /// Reads a header and checks that every field has a valid value.
    pub fn from_bytes(_bytes: &[u8; HEADER_LEN]) -> Result<Header> {
        todo!()
    }
}

/// What the user hides: a text or a file with its name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Content {
    Text(String),
    File { name: String, data: Vec<u8> },
}

impl Content {
    /// Converts the content to bytes (kind, name length, name, data).
    pub fn encode(&self) -> Vec<u8> {
        todo!()
    }

    /// Reverses [`Content::encode`].
    pub fn decode(_bytes: &[u8]) -> Result<Content> {
        todo!()
    }

    /// Length of [`Content::encode`] without building the bytes, so the
    /// capacity bar stays fast with large files.
    pub fn encoded_len(&self) -> usize {
        todo!()
    }
}

/// Largest possible [`Content::encoded_len`] for an image, in bytes.
pub fn capacity(_value_count: usize, _bits: u8, _encrypted: bool) -> usize {
    todo!()
}
