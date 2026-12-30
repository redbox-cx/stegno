//! Chi-square attack, works on any image without the original.
//!
//! The exact steps are defined in `SPEC.md`, section 7. Only the distribution
//! function comes from `statrs`, the chi-square sum is our own code.
//!
//! Source: Westfeld & Pfitzmann (2000), ch. 4.1.

/// Result of the chi-square test.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChiSquare {
    /// The chi-square sum.
    pub chi_square: f64,
    /// Number of categories minus 1.
    pub degrees_of_freedom: usize,
    /// Close to 1 means: probably contains hidden data. This is no proof.
    pub p: f64,
}

/// One point of the curve: the test for the first `percent` % of the image.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CurvePoint {
    /// 1 to 100.
    pub percent: u8,
    /// `None` if this part has too few different values for the test.
    pub p: Option<f64>,
}

/// Tests all values together. `None` if there are fewer than 2 categories.
pub fn test(_values: &[u8]) -> Option<ChiSquare> {
    todo!()
}

/// Tests the first 1 %, 2 %, ... 100 % of the values and returns 100 points.
pub fn curve(_values: &[u8]) -> Vec<CurvePoint> {
    todo!()
}
