//! Mirror test for `cli/mod.rs`: every command on the party files, in
//! process and through the binary, each run twice (root V2, T9).

use puzzlith::cli;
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
    assert_eq!(lines.next(), Some("usage: puzzlith <command> <arguments>"));
    let forms: Vec<&str> = lines.collect();
    for cmd in [
        "check", "fmt", "split", "gather", "synth", "extend", "show", "suggest", "help",
    ] {
        assert!(
            forms
                .iter()
                .any(|l| l.split_whitespace().nth(1) == Some(cmd)),
            "{cmd} missing from:\n{out}"
        );
    }
    for l in &forms {
        assert!(l.starts_with("  puzzlith "), "{l}");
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
    assert_eq!(err, format!("puzzlith: unknown command `frob`\n{usage}"));
    for (args, first, cmd) in [
        (
            vec!["check"],
            "puzzlith: `check` cannot run with no arguments",
            "check",
        ),
        (
            vec!["fmt", "--check"],
            "puzzlith: `fmt` cannot run with: --check",
            "fmt",
        ),
        (
            vec!["split", "a"],
            "puzzlith: `split` cannot run with: a",
            "split",
        ),
        (
            vec!["gather", "a", "b"],
            "puzzlith: `gather` cannot run with: a b",
            "gather",
        ),
        (
            vec!["synth", "x.puz", "3"],
            "puzzlith: `synth` cannot run with: x.puz 3",
            "synth",
        ),
        (
            vec!["synth", "x.puz", "big", "7", "out"],
            "puzzlith: `synth` needs a whole number for <size>, got `big`",
            "synth",
        ),
        (
            vec!["check", "--deep", "3", "many", "x.map"],
            "puzzlith: `check` needs a whole number for <models>, got `many`",
            "check",
        ),
        (
            vec!["check", "--deep", "3", "4", "x.puz"],
            "puzzlith: `check` cannot run with: --deep 3 4 x.puz",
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
            assert!(
                l.starts_with(&format!("  puzzlith {cmd} ")),
                "{args:?}: {l}"
            );
            assert!(usage.contains(l), "{args:?}: {l} is a line of the usage");
        }
    }
}

#[test]
fn the_binary_forwards_its_exit_code() {
    let status = std::process::Command::new(env!("CARGO_BIN_EXE_puzzlith"))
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
            "puzzlith: `check` needs at least 1 for <models>, got `0`",
        ),
        (
            "0",
            "5",
            "puzzlith: `check` needs at least 1 for <size>, got `0`",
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

/// One file of the catalogue as a fenced block under its relative path.
fn shown(page: &mut String, what: &str, rel: &str) {
    let cat = Path::new(env!("CARGO_MANIFEST_DIR")).join("catalogue");
    let text = read(&cat.join(rel));
    page.push_str(&format!(
        "{what}, `catalogue/{rel}`:\n\n```text\n{text}```\n\n"
    ));
}

/// Root T17: tests double as docs. `catalogue/SCENARIOS.md` is rendered
/// from every lens set and what `gather` prints for it, so the page can
/// never drift from what the tests check. `PUZZLITH_SCENARIOS=write`
/// rewrites it.
#[test]
fn the_scenarios_page_shows_what_gather_prints() {
    use puzzlith::syntax::parse_lenses;
    let cat = Path::new(env!("CARGO_MANIFEST_DIR")).join("catalogue");
    let mut stems: Vec<String> = std::fs::read_dir(&cat)
        .unwrap_or_else(|e| panic!("{e}"))
        .map(|e| e.unwrap_or_else(|e| panic!("{e}")).path())
        .filter(|p| p.extension().is_some_and(|x| x == "lenses"))
        .map(|p| {
            p.file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    stems.sort();
    let mut page = String::from(
        "# Catalogue scenarios\n\nEvery lens set in `catalogue/`: its files, the command, and the report it prints. The test `the_scenarios_page_shows_what_gather_prints` in `tests/cli/main.rs` runs each command and writes this page from what it prints, so the page matches what the tests check. To rewrite it, run `PUZZLITH_SCENARIOS=write cargo test --test cli scenarios`.\n",
    );
    for x in &stems {
        let lenses = parse_lenses("l", &read(&cat.join(format!("{x}.lenses"))))
            .unwrap_or_else(|r| panic!("{r:?}"));
        page.push_str(&format!("\n## {x}\n\n"));
        shown(&mut page, "The puzzle", &format!("{}.puz", lenses.puzzle.0));
        shown(&mut page, "Its data", &format!("{x}.given"));
        shown(&mut page, "A fill that holds", &format!("{x}.fill"));
        shown(&mut page, "The lens set", &format!("{x}.lenses"));
        for lens in &lenses.lenses {
            shown(
                &mut page,
                &format!("Lens `{}` maps", lens.name.0),
                &lens.via,
            );
            shown(
                &mut page,
                &format!("Lens `{}` answers", lens.name.0),
                &format!("{x}.results/{}.fill", lens.name.0),
            );
        }
        let at = |ext: &str| cat.join(format!("{x}.{ext}")).display().to_string();
        let (code, out, _) = run(&["gather", &at("lenses"), &at("given"), &at("results")]);
        page.push_str(&format!(
            "Run:\n\n```sh\npuzzlith gather catalogue/{x}.lenses catalogue/{x}.given catalogue/{x}.results\n```\n\nIt prints this report and exits {code}:\n\n```text\n{out}```\n"
        ));
    }
    let file = cat.join("SCENARIOS.md");
    if std::env::var("PUZZLITH_SCENARIOS").as_deref() == Ok("write") {
        std::fs::write(&file, &page).unwrap_or_else(|e| panic!("{e}"));
    }
    let on_disk = std::fs::read_to_string(&file).unwrap_or_default();
    assert!(
        on_disk == page,
        "catalogue/SCENARIOS.md does not match the catalogue: rerun with `PUZZLITH_SCENARIOS=write cargo test --test cli scenarios` and commit the page"
    );
}
