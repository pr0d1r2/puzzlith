//! Mirror test for `suggest/mod.rs`: `suggest`, reached as a library
//! call and as `puzzlith suggest` (suggest T1, T2; V1, V3, V4).

use puzzlith::{cli, suggest};
use std::path::{Path, PathBuf};

fn party() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/party")
}

/// A fresh directory holding `files`, as (name, text).
fn dir(test: &str, files: &[(&str, &str)]) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("suggest-{test}"));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap_or_else(|e| panic!("{e}"));
    for (name, text) in files {
        std::fs::write(d.join(name), text).unwrap_or_else(|e| panic!("{e}"));
    }
    d
}

/// `puzzlith suggest <args>`, in process: exit code, stdout, stderr.
fn run(args: &[&Path]) -> (u8, String, String) {
    let mut argv = vec!["suggest".to_owned()];
    argv.extend(args.iter().map(|p| p.display().to_string()));
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = cli::run(&argv, &mut out, &mut err);
    (
        code,
        String::from_utf8_lossy(&out).into_owned(),
        String::from_utf8_lossy(&err).into_owned(),
    )
}

#[test]
fn node_names_its_directory() {
    assert_eq!(suggest::NODE, "suggest");
}

#[test]
fn the_library_call_returns_the_names_the_command_prints() {
    let input = party().join("party-tables.puz");
    let cat = Path::new(env!("CARGO_MANIFEST_DIR")).join("catalogue");
    let names = suggest::suggest(&input, &cat).unwrap_or_else(|e| panic!("{e}"));
    let printed: String = names.iter().map(|n| format!("{n}\n")).collect();
    assert_eq!(printed, suggest_names(&input, &cat));
    assert!(suggest::suggest(&input, &input).is_err());
}

fn suggest_names(input: &Path, catalogue: &Path) -> String {
    let (code, out, err) = run(&[input, catalogue]);
    assert_eq!(code, 0, "{err}");
    out
}

const COLOURING: &str = "puzzlith 1\npuzzle graph-colouring\n  sort Node\n  sort Colour\n  given Edge(Node, Node)\n  find paint: Node -> Colour\n  rule differ: forall u: Node, v: Node. Edge(u, v) => paint(u) != paint(v)\n  goal paint\n";

const RENAMED: &str = "puzzlith 1\npuzzle maps\n  sort Land\n  sort Ink\n  given Border(Land, Land)\n  find ink: Land -> Ink\n  rule unlike: forall p: Land, q: Land. Border(p, q) => ink(p) != ink(q)\n  goal ink\n";

fn named(name: &str) -> String {
    COLOURING.replace("graph-colouring", name)
}

#[test]
fn the_closest_catalogue_puzzles_come_first_by_name_only() {
    let input = party().join("graph-colouring.puz");
    assert_eq!(
        suggest_names(&input, &party()),
        "party-tables\nparty-sunny\n"
    );
}

#[test]
fn an_extension_counts_its_base_from_the_catalogue() {
    let input = party().join("party-sunny.puz");
    assert_eq!(
        suggest_names(&input, &party()),
        "party-tables\ngraph-colouring\n"
    );
}

#[test]
fn renaming_everything_changes_no_suggestion() {
    let d = dir("renamed", &[("maps.puz", RENAMED)]);
    assert_eq!(
        suggest_names(&d.join("maps.puz"), &party()),
        "graph-colouring\nparty-tables\nparty-sunny\n"
    );
}

#[test]
fn at_most_three_names_and_ties_go_by_name() {
    let files: Vec<(String, String)> = ["e", "b", "d", "a", "c"]
        .iter()
        .map(|n| (format!("{n}.puz"), named(n)))
        .collect();
    let refs: Vec<(&str, &str)> = files
        .iter()
        .map(|(f, t)| (f.as_str(), t.as_str()))
        .collect();
    let d = dir("ties", &refs);
    assert_eq!(
        suggest_names(&party().join("graph-colouring.puz"), &d),
        "a\nb\nc\n"
    );
}

#[test]
fn the_same_input_gives_the_same_bytes() {
    let input = party().join("party-tables.puz");
    let first = suggest_names(&input, &party());
    assert_eq!(first, "graph-colouring\nparty-sunny\n");
    assert_eq!(suggest_names(&input, &party()), first);
}

#[test]
fn only_puz_files_at_the_top_of_the_catalogue_count() {
    let d = dir("only-puz", &[("a.puz", &named("a")), ("notes.txt", "hi")]);
    std::fs::create_dir_all(d.join("deeper")).unwrap_or_else(|e| panic!("{e}"));
    std::fs::write(d.join("deeper/b.puz"), named("b")).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        suggest_names(&party().join("graph-colouring.puz"), &d),
        "a\n"
    );
}

#[test]
fn an_empty_catalogue_suggests_nothing() {
    let d = dir("empty", &[]);
    assert_eq!(suggest_names(&party().join("graph-colouring.puz"), &d), "");
}

#[test]
fn an_empty_puzzle_is_as_far_from_everything() {
    let d = dir("bare", &[("bare.puz", "puzzlith 1\npuzzle bare\n")]);
    assert_eq!(
        suggest_names(&d.join("bare.puz"), &party()),
        "graph-colouring\nparty-sunny\nparty-tables\n"
    );
}

#[test]
fn an_extension_cycle_or_a_missing_base_ends() {
    let d = dir(
        "cycle",
        &[
            ("a.puz", "puzzlith 1\npuzzle a extends b\n  sort S\n"),
            ("b.puz", "puzzlith 1\npuzzle b extends a\n  sort T\n"),
            ("c.puz", "puzzlith 1\npuzzle c extends nowhere\n  sort U\n"),
        ],
    );
    assert_eq!(suggest_names(&d.join("a.puz"), &d), "b\nc\n");
}

#[test]
fn bad_input_exits_2_with_a_reason() {
    let d = dir(
        "bad",
        &[
            ("broken.puz", "puzzlith 1\nnonsense\n"),
            ("ok.puz", &named("ok")),
        ],
    );
    let ok = d.join("ok.puz");
    let cases: [(&[&Path], &str); 5] = [
        (&[], "usage"),
        (&[&ok], "usage"),
        (
            &[&d.join("missing.puz"), &party()],
            "missing.puz: cannot read it: no such file or directory\n",
        ),
        (&[&d.join("broken.puz"), &party()], "broken.puz"),
        (&[&ok, &d], "broken.puz"),
    ];
    for (args, says) in cases {
        let (code, out, err) = run(args);
        assert_eq!((code, out.as_str()), (2, ""), "{args:?}: {err}");
        assert!(err.contains(says), "{args:?}: {err}");
        assert!(!err.contains("os error"), "{args:?}: {err}");
    }
    let (code, _, err) = run(&[&ok, &ok]);
    assert_eq!(code, 2, "{err}");
}

const SUMS: &str = "puzzlith 1\npuzzle sums\n  sort Box\n  given w: Box -> Int\n  find pick: Box -> Int\n  find plan: Box -> (Box -> Box)\n  rule fit: forall b: Box. pick(b) * w(b) + 1 <= 9 and (pick(b) >= 0 or w(b) = 0)\n  goal pick\n";

#[test]
fn arithmetic_and_function_finds_are_structure_too() {
    let total = SUMS
        .replace("sums", "total")
        .replace("Box", "Bin")
        .replace("pick", "take");
    let d = dir(
        "sums",
        &[
            ("sums.puz", SUMS),
            ("total.puz", &total),
            ("g.puz", &named("g")),
        ],
    );
    assert_eq!(suggest_names(&d.join("sums.puz"), &d), "total\ng\n");
}

/// V5, T3: the catalogue's own maps are the benchmark. For every source
/// `a` of a map `a -> b`, the first suggestion is one of its `b`.
#[test]
fn every_catalogue_lens_target_ranks_first_for_its_source() {
    use std::collections::BTreeMap;
    let cat = Path::new(env!("CARGO_MANIFEST_DIR")).join("catalogue");
    let mut targets: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for entry in std::fs::read_dir(&cat).unwrap_or_else(|e| panic!("{e}")) {
        let path = entry.unwrap_or_else(|e| panic!("{e}")).path();
        if path.extension().is_none_or(|x| x != "map") {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{e}"));
        let header = text
            .lines()
            .find_map(|l| l.strip_prefix("map "))
            .unwrap_or_else(|| panic!("{}: no `map` line", path.display()));
        let (a, b) = header
            .split_once(" -> ")
            .unwrap_or_else(|| panic!("{}: `{header}`", path.display()));
        targets.entry(a.to_owned()).or_default().push(b.to_owned());
    }
    assert_eq!(targets.len(), 6, "{targets:?}");
    let misses: Vec<String> = targets
        .iter()
        .filter_map(|(a, bs)| {
            let out = suggest_names(&cat.join(format!("{a}.puz")), &cat);
            let first = out.lines().next().unwrap_or_default();
            (!bs.iter().any(|b| b == first))
                .then(|| format!("{a}: lens to {bs:?}, but suggested first: {first}"))
        })
        .collect();
    assert!(misses.is_empty(), "{}", misses.join("\n"));
}
