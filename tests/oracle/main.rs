//! Mirror test for `oracle/mod.rs` (oracle V1-V3), through the public API
//! (root V12).

mod fill;

use puzzle_notation::oracle::{self, Bound, Verdict, equivalent, truth};
use puzzle_notation::syntax::ast::{Decl, Formula};
use puzzle_notation::syntax::parse_puzzle;

#[test]
fn node_names_its_directory() {
    assert_eq!(oracle::NODE, "oracle");
}

fn rule(body: &str) -> Formula {
    let p = parse_puzzle(
        "p",
        &format!("puzzle-notation 1\npuzzle p\n  rule r: {body}\n"),
    )
    .unwrap_or_else(|r| panic!("{body}: {r:?}"));
    match p.decls.into_iter().next() {
        Some(Decl::Rule { body, .. }) => body,
        other => panic!("{other:?}"),
    }
}

const B: Bound = Bound {
    size: 3,
    models: 400,
};

fn verdict(a: &str, b: &str) -> Verdict {
    equivalent(&rule(a), &rule(b), &B)
}

#[test]
fn equivalent_formulas_agree_everywhere_tried() {
    for (a, b) in [
        ("A and B", "B and A"),
        ("A => B", "not B => not A"),
        ("forall x: K. R(x)", "not (exists x: K. not R(x))"),
        ("x < y", "y > x"),
        ("x + 1 = y", "y - 1 = x"),
        (
            "forall a: K, b: K. R(a, b) => s(a) != s(b)",
            "forall u: K, v: K. not R(u, v) or s(u) != s(v)",
        ),
    ] {
        assert_eq!(verdict(a, b), Verdict::Equal { models: 400 }, "{a} vs {b}");
    }
}

#[test]
fn a_difference_comes_with_its_model() {
    for (a, b) in [
        ("A", "B"),
        ("A => B", "B => A"),
        ("x < y", "x <= y"),
        ("forall x: K. R(x)", "exists x: K. R(x)"),
        (
            "forall a: K. exists b: K. R(a, b)",
            "exists b: K. forall a: K. R(a, b)",
        ),
    ] {
        let Verdict::Differ {
            model,
            a: va,
            b: vb,
        } = verdict(a, b)
        else {
            panic!("{a} vs {b}: no difference found");
        };
        assert_ne!(va, vb);
        assert_eq!(
            (truth(&rule(a), model, &B), truth(&rule(b), model, &B)),
            (va, vb),
            "model {model} reproduces (V1)"
        );
    }
}

#[test]
fn the_search_is_deterministic() {
    assert_eq!(verdict("A => B", "B => A"), verdict("A => B", "B => A"));
}

#[test]
fn iff_products_quotients_and_bad_literals_evaluate() {
    assert_eq!(
        verdict("A <=> B", "(A => B) and (B => A)"),
        Verdict::Equal { models: 400 }
    );
    assert_eq!(
        verdict("x * 2 >= y", "y <= 2 * x"),
        Verdict::Equal { models: 400 }
    );
    assert_eq!(
        verdict("x / 0 = 0", "1 = 1"),
        Verdict::Equal { models: 400 },
        "division by zero reads 0"
    );
    assert_eq!(
        verdict("x = 1/0", "x = 0"),
        Verdict::Equal { models: 400 },
        "an unreadable literal reads 0"
    );
}
