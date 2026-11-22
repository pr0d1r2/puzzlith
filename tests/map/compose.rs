//! Mirror test for `map/compose.rs` (map V9).

use puzzle_notation::map::{Direction, check, compose};
use puzzle_notation::syntax::ast::{Map, Puzzle};
use puzzle_notation::syntax::{check_puzzle, parse_map, print_map};

fn fixture(name: &str) -> String {
    let path = format!("{}/tests/fixtures/party/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn puzzle(file: &str, text: &str) -> Puzzle {
    check_puzzle(file, text, None).unwrap_or_else(|r| panic!("{r:?}"))
}

fn map(text: &str) -> Map {
    parse_map("m.map", text).unwrap_or_else(|r| panic!("{r:?}"))
}

const COLOURING2: &str = "puzzle-notation 1\npuzzle colouring2\n  sort V\n  sort C\n  given E(V, V)\n  given weight: V -> Int\n  find col: V -> C\n  rule diff2: forall u: V, v: V. E(u, v) => col(u) != col(v) and weight(u) >= 0\n  goal col\n";

const TO_COLOURING2: &str = "puzzle-notation 1\nmap graph-colouring -> colouring2\n  sort Node => V\n    elements n1 => v1, n2 => v2, n3 => v3, n4 => v4\n  sort Colour => C\n    elements same\n  given Edge => E\n  find paint => col\n  drops differ\n  adds diff2, weight\n";

#[test]
fn two_lenses_chain_into_one_that_checks() {
    let m1 = map(&fixture("party-to-colouring.map"));
    let m2 = map(TO_COLOURING2);
    let composite = compose(&m1, &m2).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        print_map(&composite),
        "puzzle-notation 1\nmap party-tables -> colouring2\n  sort Kid => V\n    elements ana => v1, ben => v2, cai => v3, dan => v4\n  sort Table => C\n    elements red => one, blue => two\n  given Quarrel => E\n  find seat => col\n  drops noise, loudness, apart\n  adds diff2, weight\n"
    );
    let party = puzzle("party-tables.puz", &fixture("party-tables.puz"));
    let c2 = puzzle("colouring2.puz", COLOURING2);
    let (_, report) = check(&[&party], &[&c2], "c.map", &print_map(&composite))
        .unwrap_or_else(|r| panic!("{r:?}"));
    assert_eq!(
        report.direction,
        Direction::Mixed,
        "drops and adds both kept"
    );
}

#[test]
fn what_one_step_adds_and_the_next_drops_has_no_name_left() {
    let m1 = map(
        "puzzle-notation 1\nmap a -> b\n  sort K => K\n    elements same\n  rule r => r\n  adds x\n",
    );
    let m2 = map(
        "puzzle-notation 1\nmap b -> c\n  sort K => L\n    elements same\n  rule r => s\n  drops x\n",
    );
    assert_eq!(
        compose(&m1, &m2).map(|m| print_map(&m)),
        Ok("puzzle-notation 1\nmap a -> c\n  sort K => L\n    elements same\n  rule r => s\n  drops none\n  adds none\n".to_owned())
    );
}

#[test]
fn a_dropped_image_drops_its_source_and_a_lost_distinction_stays() {
    // m2 maps K many-to-one and so also drops it (map V3): the composite
    // keeps the mapping and drops K too.
    let m1 = map(
        "puzzle-notation 1\nmap a -> b\n  sort K => K\n    elements p => q, r => s\n  drops none\n  adds none\n",
    );
    let m2 = map(
        "puzzle-notation 1\nmap b -> c\n  sort K => J\n    elements q => z, s => z\n  drops K\n  adds none\n",
    );
    assert_eq!(
        compose(&m1, &m2).map(|m| print_map(&m)),
        Ok("puzzle-notation 1\nmap a -> c\n  sort K => J\n    elements p => z, r => z\n  drops K\n  adds none\n".to_owned())
    );
}

#[test]
fn what_one_step_adds_is_added_under_its_final_name() {
    let m1 = map("puzzle-notation 1\nmap a -> b\n  sort K => K\n    elements same\n  adds x\n");
    let m2 = map(
        "puzzle-notation 1\nmap b -> c\n  sort K => K\n    elements same\n  given x => y\n  drops none\n  adds none\n",
    );
    assert_eq!(
        compose(&m1, &m2).map(|m| print_map(&m)),
        Ok("puzzle-notation 1\nmap a -> c\n  sort K => K\n    elements same\n  drops none\n  adds y\n".to_owned())
    );
}

#[test]
fn chains_that_do_not_meet_are_refused() {
    let m1 = map(&fixture("party-to-colouring.map"));
    assert!(compose(&m1, &m1).is_err_and(|e| e.contains("graph-colouring")));
    let short = map(
        "puzzle-notation 1\nmap graph-colouring -> colouring2\n  sort Node => V\n    elements n1 => v1\n  sort Colour => C\n    elements same\n  given Edge => E\n  find paint => col\n  rule differ => diff2\n  adds weight\n",
    );
    assert!(
        compose(&m1, &short).is_err_and(|e| e.contains("n2")),
        "an element m2 does not carry is named"
    );
    let unmapped = map(
        "puzzle-notation 1\nmap graph-colouring -> c\n  sort Colour => C\n    elements same\n  given Edge => E\n  find paint => col\n  rule differ => d\n",
    );
    assert!(
        compose(&m1, &unmapped).is_err_and(|e| e.contains("Node")),
        "an image m2 neither maps nor drops is named"
    );
}
