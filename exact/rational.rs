//! Exact rationals (V1, V5): normalised so the gcd of numerator and
//! denominator is 1 and the denominator is positive, so equal values have
//! equal bytes when printed.

use super::ExactError;
use num_bigint::{BigInt, Sign};
use num_integer::Integer;
use num_traits::{One, Zero};

/// An exact rational, always normalised.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Rational {
    num: BigInt,
    den: BigInt,
}

impl Rational {
    /// `num / den`, normalised; a zero denominator has no value.
    pub fn new(num: BigInt, den: BigInt) -> Result<Self, ExactError> {
        if den.is_zero() {
            return Err(ExactError::DivideByZero);
        }
        let g = num.gcd(&den);
        let (num, den) = (num / &g, den / &g);
        Ok(if den.sign() == Sign::Minus {
            Self {
                num: -num,
                den: -den,
            }
        } else {
            Self { num, den }
        })
    }

    /// The integer `n`.
    pub fn from_integer(n: i64) -> Self {
        Self {
            num: BigInt::from(n),
            den: BigInt::one(),
        }
    }

    /// Reads `n` or `n/d`, with an optional leading `-` on either part.
    pub fn parse(text: &str) -> Result<Self, ExactError> {
        let (num, den) = match text.split_once('/') {
            Some((n, d)) => (integer(n)?, integer(d)?),
            None => (integer(text)?, BigInt::one()),
        };
        Self::new(num, den)
    }

    /// The exact value of a finite float: every finite `f64` is a
    /// rational with a power-of-two denominator.
    pub fn from_f64_exact(x: f64) -> Result<Self, ExactError> {
        if !x.is_finite() {
            return Err(ExactError::NotFinite);
        }
        let bits = x.to_bits();
        let biased = (bits >> 52) & 0x7ff;
        let fraction = bits & ((1 << 52) - 1);
        // Subnormals have no implicit leading bit and the smallest exponent.
        let (mantissa, exponent) = if biased == 0 {
            (fraction, -1074_i64)
        } else {
            (fraction | (1 << 52), i64::from(biased as u16) - 1075)
        };
        let mut num = BigInt::from(mantissa);
        if bits >> 63 == 1 {
            num = -num;
        }
        let shift = usize::try_from(exponent.unsigned_abs()).map_err(|_| ExactError::NotFinite)?;
        if exponent >= 0 {
            Self::new(num << shift, BigInt::one())
        } else {
            Self::new(num, BigInt::one() << shift)
        }
    }

    /// `self + other`, exact.
    pub fn add(&self, other: &Self) -> Self {
        let num = &self.num * &other.den + &other.num * &self.den;
        Self::from_parts(num, &self.den * &other.den)
    }

    /// `self - other`, exact.
    pub fn sub(&self, other: &Self) -> Self {
        let num = &self.num * &other.den - &other.num * &self.den;
        Self::from_parts(num, &self.den * &other.den)
    }

    /// `self * other`, exact.
    pub fn mul(&self, other: &Self) -> Self {
        Self::from_parts(&self.num * &other.num, &self.den * &other.den)
    }

    /// `self / other`; dividing by zero has no value.
    pub fn checked_div(&self, other: &Self) -> Result<Self, ExactError> {
        Self::new(&self.num * &other.den, &self.den * &other.num)
    }

    /// Normalises parts whose denominator is a product of positive ones.
    fn from_parts(num: BigInt, den: BigInt) -> Self {
        let g = num.gcd(&den);
        Self {
            num: num / &g,
            den: den / &g,
        }
    }
}

/// An integer literal: digits, with at most one leading `-`.
fn integer(text: &str) -> Result<BigInt, ExactError> {
    let digits = text.strip_prefix('-').unwrap_or(text);
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return Err(ExactError::Malformed);
    }
    text.parse().map_err(|_| ExactError::Malformed)
}

impl Ord for Rational {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        (&self.num * &other.den).cmp(&(&other.num * &self.den))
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
        if self.den.is_one() {
            write!(f, "{}", self.num)
        } else {
            write!(f, "{}/{}", self.num, self.den)
        }
    }
}
