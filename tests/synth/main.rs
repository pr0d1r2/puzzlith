//! Mirror test for `synth/mod.rs` (synth V1-V3), through the public API
//! (root V12).

use puzzle_notation::eval::{Evaluator, NoMeasures, Outcome};
use puzzle_notation::oracle::Search;
use puzzle_notation::syntax::ast::{Decl, Puzzle};
use puzzle_notation::syntax::{check_given, check_puzzle, print_fill, print_given};
use puzzle_notation::synth::{self, SplitMix64, generic, synth};

#[test]
fn node_names_its_directory() {
    assert_eq!(synth::NODE, "synth");
}

fn fixture(name: &str) -> Puzzle {
    let path = format!("{}/tests/fixtures/party/{name}", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    check_puzzle(name, &text, None).unwrap_or_else(|r| panic!("{r:?}"))
}

#[test]
fn splitmix64_matches_its_reference_stream() {
    let mut r = SplitMix64::new(1_234_567);
    let first: Vec<u64> = (0..3).map(|_| r.next_u64()).collect();
    assert_eq!(
        first,
        vec![
            6_457_827_717_110_365_317,
            3_203_168_211_198_807_973,
            9_817_491_932_198_370_423
        ]
    );
    let mut z = SplitMix64::new(0);
    assert_eq!(z.next_u64(), 0xE220_A839_7B1D_CDAF);
    assert!((0..100).all(|_| z.below(7) < 7));
}

fn planted_holds(p: &Puzzle, size: u64, seed: u64) -> String {
    let (g, f) = synth(p, size, seed).unwrap_or_else(|e| panic!("{e}"));
    let text = print_given(&g);
    let g = check_given(&[p], "g", &text).unwrap_or_else(|r| panic!("{r:?}\n{text}"));
    let ev = Evaluator::new(&[p], &g).unwrap_or_else(|e| panic!("{e:?}"));
    for d in &p.decls {
        if let Decl::Rule { name, .. } = d {
            assert_eq!(
                ev.rule(name, &f, &NoMeasures),
                Ok(Outcome::Holds),
                "rule {} on seed {seed}",
                name.0
            );
        }
    }
    format!("{text}{}", print_fill(&f))
}

#[test]
fn catalogue_puzzles_get_data_their_planted_answer_solves() {
    for seed in 0..20 {
        planted_holds(&fixture("party-tables.puz"), 12, seed);
        planted_holds(&fixture("graph-colouring.puz"), 15, seed);
    }
}

#[test]
fn one_seed_gives_the_same_bytes() {
    let p = fixture("party-tables.puz");
    assert_eq!(planted_holds(&p, 8, 42), planted_holds(&p, 8, 42));
    assert_ne!(planted_holds(&p, 8, 42), planted_holds(&p, 8, 43));
}

#[test]
fn other_puzzles_are_sent_to_generic() {
    let p = check_puzzle("o.puz", "puzzle-notation 1\npuzzle other\n  sort S\n", None)
        .unwrap_or_else(|r| panic!("{r:?}"));
    assert_eq!(
        synth(&p, 3, 1),
        Err("`other` has no built-in generator: `synth` plants answers for `party-tables` and `graph-colouring` only; for any other puzzle, add `--tries <n> --ints <lo>..<hi>` to search for a fill".to_owned())
    );
    assert!(synth(&fixture("party-tables.puz"), 0, 1).is_err_and(|e| e.contains("size")));
}

#[test]
fn a_fill_that_breaks_its_puzzle_is_refused() {
    let p = fixture("party-tables.puz");
    let (g, mut f) = synth(&p, 6, 3).unwrap_or_else(|e| panic!("{e}"));
    let first = f.finds[0].1[0].1.clone();
    for pair in &mut f.finds[0].1 {
        pair.1 = first.clone();
    }
    let quarrels = g
        .lines
        .iter()
        .any(|l| matches!(l, puzzle_notation::syntax::ast::GivenLine::Facts { .. }));
    assert_eq!(
        synth::verify(&p, &g, &f).is_err(),
        quarrels,
        "everyone at one table breaks `apart` when anyone quarrels"
    );
}

fn puzzle(body: &str) -> Puzzle {
    check_puzzle(
        "g.puz",
        &format!("puzzle-notation 1\npuzzle g\n{body}"),
        None,
    )
    .unwrap_or_else(|r| panic!("{r:?}"))
}

fn search(lo: i64, hi: i64, tries: u64) -> Search {
    Search {
        ints: (lo, hi),
        tries,
    }
}

#[test]
fn any_puzzle_gets_data_drawn_from_its_seed() {
    let p = puzzle(
        "  sort K\n  given R(K)\n  given w: K -> Int\n  find x: K -> Int\n  rule same: forall k: K. x(k) = w(k)\n",
    );
    let (g, f) = generic(&p, 2, 0, &search(0, 1, 100)).unwrap_or_else(|e| panic!("{e}"));
    // SplitMix64(0) below 2: 1, 0, 1, 0. R keeps k2 only; w is k1 1, k2 0.
    assert_eq!(
        print_given(&g),
        "puzzle-notation 1\ngiven g\n  K = k1, k2\n  R = (k2)\n  w = k1 1, k2 0\n"
    );
    assert_eq!(
        print_fill(&f),
        "puzzle-notation 1\nfill g\n  x = k1 1, k2 0\n"
    );
}

#[test]
fn generic_data_and_fill_hold_and_repeat() {
    let p = fixture("graph-colouring.puz");
    let run = |seed| {
        let (g, f) = generic(&p, 4, seed, &search(0, 0, 100_000)).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(synth::verify(&p, &g, &f), Ok(()));
        format!("{}{}", print_given(&g), print_fill(&f))
    };
    assert_eq!(run(63), run(63), "one seed, the same bytes (V1)");
    assert!(run(63).contains("  Node = node1, node2, node3, node4\n"));
    // Drawn data plants nothing: seed 7 gives a node an edge to itself.
    assert!(
        generic(&p, 4, 7, &search(0, 0, 100_000))
            .is_err_and(|e| e == "seed 7: all 256 candidates fail a rule")
    );
}

#[test]
fn no_fill_is_refused_with_the_candidates_tried() {
    let p = puzzle("  sort K\n  find x: K -> Int\n  rule big: forall k: K. x(k) > 5\n");
    assert!(
        generic(&p, 1, 1, &search(0, 1, 100)).is_err_and(|e| e.contains("all 2 candidates")),
        "exhausted"
    );
    assert!(
        generic(&p, 1, 1, &search(0, 1, 1))
            .is_err_and(|e| e.contains("no fill in the first candidate; allow more tries")),
        "stopped"
    );
    let target = puzzle("  sort K\n  find x: K -> Int\n  target forall k: K. x(k) > 0\n");
    assert!(
        generic(&target, 1, 1, &search(0, 1, 100))
            .is_err_and(|e| e.contains("fails its own puzzle")),
        "the found fill is still checked on the targets"
    );
    assert!(generic(&p, 0, 1, &search(0, 1, 100)).is_err_and(|e| e.contains("size")));
}

#[test]
fn sort_valued_givens_and_early_sorts_are_refused() {
    let p = puzzle("  sort K\n  given f: K -> K\n");
    assert!(generic(&p, 1, 1, &search(0, 0, 1)).is_err_and(|e| e.contains("`f`")));
    let early = puzzle_notation::syntax::parse_puzzle(
        "e.puz",
        "puzzle-notation 1\npuzzle e\n  given R(K)\n  sort K\n",
    )
    .unwrap_or_else(|r| panic!("{r:?}"));
    assert!(
        generic(&early, 1, 1, &search(0, 0, 1)).is_err_and(|e| e.contains("before")),
        "an unchecked puzzle using a sort before its line is refused"
    );
}
