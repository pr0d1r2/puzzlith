//! Mirror test for `eval/arith.rs`: exact numbers, real intervals, and
//! what neither can compare.

use super::*;

#[test]
fn division_by_zero_stops_evaluation() {
    let p = party("  rule bad: forall a: Kid. noise(a) / 0 = 1\n");
    let r = evaluator(&p).rule(
        &n("bad"),
        &fill("ana red, ben blue, cai red, dan blue"),
        &NoMeasures,
    );
    assert!(matches!(r, Err(EvalError(m)) if m.contains("zero")));
}

#[test]
fn numeric_fills_and_exact_comparisons() {
    for body in [
        "forall a: Kid. score(a) >= 0 and score(a) != 99",
        "forall a: Kid. noise(a) + 1 > 1",
        "forall a: Kid. seat(a) = seat(a)",
        "exists a: Kid. score(a) = 3 or score(a) = 4",
    ] {
        let p = unchecked(&format!("  rule r: {body}\n"));
        assert_eq!(
            run(&p, "r", SEATS, point(0.0)),
            Ok(Outcome::Holds),
            "{body}"
        );
    }
}

#[test]
fn reals_combine_and_unknowns_propagate() {
    let p = unchecked(concat!(
        "  target calm(seat) + 1 >= 0, calm(seat) * 2 >= 0, forall k: Kid. noise(k) > 0\n",
        "  target calm(seat) >= 6 or loudness(seat) <= 6, calm(seat) >= 6 and loudness(seat) <= 6\n",
        "  target calm(seat) >= 6 <=> loudness(seat) <= 6\n",
        "  target forall k: Kid. noise(k) > 1, forall k: Kid. calm(seat) >= 6\n",
        "  target exists a: Kid. score(a) = 9 or score(a) = 8, calm(seat) >= 6 or loudness(seat) >= 9\n",
    ));
    let parts: Vec<&Formula> = p
        .decls
        .iter()
        .filter_map(|d| {
            if let Decl::Target(t) = d {
                Some(t)
            } else {
                None
            }
        })
        .flatten()
        .collect();
    let ev = evaluator(&p);
    let f = fill(SEATS);
    let at = |k: usize| {
        ev.formula(parts[k], &f, &Party(point(6.0)))
            .unwrap_or_else(|e| panic!("{e:?}"))
    };
    let undecided = Truth::Unknown(Unknown::Undecided);
    assert_eq!(
        [at(1), at(2), at(3)],
        [Truth::True, Truth::True, Truth::True]
    );
    assert_eq!(
        [at(4), at(5), at(6)],
        [Truth::True, undecided.clone(), undecided]
    );
}

#[test]
fn bad_numbers_are_errors() {
    let p = unchecked("  rule r: forall a: Kid. score(a) >= 0\n  target calm(seat) <= 1e309\n");
    let r = run(
        &p,
        "r",
        "ana red, ben blue, cai red, dan blue\n  score = ana 1/0, ben 0, cai 1, dan 2",
        point(0.0),
    );
    assert!(
        matches!(&r, Err(EvalError(m)) if m.contains("`1/0` is not a number: division by zero")),
        "{r:?}"
    );
    let Some(Decl::Target(t)) = p.decls.last() else {
        panic!("{:?}", p.decls.last());
    };
    let huge = evaluator(&p).formula(&t[0], &fill(SEATS), &Party(point(0.0)));
    assert!(
        matches!(&huge, Err(EvalError(m)) if m.contains("not finite: infinite, NaN, too large")),
        "{huge:?}"
    );
}
