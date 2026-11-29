//! Mirror test for `cli/check.rs`: `check` in its forms, and `fmt`.

use super::*;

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
        "puzzlith 1\npuzzle bad\n  rule r: Q(a)\n",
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
        "puzzlith 1\npuzzle broken\n  rule r: (\n",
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
    std::fs::write(&file, "puzzlith 1\npuzzle  messy\n\n  sort   S\n")
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(run(&["fmt", "--check", &path(&d, "messy.puz")]).0, 1);
    assert_eq!(
        read(&file),
        "puzzlith 1\npuzzle  messy\n\n  sort   S\n",
        "--check writes nothing"
    );
    assert_eq!(run(&["fmt", &path(&d, "messy.puz")]).0, 0);
    assert_eq!(read(&file), "puzzlith 1\npuzzle messy\n  sort S\n");
    assert_eq!(run(&["fmt", "--check", &path(&d, "messy.puz")]).0, 0);
    assert_eq!(run(&["fmt", "--check", &path(&d, "party.lenses")]).0, 0);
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
    std::fs::create_dir_all(config.join("puzzlith")).unwrap_or_else(|e| panic!("{e}"));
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
    let hash = puzzlith::measure::process::sha256_hex(&path).unwrap_or_else(|e| panic!("{e}"));
    std::fs::write(
        config.join("puzzlith/measures"),
        format!(
            "puzzlith 1\nmeasures\n  allow five = {path} sha256-{hash} licence MIT timeout 120\n"
        ),
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let five = cross_dir("cross-five", "five");
    // Exit, stdout and stderr together, so a refusal on a slow runner
    // says why.
    let (code, out, err) = run(&["check", "--cross", &five.display().to_string()]);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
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
    std::fs::write(config.join("puzzlith/measures"), "not an allowlist\n")
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(run(&["check", "--cross", &same.display().to_string()]).0, 2);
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
