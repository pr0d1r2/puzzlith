//! The canonical printer (T4): one layout per AST, so `parse(print(x)) =
//! x` (V1) and `fmt` is idempotent (V2, root V3).

use super::ast::{Fill, Given, Lenses, Map, Puzzle, Refusal};

/// A puzzle in canonical layout.
pub fn print_puzzle(p: &Puzzle) -> String {
    let _ = p;
    todo!()
}

/// Given data in canonical layout.
pub fn print_given(g: &Given) -> String {
    let _ = g;
    todo!()
}

/// A mapping in canonical layout.
pub fn print_map(m: &Map) -> String {
    let _ = m;
    todo!()
}

/// A lens set in canonical layout.
pub fn print_lenses(l: &Lenses) -> String {
    let _ = l;
    todo!()
}

/// A fill in canonical layout.
pub fn print_fill(f: &Fill) -> String {
    let _ = f;
    todo!()
}

/// Any notation file in canonical layout, its kind read from the header.
pub fn fmt(file: &str, text: &str) -> Result<String, Refusal> {
    let _ = (file, text);
    todo!()
}
