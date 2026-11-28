//! Mirror test for `syntax/data.rs`: given data and fills against their
//! puzzle (syntax V9).

use crate::check::{fixture, party};
use puzzle_notation::syntax::{check_fill, check_given, check_puzzle};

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
