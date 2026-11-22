//! Mirror test for `syntax/check.rs` (syntax V4, V8, V9).

use puzzle_notation::syntax::ast::{Puzzle, Refusal};
use puzzle_notation::syntax::{check_fill, check_given, check_puzzle};

fn fixture(name: &str) -> String {
    let path = format!("{}/tests/fixtures/party/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn party() -> Puzzle {
    check_puzzle("party-tables.puz", &fixture("party-tables.puz"), None)
        .unwrap_or_else(|r| panic!("{r:?}"))
}

const HEAD: &str = "puzzle-notation 1\npuzzle p\n  sort Kid\n  sort Table\n  given Q(Kid, Kid)\n  given noise: Kid -> Int\n  find seat: Kid -> Table\n  measure m: (Kid -> Table) -> Real within 0.1 by impl\n";

fn refused(extra: &str) -> Refusal {
    match check_puzzle("p.puz", &format!("{HEAD}{extra}"), None) {
        Ok(p) => panic!("{extra:?} passed: {p:?}"),
        Err(r) => r,
    }
}

#[test]
fn the_party_puzzles_pass() {
    party();
    let colouring = fixture("graph-colouring.puz");
    assert!(check_puzzle("g.puz", &colouring, None).is_ok());
    let base = party();
    let sunny = check_puzzle("s.puz", &fixture("party-sunny.puz"), Some(&base));
    assert!(sunny.is_ok(), "{sunny:?}");
    assert!(check_puzzle("s.puz", &fixture("party-sunny.puz"), None).is_err());
}

#[test]
fn each_broken_rule_is_refused_on_its_line() {
    let cases = [
        ("  sort Kid\n", "declared twice"),
        ("  given R(Pet)\n", "`Pet` is not a declared sort"),
        ("  rule r: forall a: Kid. Q(a)\n", "takes 2 arguments"),
        (
            "  rule r: forall a: Kid. Z(a, a)\n",
            "`Z` is not a declared relation",
        ),
        (
            "  rule r: forall a: Kid, t: Table. Q(a, t)\n",
            "expects `Kid`",
        ),
        (
            "  rule r: forall a: Kid. seat(a) < seat(a)\n",
            "compares numbers only",
        ),
        (
            "  rule r: forall a: Kid. seat(a) = noise(a)\n",
            "cannot equal",
        ),
        ("  rule r: Q(b, b)\n", "`b` is not bound"),
        ("  rule r: forall a: Kid. m(seat) > 1\n", "`Real`"),
        ("  goal noise\n", "`noise` is not a find"),
        ("  goal seat minimise noise\n", "`noise` is not a measure"),
        ("  target m(noise) <= 1\n", "expects `Kid -> Table`"),
        (
            "  rule r: forall a: Kid. later(a) = 1\n  find later: Kid -> Int\n",
            "`later` is not declared",
        ),
    ];
    for (extra, reason) in cases {
        let r = refused(extra);
        assert!(r.reason.contains(reason), "{extra:?}: {r:?}");
        assert_eq!(r.pos.line, 9, "{extra:?}: {r:?}");
    }
}

#[test]
fn targets_may_compare_reals() {
    let ok = check_puzzle(
        "p.puz",
        &format!("{HEAD}  target m(seat) >= 1/2, exists k: Kid. noise(k) > 2\n"),
        None,
    );
    assert!(ok.is_ok(), "{ok:?}");
}

#[test]
fn the_party_data_fits_and_broken_data_is_refused() {
    let p = party();
    assert!(check_given(&[&p], "party.given", &fixture("party.given")).is_ok());
    let base = "puzzle-notation 1\ngiven party-tables\n  Kid = ana, ben\n  Table = red\n";
    let cases = [
        ("  Quarrel = (ana, ben)\n  noise = ana 1, ben 2\n", ""),
        (
            "  Quarrel = (ana, ana)\n  Quarrel = (ben, ben)\n  noise = ana 1, ben 2\n",
            "listed twice",
        ),
        (
            "  Quarrel = (ana, ben), (ana, ben)\n  noise = ana 1, ben 2\n",
            "fact listed twice",
        ),
        (
            "  Quarrel = (ana, red)\n  noise = ana 1, ben 2\n",
            "`red` is not an element of `Kid`",
        ),
        (
            "  Quarrel = (ana)\n  noise = ana 1, ben 2\n",
            "takes 2 arguments",
        ),
        ("  noise = ana 1\n", "`noise` has no value for `ben`"),
        ("  noise = ana 1, ben 1/2\n", "is not an integer"),
        ("  noise = ana 1, ben 2, ana 3\n", "listed twice"),
        (
            "  Pet = rex\n  noise = ana 1, ben 2\n",
            "`Pet` is not a declared sort",
        ),
        ("", "`noise` has no values line"),
    ];
    for (extra, reason) in cases {
        let r = check_given(&[&p], "g.given", &format!("{base}{extra}"));
        if reason.is_empty() {
            assert!(r.is_ok(), "{extra:?}: {r:?}");
        } else {
            assert!(
                r.as_ref().is_err_and(|r| r.reason.contains(reason)),
                "{extra:?}: {r:?}"
            );
        }
    }
    let missing = check_given(
        &[&p],
        "g",
        "puzzle-notation 1\ngiven party-tables\n  Kid = ana\n  noise = ana 1\n",
    );
    assert!(missing.is_err_and(|r| r.reason.contains("`Table` has no elements line")));
    let wrong = check_given(&[&p], "g", "puzzle-notation 1\ngiven other\n");
    assert!(wrong.is_err_and(|r| r.reason.contains("party-tables")));
}

#[test]
fn arithmetic_connectives_and_term_misuse() {
    let ok = check_puzzle(
        "p.puz",
        &format!(
            "{HEAD}  rule r: forall a: Kid. noise(a) + 1 > 2 and (Q(a, a) or noise(a) * 2 = 4)\n  target m(seat) - 1 >= 0\n"
        ),
        None,
    );
    assert!(ok.is_ok(), "{ok:?}");
    let cases = [
        (
            "  rule r: forall a: Kid. seat(a) + 1 > 2\n",
            "arithmetic needs numbers",
        ),
        (
            "  rule r: forall a: Kid. Q(a, a) = 1\n",
            "`Q` is not a function or measure",
        ),
        (
            "  rule r: forall a: Kid. noise(a, a) = 1\n",
            "`noise` takes 1 argument",
        ),
    ];
    for (extra, reason) in cases {
        let r = refused(extra);
        assert!(r.reason.contains(reason), "{extra:?}: {r:?}");
    }
}

#[test]
fn base_and_data_mismatches() {
    let p = party();
    let plain = check_puzzle("g.puz", &fixture("graph-colouring.puz"), Some(&p));
    assert!(plain.is_err_and(|r| r.reason.contains("extends none")));
    assert!(
        check_given(&[], "g", &fixture("party.given"))
            .is_err_and(|r| r.reason.contains("no puzzle"))
    );
    let base = "puzzle-notation 1\ngiven party-tables\n  Table = red\n  noise = ana 1\n";
    let cases = [
        ("  Kid = ana, ana\n", "listed twice in `Kid`"),
        (
            "  Kid = ana\n  Likes = (ana)\n",
            "`Likes` is not a given relation",
        ),
        (
            "  Kid = ana\n  age = ana 3\n",
            "`age` is not a given function",
        ),
    ];
    for (extra, reason) in cases {
        let r = check_given(&[&p], "g", &format!("{base}{extra}"));
        assert!(
            r.as_ref().is_err_and(|r| r.reason.contains(reason)),
            "{extra:?}: {r:?}"
        );
    }
}

/// `body` as a fill of `puzzle`, checked against the party chain and data.
fn fill_of(puzzle: &str, body: &str) -> Result<(), String> {
    let p = party();
    let g = check_given(&[&p], "party.given", &fixture("party.given"))
        .unwrap_or_else(|r| panic!("{r:?}"));
    let text = format!("puzzle-notation 1\nfill {puzzle}\n{body}");
    check_fill(&[&p], &g, "a.fill", &text)
        .map(|_| ())
        .map_err(|r| format!("{}:{}:{}: {}", r.file, r.pos.line, r.pos.col, r.reason))
}

#[test]
fn a_fill_is_refused_at_the_line_that_breaks_it() {
    let planted = fixture("party.fill");
    let body = planted.splitn(3, '\n').nth(2).unwrap_or_default();
    assert_eq!(fill_of("party-tables", body), Ok(()));
    assert_eq!(
        fill_of("party-tables", "  seat = ana red\n"),
        Ok(()),
        "a partial fill"
    );
    let cases = [
        (
            "graph-colouring",
            "  seat = ana red\n",
            "a.fill:2:1: this fill is for `graph-colouring`, not `party-tables`",
        ),
        (
            "party-tables",
            "  seat = ana red\n  hue = ana red\n",
            "a.fill:4:3: `hue` is not a find of `party-tables`",
        ),
        (
            "party-tables",
            "  seat = ana red\n  seat = ben blue\n",
            "a.fill:4:3: `seat` listed twice",
        ),
        (
            "party-tables",
            "  seat = eve red\n",
            "a.fill:3:3: `eve` is not an element of `Kid`",
        ),
        (
            "party-tables",
            "  seat = ana purple\n",
            "a.fill:3:3: `purple` is not an element of `Table`",
        ),
        (
            "party-tables",
            "  seat = ana red, ana blue\n",
            "a.fill:3:3: `ana` has two values in `seat`",
        ),
        (
            "party-tables",
            "  seat = ana 3\n",
            "a.fill:3:3: `seat` maps into `Table`: `ana` needs an element, not 3",
        ),
    ];
    for (puzzle, body, says) in cases {
        assert_eq!(fill_of(puzzle, body), Err(says.to_owned()), "{body}");
    }
}

#[test]
fn a_number_find_needs_numbers_of_its_type() {
    let p = check_puzzle(
        "n.puz",
        "puzzle-notation 1\npuzzle n\n  sort S\n  find size: S -> Int\n  find share: S -> Rational\n",
        None,
    )
    .unwrap_or_else(|r| panic!("{r:?}"));
    let g = check_given(&[&p], "n.given", "puzzle-notation 1\ngiven n\n  S = a\n")
        .unwrap_or_else(|r| panic!("{r:?}"));
    let fill = |body: &str| {
        check_fill(
            &[&p],
            &g,
            "n.fill",
            &format!("puzzle-notation 1\nfill n\n{body}"),
        )
        .map(|_| ())
        .map_err(|r| r.reason)
    };
    assert_eq!(fill("  size = a 3\n  share = a 1/2\n"), Ok(()));
    assert_eq!(
        fill("  size = a big\n"),
        Err("`size` maps into `Int`: `a` needs a number, not `big`".to_owned())
    );
    assert_eq!(
        fill("  size = a 1/2\n"),
        Err("`size` maps into `Int`: `a` needs an integer, not 1/2".to_owned())
    );
    assert!(
        check_fill(&[], &g, "n.fill", "puzzle-notation 1\nfill n\n")
            .is_err_and(|r| r.reason == "no puzzle to check this fill against")
    );
    assert!(check_fill(&[&p], &g, "n.fill", "puzzle-notation 1\nnonsense\n").is_err());
}
