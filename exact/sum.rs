//! Reproducible float sums (V4): every input summed exactly, as a big
//! integer multiple of 2^-1074 (Kulisch's long accumulator), then rounded
//! once to nearest, ties to even. Bit-identical in any order, on any
//! platform, and correctly rounded.

use super::ExactError;
use num_bigint::{BigInt, Sign};
use num_traits::{One, ToPrimitive, Zero};

/// Mantissa bits of an f64, the implicit leading bit included.
const PRECISION: u64 = 53;

/// The correctly rounded sum of `xs`; a NaN or infinite input, or a sum
/// past `f64::MAX`, has no value.
pub fn repro_sum(xs: &[f64]) -> Result<f64, ExactError> {
    let mut acc = BigInt::zero();
    for &x in xs {
        acc += units(x)?;
    }
    round(&acc)
}

/// `x` as an exact integer count of 2^-1074, the smallest subnormal.
fn units(x: f64) -> Result<BigInt, ExactError> {
    if !x.is_finite() {
        return Err(ExactError::NotFinite);
    }
    let bits = x.to_bits();
    let biased = (bits >> 52) & 0x7ff;
    let fraction = bits & ((1 << 52) - 1);
    // A subnormal has no implicit bit and the exponent of biased 1.
    let (mantissa, shift) = if biased == 0 {
        (fraction, 0)
    } else {
        (fraction | (1 << 52), biased - 1)
    };
    let magnitude = BigInt::from(mantissa) << shift;
    Ok(if bits >> 63 == 1 {
        -magnitude
    } else {
        magnitude
    })
}

/// `acc * 2^-1074` rounded to the nearest f64, ties to even.
fn round(acc: &BigInt) -> Result<f64, ExactError> {
    let negative = acc.sign() == Sign::Minus;
    let magnitude = acc.magnitude();
    let shift = magnitude.bits().saturating_sub(PRECISION);
    let mut mantissa = magnitude >> shift;
    if shift > 0 {
        let rest = magnitude - (&mantissa << shift);
        let half = num_bigint::BigUint::one() << (shift - 1);
        let odd = mantissa.bit(0);
        if rest > half || (rest == half && odd) {
            mantissa += 1_u32;
        }
    }
    let (mantissa, shift) = if mantissa.bits() > PRECISION {
        (mantissa >> 1_u32, shift + 1)
    } else {
        (mantissa, shift)
    };
    let m = mantissa.to_u64().ok_or(ExactError::NotFinite)?;
    let bits = if m < 1 << 52 {
        // Subnormal (or zero): the count of 2^-1074 itself.
        m
    } else {
        let biased = shift + 1;
        if biased >= 0x7ff {
            return Err(ExactError::NotFinite);
        }
        (biased << 52) | (m - (1 << 52))
    };
    Ok(f64::from_bits(bits | (u64::from(negative) << 63)))
}
