//! `split` and `gather` (D9, D13, D14, D47, D49, D53, D58): briefs out,
//! fills back, verdicts on the original, the report and its exit code.

use crate::map::MapReport;
use crate::measure::Registry;
use crate::syntax::ast::{Fill, Given, Map, Name, Puzzle};

/// The spec node this module implements: its directory name.
pub const NODE: &str = "lens";

/// The problem every lens is judged on.
pub struct Original<'a> {
    /// The checked puzzle chain, top first: an extension, then its base.
    pub puzzles: Vec<&'a Puzzle>,
    /// Its given data.
    pub given: &'a Given,
    /// Implementations of its measures.
    pub registry: &'a Registry,
}

/// One lens and what its session returned.
pub struct LensInput<'a> {
    /// The lens name.
    pub name: Name,
    /// Its mapping file, as the lens set wrote it.
    pub via: String,
    /// Its checked mapping.
    pub map: &'a Map,
    /// What the mapping keeps, drops and adds.
    pub report: &'a MapReport,
    /// The lens puzzle chain, top first.
    pub puzzles: Vec<&'a Puzzle>,
    /// The data its session was given.
    pub brief: &'a Given,
    /// The session's fill, if it returned one.
    pub fill: Option<&'a Fill>,
}

/// What `gather` found, ready to print (D58).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    _seam: (),
}

/// A lens's data, translated through its map.
pub fn brief(map: &Map, src: &[&Puzzle], given: &Given) -> Result<Given, String> {
    let _ = (map, src, given);
    todo!()
}

/// Maps every fill back and judges it on the original.
pub fn gather(original: &Original<'_>, lenses: &[LensInput<'_>]) -> Result<Report, String> {
    let _ = (original, lenses);
    todo!()
}

/// The report in the notation.
pub fn print_report(r: &Report) -> String {
    let _ = r;
    todo!()
}

/// The exit code `gather` ends with (root V8).
pub fn exit_code(r: &Report) -> u8 {
    let _ = r;
    todo!()
}
