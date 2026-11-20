//! Chi-square attack, works on any image without the original.
//!
//! Source: Westfeld & Pfitzmann (2000), ch. 4.1.
//! Only the distribution function F comes from `statrs` (ChiSquared::cdf),
//! the chi-square sum is our own code.
//!
//! TODO:
//! - Pairs of values 2i / 2i+1 (i = 0..=127).
//! - Expected frequency n*_i = (H(2i) + H(2i+1)) / 2, observed n_i = H(2i).
//! - Merge or drop categories with n*_i <= 4 (document the choice).
//! - chi^2 = sum (n_i - n*_i)^2 / n*_i, degrees of freedom = categories - 1.
//! - p = 1 - F(chi^2), p close to 1 = probably something embedded.
//! - Curve: p for 1 %, 2 %, ..., 100 % of the channel values in reading order.
