//! LSB embedding and extraction (own implementation, no steganography crates).
//!
//! The lowest bits of the colour values are replaced by the data. The exact bit
//! order and the scatter algorithm are defined in `SPEC.md`, section 6.
//!
//! Sources: Cheddad (2009), sections 2.4.1 / 2.4.2;
//! sequential vs. distributed embedding: Westfeld & Pfitzmann (2000).

use crate::Result;

/// Order in which the colour values are used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Order {
    /// One after the other, from the first value on.
    Sequential,
    /// Pseudo-random positions. The same seed always gives the same positions.
    Scattered { seed: [u8; 32] },
}

/// Writes `data` into the lowest `bits` bits (1 to 4) of the colour values.
pub fn embed(_values: &mut [u8], _data: &[u8], _bits: u8, _order: &Order) -> Result<()> {
    todo!()
}

/// Reads `len` bytes back. `bits` and `order` must be the same as in [`embed`].
pub fn extract(_values: &[u8], _len: usize, _bits: u8, _order: &Order) -> Result<Vec<u8>> {
    todo!()
}
