//! Mirror test for `cli/session.rs`: `split` and `gather`.

use super::*;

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
    assert_eq!(
        stems,
        ["board", "exam", "molecules", "party", "spans", "sudoku"]
    );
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

/// Root T18: the built-in `passing-<R>` measures the slot board, and the
/// lens that drops the gates shows a partial board, `3/4`, in words.
#[test]
fn the_free_lens_shows_three_of_four_gates_passing() {
    let cat = Path::new(env!("CARGO_MANIFEST_DIR")).join("catalogue");
    let at = |f: &str| cat.join(f).display().to_string();
    let (code, out, err) = run(&[
        "gather",
        &at("board.lenses"),
        &at("board.given"),
        &at("board.results"),
    ]);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    for line in [
        "  lens free\n",
        "    rule gated fails s=sink\n",
        "    target passing(pick) >= 1 fail exact single step 1 at passing(pick) = 3/4\n",
    ] {
        assert!(out.contains(line), "{line}in:\n{out}");
    }
}
