//! Mirror test for `eval/mod.rs`: the party puzzle on its fills (eval
//! V1-V7), through the public API (root V12).

use puzzle_notation::eval::{
    self, EvalError, Evaluator, Measures, NoMeasures, Outcome, Truth, Unknown, Value,
};
use puzzle_notation::exact::{Interval, Rational};
use puzzle_notation::syntax::ast::{Decl, Fill, Formula, Name, Puzzle};
use puzzle_notation::syntax::{check_given, check_puzzle, parse_fill};

#[test]
fn node_names_its_directory() {
    assert_eq!(eval::NODE, "eval");
}

fn fixture(name: &str) -> String {
    let path = format!("{}/tests/fixtures/party/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn n(s: &str) -> Name {
    Name(s.to_owned())
}

fn party(extra: &str) -> Puzzle {
    let text = format!("{}{extra}", fixture("party-tables.puz"));
    check_puzzle("party.puz", &text, None).unwrap_or_else(|r| panic!("{r:?}"))
}

fn evaluator(p: &Puzzle) -> Evaluator {
    let g = check_given(&[p], "party.given", &fixture("party.given"))
        .unwrap_or_else(|r| panic!("{r:?}"));
    Evaluator::new(&[p], &g).unwrap_or_else(|e| panic!("{e:?}"))
}

fn fill(seats: &str) -> Fill {
    parse_fill(
        "f",
        &format!("puzzle-notation 1\nfill party-tables\n  seat = {seats}\n"),
    )
    .unwrap_or_else(|r| panic!("{r:?}"))
}

fn rule(p: &Puzzle, name: &str, seats: &str) -> Outcome {
    evaluator(p)
        .rule(&n(name), &fill(seats), &NoMeasures)
        .unwrap_or_else(|e| panic!("{e:?}"))
}

#[test]
fn the_party_fill_keeps_quarrels_apart() {
    let p = party("");
    assert_eq!(
        rule(&p, "apart", "ana red, ben blue, cai red, dan blue"),
        Outcome::Holds
    );
    assert_eq!(
        rule(&p, "apart", "ana blue, ben red, cai blue, dan red"),
        Outcome::Holds
    );
}

#[test]
fn the_first_failing_binding_is_reported() {
    let p = party("");
    assert_eq!(
        rule(&p, "apart", "dan red, cai blue, ben red, ana red"),
        Outcome::Fails {
            binding: vec![(n("a"), n("ana")), (n("b"), n("ben"))]
        }
    );
}

#[test]
fn an_empty_gap_is_unanswered_not_failed() {
    let p = party("");
    assert_eq!(
        rule(&p, "apart", "ana red, ben blue, cai red"),
        Outcome::Unanswered { find: n("seat") }
    );
    assert_eq!(
        rule(&p, "apart", "ana red, ben red, cai blue"),
        Outcome::Fails {
            binding: vec![(n("a"), n("ana")), (n("b"), n("ben"))]
        }
    );
}

#[test]
fn numbers_defs_and_connectives() {
    let p = party(concat!(
        "  rule calm: forall a: Kid. noise(a) * 2 <= 8\n",
        "  rule loud: exists a: Kid. noise(a) = 4 and not noise(a) < 4\n",
        "  def Sep(x: Kid, y: Kid) := seat(x) != seat(y)\n",
        "  rule sep: forall a: Kid, b: Kid. Quarrel(a, b) <=> Quarrel(a, b) and Sep(a, b)\n",
        "  rule none: forall a: Kid. Quarrel(a, a) => noise(a) > 100\n",
        "  rule ratio: forall a: Kid. noise(a) / 4 <= 1 and noise(a) - 1/2 >= 1/2\n",
    ));
    let seats = "ana red, ben blue, cai red, dan blue";
    for r in ["calm", "loud", "sep", "none", "ratio"] {
        assert_eq!(rule(&p, r, seats), Outcome::Holds, "{r}");
    }
    assert!(matches!(
        rule(&p, "calm", "ana red, ben blue, cai red, dan red"),
        Outcome::Holds
    ));
}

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

/// `loudness` is the loudest table's noise sum; `calm` a fixed real.
struct Party(Interval);

impl Measures for Party {
    fn value(&self, name: &Name, arg: &Value) -> Result<Value, String> {
        match (name.0.as_str(), arg) {
            ("loudness", Value::Func(f)) if f.0 == "seat" => {
                Ok(Value::Num(Rational::from_integer(5)))
            }
            ("calm", _) => Ok(Value::Real(self.0)),
            _ => Err(format!("unknown measure {}", name.0)),
        }
    }
}

fn target(p: &Puzzle, k: usize, calm: Interval) -> Truth {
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
    evaluator(p)
        .formula(
            parts[k],
            &fill("ana red, ben blue, cai red, dan blue"),
            &Party(calm),
        )
        .unwrap_or_else(|e| panic!("{e:?}"))
}

#[test]
fn targets_run_measures_and_reals_may_be_undecided() {
    let p = party(
        "  measure calm: (Kid -> Table) -> Real within 0.1 by c\n  target calm(seat) >= 6, calm(seat) - 1 < 6\n",
    );
    let iv = |lo, hi| Interval::new(lo, hi).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(target(&p, 0, iv(5.0, 5.0)), Truth::True);
    assert_eq!(target(&p, 1, iv(6.5, 6.7)), Truth::True);
    assert_eq!(target(&p, 1, iv(5.0, 5.0)), Truth::False);
    assert_eq!(
        target(&p, 1, iv(5.9, 6.1)),
        Truth::Unknown(Unknown::Undecided)
    );
    assert_eq!(target(&p, 2, iv(7.5, 7.6)), Truth::False);
    assert_eq!(
        target(&p, 2, iv(6.9, 7.1)),
        Truth::Unknown(Unknown::Undecided)
    );
}

#[test]
fn rules_run_no_measures() {
    let p = party("  rule r: loudness(seat) <= 6\n");
    let r = evaluator(&p).rule(
        &n("r"),
        &fill("ana red, ben blue, cai red, dan blue"),
        &NoMeasures,
    );
    assert!(matches!(r, Err(EvalError(m)) if m.contains("rules run none")));
}
