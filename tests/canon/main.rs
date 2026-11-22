//! Mirror test for `canon/mod.rs`: its public API, reached from outside
//! the crate as every sibling and user reaches it (root V12).

use puzzle_notation::canon;

#[test]
fn node_names_its_directory() {
    assert_eq!(canon::NODE, "canon");
}
