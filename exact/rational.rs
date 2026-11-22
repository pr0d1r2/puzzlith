//! Exact rationals (V1, V5): normalised so the gcd of numerator and
//! denominator is 1 and the denominator is positive, so equal values have
//! equal bytes when printed.

use super::ExactError;
use num_bigint::BigInt;

/// An exact rational, always normalised.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Rational {
    num: BigInt,
    den: BigInt,
}

impl Rational {
    /// `num / den`, normalised; a zero denominator has no value.
    pub fn new(num: BigInt, den: BigInt) -> Result<Self, ExactError> {
        let _ = (num, den);
        todo!()
    }

    /// The integer `n`.
    pub fn from_integer(n: i64) -> Self {
        let _ = n;
        todo!()
    }

    /// Reads `n` or `n/d`, with an optional leading `-`.
    pub fn parse(text: &str) -> Result<Self, ExactError> {
        let _ = text;
        todo!()
    }

    /// `self + other`, exact.
    pub fn add(&self, other: &Self) -> Self {
        let _ = other;
        todo!()
    }

    /// `self - other`, exact.
    pub fn sub(&self, other: &Self) -> Self {
        let _ = other;
        todo!()
    }

    /// `self * other`, exact.
    pub fn mul(&self, other: &Self) -> Self {
        let _ = other;
        todo!()
    }

    /// `self / other`; dividing by zero has no value.
    pub fn checked_div(&self, other: &Self) -> Result<Self, ExactError> {
        let _ = other;
        todo!()
    }
}

impl Ord for Rational {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let _ = other;
        todo!()
    }
}

impl PartialOrd for Rational {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

/// `n` for an integer, `n/d` otherwise.
impl std::fmt::Display for Rational {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let _ = f;
        todo!()
    }
}
