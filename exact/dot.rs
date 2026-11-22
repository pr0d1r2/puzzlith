//! Integer dot products for bit-vector measures (D32): exact in any order,
//! on any hardware, so such a measure is `exact` (D31).

use super::ExactError;
use num_bigint::BigInt;

/// `Σ a[i] * b[i]`, exact: `i128` while it fits, big integers after (V5).
pub fn exact_dot(a: &[i64], b: &[i64]) -> Result<BigInt, ExactError> {
    if a.len() != b.len() {
        return Err(ExactError::LengthMismatch);
    }
    let mut fast: i128 = 0;
    let mut pairs = a.iter().zip(b);
    for (&x, &y) in pairs.by_ref() {
        // An i64 product always fits i128; only the running sum can overflow.
        let term = i128::from(x) * i128::from(y);
        match fast.checked_add(term) {
            Some(sum) => fast = sum,
            None => return Ok(slow(BigInt::from(fast) + term, pairs)),
        }
    }
    Ok(BigInt::from(fast))
}

/// The rest of the sum in big integers, once `i128` would overflow.
fn slow<'a>(mut sum: BigInt, rest: impl Iterator<Item = (&'a i64, &'a i64)>) -> BigInt {
    for (&x, &y) in rest {
        sum += BigInt::from(x) * BigInt::from(y);
    }
    sum
}
