//! Witnesses (D42, V7): an answer's evidence, decided by a checker far
//! simpler than whatever produced it.

use crate::exact::Rational;
use crate::syntax::ast::{Fill, Given, Name, Puzzle};
use serde_json::Value as Json;

/// A witness, by kind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Witness {
    /// A fill that solves the puzzle.
    Assignment(Fill),
    /// "No solution": the oracle's odometer has exactly this many
    /// candidates and every one fails a rule.
    Exhausted(u64),
    /// Matched positions of two labelled structures.
    Alignment(Vec<(usize, usize)>),
}

impl Witness {
    /// The `witness` object of a measure's wire value.
    pub fn from_json(v: &Json) -> Result<Self, String> {
        let _ = v;
        todo!("measure T6")
    }
}

/// Every rule of `chain` holds on `fill` over `given`.
pub fn check_assignment(chain: &[&Puzzle], given: &Given, fill: &Fill) -> Result<(), String> {
    let _ = (chain, given, fill);
    todo!("measure T6")
}

/// Every find is finite and all `n` candidates fail a rule.
pub fn check_exhausted(chain: &[&Puzzle], given: &Given, n: u64) -> Result<(), String> {
    let _ = (chain, given, n);
    todo!("measure T6")
}

/// `pairs` align equal labels of `a` and `b` one to one, and their score
/// `k / (|a| + |b| - k)` is `claimed`.
pub fn check_alignment(
    a: &[Name],
    b: &[Name],
    pairs: &[(usize, usize)],
    claimed: &Rational,
) -> Result<(), String> {
    let _ = (a, b, pairs, claimed);
    todo!("measure T6")
}
