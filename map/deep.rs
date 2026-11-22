//! The deep check (D10, D56): each mapped rule, renamed by the map and its
//! defs expanded here, never by `canon`, against its image on the
//! oracle's numbered models.

use crate::oracle::{Bound, Verdict};
use crate::syntax::ast::{Map, Name, Puzzle};

/// Every mapped rule of `map` against its image, on the oracle's models.
pub fn deep(
    map: &Map,
    src: &[&Puzzle],
    dst: &[&Puzzle],
    bound: &Bound,
) -> Result<Vec<(Name, Name, Verdict)>, String> {
    let _ = (map, src, dst, bound);
    todo!("cli T4: deep")
}

/// The cli's lines for `verdicts`; any `Differ` is a refusal naming its
/// model and both truth values.
pub fn deep_lines(verdicts: &[(Name, Name, Verdict)], bound: &Bound) -> Result<String, String> {
    let _ = (verdicts, bound);
    todo!("cli T4: deep")
}
