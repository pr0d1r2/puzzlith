//! Composition (D20, V9): `A -> B` then `B -> C` is `A -> C`, every
//! step's drops and adds kept.

use crate::syntax::ast::Map;

/// `m1` then `m2`, as one map from `m1`'s source to `m2`'s target.
pub fn compose(m1: &Map, m2: &Map) -> Result<Map, String> {
    let _ = (m1, m2);
    todo!("map T7")
}
