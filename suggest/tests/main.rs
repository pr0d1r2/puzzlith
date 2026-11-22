//! Mirror test for `suggest/main.rs`.

#[test]
fn binary_runs() {
    let status = std::process::Command::new(env!("CARGO_BIN_EXE_puzzle-suggest"))
        .status()
        .expect("`puzzle-suggest` binary starts");
    assert!(status.success());
}
