//! Checks a parse cannot make (T7): names declared before use, arities,
//! sorts, duplicates, reals kept out of rules (V4, V8), and given data
//! that is total and inside its sorts (V9).

use super::ast::{Given, Puzzle, Refusal};

/// Parses and checks a puzzle; `base` is the puzzle it extends, if any.
pub fn check_puzzle(file: &str, text: &str, base: Option<&Puzzle>) -> Result<Puzzle, Refusal> {
    let _ = (file, text, base);
    todo!()
}

/// Parses given data and checks it fits `puzzles`: the puzzle and, for an
/// extension, the puzzles below it.
pub fn check_given(puzzles: &[&Puzzle], file: &str, text: &str) -> Result<Given, Refusal> {
    let _ = (puzzles, file, text);
    todo!()
}
