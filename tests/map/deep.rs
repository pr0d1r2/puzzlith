//! Mirror test for `map/deep.rs` (map V5 by a second method, D10, D56).

use puzzle_notation::map::{deep, deep_lines};
use puzzle_notation::oracle::{Bound, Verdict, truth};
use puzzle_notation::syntax::ast::{Decl, Formula, Map, Name, Puzzle};
use puzzle_notation::syntax::{check_puzzle, parse_map, parse_puzzle};

fn fixture(name: &str) -> String {
    let path = format!("{}/tests/fixtures/party/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn n(s: &str) -> Name {
    Name(s.to_owned())
}

fn puzzle(name: &str, body: &str) -> Puzzle {
    parse_puzzle("p", &format!("puzzle-notation 1\npuzzle {name}\n{body}"))
        .unwrap_or_else(|r| panic!("{r:?}"))
}

fn map(text: &str) -> Map {
    parse_map("m", text).unwrap_or_else(|r| panic!("{r:?}"))
}

fn rule(p: &Puzzle, name: &str) -> Formula {
    p.decls
        .iter()
        .find_map(|d| match d {
            Decl::Rule { name: r, body } if r.0 == name => Some(body.clone()),
            _ => None,
        })
        .unwrap_or_else(|| panic!("{name}"))
}

const B: Bound = Bound {
    size: 3,
    models: 400,
};

#[test]
fn the_party_lens_holds_on_every_model() {
    let fix = |f: &str| check_puzzle(f, &fixture(f), None).unwrap_or_else(|r| panic!("{r:?}"));
    let (party, colouring) = (fix("party-tables.puz"), fix("graph-colouring.puz"));
    let m = map(&fixture("party-to-colouring.map"));
    let verdicts = deep(&m, &[&party], &[&colouring], &B);
    assert_eq!(
        verdicts,
        Ok(vec![(
            n("apart"),
            n("differ"),
            Verdict::Equal { models: 400 }
        )])
    );
    assert_eq!(
        deep_lines(&verdicts.unwrap_or_default(), &B),
        Ok("deep apart => differ equal 400 models size 3\n".to_owned())
    );
}

const MAP: &str = "puzzle-notation 1\nmap a -> b\n  sort K => L\n    elements same\n  given P => Q\n  given w => v\n  rule r => s\n  drops none\n  adds none\n";

#[test]
fn a_different_rule_shows_its_model() {
    let a = puzzle("a", "  sort K\n  given P(K)\n  rule r: forall k: K. P(k)\n");
    let b = puzzle(
        "b",
        "  sort L\n  given Q(L)\n  rule s: forall k: L. not Q(k)\n",
    );
    let verdicts = deep(&map(MAP), &[&a], &[&b], &B).unwrap_or_else(|e| panic!("{e}"));
    let [
        (
            _,
            _,
            Verdict::Differ {
                model,
                a: va,
                b: vb,
            },
        ),
    ] = verdicts.as_slice()
    else {
        panic!("{verdicts:?}");
    };
    // Renamed by hand, the source rule reads `forall k: L. Q(k)`.
    let renamed = rule(
        &puzzle("x", "  sort L\n  given Q(L)\n  rule r: forall k: L. Q(k)\n"),
        "r",
    );
    assert_eq!(
        truth(&renamed, *model, &B),
        *va,
        "re-evaluating reproduces it"
    );
    assert_eq!(truth(&rule(&b, "s"), *model, &B), *vb);
    assert!(
        deep_lines(&verdicts, &B)
            .is_err_and(|e| e.contains(&format!("model {model}")) && e.contains("`r`")),
    );
}

#[test]
fn defs_are_expanded_on_each_side_without_capture() {
    let a = puzzle(
        "a",
        "  sort K\n  given P(K, K)\n  given w: K -> Int\n  def Near(x: K) := exists y: K. P(x, y) and w(y) > 0\n  rule r: forall y: K. Near(y)\n",
    );
    let b = puzzle(
        "b",
        "  sort L\n  given Q(L, L)\n  given v: L -> Int\n  rule s: forall y: L. exists z: L. Q(y, z) and v(z) > 0\n",
    );
    assert_eq!(
        deep(&map(MAP), &[&a], &[&b], &B),
        Ok(vec![(n("r"), n("s"), Verdict::Equal { models: 400 })]),
        "`y` in the def is not the rule's `y`"
    );
}

#[test]
fn a_mapped_rule_with_no_body_is_refused() {
    let a = puzzle("a", "  sort K\n  given P(K)\n");
    let b = puzzle("b", "  sort L\n  given Q(L)\n  rule s: forall k: L. Q(k)\n");
    assert!(deep(&map(MAP), &[&a], &[&b], &B).is_err_and(|e| e.contains("`r`")));
}

#[test]
fn every_construct_is_renamed_and_expanded() {
    // `lim` is free on both sides: an unmapped constant keeps its name.
    let a = puzzle(
        "a",
        "  sort K\n  given P(K)\n  given w: K -> Int\n  def Big(x: K) := w(x) * 2 > w(x) + 1 or not P(x)\n  rule r: forall k: K. (Big(k) <=> P(k)) and (exists j: K. w(j) / 2 = lim => P(j))\n",
    );
    let b = puzzle(
        "b",
        "  sort L\n  given Q(L)\n  given v: L -> Int\n  rule s: forall k: L. (v(k) * 2 > v(k) + 1 or not Q(k) <=> Q(k)) and (exists j: L. v(j) / 2 = lim => Q(j))\n",
    );
    assert_eq!(
        deep(&map(MAP), &[&a], &[&b], &B),
        Ok(vec![(n("r"), n("s"), Verdict::Equal { models: 400 })])
    );
}

#[test]
fn a_recursive_def_is_refused() {
    let a = puzzle(
        "a",
        "  sort K\n  given P(K)\n  def D(x: K) := P(x) and D(x)\n  rule r: forall k: K. D(k)\n",
    );
    let b = puzzle("b", "  sort L\n  given Q(L)\n  rule s: forall k: L. Q(k)\n");
    assert!(deep(&map(MAP), &[&a], &[&b], &B).is_err_and(|e| e.contains("recursive")));
}
