//! Mirror test for `lens/share.rs` (lens V11).

use puzzle_notation::lens::{brief, check_shares};
use puzzle_notation::map;
use puzzle_notation::syntax::ast::{Given, Puzzle, Share};
use puzzle_notation::syntax::{check_given, check_puzzle, parse_lenses};

fn fixture(name: &str) -> String {
    let path = format!("{}/tests/fixtures/party/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn puzzle(name: &str) -> Puzzle {
    check_puzzle(name, &fixture(name), None).unwrap_or_else(|r| panic!("{r:?}"))
}

fn shares(lines: &str) -> Vec<Share> {
    parse_lenses("l", &format!("{}{lines}", fixture("party.lenses")))
        .unwrap_or_else(|r| panic!("{r:?}"))
        .shares
}

struct Set {
    party: Puzzle,
    colouring: Puzzle,
    given: Given,
    brief: Given,
}

fn set() -> Set {
    let (party, colouring) = (puzzle("party-tables.puz"), puzzle("graph-colouring.puz"));
    let given =
        check_given(&[&party], "g", &fixture("party.given")).unwrap_or_else(|r| panic!("{r:?}"));
    let (m, _) = map::check(
        &[&party],
        &[&colouring],
        "m",
        &fixture("party-to-colouring.map"),
    )
    .unwrap_or_else(|r| panic!("{r:?}"));
    let brief = brief(&m, &[&party], &given).unwrap_or_else(|e| panic!("{e}"));
    Set {
        party,
        colouring,
        given,
        brief,
    }
}

fn checked(s: &Set, brief: &Given, lines: &str) -> Result<(), String> {
    check_shares(
        &shares(lines),
        &[(&[&s.party], &s.given), (&[&s.colouring], brief)],
    )
}

#[test]
fn a_set_without_shares_holds() {
    let s = set();
    assert_eq!(checked(&s, &s.brief, ""), Ok(()));
}

#[test]
fn sorts_listing_the_same_names_share() {
    let s = set();
    let renamed = check_given(
        &[&s.colouring],
        "b",
        "puzzle-notation 1\ngiven graph-colouring\n  Node = dan, ana, cai, ben\n  Colour = one, two\n",
    )
    .unwrap_or_else(|r| panic!("{r:?}"));
    assert_eq!(
        checked(
            &s,
            &renamed,
            "  share party-tables.Kid = graph-colouring.Node\n"
        ),
        Ok(()),
        "the same names in another order"
    );
    assert_eq!(
        checked(
            &s,
            &s.brief,
            "  share party-tables.Kid = party-tables.Kid\n"
        ),
        Ok(())
    );
}

#[test]
fn different_names_never_link() {
    let s = set();
    let out = checked(
        &s,
        &s.brief,
        "  share party-tables.Kid = graph-colouring.Node\n",
    );
    assert!(
        out.as_ref()
            .is_err_and(|e| e.contains("`ana`") && e.contains("`n1`")),
        "{out:?}"
    );
}

#[test]
fn unknown_puzzles_and_sorts_are_refused() {
    let s = set();
    assert!(
        checked(&s, &s.brief, "  share party-tables.Kid = school.Pupil\n")
            .is_err_and(|e| e.contains("`school`"))
    );
    assert!(
        checked(
            &s,
            &s.brief,
            "  share party-tables.Pupil = graph-colouring.Node\n"
        )
        .is_err_and(|e| e.contains("`Pupil`"))
    );
}
