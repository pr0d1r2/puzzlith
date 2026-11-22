//! Certified "no solution" (D41, D42, V9): a session's exhausted count,
//! checked on the lens, proves the original impossible only through a
//! relaxation that merges no elements.

use super::LensInput;

/// `None` without a claim; else whether the checked claim proves the
/// original has no solution. A count that fails its check is `Err`.
pub fn impossible(lens: &LensInput<'_>) -> Result<Option<bool>, String> {
    let _ = lens;
    todo!("lens T6")
}
