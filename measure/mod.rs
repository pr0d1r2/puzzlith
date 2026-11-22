//! Measures (D12, D31-D39): the trait, a registry of implementations,
//! exactness that turns floats into intervals, ladder steps, cross checks
//! and the catalogue's exact measures.

use crate::eval::{self, Value};
use crate::exact::{ExactError, Interval, Rational, exact_dot};
use crate::syntax::ast::{Atom, Decl, Exactness, Fill, Given, GivenLine, Name, Number, Puzzle};
use num_bigint::BigInt;
use std::cell::RefCell;
use std::collections::BTreeMap;

/// The spec node this module implements: its directory name.
pub const NODE: &str = "measure";

pub mod process;
pub mod witness;

pub use process::{Priority, ProcessMeasure};
pub use witness::{Witness, check_alignment, check_assignment, check_exhausted};

/// One measured value, before its declared exactness applies.
#[derive(Debug, Clone, PartialEq)]
pub enum Output {
    /// An exact value.
    Exact(Rational),
    /// A float, trusted only within its declared tolerance.
    Float(f64),
}

/// What a measure may read: the given data and the fill.
#[derive(Clone, Copy)]
pub struct Context<'a> {
    /// The given data.
    pub given: &'a Given,
    /// The fill being measured.
    pub fill: &'a Fill,
}

/// A measure implementation, one batch per call (V3).
pub trait Measure {
    /// One output per argument, in order.
    fn eval_batch(&self, ctx: &Context<'_>, args: &[Value]) -> Result<Vec<Output>, String>;
}

/// Implementations by name.
#[derive(Default)]
pub struct Registry {
    impls: BTreeMap<Name, Box<dyn Measure>>,
}

impl Registry {
    /// Adds `m` as implementation `name`.
    pub fn register(&mut self, name: Name, m: Box<dyn Measure>) {
        self.impls.insert(name, m);
    }

    /// Implementation `name`, if registered.
    pub fn get(&self, name: &Name) -> Option<&dyn Measure> {
        self.impls.get(name).map(AsRef::as_ref)
    }
}

/// A registry bound to the puzzles' measure declarations and one fill, at
/// one ladder step: `eval`'s `Measures` callback.
pub struct Bound<'a> {
    registry: &'a Registry,
    decls: BTreeMap<Name, (Name, Exactness)>,
    ctx: Context<'a>,
    step: usize,
    log: RefCell<Vec<Call>>,
}

/// One measure call `Bound` served: the measure, its argument, its raw
/// output and the tolerance applied, kept for the report's raw values.
#[derive(Debug, Clone, PartialEq)]
pub struct Call {
    /// The measure.
    pub measure: Name,
    /// Its argument.
    pub arg: Value,
    /// Its output before exactness applied.
    pub output: Output,
    /// The tolerance applied, `None` when exact.
    pub within: Option<Number>,
}

impl<'a> Bound<'a> {
    /// The measures `puzzles` declare, at ladder step `step` (0 first).
    pub fn new(registry: &'a Registry, puzzles: &[&Puzzle], ctx: Context<'a>, step: usize) -> Self {
        let decls = puzzles
            .iter()
            .flat_map(|p| &p.decls)
            .filter_map(|d| match d {
                Decl::Measure {
                    name,
                    exactness,
                    by,
                    ..
                } => Some((name.clone(), (by.clone(), exactness.clone()))),
                _ => None,
            })
            .collect();
        Self {
            registry,
            decls,
            ctx,
            step,
            log: RefCell::new(Vec::new()),
        }
    }

    /// Every call served so far, in order.
    pub fn calls(&self) -> Vec<Call> {
        self.log.borrow().clone()
    }

    /// How many steps measure `name` has: its ladder's length, else 1.
    pub fn steps(&self, name: &Name) -> usize {
        match self.decls.get(name) {
            Some((_, Exactness::Ladder(steps))) => steps.len(),
            _ => 1,
        }
    }
}

impl eval::Measures for Bound<'_> {
    fn value(&self, name: &Name, arg: &Value) -> Result<Value, String> {
        let (by, exactness) = self
            .decls
            .get(name)
            .ok_or_else(|| format!("`{}` is not a declared measure", name.0))?;
        let (implementation, tolerance) = match exactness {
            Exactness::Exact => (by, None),
            Exactness::Within(q) => (by, Some(q)),
            Exactness::Ladder(steps) => {
                let step = steps
                    .get(self.step)
                    .or(steps.last())
                    .ok_or("an empty ladder")?;
                (&step.name, step.within.as_ref())
            }
        };
        let m = self
            .registry
            .get(implementation)
            .ok_or_else(|| format!("no implementation `{}`", implementation.0))?;
        let out = m.eval_batch(&self.ctx, std::slice::from_ref(arg))?;
        let first = out
            .into_iter()
            .next()
            .ok_or("a measure returned no value")?;
        self.log.borrow_mut().push(Call {
            measure: name.clone(),
            arg: arg.clone(),
            output: first.clone(),
            within: tolerance.cloned(),
        });
        value(first, tolerance)
    }
}

/// An output as `eval` sees it: exact as a number, a float within `q` as
/// the interval `[v - q, v + q]` (V4).
fn value(out: Output, tolerance: Option<&Number>) -> Result<Value, String> {
    match (out, tolerance) {
        (Output::Exact(r), _) => Ok(Value::Num(r)),
        (Output::Float(f), None) => exact(&Output::Float(f)).map(Value::Num),
        (Output::Float(f), Some(q)) => {
            let bad = |e: ExactError| format!("tolerance `{}`: {e}", q.0);
            let q = Interval::from_rational(&Rational::parse(&q.0).map_err(bad)?).map_err(bad)?;
            let spread = Interval::new(-q.hi(), q.hi()).map_err(bad)?;
            let at = Interval::new(f, f).map_err(|e| format!("output {f}: {e}"))?;
            Ok(Value::Real(at.add(&spread)))
        }
    }
}

/// The tolerance two outputs may differ by: 0 for `exact`.
fn tolerance(exactness: &Exactness) -> Result<Rational, String> {
    match exactness {
        Exactness::Exact => Ok(Rational::from_integer(0)),
        Exactness::Within(q) => {
            Rational::parse(&q.0).map_err(|e| format!("tolerance `{}`: {e}", q.0))
        }
        Exactness::Ladder(_) => Err("check each ladder step with its own tolerance".to_owned()),
    }
}

fn exact(o: &Output) -> Result<Rational, String> {
    match o {
        Output::Exact(r) => Ok(r.clone()),
        Output::Float(f) => Rational::from_f64_exact(*f).map_err(|e| format!("output {f}: {e}")),
    }
}

fn shown(outputs: &[Output]) -> String {
    let parts: Vec<String> = outputs
        .iter()
        .map(|o| exact(o).map_or_else(|e| e, |r| r.to_string()))
        .collect();
    parts.join(", ")
}

/// Runs `m` twice on `args`: `exact` must give equal outputs, `within q`
/// outputs at most `q` apart (V2).
pub fn check_twice(
    m: &dyn Measure,
    ctx: &Context<'_>,
    args: &[Value],
    exactness: &Exactness,
) -> Result<(), String> {
    let limit = tolerance(exactness)?;
    let (a, b) = (m.eval_batch(ctx, args)?, m.eval_batch(ctx, args)?);
    if worst_difference(&a, &b)? > limit {
        let kind = if matches!(exactness, Exactness::Exact) {
            "an `exact` measure"
        } else {
            "a measure"
        };
        return Err(format!("{kind} gave [{}] then [{}]", shown(&a), shown(&b)));
    }
    Ok(())
}

/// How a value is confirmed (V6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Confirmation {
    /// Only one implementation exists.
    Single,
    /// Every implementation agrees within the declared exactness.
    Confirmed,
}

/// Runs every implementation on `args`; refuses, with every value, when
/// two differ beyond the declared exactness (V6).
pub fn cross(
    impls: &[&dyn Measure],
    ctx: &Context<'_>,
    args: &[Value],
    exactness: &Exactness,
) -> Result<Confirmation, String> {
    let limit = tolerance(exactness)?;
    let runs = impls
        .iter()
        .map(|m| m.eval_batch(ctx, args))
        .collect::<Result<Vec<_>, _>>()?;
    let Some(first) = runs.first() else {
        return Err("no implementation to run".to_owned());
    };
    for other in runs.iter().skip(1) {
        if worst_difference(other, first)? > limit {
            let all: Vec<String> = runs.iter().map(|r| format!("[{}]", shown(r))).collect();
            return Err(format!("implementations disagree: {}", all.join(" vs ")));
        }
    }
    Ok(if runs.len() == 1 {
        Confirmation::Single
    } else {
        Confirmation::Confirmed
    })
}

/// The largest difference between `outputs` and a `reference`, exactly.
pub fn worst_difference(outputs: &[Output], reference: &[Output]) -> Result<Rational, String> {
    if outputs.len() != reference.len() {
        return Err(format!(
            "{} outputs against {} reference values",
            outputs.len(),
            reference.len()
        ));
    }
    let mut worst = Rational::from_integer(0);
    for (a, b) in outputs.iter().zip(reference) {
        let d = exact(a)?.sub(&exact(b)?);
        let d = if d < Rational::from_integer(0) {
            Rational::from_integer(0).sub(&d)
        } else {
            d
        };
        if d > worst {
            worst = d;
        }
    }
    Ok(worst)
}

/// The largest per-group sum of given function `weight` when a find groups
/// the elements (the party's `table-noise`: loudest table). Exact.
pub struct GroupMax {
    /// The given function summed.
    pub weight: Name,
}

impl Measure for GroupMax {
    fn eval_batch(&self, ctx: &Context<'_>, args: &[Value]) -> Result<Vec<Output>, String> {
        let weights: BTreeMap<&Name, Rational> = ctx
            .given
            .lines
            .iter()
            .find_map(|l| match l {
                GivenLine::Values { func, pairs } if *func == self.weight => Some(pairs),
                _ => None,
            })
            .ok_or_else(|| format!("no values for `{}`", self.weight.0))?
            .iter()
            .map(|(e, v)| {
                Rational::parse(&v.0)
                    .map(|r| (e, r))
                    .map_err(|x| format!("`{}` of `{}` is `{}`: {x}", self.weight.0, e.0, v.0))
            })
            .collect::<Result<_, _>>()?;
        args.iter()
            .map(|a| self.loudest(ctx, &weights, a))
            .collect()
    }
}

impl GroupMax {
    /// The largest group sum under the find `arg` names.
    fn loudest(
        &self,
        ctx: &Context<'_>,
        weights: &BTreeMap<&Name, Rational>,
        arg: &Value,
    ) -> Result<Output, String> {
        let (find, pairs) = filled(ctx, arg, "GroupMax")?;
        let mut sums: BTreeMap<&Atom, Rational> = BTreeMap::new();
        for (element, group) in pairs {
            let w = weights
                .get(element)
                .ok_or_else(|| format!("`{}` has no `{}`", element.0, self.weight.0))?;
            let total = sums
                .entry(group)
                .or_insert_with(|| Rational::from_integer(0));
            *total = total.add(w);
        }
        sums.into_values()
            .max()
            .map(Output::Exact)
            .ok_or_else(|| format!("`{}` groups nothing", find.0))
    }
}

/// A find's name and its filled pairs.
type Filled<'c> = (&'c Name, &'c [(Name, Atom)]);

/// The find `arg` names and its filled pairs.
fn filled<'c>(ctx: &Context<'c>, arg: &Value, who: &str) -> Result<Filled<'c>, String> {
    let Value::Func(find) = arg else {
        return Err(format!("`{who}` takes a find"));
    };
    ctx.fill
        .finds
        .iter()
        .find(|(f, _)| f == find)
        .map(|(f, p)| (f, p.as_slice()))
        .ok_or_else(|| format!("`{}` is not filled", find.0))
}

/// The least of `score` over the pairs of the find `arg`, `X -> X`.
fn least_pair(
    ctx: &Context<'_>,
    arg: &Value,
    who: &str,
    score: impl Fn(&Name, &Name) -> Result<Rational, String>,
) -> Result<Output, String> {
    let (find, pairs) = filled(ctx, arg, who)?;
    let mut least: Option<Rational> = None;
    for (x, y) in pairs {
        let Atom::Name(y) = y else {
            return Err(format!("`{}` maps `{}` to a number", find.0, x.0));
        };
        let s = score(x, y)?;
        least = Some(least.map_or(s.clone(), |l| l.min(s)));
    }
    least
        .map(Output::Exact)
        .ok_or_else(|| format!("`{}` pairs nothing", find.0))
}

/// The least Tanimoto similarity over the pairs of a find `X -> X`, each
/// element's fingerprint drawn from given relation `rel` (T9). Exact.
pub struct Tanimoto {
    /// The relation `rel(x, p)` whose second places fingerprint `x`.
    pub rel: Name,
}

impl Measure for Tanimoto {
    fn eval_batch(&self, ctx: &Context<'_>, args: &[Value]) -> Result<Vec<Output>, String> {
        let tuples = ctx
            .given
            .lines
            .iter()
            .find_map(|l| match l {
                GivenLine::Facts { rel, tuples } if *rel == self.rel => Some(tuples),
                _ => None,
            })
            .ok_or_else(|| format!("no facts for `{}`", self.rel.0))?;
        let places: Vec<&Name> = tuples
            .iter()
            .filter_map(|t| t.get(1))
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect();
        let fp = |x: &Name| -> Vec<i64> {
            places
                .iter()
                .map(|p| {
                    i64::from(
                        tuples
                            .iter()
                            .any(|t| t.first() == Some(x) && t.get(1) == Some(p)),
                    )
                })
                .collect()
        };
        args.iter()
            .map(|a| {
                least_pair(ctx, a, "Tanimoto", |x, y| {
                    tanimoto(&fp(x), &fp(y)).map_err(|_| {
                        format!("`{}` and `{}` have no `{}` facts", x.0, y.0, self.rel.0)
                    })
                })
            })
            .collect()
    }
}

/// The least interval IoU over the pairs of a find `X -> X`, each element's
/// interval `[start x, end x]` from two given integer functions (T9). Exact.
pub struct IntervalIou {
    /// The given function of each interval's start.
    pub start: Name,
    /// The given function of each interval's end.
    pub end: Name,
}

impl Measure for IntervalIou {
    fn eval_batch(&self, ctx: &Context<'_>, args: &[Value]) -> Result<Vec<Output>, String> {
        let (start, end) = (integers(ctx, &self.start)?, integers(ctx, &self.end)?);
        let span = |x: &Name| -> Result<(i64, i64), String> {
            let at = |m: &BTreeMap<&Name, i64>, f: &Name| {
                m.get(x)
                    .copied()
                    .ok_or_else(|| format!("`{}` has no `{}`", x.0, f.0))
            };
            Ok((at(&start, &self.start)?, at(&end, &self.end)?))
        };
        args.iter()
            .map(|a| {
                least_pair(ctx, a, "IntervalIou", |x, y| {
                    interval_iou(span(x)?, span(y)?)
                        .map_err(|e| format!("`{}` and `{}`: {e}", x.0, y.0))
                })
            })
            .collect()
    }
}

/// The integer values of given function `func`.
fn integers<'c>(ctx: &Context<'c>, func: &Name) -> Result<BTreeMap<&'c Name, i64>, String> {
    ctx.given
        .lines
        .iter()
        .find_map(|l| match l {
            GivenLine::Values { func: f, pairs } if f == func => Some(pairs),
            _ => None,
        })
        .ok_or_else(|| format!("no values for `{}`", func.0))?
        .iter()
        .map(|(e, v)| {
            v.0.parse::<i64>()
                .map(|i| (e, i))
                .map_err(|_| format!("`{}` {} is not an integer", func.0, v.0))
        })
        .collect()
}

/// Tanimoto similarity of two 0/1 fingerprints, `c / (a + b - c)`, exact
/// (D32, V9).
pub fn tanimoto(a: &[i64], b: &[i64]) -> Result<Rational, ExactError> {
    let c = exact_dot(a, b)?;
    let union = exact_dot(a, a)? + exact_dot(b, b)? - &c;
    Rational::new(c, union)
}

/// Overlap over union of two closed integer intervals, exact.
pub fn interval_iou(a: (i64, i64), b: (i64, i64)) -> Result<Rational, ExactError> {
    if a.0 > a.1 || b.0 > b.1 {
        return Err(ExactError::NotFinite);
    }
    let len = |x: (i64, i64)| BigInt::from(x.1) - BigInt::from(x.0);
    let overlap = (BigInt::from(a.1.min(b.1)) - BigInt::from(a.0.max(b.0))).max(BigInt::from(0));
    let union = len(a) + len(b) - &overlap;
    Rational::new(overlap, union)
}
