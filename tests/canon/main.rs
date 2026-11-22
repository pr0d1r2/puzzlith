//! Mirror test for `canon/mod.rs` (canon V2, V3, V5), through the public
//! API (root V12).

use proptest::prelude::*;
use puzzle_notation::canon::{self, Defs, Renaming, Same, canonical, defs, same};
use puzzle_notation::syntax::ast::{Decl, Formula, Name};
use puzzle_notation::syntax::parse_puzzle;
use std::collections::BTreeMap;

#[test]
fn node_names_its_directory() {
    assert_eq!(canon::NODE, "canon");
}

fn n(s: &str) -> Name {
    Name(s.to_owned())
}

/// The rule `r` of a puzzle whose body is `body`, and the puzzle's defs.
fn rule(body: &str, extra: &str) -> (Formula, Defs) {
    let text = format!("puzzle-notation 1\npuzzle p\n{extra}  rule r: {body}\n");
    let p = parse_puzzle("p", &text).unwrap_or_else(|r| panic!("{body}: {r:?}"));
    let f = p.decls.iter().find_map(|d| match d {
        Decl::Rule { body, .. } => Some(body.clone()),
        _ => None,
    });
    (f.unwrap_or_else(|| panic!("no rule")), defs(&p))
}

fn renaming(pairs: &[(&str, &str)]) -> Renaming {
    Renaming(
        pairs
            .iter()
            .map(|(a, b)| (n(a), n(b)))
            .collect::<BTreeMap<_, _>>(),
    )
}

fn verdict(a: &str, b: &str, r: &Renaming) -> Same {
    let ((fa, da), (fb, db)) = (rule(a, ""), rule(b, ""));
    same(&fa, &da, &fb, &db, r).unwrap_or_else(|e| panic!("{e:?}"))
}

fn is_same(a: &str, b: &str) -> bool {
    verdict(a, b, &Renaming::default()) == Same::Same
}

#[test]
fn bound_variables_are_renamed_consistently() {
    assert!(is_same("forall a: K. R(a)", "forall x: K. R(x)"));
    assert!(is_same(
        "forall a: K. forall b: K. R(a, b)",
        "forall x: K, y: K. R(x, y)"
    ));
    assert!(!is_same(
        "forall a: K, b: K. R(a, b)",
        "forall a: K, b: K. R(b, a)"
    ));
    assert!(
        !is_same("forall a: K, b: K. R(a, b)", "forall b: K, a: K. R(a, b)"),
        "binder order is kept"
    );
}

#[test]
fn the_exam_schedule_is_graph_colouring() {
    let r = renaming(&[("Exam", "Node"), ("SharesStudent", "Edge"), ("at", "paint")]);
    assert_eq!(
        verdict(
            "forall a: Exam, b: Exam. SharesStudent(a, b) => at(a) != at(b)",
            "forall u: Node, v: Node. Edge(u, v) => paint(u) != paint(v)",
            &r
        ),
        Same::Same
    );
    let wrong = verdict(
        "forall a: Exam, b: Exam. SharesStudent(a, b) => at(a) = at(b)",
        "forall u: Node, v: Node. Edge(u, v) => paint(u) != paint(v)",
        &r,
    );
    assert!(matches!(wrong, Same::Differs { reason } if reason.contains("paint")));
    assert!(matches!(
        verdict(
            "forall a: Exam. at(a) = at(a)",
            "forall u: Node. paint(u) = paint(u)",
            &Renaming::default()
        ),
        Same::Differs { .. }
    ));
}

#[test]
fn connectives_are_flattened_ordered_and_rewritten() {
    assert!(is_same("A and B", "B and A"));
    assert!(is_same("A and (B and C)", "(C and A) and B"));
    assert!(is_same("A or A or B", "B or A"));
    assert!(is_same("A => B", "not A or B"));
    assert!(is_same("A => B", "not B => not A"));
    assert!(is_same("not not A", "A"));
    assert!(is_same("A <=> B", "B <=> A"));
    assert!(!is_same("A and B", "A or B"));
    assert!(!is_same("A => B", "B => A"));
}

#[test]
fn comparisons_and_arithmetic_normalise() {
    assert!(is_same("x = y", "y = x"));
    assert!(is_same("x != y", "y != x"));
    assert!(is_same("x > y", "y < x"));
    assert!(is_same("x >= y", "y <= x"));
    assert!(is_same("x + 1 + 2 = 0", "3 + x = 0"));
    assert!(is_same("x * 2 * 3 = y", "y = 6 * x"));
    assert!(is_same("x = 2/4", "x = 0.5"));
    assert!(is_same("x - 1 = 0", "x - 1 = 0"));
    assert!(!is_same("x < y", "x <= y"));
    assert!(!is_same("x - y = 0", "y - x = 0"));
}

#[test]
fn defs_are_expanded_in_place() {
    let def = "  def Apart(a: K, b: K) := s(a) != s(b)\n";
    let (with, d) = rule("forall a: K, b: K. Q(a, b) => Apart(a, b)", def);
    let (without, none) = rule("forall a: K, b: K. Q(a, b) => s(a) != s(b)", "");
    assert_eq!(
        same(&with, &d, &without, &none, &Renaming::default()),
        Ok(Same::Same)
    );
    let (rec, d) = rule("forall a: K. D(a)", "  def D(x: K) := D(x)\n");
    assert!(canonical(&rec, &d, &Renaming::default()).is_err_and(|e| e.0.contains("recursive")));
}

#[test]
fn canonical_forms_print_and_order() {
    let (f, d) = rule("forall a: K. R(a) and not S(a)", "");
    let c = canonical(&f, &d, &Renaming::default()).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(c.to_string(), "forall x0: K. R(x0) and not S(x0)");
    let (g, _) = rule("forall a: K. not S(a) and R(a)", "");
    assert_eq!(canonical(&g, &d, &Renaming::default()), Ok(c));
}

const NAMES: [&str; 4] = ["A", "B", "x", "y"];

fn formula() -> impl Strategy<Value = String> {
    let atom = prop_oneof![
        prop::sample::select(NAMES[..2].to_vec()).prop_map(str::to_owned),
        (
            prop::sample::select(NAMES[2..].to_vec()),
            prop::sample::select(vec!["<", "<=", "=", "!=", ">", ">="]),
            prop::sample::select(NAMES[2..].to_vec())
        )
            .prop_map(|(a, o, b)| format!("{a} {o} {b} + 1")),
        Just("forall v: K. R(v, x)".to_owned()),
    ];
    atom.prop_recursive(4, 16, 2, |inner| {
        prop_oneof![
            (inner.clone(), inner.clone()).prop_map(|(a, b)| format!("({a}) and ({b})")),
            (inner.clone(), inner.clone()).prop_map(|(a, b)| format!("({a}) or ({b})")),
            (inner.clone(), inner.clone()).prop_map(|(a, b)| format!("({a}) => ({b})")),
            inner.prop_map(|a| format!("not ({a})")),
        ]
    })
}

proptest! {
    #[test]
    fn canonical_form_is_idempotent(text in formula()) {
        let (f, d) = rule(&text, "");
        let c = canonical(&f, &d, &Renaming::default()).map_err(|e| TestCaseError::fail(e.0))?;
        prop_assert_eq!(canonical(&c.formula(), &Defs::new(), &Renaming::default()), Ok(c.clone()));
        prop_assert_eq!(same(&f, &d, &c.formula(), &Defs::new(), &Renaming::default()), Ok(Same::Same));
    }
}

#[test]
fn constant_division_by_zero_stays_and_bad_literals_are_refused() {
    assert!(is_same("x = 1 / 0", "x = 1 / 0"));
    assert!(!is_same("x = 1 / 0", "x = 2 / 0"));
    let (f, d) = rule("x = 1/0", "");
    assert!(canonical(&f, &d, &Renaming::default()).is_err_and(|e| e.0.contains("1/0")));
}

#[test]
fn exists_constants_and_round_trips() {
    assert!(is_same(
        "exists a: K. exists b: K. R(a, b)",
        "exists x: K, y: K. R(x, y)"
    ));
    assert!(!is_same("exists a: K. R(a)", "forall a: K. R(a)"));
    assert!(is_same("x = 3 - 1", "x = 2"));
    assert!(is_same("x = y / z", "x = y / z"));
    assert!(is_same("x + 0 = y", "x = y"));
    for text in ["exists a: K. R(a)", "A <=> B", "x = y / z", "x * 2 = y"] {
        let (f, d) = rule(text, "");
        let c = canonical(&f, &d, &Renaming::default()).unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(
            canonical(&c.formula(), &Defs::new(), &Renaming::default()),
            Ok(c),
            "{text}"
        );
    }
}

/// Pairs that canon should call the same, and random pairs it should not.
fn pair() -> impl Strategy<Value = (String, String)> {
    (formula(), formula(), 0_u8..9).prop_map(|(a, b, k)| match k {
        // Near misses: one operator changed, which a sound canon refuses.
        6 => (a.clone(), a.replacen(" < ", " <= ", 1)),
        7 => (a.clone(), a.replacen(" and ", " or ", 1)),
        8 => (a.clone(), a.replacen("not ", "", 1)),
        0 => (format!("({a}) and ({b})"), format!("({b}) and ({a})")),
        1 => (format!("({a}) => ({b})"), format!("not ({a}) or ({b})")),
        2 => (format!("not (not ({a}))"), a),
        3 => (format!("({a}) => ({b})"), format!("not ({b}) => not ({a})")),
        4 => (
            format!("({a}) or ({a}) or ({b})"),
            format!("({b}) or ({a})"),
        ),
        _ => (a, b),
    })
}

proptest! {
    /// canon V1: `Same` is never returned for formulas some model tells
    /// apart. A pair the oracle cannot tell apart but canon refuses is a
    /// candidate rule (V2), allowed.
    #[test]
    fn same_is_sound_against_the_oracle((a, b) in pair()) {
        let ((fa, da), (fb, db)) = (rule(&a, ""), rule(&b, ""));
        let verdict = same(&fa, &da, &fb, &db, &Renaming::default()).map_err(|e| TestCaseError::fail(e.0))?;
        let bound = puzzle_notation::oracle::Bound { size: 3, models: 200 };
        if verdict == Same::Same {
            let found = puzzle_notation::oracle::equivalent(&fa, &fb, &bound);
            prop_assert!(matches!(found, puzzle_notation::oracle::Verdict::Equal { .. }), "canon said same, oracle found {found:?}: {a} | {b}");
        }
    }
}

#[test]
fn a_bad_number_is_refused_in_plain_words() {
    use puzzle_notation::syntax::ast::{CmpOp, Expr, Number};
    let f = Formula::Cmp(
        CmpOp::Eq,
        Expr::Num(Number("1/0".to_owned())),
        Expr::Num(Number("1".to_owned())),
    );
    assert_eq!(
        canonical(&f, &Defs::default(), &Renaming::default()).map_err(|e| e.0),
        Err("`1/0` is not a number: division by zero".to_owned())
    );
}
