//! Mirror test for `syntax/mod.rs`: its public API, reached from outside
//! the crate as every sibling and user reaches it (root V12).

mod ast;
mod check;
mod cursor;
mod data;
mod formula;
mod lex;
mod parse;
mod print;

use puzzle_notation::syntax;

#[test]
fn node_names_its_directory() {
    assert_eq!(syntax::NODE, "syntax");
}
