//! A bounded search for a fill (D56): every candidate in one fixed order,
//! each checked by `eval`, so a `Found` fill holds every rule (V4, V5).

use crate::syntax::ast::{Fill, Given, Puzzle};

/// How far to search: the integers an `Int` or `Rational` find may take,
/// and how many candidates to check. Both explicit (D2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Search {
    /// Integer values `lo..=hi`.
    pub ints: (i64, i64),
    /// The most candidates to check.
    pub tries: u64,
}

/// What the search found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Filled {
    /// A fill every rule holds on, the `tried`-th candidate.
    Found {
        /// The fill.
        fill: Fill,
        /// Candidates checked, this one included.
        tried: u64,
    },
    /// Every candidate fails a rule.
    Exhausted {
        /// Candidates checked: all of them.
        tried: u64,
    },
    /// `tries` spent before the candidates ran out.
    Stopped {
        /// Candidates checked.
        tried: u64,
    },
}

/// The first fill, in the fixed candidate order, that every rule of
/// `puzzles` (top first) holds on over `given`.
pub fn find_fill(puzzles: &[&Puzzle], given: &Given, search: &Search) -> Result<Filled, String> {
    let _ = (puzzles, given, search);
    todo!("oracle T3")
}
