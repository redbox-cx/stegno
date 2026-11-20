//! Experiment mode: measurement series for the practical part of the paper.
//!
//! TODO:
//! - For each test image: embed random bits at 0, 10, 25, 50, 75 and 100 %
//!   of the capacity, sequential and distributed, k = 1..=4.
//! - Measure PSNR, MSE and chi-square (p at 100 % and the curve).
//! - Export as CSV (crate `csv`), with a fixed seed saved in the CSV so the
//!   results can be reproduced.
