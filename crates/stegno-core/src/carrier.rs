//! Loading and saving the images that carry the hidden data.

use std::path::Path;

use crate::Result;

/// An image in memory, split into colour values and transparency.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Carrier {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// Colour values R, G, B, R, G, B, ... row by row.
    pub rgb: Vec<u8>,
    /// One value per pixel, only if the image has transparency. Never changed,
    /// because changes in transparent areas would be easy to notice.
    pub alpha: Option<Vec<u8>>,
}

/// File format an image was loaded from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceFormat {
    Png,
    Bmp,
    Jpeg,
}

impl Carrier {
    /// Loads a PNG, BMP or JPEG file and also returns which format it was.
    pub fn load(_path: &Path) -> Result<(Carrier, SourceFormat)> {
        todo!()
    }

    /// Saves the image as PNG, the only output format, because it is lossless.
    pub fn save_png(&self, _path: &Path) -> Result<()> {
        todo!()
    }
}
