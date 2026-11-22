//! Mirror test for `measure/mod.rs` (measure V2-V6, V9), through the
//! public API (root V12).

mod process;
mod witness;

use puzzle_notation::eval::{Evaluator, Truth, Unknown, Value};
use puzzle_notation::exact::{ExactError, Rational};
use puzzle_notation::measure::{
    self, Bound, Confirmation, Context, GroupMax, IntervalIou, Measure, Output, Registry, Tanimoto,
    check_twice, cross, interval_iou, tanimoto, worst_difference,
};
use puzzle_notation::syntax::ast::{Decl, Exactness, Fill, Formula, Given, Name, Number, Puzzle};
use puzzle_notation::syntax::{check_given, check_puzzle, parse_fill, parse_given};
use std::cell::Cell;

#[test]
fn node_names_its_directory() {
    assert_eq!(measure::NODE, "measure");
}

fn fixture(name: &str) -> String {
    let path = format!("{}/tests/fixtures/party/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn n(s: &str) -> Name {
    Name(s.to_owned())
}

fn q(s: &str) -> Rational {
    Rational::parse(s).unwrap_or_else(|e| panic!("{s}: {e:?}"))
}

fn party(extra: &str) -> (Puzzle, Given) {
    let p = check_puzzle(
        "p.puz",
        &format!("{}{extra}", fixture("party-tables.puz")),
        None,
    )
    .unwrap_or_else(|r| panic!("{r:?}"));
    let g = check_given(&[&p], "g", &fixture("party.given")).unwrap_or_else(|r| panic!("{r:?}"));
    (p, g)
}

fn fill(seats: &str) -> Fill {
    parse_fill(
        "f",
        &format!("puzzle-notation 1\nfill party-tables\n  seat = {seats}\n"),
    )
    .unwrap_or_else(|r| panic!("{r:?}"))
}

fn loudness(g: &Given, f: &Fill) -> Vec<Output> {
    let m = GroupMax { weight: n("noise") };
    m.eval_batch(&Context { given: g, fill: f }, &[Value::Func(n("seat"))])
        .unwrap_or_else(|e| panic!("{e}"))
}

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

/// Always `self.0`, as a float.
struct Fixed(f64);

impl Measure for Fixed {
    fn eval_batch(&self, _ctx: &Context<'_>, args: &[Value]) -> Result<Vec<Output>, String> {
        Ok(args.iter().map(|_| Output::Float(self.0)).collect())
    }
}

/// Always `self.0`, exactly.
struct Exactly(&'static str);

impl Measure for Exactly {
    fn eval_batch(&self, _ctx: &Context<'_>, args: &[Value]) -> Result<Vec<Output>, String> {
        Ok(args.iter().map(|_| Output::Exact(q(self.0))).collect())
    }
}

fn registry() -> Registry {
    let mut r = Registry::default();
    r.register(
        n("group-max-noise"),
        Box::new(GroupMax { weight: n("noise") }),
    );
    r.register(n("rough"), Box::new(Fixed(5.95)));
    r.register(n("f32"), Box::new(Fixed(5.95)));
    r.register(n("exact"), Box::new(Exactly("119/20")));
    r
}

fn targets(p: &Puzzle) -> Vec<Formula> {
    p.decls
        .iter()
        .filter_map(|d| {
            if let Decl::Target(t) = d {
                Some(t.clone())
            } else {
                None
            }
        })
        .flatten()
        .collect()
}

fn verdicts(extra: &str, step: usize) -> Vec<Truth> {
    let (p, g) = party(extra);
    let f = fill("ana red, ben blue, cai red, dan blue");
    let reg = registry();
    let bound = Bound::new(
        &reg,
        &[&p],
        Context {
            given: &g,
            fill: &f,
        },
        step,
    );
    let ev = Evaluator::new(&[&p], &g).unwrap_or_else(|e| panic!("{e:?}"));
    targets(&p)
        .iter()
        .map(|t| {
            ev.formula(t, &f, &bound)
                .unwrap_or_else(|e| panic!("{e:?}"))
        })
        .collect()
}

#[test]
fn exact_measures_decide_and_tolerances_widen() {
    let extra = "  measure calm: (Kid -> Table) -> Real within 0.1 by rough\n  target calm(seat) <= 6, calm(seat) <= 7\n";
    let undecided = Truth::Unknown(Unknown::Undecided);
    assert_eq!(
        verdicts(extra, 0),
        vec![Truth::True, undecided, Truth::True]
    );
}

#[test]
fn a_ladder_climbs_to_its_exact_step() {
    let extra = "  measure calm: (Kid -> Table) -> Real ladder (f32 within 0.1, exact) by rough\n  target calm(seat) <= 6\n";
    assert_eq!(verdicts(extra, 0)[1], Truth::Unknown(Unknown::Undecided));
    assert_eq!(verdicts(extra, 1)[1], Truth::True);
    let (p, g) = party(extra);
    let f = fill("ana red");
    let reg = registry();
    let bound = Bound::new(
        &reg,
        &[&p],
        Context {
            given: &g,
            fill: &f,
        },
        0,
    );
    assert_eq!(
        (bound.steps(&n("calm")), bound.steps(&n("loudness"))),
        (2, 1)
    );
    let v = puzzle_notation::eval::Measures::value(&bound, &n("calm"), &Value::Func(n("seat")));
    assert!(v.is_ok());
    let calls = bound.calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(
        (calls[0].measure.clone(), calls[0].output.clone()),
        (n("calm"), Output::Float(5.95))
    );
    assert_eq!(calls[0].within, Some(Number("0.1".to_owned())));
}

#[test]
fn unknown_implementations_are_errors() {
    let (p, g) = party("  measure calm: (Kid -> Table) -> Real within 0.1 by nowhere\n");
    let f = fill("ana red");
    let reg = registry();
    let bound = Bound::new(
        &reg,
        &[&p],
        Context {
            given: &g,
            fill: &f,
        },
        0,
    );
    let r = puzzle_notation::eval::Measures::value(&bound, &n("calm"), &Value::Func(n("seat")));
    assert!(r.is_err_and(|e| e.contains("nowhere")));
}

/// Returns a different float each call.
struct Drifting(Cell<f64>);

impl Measure for Drifting {
    fn eval_batch(&self, _ctx: &Context<'_>, args: &[Value]) -> Result<Vec<Output>, String> {
        let v = self.0.get();
        self.0.set(v + 0.01);
        Ok(args.iter().map(|_| Output::Float(v)).collect())
    }
}

#[test]
fn two_runs_must_agree_within_exactness() {
    let (_, g) = party("");
    let f = fill("ana red");
    let ctx = Context {
        given: &g,
        fill: &f,
    };
    let args = [Value::Func(n("seat"))];
    let within = |s: &str| Exactness::Within(Number(s.to_owned()));
    assert_eq!(
        check_twice(&Fixed(1.0), &ctx, &args, &Exactness::Exact),
        Ok(())
    );
    assert!(
        check_twice(&Drifting(Cell::new(1.0)), &ctx, &args, &Exactness::Exact)
            .is_err_and(|e| e.contains("exact"))
    );
    assert_eq!(
        check_twice(&Drifting(Cell::new(1.0)), &ctx, &args, &within("0.1")),
        Ok(())
    );
    assert!(check_twice(&Drifting(Cell::new(1.0)), &ctx, &args, &within("0.001")).is_err());
}

#[test]
fn implementations_confirm_or_refuse_never_vote() {
    let (_, g) = party("");
    let f = fill("ana red");
    let ctx = Context {
        given: &g,
        fill: &f,
    };
    let args = [Value::Func(n("seat"))];
    let within = Exactness::Within(Number("0.1".to_owned()));
    assert_eq!(
        cross(&[&Fixed(2.0)], &ctx, &args, &Exactness::Exact),
        Ok(Confirmation::Single)
    );
    assert_eq!(
        cross(
            &[&Fixed(2.0), &Exactly("2")],
            &ctx,
            &args,
            &Exactness::Exact
        ),
        Ok(Confirmation::Confirmed)
    );
    assert_eq!(
        cross(&[&Fixed(2.0), &Fixed(2.05)], &ctx, &args, &within),
        Ok(Confirmation::Confirmed)
    );
    let r = cross(&[&Fixed(2.0), &Fixed(3.0)], &ctx, &args, &within);
    assert!(r.is_err_and(|e| e.contains('2') && e.contains('3')));
}

#[test]
fn the_worst_difference_is_exact() {
    let d = worst_difference(
        &[Output::Float(0.5), Output::Exact(q("1/3"))],
        &[Output::Exact(q("1/2")), Output::Exact(q("1/2"))],
    );
    assert_eq!(d, Ok(q("1/6")));
    assert!(worst_difference(&[Output::Float(1.0)], &[]).is_err());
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

#[test]
fn edge_cases_are_errors_or_exact() {
    let (p, g) = party("  measure plain: (Kid -> Table) -> Real exact by rough\n");
    let f = fill("ana red");
    let ctx = Context {
        given: &g,
        fill: &f,
    };
    let reg = registry();
    let bound = Bound::new(&reg, &[&p], ctx, 0);
    let v = puzzle_notation::eval::Measures::value(&bound, &n("plain"), &Value::Func(n("seat")));
    assert_eq!(
        v,
        Ok(Value::Num(
            Rational::from_f64_exact(5.95).unwrap_or_else(|e| panic!("{e:?}"))
        ))
    );
    let args = [Value::Func(n("seat"))];
    let ladder = Exactness::Ladder(vec![]);
    assert!(
        check_twice(&Fixed(1.0), &ctx, &args, &ladder).is_err_and(|e| e.contains("ladder step"))
    );
    assert!(
        cross(&[], &ctx, &args, &Exactness::Exact).is_err_and(|e| e.contains("no implementation"))
    );
    let not_a_find = GroupMax { weight: n("noise") }.eval_batch(&ctx, &[Value::Num(q("1"))]);
    assert!(not_a_find.is_err_and(|e| e.contains("takes a find")));
}

#[test]
fn every_failure_says_what_failed() {
    let (p, g) = party(
        "  measure nan: (Kid -> Table) -> Real exact by nan\n  measure fuzzy: (Kid -> Table) -> Real within 0.1 by nan\n  measure wide: (Kid -> Table) -> Real within 1/0 by one\n",
    );
    let seats = fill("ana red, ben blue, cai red, dan blue");
    let ctx = Context {
        given: &g,
        fill: &seats,
    };
    let mut reg = registry();
    reg.register(n("nan"), Box::new(Fixed(f64::NAN)));
    reg.register(n("one"), Box::new(Fixed(1.0)));
    let bound = Bound::new(&reg, &[&p], ctx, 0);
    let value =
        |m: &str| puzzle_notation::eval::Measures::value(&bound, &n(m), &Value::Func(n("seat")));
    assert!(value("nowhere").is_err_and(|e| e.contains("not a declared measure")));
    assert!(value("nan").is_err_and(|e| e.contains("output NaN: not finite")));
    assert!(value("fuzzy").is_err_and(|e| e.contains("output NaN: not finite")));
    assert!(value("wide").is_err_and(|e| e.contains("tolerance `1/0`: division by zero")));
    let args = [Value::Func(n("seat"))];
    let bad = Exactness::Within(Number("1/0".to_owned()));
    assert!(
        check_twice(&Fixed(1.0), &ctx, &args, &bad)
            .is_err_and(|e| e.contains("tolerance `1/0`: division by zero"))
    );
    assert!(
        check_twice(&Fixed(f64::NAN), &ctx, &args, &Exactness::Exact)
            .is_err_and(|e| e.contains("output NaN: not finite"))
    );
    let loud = |weight: &str, f: &Fill| {
        GroupMax { weight: n(weight) }.eval_batch(&Context { given: &g, fill: f }, &args)
    };
    assert!(loud("height", &seats).is_err_and(|e| e.contains("no values for `height`")));
    let other = parse_fill(
        "f",
        "puzzle-notation 1\nfill party-tables\n  place = ana red\n",
    )
    .unwrap_or_else(|r| panic!("{r:?}"));
    assert!(loud("noise", &other).is_err_and(|e| e.contains("is not filled")));
    let stranger = fill("eve red");
    assert!(loud("noise", &stranger).is_err_and(|e| e.contains("`eve` has no `noise`")));
    let empty = Fill {
        puzzle: n("party-tables"),
        finds: vec![(n("seat"), vec![])],
    };
    assert!(loud("noise", &empty).is_err_and(|e| e.contains("groups nothing")));
    let mut odd = g.clone();
    if let Some(puzzle_notation::syntax::ast::GivenLine::Values { pairs, .. }) =
        odd.lines.get_mut(3)
    {
        pairs[0].1 = Number("x".to_owned());
    }
    let r = GroupMax { weight: n("noise") }.eval_batch(
        &Context {
            given: &odd,
            fill: &seats,
        },
        &args,
    );
    assert!(r.is_err_and(|e| e.contains("`noise` of `ana` is `x`: not a number")));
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
