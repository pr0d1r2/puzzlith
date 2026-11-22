//! Parsers for every file kind (T2, T3): tokens to the AST of `ast`,
//! refusing with file, line and column (V3), nesting no deeper than 64
//! (V5).

use super::ast::{Fill, Given, Lenses, Map, Puzzle, Refusal};

/// A `.puz` file.
pub fn parse_puzzle(file: &str, text: &str) -> Result<Puzzle, Refusal> {
    let _ = (file, text);
    todo!()
}

/// A `.given` file.
pub fn parse_given(file: &str, text: &str) -> Result<Given, Refusal> {
    let _ = (file, text);
    todo!()
}

/// A `.map` file.
pub fn parse_map(file: &str, text: &str) -> Result<Map, Refusal> {
    let _ = (file, text);
    todo!()
}

/// A `.lenses` file.
pub fn parse_lenses(file: &str, text: &str) -> Result<Lenses, Refusal> {
    let _ = (file, text);
    todo!()
}

/// A `.fill` file.
pub fn parse_fill(file: &str, text: &str) -> Result<Fill, Refusal> {
    let _ = (file, text);
    todo!()
}
