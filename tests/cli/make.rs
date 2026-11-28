//! Mirror test for `cli/make.rs`: `synth`, `extend` and `show`.

use super::*;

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
