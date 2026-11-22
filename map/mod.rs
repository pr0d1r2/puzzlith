//! Mapping checks (D10, D18, D20, D30, D40, D41, D46): what a lens keeps,
//! drops and adds, its direction, data forth and answers back, and hints.

use crate::syntax::ast::{Fill, Formula, Given, Map, Name, Puzzle, Refusal};

/// The spec node this module implements: its directory name.
pub const NODE: &str = "map";

/// How a lens relates to its source (V7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// Drops no rule and adds none.
    Exact,
    /// Only drops rules: every source solution is a lens solution.
    Relaxation,
    /// Only adds rules: every lens solution that maps back solves the source.
    Restriction,
    /// Drops and adds rules.
    Mixed,
}

/// What a checked mapping keeps, drops and adds, by name (D13).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapReport {
    /// Source items mapped, in source order.
    pub keeps: Vec<Name>,
    /// Source items dropped, as the map lists them.
    pub drops: Vec<Name>,
    /// Target items added, as the map lists them.
    pub adds: Vec<Name>,
    /// Derived from dropped and added rules, never declared.
    pub direction: Direction,
}

/// Parses `text` and checks it maps `src` onto `dst`; each slice top first.
pub fn check(
    src: &[&Puzzle],
    dst: &[&Puzzle],
    file: &str,
    text: &str,
) -> Result<(Map, MapReport), Refusal> {
    let _ = (src, dst, file, text);
    todo!()
}

/// Source data in the target's names.
pub fn forth(map: &Map, given: &Given) -> Result<Given, String> {
    let _ = (map, given);
    todo!()
}

/// A target fill in the source's names, for the source's goal finds.
pub fn back(map: &Map, src: &[&Puzzle], given: &Given, fill: &Fill) -> Result<Fill, String> {
    let _ = (map, src, given, fill);
    todo!()
}

/// What a failing part mentions that the map drops (V10).
pub fn hint(map: &Map, failing: &Formula, rule: Option<&Name>) -> Vec<Name> {
    let _ = (map, failing, rule);
    todo!()
}

/// The names extension `b` adds to its base `a` (V8).
pub fn extension(b: &Puzzle, a: &Puzzle) -> Result<Vec<Name>, String> {
    let _ = (b, a);
    todo!()
}
