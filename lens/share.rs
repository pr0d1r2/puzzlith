//! Shared identity across puzzles (D27, D56, V11): a `share` line links
//! two sorts only when both are declared and both givens list the same
//! element names.

use crate::syntax::ast::{Given, Puzzle, Share};

/// Every share of a lens set holds over `sides`: the original chain and
/// its given, then each lens's chain and brief.
pub fn check_shares(shares: &[Share], sides: &[(&[&Puzzle], &Given)]) -> Result<(), String> {
    let _ = (shares, sides);
    todo!("lens T7")
}
