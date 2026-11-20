//! Image quality and visual analysis.
//!
//! Sources: Cheddad (2009), Eq. 2.7 and 2.8 (MSE, PSNR);
//! Westfeld & Pfitzmann (2000), ch. 3 (visual attack).
//!
//! TODO:
//! - MSE and PSNR between original and stego image (in dB).
//!   Identical images: MSE = 0, PSNR = infinity -> needs its own case.
//!   Check the exact form of the formulas in the Cheddad PDF.
//! - Bit plane image (visual attack): lowest bit 0 -> black, 1 -> white,
//!   selectable per colour channel.
//! - Amplified difference image (e.g. difference * 64).
