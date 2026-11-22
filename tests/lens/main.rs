//! Mirror test for `lens/mod.rs`: its public API, reached from outside
//! the crate as every sibling and user reaches it (root V12).

use puzzle_notation::lens;

#[test]
fn node_names_its_directory() {
    assert_eq!(lens::NODE, "lens");
}
