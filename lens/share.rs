//! Shared identity across puzzles (D27, D56, V11): a `share` line links
//! two sorts only when both are declared and both givens list the same
//! element names.

use crate::syntax::ast::{Decl, Given, GivenLine, Name, Puzzle, Share};
use std::collections::BTreeSet;

/// Every share of a lens set holds over `sides`: the original chain and
/// its given, then each lens's chain and brief.
pub fn check_shares(shares: &[Share], sides: &[(&[&Puzzle], &Given)]) -> Result<(), String> {
    for s in shares {
        let line = format!(
            "share {}.{} = {}.{}",
            s.left.0.0, s.left.1.0, s.right.0.0, s.right.1.0
        );
        let left = elements(&s.left, sides).map_err(|e| format!("{line}: {e}"))?;
        let right = elements(&s.right, sides).map_err(|e| format!("{line}: {e}"))?;
        if left != right {
            let only = |a: &BTreeSet<&Name>, b: &BTreeSet<&Name>| {
                a.difference(b)
                    .map(|n| format!("`{}`", n.0))
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            return Err(format!(
                "{line}: the givens list different elements; only the left has {}, only the right {}",
                only(&left, &right),
                only(&right, &left)
            ));
        }
    }
    Ok(())
}

/// The element names `puzzle.sort` lists on the side that holds it.
fn elements<'g>(
    (puzzle, sort): &(Name, Name),
    sides: &[(&[&Puzzle], &'g Given)],
) -> Result<BTreeSet<&'g Name>, String> {
    let (chain, given) = sides
        .iter()
        .find(|(chain, _)| chain.iter().any(|p| &p.name == puzzle))
        .ok_or_else(|| format!("no puzzle `{}` in this lens set", puzzle.0))?;
    let declared = chain
        .iter()
        .flat_map(|p| &p.decls)
        .any(|d| matches!(d, Decl::Sort(s) if s == sort));
    let listed = given.lines.iter().find_map(|l| match l {
        GivenLine::Elements { sort: s, elements } if s == sort => Some(elements),
        _ => None,
    });
    match (declared, listed) {
        (true, Some(e)) => Ok(e.iter().collect()),
        _ => Err(format!("`{}` is not a sort of `{}`", sort.0, puzzle.0)),
    }
}
