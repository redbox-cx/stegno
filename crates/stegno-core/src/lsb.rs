//! LSB embedding and extraction (own implementation, no steganography crates).
//!
//! Source: Cheddad (2009), sections 2.4.1 / 2.4.2;
//! sequential vs. distributed embedding: Westfeld & Pfitzmann (2000).
//!
//! TODO:
//! - Write k bits (k = 1..=4) into each colour channel value (R, G, B).
//!   The alpha channel is never changed.
//!   embed:   value = (value & !mask) | bits,   mask = (1 << k) - 1
//!   extract: bits  = value & mask
//! - Sequential mode: row by row, pixel by pixel, R -> G -> B.
//! - Distributed mode: order of the channel values is a Fisher-Yates
//!   permutation (rand_chacha) seeded with the second half of the Argon2id
//!   output (see `crypto.rs`). The header positions are left out.
//! - Work on a flat slice of bytes, avoid unnecessary copies
//!   (a 12-megapixel image has about 36 million channel values).
