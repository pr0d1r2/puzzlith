//! Certified "no solution" (D41, D42, V9): a session's exhausted count,
//! checked on the lens, proves the original impossible only through a
//! relaxation that merges no elements.

use super::LensInput;
use crate::map::Direction;
use crate::measure::check_exhausted;

/// `None` without a claim; else whether the checked claim proves the
/// original has no solution. A count that fails its check is `Err`.
pub fn impossible(lens: &LensInput<'_>) -> Result<Option<bool>, String> {
    let Some(n) = lens.refuted else {
        return Ok(None);
    };
    check_exhausted(&lens.puzzles, lens.brief, n)
        .map_err(|e| format!("lens `{}`: no solution claimed: {e}", lens.name.0))?;
    let relaxes = matches!(
        lens.report.direction,
        Direction::Relaxation | Direction::Exact
    );
    // A sort both kept and dropped is mapped many-to-one (map V3): merged
    // elements can make the lens harder than the original.
    let merges = lens
        .report
        .drops
        .iter()
        .any(|d| lens.report.keeps.contains(d));
    Ok(Some(relaxes && !merges))
}
