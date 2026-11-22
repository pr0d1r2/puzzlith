//! Mirror test for `synth/mod.rs` (synth V1-V3), through the public API
//! (root V12).

use puzzle_notation::eval::{Evaluator, NoMeasures, Outcome};
use puzzle_notation::syntax::ast::{Decl, Puzzle};
use puzzle_notation::syntax::{check_given, check_puzzle, print_fill, print_given};
use puzzle_notation::synth::{self, SplitMix64, synth};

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
fn other_puzzles_wait_for_the_oracle() {
    let p = check_puzzle("o.puz", "puzzle-notation 1\npuzzle other\n  sort S\n", None)
        .unwrap_or_else(|r| panic!("{r:?}"));
    assert!(synth(&p, 3, 1).is_err_and(|e| e.contains("find_fill")));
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
