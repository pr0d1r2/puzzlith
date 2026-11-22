//! Intervals of reals, outward rounded (V2), and where one sits against an
//! exact bound (V3).

use super::{ExactError, Rational, Side};

/// `[lo, hi]`, finite, `lo <= hi`; every operation widens its result by
/// one ulp each way, so it encloses the true real result.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Interval {
    lo: f64,
    hi: f64,
}

impl Interval {
    /// `[lo, hi]`; refused unless both are finite and `lo <= hi`.
    pub fn new(lo: f64, hi: f64) -> Result<Self, ExactError> {
        let _ = (lo, hi);
        todo!()
    }

    /// Lower end.
    pub fn lo(&self) -> f64 {
        todo!()
    }

    /// Upper end.
    pub fn hi(&self) -> f64 {
        todo!()
    }

    /// Encloses `self + other`.
    pub fn add(&self, other: &Self) -> Self {
        let _ = other;
        todo!()
    }

    /// Encloses `self - other`.
    pub fn sub(&self, other: &Self) -> Self {
        let _ = other;
        todo!()
    }

    /// Encloses `self * other`.
    pub fn mul(&self, other: &Self) -> Self {
        let _ = other;
        todo!()
    }

    /// `Below` or `Above` only when the whole interval is strictly on that
    /// side of `bound`; touching or containing it is `Straddles` (V3).
    pub fn side_of(&self, bound: &Rational) -> Side {
        let _ = bound;
        todo!()
    }
}
