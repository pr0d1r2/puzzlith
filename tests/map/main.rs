//! Mirror test for `map/mod.rs`: the party lens (map V1-V8, V10), through
//! the public API (root V12).

mod compose;
mod deep;
mod hint;
mod travel;

use puzzle_notation::map::{self, Direction, MapReport, back, check, extension, forth};
use puzzle_notation::syntax::ast::{Decl, Formula, Given, Map, Name, Puzzle};
use puzzle_notation::syntax::{
    check_given, check_puzzle, parse_fill, parse_given, print_fill, print_given,
};

#[test]
fn node_names_its_directory() {
    assert_eq!(map::NODE, "map");
}

fn fixture(name: &str) -> String {
    let path = format!("{}/tests/fixtures/party/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn n(s: &str) -> Name {
    Name(s.to_owned())
}

fn names(s: &[&str]) -> Vec<Name> {
    s.iter().map(|x| n(x)).collect()
}

fn puzzle(file: &str) -> Puzzle {
    check_puzzle(file, &fixture(file), None).unwrap_or_else(|r| panic!("{r:?}"))
}

fn party_given(p: &Puzzle) -> Given {
    check_given(&[p], "g", &fixture("party.given")).unwrap_or_else(|r| panic!("{r:?}"))
}

fn lens(text: &str) -> Result<(Map, MapReport), String> {
    let (p, c) = (puzzle("party-tables.puz"), puzzle("graph-colouring.puz"));
    check(&[&p], &[&c], "m.map", text)
        .map_err(|r| format!("{}:{}: {}", r.pos.line, r.pos.col, r.reason))
}

fn edited(from: &str, to: &str) -> String {
    let text = fixture("party-to-colouring.map");
    assert!(text.contains(from), "{from}");
    text.replace(from, to)
}

#[test]
fn the_party_lens_keeps_drops_and_relaxes_its_target() {
    let (_, report) = lens(&fixture("party-to-colouring.map")).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        report,
        MapReport {
            keeps: names(&["Kid", "Table", "Quarrel", "seat", "apart"]),
            drops: names(&["noise", "loudness"]),
            adds: vec![],
            direction: Direction::Relaxation,
        }
    );
}

#[test]
fn a_dropped_measure_relaxes_only_when_a_target_mentions_it() {
    let untargeted = fixture("party-tables.puz").replace("  target loudness(seat) <= 6\n", "");
    let p = check_puzzle("p.puz", &untargeted, None).unwrap_or_else(|r| panic!("{r:?}"));
    let c = puzzle("graph-colouring.puz");
    let (_, r) = check(&[&p], &[&c], "m", &fixture("party-to-colouring.map"))
        .unwrap_or_else(|r| panic!("{r:?}"));
    assert_eq!(
        r.direction,
        Direction::Exact,
        "no target: the measure is unused"
    );
}

#[test]
fn every_item_is_mapped_dropped_or_added() {
    let cases = [
        (
            "  drops noise, loudness\n",
            "  drops noise\n",
            "`loudness` is neither mapped nor dropped: map it, or list it in `drops`",
        ),
        (
            "  drops noise, loudness\n",
            "  drops noise, loudness, ghost\n",
            "`ghost` is not in `party-tables`",
        ),
        (
            "  rule apart => differ\n",
            "",
            "`apart` is neither mapped nor dropped: map it, or list it in `drops`",
        ),
        (
            "  given Quarrel => Edge\n",
            "  find Quarrel => Edge\n",
            "`Quarrel` is a given, not a find",
        ),
        (
            "  rule apart => differ\n",
            "  rule apart => paint\n",
            "`paint` is a find, not a rule",
        ),
        (
            "    elements red => one, blue => two\n",
            "    elements red => one, blue => one\n",
            "`Table` must map one-to-one",
        ),
        (
            "    elements ana => n1, ben => n2, cai => n3, dan => n4\n",
            "    elements ana => n1, ana => n2\n",
            "`ana` is mapped twice",
        ),
        (
            "  find seat => paint\n",
            "  find seat => paint\n  find seat => paint\n",
            "`seat` is mapped twice",
        ),
    ];
    for (from, to, reason) in cases {
        let r = lens(&edited(from, to));
        assert!(
            r.as_ref().is_err_and(|e| e.contains(reason)),
            "{to:?}: {r:?}"
        );
    }
}

#[test]
fn a_rule_must_be_the_same_after_renaming() {
    let (p, _) = (puzzle("party-tables.puz"), ());
    let other =
        fixture("graph-colouring.puz").replace("paint(u) != paint(v)", "paint(u) = paint(v)");
    let c = check_puzzle("c.puz", &other, None).unwrap_or_else(|r| panic!("{r:?}"));
    let r = check(&[&p], &[&c], "m.map", &fixture("party-to-colouring.map"));
    assert!(r.is_err_and(|r| {
        r.reason
            .contains("`apart` is not the same rule as `differ`")
            && r.pos.line == 9
    }));
}

#[test]
fn added_and_dropped_rules_set_the_direction() {
    let target = fixture("graph-colouring.puz") + "  rule loop: forall u: Node. not Edge(u, u)\n";
    let c = check_puzzle("c.puz", &target, None).unwrap_or_else(|r| panic!("{r:?}"));
    // Without its target, dropping `loudness` relaxes nothing (V7).
    let untargeted = fixture("party-tables.puz").replace("  target loudness(seat) <= 6\n", "");
    let p = check_puzzle("p.puz", &untargeted, None).unwrap_or_else(|r| panic!("{r:?}"));
    let added = edited("  adds none\n", "  adds loop\n");
    let (_, r) = check(&[&p], &[&c], "m", &added).unwrap_or_else(|r| panic!("{r:?}"));
    assert_eq!(r.direction, Direction::Restriction);
    let both = added
        .replace("  rule apart => differ\n", "")
        .replace("drops noise, loudness", "drops noise, loudness, apart")
        .replace("adds loop", "adds loop, differ");
    let (_, r) = check(&[&p], &[&c], "m", &both).unwrap_or_else(|r| panic!("{r:?}"));
    assert_eq!(r.direction, Direction::Mixed);
    let c = puzzle("graph-colouring.puz");
    let dropped = edited("  rule apart => differ\n", "")
        .replace("drops noise, loudness", "drops noise, loudness, apart")
        .replace("adds none", "adds differ");
    let (_, r) = check(&[&p], &[&c], "m", &dropped).unwrap_or_else(|r| panic!("{r:?}"));
    assert_eq!(r.direction, Direction::Mixed);
    let relaxed = fixture("graph-colouring.puz").replace(
        "  rule differ: forall u: Node, v: Node. Edge(u, v) => paint(u) != paint(v)\n",
        "",
    );
    let c = check_puzzle("c.puz", &relaxed, None).unwrap_or_else(|r| panic!("{r:?}"));
    let only_drops = edited("  rule apart => differ\n", "")
        .replace("drops noise, loudness", "drops noise, loudness, apart");
    let (_, r) = check(&[&p], &[&c], "m", &only_drops).unwrap_or_else(|r| panic!("{r:?}"));
    assert_eq!(r.direction, Direction::Relaxation);
}

#[test]
fn an_extension_adds_and_changes_nothing() {
    let a = puzzle("party-tables.puz");
    let b = check_puzzle("s.puz", &fixture("party-sunny.puz"), Some(&a))
        .unwrap_or_else(|r| panic!("{r:?}"));
    assert_eq!(
        extension(&b, &a),
        Ok(names(&["LikesSun", "Sunny", "sun", "calm", "Apart"]))
    );
    assert!(extension(&a, &b).is_err_and(|e| e.contains("does not extend")));
    let g = parse_given("g", &fixture("party.given")).unwrap_or_else(|r| panic!("{r:?}"));
    assert_eq!(g.puzzle, n("party-tables"));
}

const SMALL: &str = "puzzle-notation 1\npuzzle small\n  sort Kid\n  given noise: Kid -> Int\n";

fn small(extra: &str) -> Puzzle {
    check_puzzle("small.puz", &format!("{SMALL}{extra}"), None).unwrap_or_else(|r| panic!("{r:?}"))
}

#[test]
fn an_identity_lens_maps_everything_onto_itself() {
    let p = puzzle("party-tables.puz");
    let text = "puzzle-notation 1\nmap party-tables -> party-tables\n  sort Kid => Kid\n    elements same\n  sort Table => Table\n    elements same\n  given Quarrel => Quarrel\n  given noise => noise\n  find seat => seat\n  rule apart => apart\n  measure loudness => loudness\n  drops none\n  adds none\n";
    let (m, r) = check(&[&p], &[&p], "id.map", text).unwrap_or_else(|r| panic!("{r:?}"));
    assert_eq!((r.direction, r.drops.len()), (Direction::Exact, 0));
    let g = party_given(&p);
    assert_eq!(
        forth(&m, &[&p], &g),
        Ok(Given {
            puzzle: n("party-tables"),
            lines: g.lines.clone()
        })
    );
}

#[test]
fn merging_elements_drops_their_distinctions() {
    let p = puzzle("party-tables.puz");
    let s = small("");
    let head = "puzzle-notation 1\nmap party-tables -> small\n  sort Kid => Kid\n    elements ana => a, ben => a, cai => c, dan => d\n  given noise => noise\n";
    let rest = "  drops Table, Quarrel, seat, apart, loudness\n  adds none\n";
    let r = check(&[&p], &[&s], "m", &format!("{head}{rest}"));
    assert!(r.is_err_and(|r| r.reason.contains("`Kid` maps elements many-to-one")));
    let (m, _) = check(
        &[&p],
        &[&s],
        "m",
        &format!("{head}  drops Kid, Table, Quarrel, seat, apart, loudness\n  adds none\n"),
    )
    .unwrap_or_else(|r| panic!("{r:?}"));
    let g = party_given(&p);
    assert!(forth(&m, &[&p], &g).is_err_and(|e| e.contains("`a` gets two values of `noise`")));
    let partial = m.clone();
    let mut partial = partial;
    if let Some(puzzle_notation::syntax::ast::MapLine::Sort { elements, .. }) =
        partial.lines.first_mut()
    {
        *elements = puzzle_notation::syntax::ast::Elements::List(vec![(n("ana"), n("a"))]);
    }
    assert!(
        forth(&partial, &[&p], &g).is_err_and(|e| e
            == "`ben` of `Kid` is in the data but not in the map: add `ben => <element>` to the `elements` of `sort Kid`")
    );
}

#[test]
fn dropped_sorts_and_relations_stay_behind() {
    let p = puzzle("party-tables.puz");
    let s = small("");
    let text = "puzzle-notation 1\nmap party-tables -> small\n  sort Kid => Kid\n    elements same\n  given noise => noise\n  drops Table, Quarrel, seat, apart, loudness\n  adds none\n";
    let (m, r) = check(&[&p], &[&s], "m", text).unwrap_or_else(|r| panic!("{r:?}"));
    assert_eq!(r.direction, Direction::Relaxation);
    let g = forth(&m, &[&p], &party_given(&p)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        print_given(&g),
        "puzzle-notation 1\ngiven small\n  Kid = ana, ben, cai, dan\n  noise = ana 3, ben 1, cai 2, dan 4\n"
    );
}

#[test]
fn malformed_lenses_are_refused() {
    let p = puzzle("party-tables.puz");
    let s = small("  find f: Kid -> Kid\n");
    let base = "puzzle-notation 1\nmap party-tables -> small\n  sort Kid => Kid\n    elements same\n  given noise => noise\n";
    let cases = [
        (
            "  sort Pet => Kid\n    elements same\n  drops Table, Quarrel, seat, apart, loudness\n  adds f\n",
            "`Pet` is not in `party-tables`",
        ),
        (
            "  drops Table, Quarrel, seat, apart, loudness\n  adds ghost\n",
            "`ghost` is not in `small`",
        ),
        (
            "  drops Table, Quarrel, seat, apart, loudness, noise\n  adds f\n",
            "`noise` is both mapped and dropped",
        ),
        (
            "  drops Table, Quarrel, seat, apart, loudness\n  adds none\n",
            "`f` is neither mapped to nor added: map a source item to it, or list it in `adds`",
        ),
    ];
    for (rest, reason) in cases {
        let r = check(&[&p], &[&s], "m", &format!("{base}{rest}"));
        assert!(
            r.as_ref().is_err_and(|r| r.reason.contains(reason)),
            "{rest:?}: {r:?}"
        );
    }
    let wrong = check(&[&p], &[&s], "m", "puzzle-notation 1\nmap a -> b\n");
    assert!(wrong.is_err_and(|r| r.reason.contains("this maps `a` to `b`")));
    assert!(check(&[], &[&s], "m", base).is_err_and(|r| r.reason.contains("both puzzles")));
}

#[test]
fn an_extension_may_not_redeclare_its_base() {
    let a = puzzle("party-tables.puz");
    let b = puzzle_notation::syntax::parse_puzzle(
        "b",
        "puzzle-notation 1\npuzzle b extends party-tables\n  sort Kid\n",
    )
    .unwrap_or_else(|r| panic!("{r:?}"));
    assert!(extension(&b, &a).is_err_and(|e| e.contains("changes `Kid`")));
}
