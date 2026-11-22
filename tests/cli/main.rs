//! Mirror test for `cli/mod.rs`: its public API, reached from outside
//! the crate as every sibling and user reaches it (root V12).

use puzzle_notation::cli;

#[test]
fn node_names_its_directory() {
    assert_eq!(cli::NODE, "cli");
}

#[test]
fn binary_runs() {
    let status = std::process::Command::new(env!("CARGO_BIN_EXE_puzzle"))
        .status()
        .expect("`puzzle` binary starts");
    assert!(status.success());
}
