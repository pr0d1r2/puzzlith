//! Measures (D12, D31-D39): the trait, a registry of implementations,
//! exactness that turns floats into intervals, ladder steps, cross checks
//! and the catalogue's exact measures.

use crate::eval::{self, Value};
use crate::exact::{ExactError, Rational};
use crate::syntax::ast::{Exactness, Fill, Given, Name, Puzzle};
use std::collections::BTreeMap;

/// The spec node this module implements: its directory name.
pub const NODE: &str = "measure";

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
    _impls: BTreeMap<Name, Box<dyn Measure>>,
}

impl Registry {
    /// Adds `m` as implementation `name`.
    pub fn register(&mut self, name: Name, m: Box<dyn Measure>) {
        let _ = (name, m);
        todo!()
    }

    /// Implementation `name`, if registered.
    pub fn get(&self, name: &Name) -> Option<&dyn Measure> {
        let _ = name;
        todo!()
    }
}

/// A registry bound to the puzzles' measure declarations and one fill, at
/// one ladder step: `eval`'s `Measures` callback.
pub struct Bound<'a> {
    _seam: std::marker::PhantomData<&'a ()>,
}

impl<'a> Bound<'a> {
    /// The measures `puzzles` declare, at ladder step `step` (0 first).
    pub fn new(registry: &'a Registry, puzzles: &[&Puzzle], ctx: Context<'a>, step: usize) -> Self {
        let _ = (registry, puzzles, ctx, step);
        todo!()
    }

    /// How many steps measure `name` has: its ladder's length, else 1.
    pub fn steps(&self, name: &Name) -> usize {
        let _ = name;
        todo!()
    }
}

impl eval::Measures for Bound<'_> {
    fn value(&self, name: &Name, arg: &Value) -> Result<Value, String> {
        let _ = (name, arg);
        todo!()
    }
}

/// Runs `m` twice on `args`: `exact` must give equal outputs, `within q`
/// outputs at most `q` apart (V2).
pub fn check_twice(
    m: &dyn Measure,
    ctx: &Context<'_>,
    args: &[Value],
    exactness: &Exactness,
) -> Result<(), String> {
    let _ = (m, ctx, args, exactness);
    todo!()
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
    let _ = (impls, ctx, args, exactness);
    todo!()
}

/// The largest difference between `outputs` and a `reference`, exactly.
pub fn worst_difference(outputs: &[Output], reference: &[Output]) -> Result<Rational, String> {
    let _ = (outputs, reference);
    todo!()
}

/// The largest per-group sum of given function `weight` when a find groups
/// the elements (the party's `table-noise`: loudest table). Exact.
pub struct GroupMax {
    /// The given function summed.
    pub weight: Name,
}

impl Measure for GroupMax {
    fn eval_batch(&self, ctx: &Context<'_>, args: &[Value]) -> Result<Vec<Output>, String> {
        let _ = (ctx, args);
        todo!()
    }
}

/// Tanimoto similarity of two 0/1 fingerprints, `c / (a + b - c)`, exact
/// (D32, V9).
pub fn tanimoto(a: &[i64], b: &[i64]) -> Result<Rational, ExactError> {
    let _ = (a, b);
    todo!()
}

/// Overlap over union of two closed integer intervals, exact.
pub fn interval_iou(a: (i64, i64), b: (i64, i64)) -> Result<Rational, ExactError> {
    let _ = (a, b);
    todo!()
}
