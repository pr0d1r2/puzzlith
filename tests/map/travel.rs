//! Mirror test for `map/travel.rs`: data forth, answers back (map V2, V4).

use super::*;
use puzzle_notation::map::hint;

#[test]
fn data_goes_forth_in_target_names() {
    let p = puzzle("party-tables.puz");
    let (m, _) = lens(&fixture("party-to-colouring.map")).unwrap_or_else(|e| panic!("{e}"));
    let g = forth(&m, &[&p], &party_given(&p)).unwrap_or_else(|e| panic!("{e}"));
    let expected = "puzzle-notation 1\ngiven graph-colouring\n  Node = n1, n2, n3, n4\n  Colour = one, two\n  Edge = (n1, n2), (n2, n3), (n3, n4)\n";
    assert_eq!(print_given(&g), expected);
    assert!(check_given(&[&puzzle("graph-colouring.puz")], "g", expected).is_ok());
}

#[test]
fn answers_come_back_in_source_names() {
    let p = puzzle("party-tables.puz");
    let g = party_given(&p);
    let (m, _) = lens(&fixture("party-to-colouring.map")).unwrap_or_else(|e| panic!("{e}"));
    let answer = parse_fill(
        "f",
        "puzzle-notation 1\nfill graph-colouring\n  paint = n1 one, n2 two, n3 one, n4 two\n",
    )
    .unwrap_or_else(|r| panic!("{r:?}"));
    let f = back(&m, &[&p], &g, &answer).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(print_fill(&f), fixture("party.fill"));
    let partial = parse_fill(
        "f",
        "puzzle-notation 1\nfill graph-colouring\n  paint = n1 one, n2 two\n",
    )
    .unwrap_or_else(|r| panic!("{r:?}"));
    let f = back(&m, &[&p], &g, &partial).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        print_fill(&f),
        "puzzle-notation 1\nfill party-tables\n  seat = ana red, ben blue\n"
    );
    let stray = parse_fill(
        "f",
        "puzzle-notation 1\nfill graph-colouring\n  paint = n1 three\n",
    )
    .unwrap_or_else(|r| panic!("{r:?}"));
    assert_eq!(
        back(&m, &[&p], &g, &stray),
        Err("the answer `three` has no way back: no `Table` element maps to it".to_owned())
    );
}

#[test]
fn numeric_answers_pass_back_and_unmapped_finds_stay() {
    let src = check_puzzle(
        "s.puz",
        "puzzle-notation 1\npuzzle s\n  sort Kid\n  given w: Kid -> Int\n  find score: Kid -> Int\n  find spare: Kid -> Kid\n  goal score\n",
        None,
    );
    let src = src.unwrap_or_else(|r| panic!("{r:?}"));
    let dst = check_puzzle("d.puz", "puzzle-notation 1\npuzzle d\n  sort K\n  given w: K -> Int\n  find score: K -> Int\n  goal score\n", None)
        .unwrap_or_else(|r| panic!("{r:?}"));
    let text = "puzzle-notation 1\nmap s -> d\n  sort Kid => K\n    elements ana => a, ben => a, cai => c\n  given w => w\n  find score => score\n  drops Kid, spare\n  adds none\n";
    let (m, _) = check(&[&src], &[&dst], "m", text).unwrap_or_else(|r| panic!("{r:?}"));
    let g = check_given(
        &[&src],
        "g",
        "puzzle-notation 1\ngiven s\n  Kid = ana, ben, cai, dan\n  w = ana 1, ben 1, cai 2, dan 3\n",
    );
    let g = g.unwrap_or_else(|r| panic!("{r:?}"));
    let mut covered = g.clone();
    if let Some(puzzle_notation::syntax::ast::GivenLine::Elements { elements, .. }) =
        covered.lines.first_mut()
    {
        elements.pop();
    }
    if let Some(puzzle_notation::syntax::ast::GivenLine::Values { pairs, .. }) =
        covered.lines.get_mut(1)
    {
        pairs.pop();
    }
    let there = forth(&m, &[&src], &covered).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        print_given(&there),
        "puzzle-notation 1\ngiven d\n  K = a, c\n  w = a 1, c 2\n"
    );
    let answer = parse_fill("f", "puzzle-notation 1\nfill d\n  score = a 7, c -1/2\n")
        .unwrap_or_else(|r| panic!("{r:?}"));
    let f = back(&m, &[&src], &g, &answer).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        print_fill(&f),
        "puzzle-notation 1\nfill s\n  score = ana 7, ben 7, cai -1/2\n"
    );
    let arith = puzzle_notation::syntax::parse_puzzle(
        "r",
        "puzzle-notation 1\npuzzle r\n  rule r: w(x) + spare(x) > 0\n",
    )
    .unwrap_or_else(|r| panic!("{r:?}"));
    let Some(Decl::Rule { body, .. }) = arith.decls.first() else {
        panic!()
    };
    assert_eq!(hint(&m, body, None), names(&["spare"]));
}
