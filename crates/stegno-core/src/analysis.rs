//! Image quality and visual analysis.
//!
//! The formulas are defined in `SPEC.md`, section 3.
//!
//! Sources: Cheddad (2009), Eq. 2.7 and 2.8 (MSE, PSNR);
//! Westfeld & Pfitzmann (2000), ch. 3 (visual attack).

use crate::Result;

/// Mean squared error over all colour values. 0 means identical.
pub fn mse(_original: &[u8], _stego: &[u8]) -> Result<f64> {
    todo!()
}

/// Converts an MSE to PSNR in dB. A high value means hardly any change,
/// identical images (MSE 0) give infinity.
pub fn psnr(_mse: f64) -> f64 {
    todo!()
}

/// Makes a single bit of every colour value visible: 0 stays 0, 1 becomes 255.
/// Bit 0 is the lowest one.
pub fn bit_plane(_values: &[u8], _bit: u8) -> Vec<u8> {
    todo!()
}

/// Difference of two images, multiplied by `gain` so small changes are visible.
pub fn difference(_original: &[u8], _stego: &[u8], _gain: u8) -> Result<Vec<u8>> {
    todo!()
}
