//! Certified "no solution" (lens V9, V10): a relaxation's exhausted count
//! proves the original has none; a resolved lens beside it contradicts.

use super::*;
use puzzle_notation::syntax::check_given;

/// The party data with a quarrel triangle: two tables cannot seat it.
fn triangle(w: &World) -> Given {
    let text = fixture("party.given").replace("(cai, dan)", "(ana, cai)");
    check_given(&[&w.party], "t.given", &text).unwrap_or_else(|r| panic!("{r:?}"))
}

fn original<'a>(w: &'a World, given: &'a Given) -> Original<'a> {
    Original {
        puzzles: vec![&w.party],
        given,
        registry: &w.registry,
    }
}

#[test]
fn a_certified_exact_lens_proves_the_original_impossible() {
    let w = world("");
    let t = triangle(&w);
    let b = brief(&w.map, &[&w.party], &t).unwrap_or_else(|e| panic!("{e}"));
    let mut i = input(&w, &b, None, "colouring");
    i.refuted = Some(16);
    let r = gather(&original(&w, &t), &[i]).unwrap_or_else(|e| panic!("{e}"));
    let text = print_report(&r);
    assert_eq!(exit_code(&r), 4, "{text}");
    assert!(
        text.contains("    no solution certified exhausted 16\n    impossible\n"),
        "{text}"
    );
}

#[test]
fn a_count_that_is_not_the_whole_odometer_is_refused() {
    let w = world("");
    let t = triangle(&w);
    let b = brief(&w.map, &[&w.party], &t).unwrap_or_else(|e| panic!("{e}"));
    let mut i = input(&w, &b, None, "colouring");
    i.refuted = Some(15);
    assert!(gather(&original(&w, &t), &[i]).is_err());
}

#[test]
fn impossible_beside_resolved_is_a_contradiction() {
    let w = world("");
    let t = triangle(&w);
    let tampered = brief(&w.map, &[&w.party], &t).unwrap_or_else(|e| panic!("{e}"));
    let honest = brief(&w.map, &[&w.party], &w.given).unwrap_or_else(|e| panic!("{e}"));
    let fill = answer("n1 one, n2 two, n3 one, n4 two");
    let mut none = input(&w, &tampered, None, "none");
    none.refuted = Some(16);
    let solved = input(&w, &honest, Some(&fill), "solved");
    assert!(
        gather(&original(&w, &w.given), &[solved, none])
            .is_err_and(|e| e.contains("contradiction"))
    );
}

#[test]
fn a_lens_that_merges_elements_proves_nothing() {
    let w = world("");
    let text = fixture("party-to-colouring.map")
        .replace(
            "ana => n1, ben => n2, cai => n3, dan => n4",
            "ana => n1, ben => n1, cai => n2, dan => n3",
        )
        .replace("drops noise, loudness", "drops noise, loudness, Kid");
    let (m, report) = maps::check(&[&w.party], &[&w.colouring], "merge.map", &text)
        .unwrap_or_else(|r| panic!("{r:?}"));
    let b = brief(&m, &[&w.party], &w.given).unwrap_or_else(|e| panic!("{e}"));
    let i = LensInput {
        name: n("merged"),
        via: "merge.map".to_owned(),
        map: &m,
        report: &report,
        puzzles: vec![&w.colouring],
        brief: &b,
        fill: None,
        refuted: Some(8),
    };
    let r = gather(&original(&w, &w.given), &[i]).unwrap_or_else(|e| panic!("{e}"));
    let text = print_report(&r);
    assert_eq!(exit_code(&r), 3, "{text}");
    assert!(
        text.contains("    no solution certified exhausted 8\n    unresolved\n"),
        "ana and ben share n1, so the self-loop is the lens's own: {text}"
    );
}
