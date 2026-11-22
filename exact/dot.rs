//! Integer dot products for bit-vector measures (D32): exact in any order,
//! on any hardware, so such a measure is `exact` (D31).

use super::ExactError;
use num_bigint::BigInt;

/// `Σ a[i] * b[i]`, exact: `i128` while it fits, big integers after (V5).
pub fn exact_dot(a: &[i64], b: &[i64]) -> Result<BigInt, ExactError> {
    let _ = (a, b);
    todo!()
}
