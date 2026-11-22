//! Mirror test for `suggest/main.rs`.

#[test]
fn binary_builds() {
    assert!(env!("CARGO_BIN_EXE_puzzle-suggest").ends_with("puzzle-suggest"));
}
