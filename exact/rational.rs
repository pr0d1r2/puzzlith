//! Exact rationals (V1, V5): normalised so the gcd of numerator and
//! denominator is 1 and the denominator is positive, so equal values have
//! equal bytes when printed.

use super::ExactError;
use num_bigint::{BigInt, Sign};
use num_integer::Integer;
use num_traits::{One, ToPrimitive, Zero};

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

    /// Reads `n`, `n/d`, a decimal `1.25` or scientific `1e-9`, exactly,
    /// with an optional leading `-`.
    pub fn parse(text: &str) -> Result<Self, ExactError> {
        match text.split_once('/') {
            Some((n, d)) => Self::new(integer(n)?, integer(d)?),
            None => decimal(text),
        }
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

    /// A float near the value, within a few ulps; `Interval::from_rational`
    /// widens it until exact comparison shows enclosure. Each part keeps
    /// its top 1000 bits, and the dropped powers of two are put back as one
    /// scale, applied in two steps so no intermediate overflows.
    pub(super) fn approx_f64(&self) -> f64 {
        let top = |x: &BigInt| x.bits().saturating_sub(1000);
        let (sn, sd) = (top(&self.num), top(&self.den));
        let part = |x: &BigInt, s: u64| {
            (x >> usize::try_from(s).unwrap_or(usize::MAX))
                .to_f64()
                .unwrap_or(f64::NAN)
        };
        let ratio = part(&self.num, sn) / part(&self.den, sd);
        let scale = i64::try_from(sn).unwrap_or(i64::MAX) - i64::try_from(sd).unwrap_or(i64::MAX);
        let half = i32::try_from(scale / 2).unwrap_or(if scale < 0 { i32::MIN } else { i32::MAX });
        let rest = i32::try_from(scale - i64::from(half)).unwrap_or(half);
        ratio * 2_f64.powi(half) * 2_f64.powi(rest)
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

/// The largest power of ten a decimal literal may scale by.
const MAX_SCALE: u32 = 4096;

/// `int[.digits][e[-]digits]`, exactly: the digits over a power of ten.
fn decimal(text: &str) -> Result<Rational, ExactError> {
    let (mantissa, exponent) = match text.split_once('e') {
        Some((m, e)) => (m, integer(e)?),
        None => (text, BigInt::zero()),
    };
    let (whole, fraction) = match mantissa.split_once('.') {
        Some((w, f)) if !f.is_empty() && f.bytes().all(|b| b.is_ascii_digit()) => (w, f),
        Some(_) => return Err(ExactError::Malformed),
        None => (mantissa, ""),
    };
    // `.5` and `-.5` lack the whole part the literal form requires.
    integer(whole)?;
    let digits = integer(&format!("{whole}{fraction}"))?;
    let scale = exponent - BigInt::from(fraction.len());
    // Untrusted input (root V14): a scale past 10^4096 is refused rather
    // than allocated.
    let power = |k: &BigInt| -> Result<BigInt, ExactError> {
        match u32::try_from(k) {
            Ok(k) if k <= MAX_SCALE => Ok(BigInt::from(10).pow(k)),
            _ => Err(ExactError::Malformed),
        }
    };
    if scale.sign() == Sign::Minus {
        Rational::new(digits, power(&-scale)?)
    } else {
        Rational::new(digits * power(&scale)?, BigInt::one())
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
