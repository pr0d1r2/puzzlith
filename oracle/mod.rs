//! A bounded, sampling oracle: the second method that confirms `canon`
//! (D37). Both formulas are evaluated on the same numbered models; a
//! difference is real, equality is only "on every model tried" (V1, V2).

use crate::syntax::ast::Formula;

/// The spec node this module implements: its directory name.
pub const NODE: &str = "oracle";

/// How far to look: sort sizes 1..=size, and how many models.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bound {
    /// The largest sort size.
    pub size: u64,
    /// How many models to try.
    pub models: u64,
}

/// What the oracle found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// No model tried tells them apart.
    Equal {
        /// How many models were tried.
        models: u64,
    },
    /// Model `model` gives them different truth values.
    Differ {
        /// The model number.
        model: u64,
        /// The first formula's value there.
        a: bool,
        /// The second's.
        b: bool,
    },
}

/// Whether `a` and `b` agree on every model within `bound`.
pub fn equivalent(a: &Formula, b: &Formula, bound: &Bound) -> Verdict {
    let _ = (a, b, bound);
    todo!()
}

/// `f`'s truth value on model `model`.
pub fn truth(f: &Formula, model: u64, bound: &Bound) -> bool {
    let _ = (f, model, bound);
    todo!()
}
