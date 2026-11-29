//! Mirror test for `lens/mod.rs`: the party example end to end (lens
//! V1-V8, V10, V11), through the public API (root V12).

mod impossible;
mod judge;
mod report;
mod share;

use puzzle_notation::eval::Value;
use puzzle_notation::lens::{self, LensInput, Original, brief, exit_code, gather, print_report};
use puzzle_notation::map::{self as maps, MapReport};
use puzzle_notation::measure::{Context, GroupMax, Measure, Output, Registry};
use puzzle_notation::syntax::ast::{Fill, Given, Map, Name, Puzzle};
use puzzle_notation::syntax::{check_given, check_puzzle, parse_fill, print_given};

#[test]
fn node_names_its_directory() {
    assert_eq!(lens::NODE, "lens");
}

fn fixture(name: &str) -> String {
    let path = format!("{}/tests/fixtures/party/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn n(s: &str) -> Name {
    Name(s.to_owned())
}

struct World {
    party: Puzzle,
    sunny: Puzzle,
    colouring: Puzzle,
    given: Given,
    sunny_given: Given,
    map: Map,
    report: MapReport,
    registry: Registry,
}

/// Always `self.0`, as a float.
struct Fixed(f64);

impl Measure for Fixed {
    fn eval_batch(&self, _ctx: &Context<'_>, args: &[Value]) -> Result<Vec<Output>, String> {
        Ok(args.iter().map(|_| Output::Float(self.0)).collect())
    }
}

fn world(sunny_extra: &str) -> World {
    let party = check_puzzle("party-tables.puz", &fixture("party-tables.puz"), None)
        .unwrap_or_else(|r| panic!("{r:?}"));
    let sunny_text = format!("{}{sunny_extra}", fixture("party-sunny.puz"));
    let sunny = check_puzzle("party-sunny.puz", &sunny_text, Some(&party))
        .unwrap_or_else(|r| panic!("{r:?}"));
    let colouring = check_puzzle("graph-colouring.puz", &fixture("graph-colouring.puz"), None)
        .unwrap_or_else(|r| panic!("{r:?}"));
    let given = check_given(&[&party], "party.given", &fixture("party.given"))
        .unwrap_or_else(|r| panic!("{r:?}"));
    let sunny_data = fixture("party.given").replace("given party-tables", "given party-sunny")
        + "  LikesSun = (dan)\n  Sunny = (blue)\n";
    let sunny_given = check_given(&[&sunny, &party], "sunny.given", &sunny_data)
        .unwrap_or_else(|r| panic!("{r:?}"));
    let (map, report) = maps::check(
        &[&party],
        &[&colouring],
        "party-to-colouring.map",
        &fixture("party-to-colouring.map"),
    )
    .unwrap_or_else(|r| panic!("{r:?}"));
    let mut registry = Registry::default();
    registry.register(
        n("group-max-noise"),
        Box::new(GroupMax { weight: n("noise") }),
    );
    registry.register(n("table-calm"), Box::new(Fixed(0.75)));
    registry.register(n("f32"), Box::new(Fixed(0.75)));
    registry.register(n("f64"), Box::new(Fixed(0.75)));
    registry.register(n("exact"), Box::new(Fixed(0.75)));
    World {
        party,
        sunny,
        colouring,
        given,
        sunny_given,
        map,
        report,
        registry,
    }
}

fn answer(paint: &str) -> Fill {
    parse_fill(
        "f",
        &format!("puzzle-notation 1\nfill graph-colouring\n  paint = {paint}\n"),
    )
    .unwrap_or_else(|r| panic!("{r:?}"))
}

fn input<'a>(w: &'a World, brief: &'a Given, fill: Option<&'a Fill>, name: &str) -> LensInput<'a> {
    LensInput {
        name: n(name),
        via: "party-to-colouring.map".to_owned(),
        map: &w.map,
        report: &w.report,
        puzzles: vec![&w.colouring],
        brief,
        fill,
        refuted: None,
    }
}

#[test]
fn the_brief_holds_only_the_lens_data() {
    let w = world("");
    let b = brief(&w.map, &[&w.party], &w.given).unwrap_or_else(|e| panic!("{e}"));
    let text = print_given(&b);
    assert_eq!(
        text,
        "puzzle-notation 1\ngiven graph-colouring\n  Node = n1, n2, n3, n4\n  Colour = one, two\n  Edge = (n1, n2), (n2, n3), (n3, n4)\n"
    );
    for secret in ["ana", "noise", "Quarrel", "red", "party"] {
        assert!(!text.contains(secret), "{secret} leaked");
    }
}

const RESOLVED: &str = "puzzle-notation 1
report party-tables
  lens colouring
    via party-to-colouring.map
    checked party-tables
    direction relaxation
    keeps Kid, Table, Quarrel, seat, apart
    drops noise, loudness
    adds none
    answered seat
    rule apart holds
    target loudness(seat) <= 6 pass exact single step 1 at loudness(seat) = 5
    resolved
  conflicts none
  dominates none
  exit 0
";

#[test]
fn the_party_answer_resolves_the_original() {
    let w = world("");
    let b = brief(&w.map, &[&w.party], &w.given).unwrap_or_else(|e| panic!("{e}"));
    let fill = answer("n1 one, n2 two, n3 one, n4 two");
    let original = Original {
        puzzles: vec![&w.party],
        given: &w.given,
        registry: &w.registry,
    };
    let r = gather(&original, &[input(&w, &b, Some(&fill), "colouring")])
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(print_report(&r), RESOLVED);
    assert_eq!(exit_code(&r), 0);
    let again = gather(&original, &[input(&w, &b, Some(&fill), "colouring")])
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        print_report(&again),
        RESOLVED,
        "byte-identical on rerun (root V2)"
    );
}

#[test]
fn the_sunny_extension_names_what_the_lens_dropped() {
    let w = world("");
    let b = brief(&w.map, &[&w.party], &w.given).unwrap_or_else(|e| panic!("{e}"));
    let fill = answer("n1 two, n2 one, n3 two, n4 one");
    let original = Original {
        puzzles: vec![&w.sunny, &w.party],
        given: &w.sunny_given,
        registry: &w.registry,
    };
    let r = gather(&original, &[input(&w, &b, Some(&fill), "colouring")])
        .unwrap_or_else(|e| panic!("{e}"));
    let text = print_report(&r);
    for line in [
        "    checked party-sunny",
        "    concepts dropped LikesSun, Sunny, sun, calm, Apart",
        "    rule apart holds",
        "    rule sun fails k=dan",
        "    hint LikesSun, Sunny, sun",
        "    target calm(seat) >= 1/2 pass within 0.001 single step 1",
        "    unresolved",
        "  exit 3",
    ] {
        assert!(text.contains(line), "missing {line:?} in:\n{text}");
    }
    assert_eq!(exit_code(&r), 3);
}

#[test]
fn a_missing_answer_is_unanswered() {
    let w = world("");
    let b = brief(&w.map, &[&w.party], &w.given).unwrap_or_else(|e| panic!("{e}"));
    let original = Original {
        puzzles: vec![&w.party],
        given: &w.given,
        registry: &w.registry,
    };
    let r =
        gather(&original, &[input(&w, &b, None, "colouring")]).unwrap_or_else(|e| panic!("{e}"));
    let text = print_report(&r);
    assert!(
        text.contains("    unanswered seat missing ana, ben, cai, dan\n")
            && text.contains("    rule apart unanswered seat"),
        "{text}"
    );
    assert_eq!(exit_code(&r), 3);
    let half = parse_fill(
        "f",
        "puzzle-notation 1\nfill graph-colouring\n  paint = n1 one, n3 two\n",
    )
    .unwrap_or_else(|r| panic!("{r:?}"));
    let r = gather(&original, &[input(&w, &b, Some(&half), "colouring")])
        .unwrap_or_else(|e| panic!("{e}"));
    let text = print_report(&r);
    assert!(
        text.contains("    unanswered seat missing ben, dan\n"),
        "{text}"
    );
}

#[test]
fn two_lenses_conflict_and_one_dominates() {
    let w = world("");
    let b = brief(&w.map, &[&w.party], &w.given).unwrap_or_else(|e| panic!("{e}"));
    let good = answer("n1 one, n2 two, n3 one, n4 two");
    let bad = answer("n1 one, n2 one, n3 two, n4 two");
    let original = Original {
        puzzles: vec![&w.party],
        given: &w.given,
        registry: &w.registry,
    };
    let r = gather(
        &original,
        &[
            input(&w, &b, Some(&good), "first"),
            input(&w, &b, Some(&bad), "second"),
        ],
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let text = print_report(&r);
    assert!(
        text.contains(
            "  conflicts seat(ben): first blue, second red; seat(cai): first red, second blue"
        ),
        "{text}"
    );
    assert!(text.contains("  dominates first over second"), "{text}");
    assert_eq!(exit_code(&r), 0);
}

#[test]
fn a_lens_from_outside_the_original_is_refused() {
    let w = world("");
    let b = brief(&w.map, &[&w.party], &w.given).unwrap_or_else(|e| panic!("{e}"));
    let original = Original {
        puzzles: vec![&w.colouring],
        given: &b,
        registry: &w.registry,
    };
    let r = gather(&original, &[input(&w, &b, None, "colouring")]);
    assert!(r.is_err_and(|e| e.contains("which the original does not include")));
    assert!(
        gather(
            &Original {
                puzzles: vec![],
                given: &b,
                registry: &w.registry
            },
            &[]
        )
        .is_err()
    );
}

#[test]
fn every_direction_prints() {
    let w = world("");
    let b = brief(&w.map, &[&w.party], &w.given).unwrap_or_else(|e| panic!("{e}"));
    let fill = answer("n1 one, n2 two, n3 one, n4 two");
    let original = Original {
        puzzles: vec![&w.party],
        given: &w.given,
        registry: &w.registry,
    };
    for (d, word) in [
        (maps::Direction::Relaxation, "relaxation"),
        (maps::Direction::Restriction, "restriction"),
        (maps::Direction::Mixed, "mixed"),
    ] {
        let report = MapReport {
            direction: d,
            ..w.report.clone()
        };
        let mut i = input(&w, &b, Some(&fill), "colouring");
        i.report = &report;
        let r = gather(&original, &[i]).unwrap_or_else(|e| panic!("{e}"));
        assert!(
            print_report(&r).contains(&format!("    direction {word}\n")),
            "{word}"
        );
    }
}
