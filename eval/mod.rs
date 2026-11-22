//! Evaluates rules on given data & a fill, in Rust (D48): three-valued,
//! exact, deterministic (V1-V7). Verdicts come only from here and from
//! measures (root V6).

use crate::exact::{Interval, Rational};
use crate::syntax::ast::{Fill, Formula, Given, Name, Puzzle};

/// The spec node this module implements: its directory name.
pub const NODE: &str = "eval";

/// A value a term can take.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    /// An element of a sort.
    Elem(Name),
    /// An exact number.
    Num(Rational),
    /// A real, from a measure, as an enclosing interval.
    Real(Interval),
    /// A find or given function, passed whole to a measure.
    Func(Name),
}

/// Why a formula is neither true nor false.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unknown {
    /// A real lies too close to its bound to decide (V6).
    Undecided,
    /// The fill leaves this find empty where the formula needs it (V4).
    Unanswered(Name),
}

/// A formula's three-valued verdict (V6).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Truth {
    /// Holds.
    True,
    /// Fails.
    False,
    /// Neither, and why.
    Unknown(Unknown),
}

/// A rule's verdict.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// The rule holds for every binding.
    Holds,
    /// The first failing binding, in canonical element order (V3).
    Fails {
        /// Each leading `forall` variable and its element.
        binding: Vec<(Name, Name)>,
    },
    /// The rule needs a find the fill leaves empty (V4).
    Unanswered {
        /// That find.
        find: Name,
    },
}

/// What stops evaluation: never a verdict (V7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvalError(pub String);

/// Runs measures for `eval`, which runs none itself (D12).
pub trait Measures {
    /// `name(arg)`.
    fn value(&self, name: &Name, arg: &Value) -> Result<Value, String>;
}

/// For rules: refuses every measure call.
pub struct NoMeasures;

impl Measures for NoMeasures {
    fn value(&self, name: &Name, _arg: &Value) -> Result<Value, String> {
        Err(format!("`{}` is a measure; rules run none", name.0))
    }
}

/// Puzzles and their given data, indexed once (V5).
pub struct Evaluator {
    _seam: (),
}

impl Evaluator {
    /// From checked puzzles, top first, and their checked given data.
    pub fn new(puzzles: &[&Puzzle], given: &Given) -> Result<Self, EvalError> {
        let _ = (puzzles, given);
        todo!()
    }

    /// Rule `name` on `fill`.
    pub fn rule(
        &self,
        name: &Name,
        fill: &Fill,
        measures: &dyn Measures,
    ) -> Result<Outcome, EvalError> {
        let _ = (name, fill, measures);
        todo!()
    }

    /// A formula, such as a target component, on `fill`.
    pub fn formula(
        &self,
        f: &Formula,
        fill: &Fill,
        measures: &dyn Measures,
    ) -> Result<Truth, EvalError> {
        let _ = (f, fill, measures);
        todo!()
    }
}
