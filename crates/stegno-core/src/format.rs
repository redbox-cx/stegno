//! Layout of the hidden data (header) and capacity calculation.
//!
//! Layout (sizes in bytes):
//!
//! ```text
//! [magic "STG1" 4][version 1][mode 1][bits per channel 1][encrypted 1]
//! [salt 16][nonce 12][payload length 4][payload n]
//! ```
//!
//! - The header (40 bytes = 320 bits) is always written sequentially with
//!   1 bit per channel value into the first 320 channel values. The receiver
//!   can read mode, k and salt before knowing the permutation.
//! - The payload uses the remaining channel values with k bits each.
//! - Without a password: encrypted = 0, salt and nonce are zero, no tag,
//!   only sequential mode is allowed.
//!
//! TODO:
//! - Write and read the header; an image without "STG1" gives a `StegnoError`.
//! - Capacity: N = width * height * 3 - 320 free channel values,
//!   max. message in bytes = floor(N * k / 8) - 16 (the -16 only when encrypted).
