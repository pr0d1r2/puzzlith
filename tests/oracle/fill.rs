//! Mirror test for `oracle/fill.rs` (oracle V4, V5).

use puzzle_notation::eval::{Evaluator, NoMeasures, Outcome};
use puzzle_notation::oracle::{Filled, Search, find_fill};
use puzzle_notation::syntax::ast::{Decl, Fill, Given, Puzzle};
use puzzle_notation::syntax::{parse_fill, parse_given, parse_puzzle};

fn puzzle(body: &str) -> Puzzle {
    parse_puzzle("p.puz", &format!("puzzle-notation 1\npuzzle p\n{body}"))
        .unwrap_or_else(|r| panic!("{r:?}"))
}

fn given(body: &str) -> Given {
    parse_given("p.given", &format!("puzzle-notation 1\ngiven p\n{body}"))
        .unwrap_or_else(|r| panic!("{r:?}"))
}

fn fill(body: &str) -> Fill {
    parse_fill("p.fill", &format!("puzzle-notation 1\nfill p\n{body}"))
        .unwrap_or_else(|r| panic!("{r:?}"))
}

const COLOURING: &str = "  sort Node\n  sort Colour\n  given Edge(Node, Node)\n  find paint: Node -> Colour\n  rule differ: forall u: Node, v: Node. Edge(u, v) => paint(u) != paint(v)\n";

fn triangle(colours: &str) -> Given {
    given(&format!(
        "  Node = a, b, c\n  Colour = {colours}\n  Edge = (a, b), (b, c), (a, c)\n"
    ))
}

const ALL: Search = Search {
    ints: (0, 0),
    tries: 1000,
};

fn holds(p: &Puzzle, g: &Given, f: &Fill) {
    let ev = Evaluator::new(&[p], g).unwrap_or_else(|e| panic!("{e:?}"));
    for d in &p.decls {
        if let Decl::Rule { name, .. } = d {
            assert_eq!(ev.rule(name, f, &NoMeasures), Ok(Outcome::Holds));
        }
    }
}

#[test]
fn the_first_fill_in_odometer_order_is_found_and_holds() {
    let (p, g) = (puzzle(COLOURING), triangle("r, g, b"));
    let out = find_fill(&[&p], &g, &ALL);
    // c turns fastest: rrr, rrg, rrb, rgr, rgg, then rgb, the sixth.
    assert_eq!(
        out,
        Ok(Filled::Found {
            fill: fill("  paint = a r, b g, c b\n"),
            tried: 6
        })
    );
    if let Ok(Filled::Found { fill, .. }) = &out {
        holds(&p, &g, fill);
    }
    assert_eq!(find_fill(&[&p], &g, &ALL), out, "same inputs, same answer");
}

#[test]
fn no_fill_is_exhausted_after_every_candidate() {
    let (p, g) = (puzzle(COLOURING), triangle("r, g"));
    assert_eq!(
        find_fill(&[&p], &g, &ALL),
        Ok(Filled::Exhausted { tried: 8 })
    );
    let ints = puzzle("  sort K\n  find x: K -> Int\n");
    let empty = Search {
        ints: (1, 0),
        tries: 10,
    };
    assert_eq!(
        find_fill(&[&ints], &given("  K = a\n"), &empty),
        Ok(Filled::Exhausted { tried: 0 }),
        "no integer, no candidate"
    );
}

#[test]
fn spent_tries_stop_the_search() {
    let (p, g) = (puzzle(COLOURING), triangle("r, g, b"));
    let three = Search {
        ints: (0, 0),
        tries: 3,
    };
    assert_eq!(
        find_fill(&[&p], &g, &three),
        Ok(Filled::Stopped { tried: 3 })
    );
    let zero = Search {
        ints: (0, 0),
        tries: 0,
    };
    assert_eq!(
        find_fill(&[&p], &g, &zero),
        Ok(Filled::Stopped { tried: 0 })
    );
}

#[test]
fn integer_finds_take_lo_to_hi() {
    let p = puzzle(
        "  sort K\n  find x: K -> Int\n  find q: K -> Rational\n  rule big: forall k: K. x(k) > 0 and q(k) < x(k)\n",
    );
    let g = given("  K = a\n");
    let out = find_fill(
        &[&p],
        &g,
        &Search {
            ints: (-1, 1),
            tries: 100,
        },
    );
    // x turns slowest: x=-1 (3 q values), x=0 (3), then x=1, q=-1.
    assert_eq!(
        out,
        Ok(Filled::Found {
            fill: fill("  x = a 1\n  q = a -1\n"),
            tried: 7
        })
    );
}

#[test]
fn a_puzzle_without_finds_has_one_empty_fill() {
    let p = puzzle("  sort K\n  rule r: forall k: K. k = k\n");
    assert_eq!(
        find_fill(&[&p], &given("  K = a\n"), &ALL),
        Ok(Filled::Found {
            fill: Fill {
                puzzle: p.name.clone(),
                finds: vec![]
            },
            tried: 1
        })
    );
}

#[test]
fn reals_measures_and_missing_data_are_refused() {
    let real = puzzle("  sort K\n  find x: K -> Real\n");
    assert!(find_fill(&[&real], &given("  K = a\n"), &ALL).is_err_and(|e| e.contains("Real")));
    let measured = puzzle(
        "  sort K\n  find x: K -> Int\n  measure m: (K -> Int) -> Int exact by m\n  rule r: m(x) > 0\n",
    );
    assert!(find_fill(&[&measured], &given("  K = a\n"), &ALL).is_err());
    let (p, g) = (puzzle(COLOURING), given("  Node = a\n"));
    assert!(
        find_fill(&[&p], &g, &ALL).is_err_and(|e| e.contains("Colour")),
        "a sort without elements in the given is refused"
    );
}
