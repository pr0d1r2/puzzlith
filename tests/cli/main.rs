//! Mirror test for `cli/mod.rs`: every command on the party files, in
//! process and through the binary, each run twice (root V2, T9).

use puzzle_notation::cli;
mod check;
mod make;
mod session;

use std::path::{Path, PathBuf};

#[test]
fn node_names_its_directory() {
    assert_eq!(cli::NODE, "cli");
}

/// A fresh copy of the party fixtures in its own directory.
fn party(test: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("cli")
        .join(test);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/party");
    for entry in std::fs::read_dir(&fixtures).unwrap_or_else(|e| panic!("{e}")) {
        let path = entry.unwrap_or_else(|e| panic!("{e}")).path();
        let name = path.file_name().unwrap_or_default();
        std::fs::copy(&path, dir.join(name)).unwrap_or_else(|e| panic!("{e}"));
    }
    dir
}

/// Runs `args` twice in process; both runs must print the same bytes and
/// exit the same way (root V2). Returns code, stdout, stderr.
fn run(args: &[&str]) -> (u8, String, String) {
    let once = || {
        let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = cli::run(&args, &mut out, &mut err);
        (
            code,
            String::from_utf8_lossy(&out).into_owned(),
            String::from_utf8_lossy(&err).into_owned(),
        )
    };
    let first = once();
    assert_eq!(once(), first, "{args:?} differs between runs");
    first
}

fn path(dir: &Path, name: &str) -> String {
    dir.join(name).display().to_string()
}

fn read(p: &Path) -> String {
    std::fs::read_to_string(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

#[test]
fn help_lists_every_form_with_its_purpose() {
    let (code, out, err) = run(&["help"]);
    assert_eq!((code, err.as_str()), (0, ""));
    let mut lines = out.lines();
    assert_eq!(lines.next(), Some("usage: puzzle <command> <arguments>"));
    let forms: Vec<&str> = lines.collect();
    for cmd in [
        "check", "fmt", "split", "gather", "synth", "extend", "show", "help",
    ] {
        assert!(
            forms
                .iter()
                .any(|l| l.split_whitespace().nth(1) == Some(cmd)),
            "{cmd} missing from:\n{out}"
        );
    }
    for l in &forms {
        assert!(l.starts_with("  puzzle "), "{l}");
        assert!(l.contains("   "), "a form and its purpose: {l}");
    }
    assert_eq!(
        run(&[]),
        (2, String::new(), out),
        "no command prints the usage"
    );
}

#[test]
fn argument_errors_say_what_was_wrong_and_show_that_command() {
    let (_, usage, _) = run(&["help"]);
    let (code, out, err) = run(&["frob", "x"]);
    assert_eq!((code, out.as_str()), (2, ""));
    assert_eq!(err, format!("puzzle: unknown command `frob`\n{usage}"));
    for (args, first, cmd) in [
        (
            vec!["check"],
            "puzzle: `check` cannot run with no arguments",
            "check",
        ),
        (
            vec!["fmt", "--check"],
            "puzzle: `fmt` cannot run with: --check",
            "fmt",
        ),
        (
            vec!["split", "a"],
            "puzzle: `split` cannot run with: a",
            "split",
        ),
        (
            vec!["gather", "a", "b"],
            "puzzle: `gather` cannot run with: a b",
            "gather",
        ),
        (
            vec!["synth", "x.puz", "3"],
            "puzzle: `synth` cannot run with: x.puz 3",
            "synth",
        ),
        (
            vec!["synth", "x.puz", "big", "7", "out"],
            "puzzle: `synth` needs a whole number for <size>, got `big`",
            "synth",
        ),
        (
            vec!["check", "--deep", "3", "many", "x.map"],
            "puzzle: `check` needs a whole number for <models>, got `many`",
            "check",
        ),
        (
            vec!["check", "--deep", "3", "4", "x.puz"],
            "puzzle: `check` cannot run with: --deep 3 4 x.puz",
            "check",
        ),
    ] {
        let (code, out, err) = run(&args);
        assert_eq!((code, out.as_str()), (2, ""), "{args:?}");
        let mut lines = err.lines();
        assert_eq!(lines.next(), Some(first), "{args:?}");
        assert_eq!(lines.next(), Some("usage:"), "{args:?}");
        let forms: Vec<&str> = lines.collect();
        assert!(!forms.is_empty(), "{args:?}");
        for l in forms {
            assert!(l.starts_with(&format!("  puzzle {cmd} ")), "{args:?}: {l}");
            assert!(usage.contains(l), "{args:?}: {l} is a line of the usage");
        }
    }
}

#[test]
fn the_binary_forwards_its_exit_code() {
    let status = std::process::Command::new(env!("CARGO_BIN_EXE_puzzle"))
        .status()
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(status.code(), Some(2));
}

/// Clarity audit: a check of nothing is refused, and a file that cannot
/// be read says so in words.
#[test]
fn zero_models_and_unreadable_files_are_refused_in_words() {
    let d = party("words");
    let map = path(&d, "party-to-colouring.map");
    for (size, models, says) in [
        (
            "2",
            "0",
            "puzzle: `check` needs at least 1 for <models>, got `0`",
        ),
        (
            "0",
            "5",
            "puzzle: `check` needs at least 1 for <size>, got `0`",
        ),
    ] {
        let (code, out, err) = run(&["check", "--deep", size, models, &map]);
        assert_eq!((code, out.as_str()), (2, ""), "{err}");
        assert_eq!(err.lines().next(), Some(says));
    }
    let missing = path(&d, "missing.puz");
    assert_eq!(
        run(&["check", &missing]),
        (
            2,
            String::new(),
            format!("{missing}: cannot read it: no such file or directory\n")
        )
    );
    let folder = path(&d, "");
    let (code, _, err) = run(&["fmt", &folder]);
    assert_eq!(code, 2);
    assert_eq!(err, format!("{folder}: cannot read it: is a directory\n"));
}
