//! Mirror test for `oracle/mod.rs`: its public API, reached from outside
//! the crate as every sibling and user reaches it (root V12).

use puzzle_notation::oracle;

#[test]
fn node_names_its_directory() {
    assert_eq!(oracle::NODE, "oracle");
}
