//! Mirror test for `synth/mod.rs`: its public API, reached from outside
//! the crate as every sibling and user reaches it (root V12).

use puzzle_notation::synth;

#[test]
fn node_names_its_directory() {
    assert_eq!(synth::NODE, "synth");
}
