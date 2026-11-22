//! Exact and interval arithmetic for rules, bounds and measures.

/// The spec node this module implements: its directory name.
pub const NODE: &str = "exact";

/// An exact rational: normalised so the gcd of numerator and denominator
/// is 1 and the denominator is positive (V1). Its representation lands with
/// wave 1; siblings name the type now.
#[derive(Debug, Clone)]
pub struct Rational {
    _seam: (),
}

/// An interval of reals, outward rounded so it encloses the true result
/// (V2).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Interval {
    /// Lower end, rounded down.
    pub lo: f64,
    /// Upper end, rounded up.
    pub hi: f64,
}

/// Where an interval sits against a bound (V3): only a whole interval on
/// one side decides.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    /// Every point is below the bound.
    Below,
    /// Every point is above the bound.
    Above,
    /// The bound lies inside the interval: undecided.
    Straddles,
}

/// Why an exact operation has no value (V5): ⊥ inf, ⊥ NaN.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactError {
    /// A division by zero.
    DivideByZero,
}
