//! Mirror test for `measure/witness.rs` (measure V7).

use puzzle_notation::exact::Rational;
use puzzle_notation::measure::{Witness, check_alignment, check_assignment, check_exhausted};
use puzzle_notation::syntax::ast::{Fill, Given, Name, Puzzle};
use puzzle_notation::syntax::{parse_fill, parse_given, parse_puzzle};
use serde_json::json;

fn colouring() -> Puzzle {
    parse_puzzle(
        "p",
        "puzzle-notation 1\npuzzle p\n  sort Node\n  sort Colour\n  given Edge(Node, Node)\n  find paint: Node -> Colour\n  rule differ: forall u: Node, v: Node. Edge(u, v) => paint(u) != paint(v)\n",
    )
    .unwrap_or_else(|r| panic!("{r:?}"))
}

fn triangle(colours: &str) -> Given {
    parse_given(
        "g",
        &format!("puzzle-notation 1\ngiven p\n  Node = a, b, c\n  Colour = {colours}\n  Edge = (a, b), (b, c), (a, c)\n"),
    )
    .unwrap_or_else(|r| panic!("{r:?}"))
}

fn fill(paint: &str) -> Fill {
    parse_fill(
        "f",
        &format!("puzzle-notation 1\nfill p\n  paint = {paint}\n"),
    )
    .unwrap_or_else(|r| panic!("{r:?}"))
}

#[test]
fn an_assignment_certifies_only_when_every_rule_holds() {
    let (p, g) = (colouring(), triangle("r, g, b"));
    assert_eq!(check_assignment(&[&p], &g, &fill("a r, b g, c b")), Ok(()));
    assert!(
        check_assignment(&[&p], &g, &fill("a r, b r, c b")).is_err_and(|e| e.contains("`differ`"))
    );
    assert!(
        check_assignment(&[&p], &g, &fill("a r, b g")).is_err(),
        "an unanswered rule certifies nothing"
    );
}

#[test]
fn an_exhausted_count_must_be_the_whole_odometer() {
    let p = colouring();
    let two = triangle("r, g");
    assert_eq!(
        check_exhausted(&[&p], &two, 8),
        Ok(()),
        "2^3 candidates, all fail"
    );
    assert!(
        check_exhausted(&[&p], &two, 7).is_err(),
        "one short is not all"
    );
    assert!(check_exhausted(&[&p], &two, 9).is_err_and(|e| e.contains("8")));
    assert!(
        check_exhausted(&[&p], &triangle("r, g, b"), 27).is_err(),
        "a colouring exists"
    );
    let ints = parse_puzzle(
        "p",
        "puzzle-notation 1\npuzzle p\n  sort Node\n  find x: Node -> Int\n",
    )
    .unwrap_or_else(|r| panic!("{r:?}"));
    assert!(
        check_exhausted(&[&ints], &two, 1).is_err_and(|e| e.contains("finite")),
        "an Int find has no finite odometer"
    );
}

fn names(s: &[&str]) -> Vec<Name> {
    s.iter().map(|x| Name((*x).to_owned())).collect()
}

fn q(s: &str) -> Rational {
    Rational::parse(s).unwrap_or_else(|e| panic!("{e:?}"))
}

#[test]
fn an_alignment_recomputes_its_score() {
    let (a, b) = (names(&["x", "y", "z"]), names(&["y", "x", "w"]));
    assert_eq!(
        check_alignment(&a, &b, &[(0, 1), (1, 0)], &q("1/2")),
        Ok(())
    );
    assert!(
        check_alignment(&a, &b, &[(0, 1), (1, 0)], &q("2/3")).is_err_and(|e| e.contains("1/2"))
    );
    assert!(check_alignment(&a, &b, &[(2, 2)], &q("1/5")).is_err_and(|e| e.contains("`z`")));
    assert!(
        check_alignment(&a, &b, &[(0, 1), (0, 1)], &q("1")).is_err_and(|e| e.contains("twice"))
    );
    assert!(check_alignment(&a, &b, &[(3, 0)], &q("1/5")).is_err_and(|e| e.contains("range")));
    assert_eq!(
        check_alignment(&[], &[], &[], &q("0")),
        Ok(()),
        "two empty structures score 0, not 0/0"
    );
}

#[test]
fn witnesses_read_from_the_wire() {
    assert_eq!(
        Witness::from_json(&json!({ "exhausted": 8 })),
        Ok(Witness::Exhausted(8))
    );
    assert_eq!(
        Witness::from_json(&json!({ "alignment": [[0, 1], [1, 0]] })),
        Ok(Witness::Alignment(vec![(0, 1), (1, 0)]))
    );
    assert_eq!(
        Witness::from_json(&json!({ "assignment": "puzzle-notation 1\nfill p\n  paint = a r\n" })),
        Ok(Witness::Assignment(fill("a r")))
    );
    for bad in [
        json!({ "proof": 1 }),
        json!({ "exhausted": -1 }),
        json!({ "alignment": [[0]] }),
        json!({ "assignment": "not a fill" }),
    ] {
        assert!(Witness::from_json(&bad).is_err(), "{bad}");
    }
}
