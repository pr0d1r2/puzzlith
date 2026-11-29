//! Mirror test for `measure/builtin.rs`: the catalogue's exact measures.

use super::*;

#[test]
fn table_noise_is_the_loudest_table() {
    let (_, g) = party("");
    assert_eq!(
        loudness(&g, &fill("ana red, ben blue, cai red, dan blue")),
        vec![Output::Exact(q("5"))]
    );
    assert_eq!(
        loudness(&g, &fill("ana red, ben red, cai red, dan red")),
        vec![Output::Exact(q("10"))]
    );
    assert_eq!(
        loudness(&g, &fill("ana red, ben blue, cai blue, dan blue")),
        vec![Output::Exact(q("7"))]
    );
}

#[test]
fn tanimoto_and_interval_iou_are_exact() {
    assert_eq!(
        tanimoto(&[1, 0, 1, 1, 0, 1], &[1, 1, 1, 0, 0, 1]),
        Ok(q("3/5"))
    );
    assert_eq!(tanimoto(&[1, 1], &[1, 1]), Ok(q("1")));
    assert_eq!(tanimoto(&[0, 0], &[0, 0]), Err(ExactError::DivideByZero));
    assert_eq!(tanimoto(&[1], &[1, 0]), Err(ExactError::LengthMismatch));
    assert_eq!(interval_iou((0, 10), (5, 15)), Ok(q("1/3")));
    assert_eq!(interval_iou((0, 1), (5, 6)), Ok(q("0")));
    assert_eq!(interval_iou((3, 3), (3, 3)), Err(ExactError::DivideByZero));
    assert_eq!(interval_iou((4, 2), (0, 1)), Err(ExactError::NotFinite));
}

/// Runs `m` on find `near` of `fill` (one `near = ..` line) over `given`.
fn least(m: &dyn Measure, given: &str, near: &str) -> Result<Vec<Output>, String> {
    let g = parse_given("g", &format!("puzzle-notation 1\ngiven p\n{given}"))
        .unwrap_or_else(|r| panic!("{r:?}"));
    let f = parse_fill(
        "f",
        &format!("puzzle-notation 1\nfill p\n  near = {near}\n"),
    )
    .unwrap_or_else(|r| panic!("{r:?}"));
    m.eval_batch(
        &Context {
            given: &g,
            fill: &f,
        },
        &[Value::Func(n("near"))],
    )
}

const MOLS: &str = "  Mol = a, b, c\n  Feature = f1, f2, f3, f4\n  Has = (a, f1), (a, f2), (b, f1), (b, f2), (b, f3), (c, f2), (c, f4)\n";

#[test]
fn tanimoto_scores_a_find_by_its_least_similar_pair() {
    let m = Tanimoto { rel: n("Has") };
    assert_eq!(
        least(&m, MOLS, "a b, b a, c a"),
        Ok(vec![Output::Exact(q("1/3"))])
    );
    assert_eq!(
        least(&m, MOLS, "a b, b a"),
        Ok(vec![Output::Exact(q("2/3"))])
    );
    assert_eq!(least(&m, MOLS, "c c"), Ok(vec![Output::Exact(q("1"))]));
}

#[test]
fn tanimoto_refuses_what_it_cannot_score() {
    let m = Tanimoto { rel: n("Has") };
    let bare = "  Mol = a, b\n  Has = (a, a)\n";
    assert!(least(&m, bare, "b b").is_err_and(|e| e.contains("`b`")));
    assert!(least(&m, "  Mol = a\n", "a a").is_err_and(|e| e.contains("`Has`")));
    assert!(least(&m, MOLS, "a 3").is_err_and(|e| e.contains("number")));
    let g = parse_given("g", &format!("puzzle-notation 1\ngiven p\n{MOLS}"))
        .unwrap_or_else(|r| panic!("{r:?}"));
    let f = parse_fill("f", "puzzle-notation 1\nfill p\n").unwrap_or_else(|r| panic!("{r:?}"));
    let ctx = Context {
        given: &g,
        fill: &f,
    };
    assert!(
        m.eval_batch(&ctx, &[Value::Func(n("near"))])
            .is_err_and(|e| e.contains("`near`"))
    );
    assert!(
        m.eval_batch(&ctx, &[Value::Num(q("1"))])
            .is_err_and(|e| e.contains("find"))
    );
    let empty = Fill {
        puzzle: n("p"),
        finds: vec![(n("near"), vec![])],
    };
    let ctx = Context {
        given: &g,
        fill: &empty,
    };
    assert!(
        m.eval_batch(&ctx, &[Value::Func(n("near"))])
            .is_err_and(|e| e.contains("nothing"))
    );
}

const SPANS: &str = "  Span = s1, s2, s3\n  start = s1 0, s2 2, s3 10\n  end = s1 4, s2 6, s3 12\n";

#[test]
fn interval_iou_scores_a_find_by_its_least_overlapping_pair() {
    let m = IntervalIou {
        start: n("start"),
        end: n("end"),
    };
    assert_eq!(
        least(&m, SPANS, "s1 s2, s2 s1, s3 s3"),
        Ok(vec![Output::Exact(q("1/3"))])
    );
    assert_eq!(least(&m, SPANS, "s3 s3"), Ok(vec![Output::Exact(q("1"))]));
    assert_eq!(least(&m, SPANS, "s1 s3"), Ok(vec![Output::Exact(q("0"))]));
}

#[test]
fn interval_iou_refuses_what_it_cannot_score() {
    let m = IntervalIou {
        start: n("start"),
        end: n("end"),
    };
    let cases = [
        ("  Span = s1\n  start = s1 0\n", "s1 s1", "`end`"),
        (
            "  Span = s1, s2\n  start = s1 0\n  end = s1 4, s2 5\n",
            "s2 s1",
            "`s2`",
        ),
        (
            "  Span = s1\n  start = s1 1/2\n  end = s1 4\n",
            "s1 s1",
            "integer",
        ),
        ("  Span = s1\n  start = s1 5\n  end = s1 4\n", "s1 s1", "s1"),
        ("  Span = s1\n  start = s1 4\n  end = s1 4\n", "s1 s1", "s1"),
    ];
    for (given, near, says) in cases {
        let got = least(&m, given, near);
        assert!(
            got.as_ref().is_err_and(|e| e.contains(says)),
            "{given}: {got:?}"
        );
    }
}

const BOARD: &str =
    "  Slot = s1, s2, s3, s4\n  Part = p1, p2\n  Passes = (s1, p1), (s2, p2), (s3, p1), (s4, p2)\n";

#[test]
fn passing_is_the_share_of_pairs_whose_fact_holds() {
    let m = Passing { rel: n("Passes") };
    assert_eq!(
        least(&m, BOARD, "s1 p1, s2 p2, s3 p1, s4 p2"),
        Ok(vec![Output::Exact(q("1"))])
    );
    assert_eq!(
        least(&m, BOARD, "s1 p1, s2 p2, s3 p2, s4 p2"),
        Ok(vec![Output::Exact(q("3/4"))])
    );
    assert_eq!(
        least(&m, BOARD, "s1 p2, s2 p1"),
        Ok(vec![Output::Exact(q("0"))])
    );
}

#[test]
fn passing_refuses_what_it_cannot_count() {
    let m = Passing { rel: n("Passes") };
    assert_eq!(
        least(&m, "  Slot = s1\n  Part = p1\n", "s1 p1"),
        Err("no facts for `Passes`".to_owned())
    );
    assert_eq!(
        least(&m, BOARD, "s1 3"),
        Err("`near` maps `s1` to a number".to_owned())
    );
    let g = parse_given("g", &format!("puzzle-notation 1\ngiven p\n{BOARD}"))
        .unwrap_or_else(|r| panic!("{r:?}"));
    let f = Fill {
        puzzle: n("p"),
        finds: vec![(n("near"), vec![])],
    };
    let ctx = Context {
        given: &g,
        fill: &f,
    };
    assert_eq!(
        m.eval_batch(&ctx, &[Value::Func(n("near"))]),
        Err("`near` pairs nothing".to_owned())
    );
}
