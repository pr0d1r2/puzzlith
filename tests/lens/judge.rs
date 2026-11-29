//! Mirror test for `lens/judge.rs`: fills checked, rules and targets
//! judged on the original (lens V2, V3).

use super::*;

#[test]
fn a_fill_that_strays_is_refused() {
    let w = world("");
    let b = brief(&w.map, &[&w.party], &w.given).unwrap_or_else(|e| panic!("{e}"));
    let original = Original {
        puzzles: vec![&w.party],
        given: &w.given,
        registry: &w.registry,
    };
    let cases = [
        (
            "puzzle-notation 1\nfill party-tables\n  seat = ana red\n",
            "names `party-tables`",
        ),
        (
            "puzzle-notation 1\nfill graph-colouring\n  colour = n1 one\n",
            "`colour` is not a find",
        ),
        (
            "puzzle-notation 1\nfill graph-colouring\n  paint = n9 one\n",
            "`n9` is not an element of `Node`",
        ),
        (
            "puzzle-notation 1\nfill graph-colouring\n  paint = n1 three\n",
            "`three` is not an element of `Colour`",
        ),
    ];
    for (text, reason) in cases {
        let f = parse_fill("f", text).unwrap_or_else(|r| panic!("{r:?}"));
        let r = gather(&original, &[input(&w, &b, Some(&f), "colouring")]);
        assert!(
            r.as_ref().is_err_and(|e| e.contains(reason)),
            "{text}: {:?}",
            r.map(|r| print_report(&r))
        );
    }
}

#[test]
fn undecided_reals_exit_5_and_a_ladder_decides() {
    let rough = "  measure doubt: (Kid -> Table) -> Real within 0.5 by table-calm\n  target doubt(seat) >= 1/2\n";
    let w = world(rough);
    let b = brief(&w.map, &[&w.party], &w.given).unwrap_or_else(|e| panic!("{e}"));
    let fill = answer("n1 one, n2 two, n3 one, n4 two");
    let original = Original {
        puzzles: vec![&w.sunny, &w.party],
        given: &w.sunny_given,
        registry: &w.registry,
    };
    let r = gather(&original, &[input(&w, &b, Some(&fill), "colouring")])
        .unwrap_or_else(|e| panic!("{e}"));
    let text = print_report(&r);
    assert!(
        text.contains("    target doubt(seat) >= 1/2 undecided within 0.5 single step 1"),
        "{text}"
    );
    assert!(
        text.contains("  values\n") && text.contains("    colouring doubt(seat) 0.75\n"),
        "{text}"
    );
    assert_eq!(exit_code(&r), 5);
}

#[test]
fn failing_targets_ladders_gaps_and_connectives() {
    let extra = concat!(
        "  find spare: Kid -> Kid\n",
        "  measure slow: (Kid -> Table) -> Real ladder (f32 within 0.5, exact) by table-calm\n",
        "  target slow(seat) >= 1/2, forall k: Kid. spare(k) = k\n",
        "  target loudness(seat) <= 6 and (calm(seat) >= 0 or loudness(seat) + 1 > 0) => loudness(seat) >= 0\n",
        "  measure scaled: Rational -> Real within 0.1 by table-calm\n",
        "  target scaled(3) >= 0\n",
    );
    let w = world(extra);
    let b = brief(&w.map, &[&w.party], &w.given).unwrap_or_else(|e| panic!("{e}"));
    let crowded = answer("n1 one, n2 one, n3 one, n4 one");
    let original = Original {
        puzzles: vec![&w.sunny, &w.party],
        given: &w.sunny_given,
        registry: &w.registry,
    };
    let r = gather(&original, &[input(&w, &b, Some(&crowded), "colouring")])
        .unwrap_or_else(|e| panic!("{e}"));
    let text = print_report(&r);
    for line in [
        "    target loudness(seat) <= 6 fail exact single step 1 at loudness(seat) = 10\n",
        "    target slow(seat) >= 1/2 pass exact single step 2",
        "    target forall k: Kid. spare(k) = k unanswered exact single step 1",
        "pass exact single step 1",
        "    hint LikesSun, Sunny, sun, loudness, spare",
        "    target loudness(seat) <= 6 and (calm(seat) >= 0 or loudness(seat) + 1 > 0) => loudness(seat) >= 0 pass within 0.001 single step 1 at loudness(seat) = 10\n",
        "    target calm(seat) >= 1/2 pass within 0.001 single step 1\n",
    ] {
        assert!(text.contains(line), "missing {line:?} in:\n{text}");
    }
}

#[test]
fn numeric_answers_are_checked_against_their_sorts_only() {
    let w = world("");
    let numeric = check_puzzle("n.puz", "puzzle-notation 1\npuzzle graph-colouring\n  sort Node\n  find score: Node -> Int\n  goal score\n", None)
        .unwrap_or_else(|r| panic!("{r:?}"));
    let b = brief(&w.map, &[&w.party], &w.given).unwrap_or_else(|e| panic!("{e}"));
    let fill = parse_fill(
        "f",
        "puzzle-notation 1\nfill graph-colouring\n  score = n1 3\n",
    )
    .unwrap_or_else(|r| panic!("{r:?}"));
    let mut lens_input = input(&w, &b, Some(&fill), "numeric");
    lens_input.puzzles = vec![&numeric];
    let original = Original {
        puzzles: vec![&w.party],
        given: &w.given,
        registry: &w.registry,
    };
    assert!(gather(&original, &[lens_input]).is_ok());
}
