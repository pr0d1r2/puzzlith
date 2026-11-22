//! Exact and interval arithmetic for rules, bounds and measures.

/// The spec node this module implements: its directory name.
pub const NODE: &str = "exact";

pub mod rational;

pub use rational::Rational;

pub mod dot;

pub use dot::exact_dot;

pub mod sum;

pub use sum::repro_sum;

pub mod interval;

pub use interval::Interval;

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
    /// Text that is not a number: an integer `n` or a ratio `n/d`.
    Malformed,
    /// A float that is infinite or NaN, or an interval whose ends are out
    /// of order.
    NotFinite,
    /// Two vectors of different lengths.
    LengthMismatch,
}

impl std::fmt::Display for ExactError {
    fn fmt(&self, _f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        todo!("exact T8")
    }
}
