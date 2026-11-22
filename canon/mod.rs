//! Canonical form of formulas and the same-formula check behind every
//! mapping (D10, D57): refuses on doubt, never accepts a difference (V1,
//! V2).

use crate::syntax::ast::{Binder, Formula, Name, Puzzle};
use std::collections::BTreeMap;

/// The spec node this module implements: its directory name.
pub const NODE: &str = "canon";

/// A puzzle's defs by name: parameters and body.
pub type Defs = BTreeMap<Name, (Vec<Binder>, Formula)>;

/// Source name → target name; a name not listed stays as it is.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Renaming(pub BTreeMap<Name, Name>);

/// A formula in canonical form (V3): ordered, printable.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Canon {
    _seam: (),
}

/// Why no canonical form exists: a recursive def, or a malformed number.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CanonError(pub String);

/// The verdict of `same`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Same {
    /// The same formula after renaming, up to canonical form.
    Same,
    /// Not shown the same; the reason holds both canonical forms.
    Differs {
        /// What differs.
        reason: String,
    },
}

/// The defs `p` declares.
pub fn defs(p: &Puzzle) -> Defs {
    let _ = p;
    todo!()
}

/// `f` in canonical form, its defs expanded and its names renamed.
pub fn canonical(f: &Formula, defs: &Defs, renaming: &Renaming) -> Result<Canon, CanonError> {
    let _ = (f, defs, renaming);
    todo!()
}

/// Whether `a`, renamed, is `b` up to canonical form; each side expands
/// its own defs.
pub fn same(
    a: &Formula,
    a_defs: &Defs,
    b: &Formula,
    b_defs: &Defs,
    renaming: &Renaming,
) -> Result<Same, CanonError> {
    let _ = (a, a_defs, b, b_defs, renaming);
    todo!()
}

impl Canon {
    /// Back to a formula, bound variables named `x0`, `x1`, .. by depth.
    pub fn formula(&self) -> Formula {
        todo!()
    }
}

impl std::fmt::Display for Canon {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let _ = f;
        todo!()
    }
}
