//! Mirror test for `cli/mod.rs`: every command on the party files, in
//! process and through the binary, each run twice (root V2, T9).

use puzzle_notation::cli;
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
fn check_accepts_the_party_and_its_data() {
    let d = party("check");
    assert_eq!(
        run(&[
            "check",
            &path(&d, "party-tables.puz"),
            &path(&d, "party.given")
        ]),
        (0, "ok\n".to_owned(), String::new())
    );
    assert_eq!(
        run(&["check", &path(&d, "party-sunny.puz")]).0,
        0,
        "the base is found by name"
    );
}

#[test]
fn check_refuses_with_position_and_code() {
    let d = party("refuse");
    std::fs::write(
        d.join("bad.puz"),
        "puzzle-notation 1\npuzzle bad\n  rule r: Q(a)\n",
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let (code, out, err) = run(&["check", &path(&d, "bad.puz")]);
    assert_eq!((code, out.as_str()), (1, ""));
    assert!(
        err.starts_with(&format!("{}:3:3: ", path(&d, "bad.puz"))) && err.contains("`Q`"),
        "{err}"
    );
    std::fs::write(
        d.join("broken.puz"),
        "puzzle-notation 1\npuzzle broken\n  rule r: (\n",
    )
    .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(run(&["check", &path(&d, "broken.puz")]).0, 2);
    assert_eq!(run(&["check", &path(&d, "missing.puz")]).0, 2);
}

#[test]
fn check_reports_what_a_map_keeps() {
    let d = party("map");
    let (code, out, _) = run(&["check", &path(&d, "party-to-colouring.map")]);
    assert_eq!(code, 0);
    assert_eq!(
        out,
        "keeps Kid, Table, Quarrel, seat, apart\ndrops noise, loudness\nadds none\ndirection relaxation\n"
    );
}

#[test]
fn fmt_rewrites_and_checks() {
    let d = party("fmt");
    let file = d.join("messy.puz");
    std::fs::write(&file, "puzzle-notation 1\npuzzle  messy\n\n  sort   S\n")
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(run(&["fmt", "--check", &path(&d, "messy.puz")]).0, 1);
    assert_eq!(
        read(&file),
        "puzzle-notation 1\npuzzle  messy\n\n  sort   S\n",
        "--check writes nothing"
    );
    assert_eq!(run(&["fmt", &path(&d, "messy.puz")]).0, 0);
    assert_eq!(read(&file), "puzzle-notation 1\npuzzle messy\n  sort S\n");
    assert_eq!(run(&["fmt", "--check", &path(&d, "messy.puz")]).0, 0);
    assert_eq!(run(&["fmt", "--check", &path(&d, "party.lenses")]).0, 0);
}

#[test]
fn split_writes_one_brief_per_lens() {
    let d = party("split");
    let out = d.join("briefs");
    assert_eq!(
        run(&[
            "split",
            &path(&d, "party.lenses"),
            &path(&d, "party.given"),
            &out.display().to_string()
        ])
        .0,
        0
    );
    let brief = out.join("colouring");
    assert_eq!(
        read(&brief.join("graph-colouring.puz")),
        read(&d.join("graph-colouring.puz"))
    );
    assert_eq!(
        read(&brief.join("graph-colouring.given")),
        "puzzle-notation 1\ngiven graph-colouring\n  Node = n1, n2, n3, n4\n  Colour = one, two\n  Edge = (n1, n2), (n2, n3), (n3, n4)\n"
    );
    assert!(!brief.join("party-tables.puz").exists());
}

#[test]
fn gather_resolves_with_the_colouring_answer() {
    let d = party("gather");
    let results = d.join("results");
    std::fs::create_dir_all(&results).unwrap_or_else(|e| panic!("{e}"));
    let lenses = path(&d, "party.lenses");
    let given = path(&d, "party.given");
    let (code, out, _) = run(&["gather", &lenses, &given, &results.display().to_string()]);
    assert_eq!(code, 3, "no answers yet: {out}");
    std::fs::write(
        results.join("colouring.fill"),
        "puzzle-notation 1\nfill graph-colouring\n  paint = n1 one, n2 two, n3 one, n4 two\n",
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let (code, out, err) = run(&["gather", &lenses, &given, &results.display().to_string()]);
    assert_eq!(code, 0, "{err}");
    assert!(
        out.starts_with("puzzle-notation 1\nreport party-tables\n  lens colouring\n")
            && out.contains("    resolved\n"),
        "{out}"
    );
}

#[test]
fn split_and_gather_refuse_a_share_that_does_not_hold() {
    let d = party("share");
    let lenses = d.join("party.lenses");
    let text = read(&lenses);
    std::fs::write(
        &lenses,
        format!("{text}  share party-tables.Kid = graph-colouring.Node\n"),
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let (lenses, given) = (lenses.display().to_string(), path(&d, "party.given"));
    let out = d.join("out").display().to_string();
    for args in [
        ["split", &lenses, &given, &out],
        ["gather", &lenses, &given, &out],
    ] {
        let (code, _, err) = run(&args);
        assert_eq!(code, 1, "{args:?}: {err}");
        assert!(err.contains("share"), "{err}");
    }
    assert!(!d.join("out").exists(), "refused before writing anything");
}

#[test]
fn check_deep_confirms_each_mapped_rule_on_the_oracle() {
    let d = party("deep");
    let m = path(&d, "party-to-colouring.map");
    assert_eq!(
        run(&["check", "--deep", "3", "400", &m]),
        (
            0,
            "keeps Kid, Table, Quarrel, seat, apart\ndrops noise, loudness\nadds none\ndirection relaxation\ndeep apart => differ equal 400 models size 3\n".to_owned(),
            String::new()
        )
    );
    assert_eq!(run(&["check", "--deep", "x", "400", &m]).0, 2);
    assert_eq!(
        run(&["check", "--deep", "3", "400", &path(&d, "party-tables.puz")]).0,
        2,
        "only a map has rules to check deeply"
    );
}

#[test]
fn gather_reads_a_none_claim_and_ends_impossible() {
    let d = party("none");
    let given = d.join("party.given");
    let text = read(&given).replace("(cai, dan)", "(ana, cai)");
    std::fs::write(&given, text).unwrap_or_else(|e| panic!("{e}"));
    let results = d.join("results");
    std::fs::create_dir_all(&results).unwrap_or_else(|e| panic!("{e}"));
    let none = results.join("colouring.none");
    let (lenses, given) = (path(&d, "party.lenses"), given.display().to_string());
    let gather = |claim: &str| {
        std::fs::write(&none, claim).unwrap_or_else(|e| panic!("{e}"));
        run(&["gather", &lenses, &given, &results.display().to_string()])
    };
    let (code, out, err) = gather("puzzle-notation 1\nnone graph-colouring\n  exhausted 16\n");
    assert_eq!(code, 4, "{err}");
    assert!(out.contains("    impossible\n"), "{out}");
    let (code, _, err) = gather("puzzle-notation 1\nnone party-tables\n  exhausted 16\n");
    assert_eq!(code, 2, "a claim about another puzzle: {err}");
    std::fs::write(
        results.join("colouring.fill"),
        "puzzle-notation 1\nfill graph-colouring\n  paint = n1 one, n2 two, n3 one, n4 two\n",
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let (code, _, err) = gather("puzzle-notation 1\nnone graph-colouring\n  exhausted 16\n");
    assert_eq!(code, 2, "an answer and a claim of none at once: {err}");
}

/// A `--cross` directory: the party triple, its measure also run by
/// `also`, and a second puzzle whose implementations disagree.
fn cross_dir(test: &str, also: &str) -> PathBuf {
    let d = party(test);
    let dir = d.join("cross");
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
    let by = match also {
        "" => "by group-max-noise".to_owned(),
        a => format!("by group-max-noise also {a}"),
    };
    let puz = read(&d.join("party-tables.puz")).replace("by group-max-noise", &by);
    std::fs::write(dir.join("party-tables.puz"), puz).unwrap_or_else(|e| panic!("{e}"));
    for (from, to) in [
        ("party.given", "party-tables.given"),
        ("party.fill", "party-tables.fill"),
    ] {
        std::fs::copy(d.join(from), dir.join(to)).unwrap_or_else(|e| panic!("{e}"));
    }
    dir
}

#[test]
fn check_cross_reruns_every_call_by_every_implementation() {
    let config = Path::new(env!("CARGO_TARGET_TMPDIR")).join("cli-cross-config");
    let _ = std::fs::remove_dir_all(&config);
    std::fs::create_dir_all(config.join("puzzle-notation")).unwrap_or_else(|e| panic!("{e}"));
    // SAFETY: only `check --cross` reads this variable, and only this test
    // runs it.
    unsafe { std::env::set_var("XDG_CONFIG_HOME", &config) };
    let same = cross_dir("cross-same", "group-max-noise");
    assert_eq!(
        run(&["check", "--cross", &same.display().to_string()]),
        (
            0,
            "cross party-tables loudness confirmed\n".to_owned(),
            String::new()
        )
    );
    assert_eq!(run(&["check", "--cross", "/nonexistent/cross"]).0, 2);
    let failing = cross_dir("cross-failing", "");
    let puz = failing.join("party-tables.puz");
    let text = read(&puz).replace("by group-max-noise", "by group-max-quiet");
    std::fs::write(&puz, text).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        run(&["check", "--cross", &failing.display().to_string()]).0,
        1,
        "an implementation that fails on its call"
    );
    let alone = cross_dir("cross-alone", "");
    assert_eq!(
        run(&["check", "--cross", &alone.display().to_string()]).1,
        "cross party-tables loudness single\n",
        "one implementation confirms nothing"
    );
    // An allowlisted process answering 5, the loudest table's noise.
    let script = config.join("five.sh");
    std::fs::write(
        &script,
        "#!/bin/sh\ncat > /dev/null\necho '{\"values\":[{\"exact\":\"5\"}]}'\n",
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let mut perms = std::fs::metadata(&script)
        .unwrap_or_else(|e| panic!("{e}"))
        .permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut perms, 0o755);
    std::fs::set_permissions(&script, perms).unwrap_or_else(|e| panic!("{e}"));
    let path = script.display().to_string();
    let hash =
        puzzle_notation::measure::process::sha256_hex(&path).unwrap_or_else(|e| panic!("{e}"));
    std::fs::write(
        config.join("puzzle-notation/measures"),
        format!("puzzle-notation 1\nmeasures\n  allow five = {path} sha256-{hash} licence MIT timeout 5\n"),
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let five = cross_dir("cross-five", "five");
    assert_eq!(run(&["check", "--cross", &five.display().to_string()]).0, 0);
    let wrong = cross_dir("cross-wrong", "group-max-other");
    let given = wrong.join("party-tables.given");
    let text = read(&given) + "  other = ana 9, ben 9, cai 9, dan 9\n";
    std::fs::write(&given, text).unwrap_or_else(|e| panic!("{e}"));
    let puz = wrong.join("party-tables.puz");
    let text = read(&puz).replace(
        "  given noise: Kid -> Int\n",
        "  given noise: Kid -> Int\n  given other: Kid -> Int\n",
    );
    std::fs::write(&puz, text).unwrap_or_else(|e| panic!("{e}"));
    let (code, _, err) = run(&["check", "--cross", &wrong.display().to_string()]);
    assert_eq!(code, 1, "5 against 18: {err}");
    assert!(err.contains("disagree"), "{err}");
    let missing = cross_dir("cross-missing", "nowhere");
    assert_eq!(
        run(&["check", "--cross", &missing.display().to_string()]).0,
        2
    );
    std::fs::remove_file(missing.join("party-tables.fill")).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        run(&["check", "--cross", &missing.display().to_string()]).0,
        2
    );
    std::fs::write(
        config.join("puzzle-notation/measures"),
        "not an allowlist\n",
    )
    .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(run(&["check", "--cross", &same.display().to_string()]).0, 2);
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

#[test]
fn lenses_over_an_extension_use_its_ladders() {
    let d = party("sunny");
    let data = read(&d.join("party.given")).replace("given party-tables", "given party-sunny")
        + "  LikesSun = (dan)\n  Sunny = (blue)\n";
    std::fs::write(d.join("sunny.given"), data).unwrap_or_else(|e| panic!("{e}"));
    std::fs::write(
        d.join("sunny.lenses"),
        "puzzle-notation 1\nlenses party-sunny\n  lens colouring via party-to-colouring.map\n",
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let results = d.join("results");
    std::fs::create_dir_all(&results).unwrap_or_else(|e| panic!("{e}"));
    std::fs::write(
        results.join("colouring.fill"),
        "puzzle-notation 1\nfill graph-colouring\n  paint = n1 two, n2 one, n3 two, n4 one\n",
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let (code, out, err) = run(&[
        "gather",
        &path(&d, "sunny.lenses"),
        &path(&d, "sunny.given"),
        &results.display().to_string(),
    ]);
    assert_eq!(
        code, 1,
        "no implementation for the ladder's steps: {out}{err}"
    );
    assert!(err.contains("no implementation `f32`"), "{err}");
}

#[test]
fn split_and_gather_refuse_what_they_cannot_do() {
    let d = party("refusals");
    let lenses = path(&d, "party.lenses");
    let given = path(&d, "party.given");
    std::fs::write(d.join("blocked"), "a file, not a directory").unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(run(&["split", &lenses, &given, &path(&d, "blocked")]).0, 2);
    let out = d.join("briefs");
    std::fs::create_dir_all(out.join("colouring").join("graph-colouring.given"))
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        run(&["split", &lenses, &given, &out.display().to_string()]).0,
        2
    );
    let results = d.join("results");
    std::fs::create_dir_all(&results).unwrap_or_else(|e| panic!("{e}"));
    std::fs::write(
        results.join("colouring.fill"),
        "puzzle-notation 1\nfill party-tables\n  seat = ana red\n",
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let (code, _, err) = run(&["gather", &lenses, &given, &results.display().to_string()]);
    assert!(
        code == 1
            && err.ends_with(
                "colouring.fill:2:1: this fill is for `party-tables`, not `graph-colouring`\n"
            ),
        "{err}"
    );
    let partial = read(&d.join("party-to-colouring.map")).replace(
        "elements ana => n1, ben => n2, cai => n3, dan => n4",
        "elements ana => n1",
    );
    std::fs::write(d.join("party-to-colouring.map"), partial).unwrap_or_else(|e| panic!("{e}"));
    let (code, _, err) = run(&["split", &lenses, &given, &out.display().to_string()]);
    assert_eq!(code, 1, "{err}");
    assert_eq!(
        err,
        format!(
            "{}: lens `colouring`: `ben` of `Kid` is in the data but not in the map: add `ben => <element>` to the `elements` of `sort Kid`\n",
            d.join("party-to-colouring.map").display()
        )
    );
}

#[test]
fn synth_writes_data_and_answer_that_check() {
    let d = party("synth");
    let out = d.join("synthetic");
    let args = [
        "synth",
        &path(&d, "party-tables.puz"),
        "10",
        "7",
        &out.display().to_string(),
    ];
    assert_eq!(run(&args).0, 0);
    let given = out.join("party-tables.given");
    assert_eq!(
        run(&[
            "check",
            &path(&d, "party-tables.puz"),
            &given.display().to_string()
        ])
        .0,
        0
    );
    assert!(
        read(&out.join("party-tables.fill"))
            .starts_with("puzzle-notation 1\nfill party-tables\n  seat = k1 ")
    );
    assert_eq!(
        run(&[
            "synth",
            &path(&d, "party-sunny.puz"),
            "3",
            "1",
            &out.display().to_string()
        ])
        .0,
        1
    );
    assert_eq!(
        run(&[
            "synth",
            &path(&d, "party-tables.puz"),
            "ten",
            "1",
            &out.display().to_string()
        ])
        .0,
        2
    );
}

#[test]
fn synth_with_tries_searches_any_puzzle() {
    let d = party("synth-generic");
    let puz = d.join("g.puz");
    let body = "puzzle-notation 1\npuzzle g\n  sort K\n  given R(K)\n  given w: K -> Int\n  find x: K -> Int\n";
    std::fs::write(
        &puz,
        format!("{body}  rule same: forall k: K. x(k) = w(k)\n"),
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let (puz, out) = (puz.display().to_string(), path(&d, "out"));
    let synth = |tries: &str, ints: &str| {
        run(&[
            "synth", "--tries", tries, "--ints", ints, &puz, "2", "0", &out,
        ])
    };
    assert_eq!(synth("100", "0..1"), (0, String::new(), String::new()));
    // Same draw as synth's own test: seed 0 keeps R(k2), w is k1 1, k2 0.
    assert_eq!(
        read(&d.join("out/g.given")),
        "puzzle-notation 1\ngiven g\n  K = k1, k2\n  R = (k2)\n  w = k1 1, k2 0\n"
    );
    assert_eq!(
        read(&d.join("out/g.fill")),
        "puzzle-notation 1\nfill g\n  x = k1 1, k2 0\n"
    );
    std::fs::write(
        d.join("g.puz"),
        format!("{body}  rule never: forall k: K. x(k) != x(k)\n"),
    )
    .unwrap_or_else(|e| panic!("{e}"));
    for (tries, why) in [
        ("100", "seed 0: all 4 candidates fail a rule"),
        (
            "1",
            "seed 0: no fill in the first candidate; allow more tries",
        ),
        (
            "3",
            "seed 0: no fill in the first 3 candidates; allow more tries",
        ),
    ] {
        assert_eq!(
            synth(tries, "0..1"),
            (1, String::new(), format!("{puz}: {why}\n"))
        );
    }
    for (tries, ints, first) in [
        (
            "0",
            "0..1",
            "puzzle: `synth` needs at least 1 for <n>, got `0`",
        ),
        (
            "many",
            "0..1",
            "puzzle: `synth` needs a whole number for <n>, got `many`",
        ),
        (
            "9",
            "0-1",
            "puzzle: `synth` needs <lo>..<hi> for --ints, got `0-1`",
        ),
        (
            "9",
            "a..1",
            "puzzle: `synth` needs <lo>..<hi> for --ints, got `a..1`",
        ),
        (
            "9",
            "2..1",
            "puzzle: `synth` needs <lo> no more than <hi> for --ints, got `2..1`",
        ),
    ] {
        let (code, _, err) = synth(tries, ints);
        assert_eq!((code, err.lines().next()), (2, Some(first)), "{err}");
    }
    assert_eq!(synth("9", "-1..1").0, 1, "negative ends are integers too");
}

#[test]
fn extend_prints_a_skeleton_from_the_adds() {
    let d = party("extend");
    let target = read(&d.join("graph-colouring.puz")) + "  given Window(Colour)\n";
    std::fs::write(d.join("graph-colouring.puz"), target).unwrap_or_else(|e| panic!("{e}"));
    let map = read(&d.join("party-to-colouring.map")).replace("  adds none\n", "  adds Window\n");
    std::fs::write(d.join("party-to-colouring.map"), map).unwrap_or_else(|e| panic!("{e}"));
    let (code, out, err) = run(&["extend", &path(&d, "party-to-colouring.map")]);
    assert_eq!(
        (code, out.as_str()),
        (
            0,
            "puzzle-notation 1\npuzzle party-tables-extended extends party-tables\n  given Window(Colour)\n"
        ),
        "{err}"
    );
}

#[test]
fn show_lines_up_both_sides() {
    let d = party("show");
    let (code, out, _) = run(&["show", &path(&d, "party-to-colouring.map")]);
    assert_eq!(code, 0);
    assert!(out.contains("sort Kid  =>  sort Node\n"), "{out}");
    assert!(out.contains("rule apart: forall a: Kid, b: Kid. Quarrel(a, b) => seat(a) != seat(b)  =>  rule differ: forall u: Node, v: Node. Edge(u, v) => paint(u) != paint(v)\n"), "{out}");
    assert!(out.ends_with("drops noise, loudness\nadds none\n"), "{out}");
}

#[test]
fn synth_refuses_unwritable_outputs() {
    let d = party("synth-out");
    let puzzle = path(&d, "party-tables.puz");
    std::fs::write(d.join("taken"), "a file").unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(run(&["synth", &puzzle, "3", "1", &path(&d, "taken")]).0, 2);
    for blocked in ["party-tables.given", "party-tables.fill"] {
        let out = d.join(format!("out-{blocked}"));
        std::fs::create_dir_all(out.join(blocked)).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(
            run(&["synth", &puzzle, "3", "1", &out.display().to_string()]).0,
            2,
            "{blocked}"
        );
    }
}

#[test]
fn show_prints_defs_too() {
    let d = party("show-def");
    std::fs::write(
        d.join("d.puz"),
        "puzzle-notation 1\npuzzle d\n  sort K\n  def D(x: K) := x = x\n",
    )
    .unwrap_or_else(|e| panic!("{e}"));
    std::fs::write(d.join("d.map"), "puzzle-notation 1\nmap d -> d\n  sort K => K\n    elements same\n  def D => D\n  drops none\n  adds none\n").unwrap_or_else(|e| panic!("{e}"));
    let (code, out, _) = run(&["show", &path(&d, "d.map")]);
    assert_eq!(code, 0);
    assert!(
        out.contains("def D(x: K) := x = x  =>  def D(x: K) := x = x\n"),
        "{out}"
    );
}

/// Root T13: every lens set of `catalogue/` has a planted fill that holds,
/// and `gather` prints its `.report` byte for byte, exiting as it says.
#[test]
fn the_starter_catalogue_gathers_to_its_reports() {
    use puzzle_notation::measure::check_assignment;
    use puzzle_notation::syntax::{parse_fill, parse_given, parse_lenses, parse_puzzle};
    let cat = Path::new(env!("CARGO_MANIFEST_DIR")).join("catalogue");
    let mut sets: Vec<PathBuf> = std::fs::read_dir(&cat)
        .unwrap_or_else(|e| panic!("{e}"))
        .map(|e| e.unwrap_or_else(|e| panic!("{e}")).path())
        .filter(|p| p.extension().is_some_and(|x| x == "lenses"))
        .collect();
    sets.sort();
    let stems: Vec<String> = sets
        .iter()
        .map(|p| {
            p.file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    assert_eq!(stems, ["exam", "molecules", "party", "spans", "sudoku"]);
    for x in &stems {
        let file = |ext: &str| cat.join(format!("{x}.{ext}"));
        let lenses = parse_lenses("l", &read(&file("lenses"))).unwrap_or_else(|r| panic!("{r:?}"));
        let puz = cat.join(format!("{}.puz", lenses.puzzle.0));
        let p = parse_puzzle("p", &read(&puz)).unwrap_or_else(|r| panic!("{r:?}"));
        let g = parse_given("g", &read(&file("given"))).unwrap_or_else(|r| panic!("{r:?}"));
        let f = parse_fill("f", &read(&file("fill"))).unwrap_or_else(|r| panic!("{r:?}"));
        check_assignment(&[&p], &g, &f).unwrap_or_else(|e| panic!("{x}: planted fill: {e}"));
        let expected = read(&file("report"));
        let (code, out, err) = run(&[
            "gather",
            &file("lenses").display().to_string(),
            &file("given").display().to_string(),
            &file("results").display().to_string(),
        ]);
        assert_eq!(out, expected, "{x}: {err}");
        let exit = expected
            .lines()
            .find_map(|l| l.trim().strip_prefix("exit "))
            .unwrap_or_else(|| panic!("{x}: report has no exit line"));
        assert_eq!(code.to_string(), exit, "{x}");
    }
}

/// Root V14: a bad lens fill is refused at its file and line.
#[test]
fn gather_refuses_a_bad_fill_at_its_line() {
    let d = party("bad-fill");
    let results = d.join("results");
    std::fs::create_dir_all(&results).unwrap_or_else(|e| panic!("{e}"));
    let fill = results.join("colouring.fill");
    let gather = |body: &str| {
        std::fs::write(
            &fill,
            format!("puzzle-notation 1\nfill graph-colouring\n{body}"),
        )
        .unwrap_or_else(|e| panic!("{e}"));
        run(&[
            "gather",
            &path(&d, "party.lenses"),
            &path(&d, "party.given"),
            &results.display().to_string(),
        ])
    };
    let at = fill.display();
    for (body, says) in [
        (
            "  hue = n1 one\n",
            format!("{at}:3:3: `hue` is not a find of `graph-colouring`\n"),
        ),
        (
            "  paint = n1 one, n2 two\n  paint = n3 one\n",
            format!("{at}:4:3: `paint` listed twice\n"),
        ),
        (
            "  paint = n1 purple\n",
            format!("{at}:3:3: `purple` is not an element of `Colour`\n"),
        ),
    ] {
        assert_eq!(gather(body), (1, String::new(), says), "{body}");
    }
}

/// Lens report: past ten missing elements the rest are counted.
#[test]
fn a_long_unanswered_list_is_cut_after_ten() {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("cli")
        .join("many");
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("results")).unwrap_or_else(|e| panic!("{e}"));
    let kids: Vec<String> = (1..=12).map(|i| format!("k{i:02}")).collect();
    let pairs: Vec<String> = kids
        .iter()
        .map(|k| format!("{k} => n{}", &k[1..]))
        .collect();
    let files = [
        (
            "big.puz",
            "puzzle-notation 1\npuzzle big\n  sort Kid\n  sort Table\n  find seat: Kid -> Table\n  goal seat\n".to_owned(),
        ),
        (
            "small.puz",
            "puzzle-notation 1\npuzzle small\n  sort Node\n  sort Colour\n  find paint: Node -> Colour\n  goal paint\n".to_owned(),
        ),
        (
            "big.given",
            format!("puzzle-notation 1\ngiven big\n  Kid = {}\n  Table = red\n", kids.join(", ")),
        ),
        (
            "big-to-small.map",
            format!(
                "puzzle-notation 1\nmap big -> small\n  sort Kid => Node\n    elements {}\n  sort Table => Colour\n    elements red => one\n  find seat => paint\n  drops none\n  adds none\n",
                pairs.join(", ")
            ),
        ),
        (
            "big.lenses",
            "puzzle-notation 1\nlenses big\n  lens small via big-to-small.map\n".to_owned(),
        ),
    ];
    for (name, text) in &files {
        std::fs::write(d.join(name), text).unwrap_or_else(|e| panic!("{e}"));
    }
    let (code, out, err) = run(&[
        "gather",
        &path(&d, "big.lenses"),
        &path(&d, "big.given"),
        &path(&d, "results"),
    ]);
    assert_eq!(code, 3, "{err}");
    assert!(
        out.contains(
            "    unanswered seat missing k01, k02, k03, k04, k05, k06, k07, k08, k09, k10 and 2 more\n"
        ),
        "{out}"
    );
}

/// lens T9: `fmt` takes a report like any other file.
#[test]
fn fmt_lays_out_a_report() {
    let d = party("fmt-report");
    let cat = Path::new(env!("CARGO_MANIFEST_DIR")).join("catalogue/party.report");
    let canonical = read(&cat);
    let file = d.join("party.report");
    std::fs::write(&file, canonical.replace("  exit 0", "  exit   0"))
        .unwrap_or_else(|e| panic!("{e}"));
    let f = file.display().to_string();
    assert_eq!(run(&["fmt", "--check", &f]).0, 1);
    assert_eq!(run(&["fmt", &f]), (0, String::new(), String::new()));
    assert_eq!(read(&file), canonical);
    assert_eq!(
        run(&["fmt", "--check", &f]),
        (0, String::new(), String::new())
    );
    std::fs::write(&file, canonical.replace("  exit 0\n", "")).unwrap_or_else(|e| panic!("{e}"));
    let (code, _, err) = run(&["fmt", &f]);
    assert_eq!(code, 2);
    assert!(
        err.ends_with("party.report:16:1: the report ends before its `exit` line\n"),
        "{err}"
    );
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
