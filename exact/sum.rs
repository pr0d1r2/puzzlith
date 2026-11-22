//! Reproducible float sums (V4): every input summed exactly, as a big
//! integer multiple of 2^-1074 (Kulisch's long accumulator), then rounded
//! once to nearest, ties to even. Bit-identical in any order, on any
//! platform, and correctly rounded.

use super::ExactError;

/// The correctly rounded sum of `xs`; a NaN or infinite input, or a sum
/// past `f64::MAX`, has no value.
pub fn repro_sum(xs: &[f64]) -> Result<f64, ExactError> {
    let _ = xs;
    todo!()
}
