//! Evaluates rules on given data & a fill, in Rust (D48): three-valued,
//! exact, deterministic (V1-V7). Verdicts come only from here and from
//! measures (root V6).

use crate::exact::{Interval, Rational, Side};
use crate::syntax::ast::{
    ArithOp, Atom, Binder, CmpOp, Decl, Expr, Fill, Formula, Given, GivenLine, Name, Number, Puzzle,
};
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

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
    elements: BTreeMap<Name, Vec<Name>>,
    facts: BTreeMap<Name, BTreeSet<Vec<Name>>>,
    funcs: BTreeMap<Name, BTreeMap<Name, Rational>>,
    rules: BTreeMap<Name, Formula>,
    defs: BTreeMap<Name, (Vec<Binder>, Formula)>,
    finds: BTreeSet<Name>,
    measures: BTreeSet<Name>,
}

/// A term's value, or the find it needs that the fill leaves empty.
type Term = Result<Value, Name>;

impl Evaluator {
    /// From checked puzzles, top first, and their checked given data.
    pub fn new(puzzles: &[&Puzzle], given: &Given) -> Result<Self, EvalError> {
        let mut ev = Self {
            elements: BTreeMap::new(),
            facts: BTreeMap::new(),
            funcs: BTreeMap::new(),
            rules: BTreeMap::new(),
            defs: BTreeMap::new(),
            finds: BTreeSet::new(),
            measures: BTreeSet::new(),
        };
        for d in puzzles.iter().flat_map(|p| &p.decls) {
            match d {
                Decl::Rule { name, body } => {
                    ev.rules.insert(name.clone(), body.clone());
                }
                Decl::Def { name, params, body } => {
                    ev.defs.insert(name.clone(), (params.clone(), body.clone()));
                }
                Decl::Find { name, .. } => {
                    ev.finds.insert(name.clone());
                }
                Decl::Measure { name, .. } => {
                    ev.measures.insert(name.clone());
                }
                _ => {}
            }
        }
        for line in &given.lines {
            match line {
                GivenLine::Elements { sort, elements } => {
                    let mut e = elements.clone();
                    e.sort();
                    ev.elements.insert(sort.clone(), e);
                }
                GivenLine::Facts { rel, tuples } => {
                    ev.facts
                        .insert(rel.clone(), tuples.iter().cloned().collect());
                }
                GivenLine::Values { func, pairs } => {
                    let mut values = BTreeMap::new();
                    for (e, v) in pairs {
                        values.insert(e.clone(), number(v)?);
                    }
                    ev.funcs.insert(func.clone(), values);
                }
            }
        }
        Ok(ev)
    }

    /// Rule `name` on `fill`: its leading `forall` bindings in canonical
    /// order, the first that fails reported (V3); an empty gap makes the
    /// rule unanswered only when no binding fails (V4).
    pub fn rule(
        &self,
        name: &Name,
        fill: &Fill,
        measures: &dyn Measures,
    ) -> Result<Outcome, EvalError> {
        let body = self
            .rules
            .get(name)
            .ok_or_else(|| EvalError(format!("no rule `{}`", name.0)))?;
        let mut binders = Vec::new();
        let mut inner = body;
        while let Formula::Forall(b, rest) = inner {
            binders.extend(b.iter().cloned());
            inner = rest;
        }
        let env = Env {
            ev: self,
            fill: index(fill),
            measures,
        };
        let mut unanswered = None;
        for binding in self.bindings(&binders) {
            match env.formula(inner, &binding)? {
                Truth::True => {}
                Truth::False => return Ok(Outcome::Fails { binding }),
                Truth::Unknown(Unknown::Unanswered(find)) => {
                    unanswered.get_or_insert(find);
                }
                Truth::Unknown(Unknown::Undecided) => {
                    return Err(EvalError(format!(
                        "rule `{}` is undecided; rules are exact",
                        name.0
                    )));
                }
            }
        }
        Ok(match unanswered {
            Some(find) => Outcome::Unanswered { find },
            None => Outcome::Holds,
        })
    }

    /// A formula, such as a target component, on `fill`.
    pub fn formula(
        &self,
        f: &Formula,
        fill: &Fill,
        measures: &dyn Measures,
    ) -> Result<Truth, EvalError> {
        Env {
            ev: self,
            fill: index(fill),
            measures,
        }
        .formula(f, &[])
    }

    /// Every binding of `binders`, in canonical element order.
    fn bindings(&self, binders: &[Binder]) -> Vec<Vec<(Name, Name)>> {
        let mut out = vec![Vec::new()];
        for b in binders {
            let elements = self
                .elements
                .get(&b.sort)
                .map(Vec::as_slice)
                .unwrap_or_default();
            out = out
                .into_iter()
                .flat_map(|prefix| {
                    elements.iter().map(move |e| {
                        let mut next = prefix.clone();
                        next.push((b.var.clone(), e.clone()));
                        next
                    })
                })
                .collect();
        }
        out
    }
}

fn number(n: &Number) -> Result<Rational, EvalError> {
    Rational::parse(&n.0).map_err(|e| EvalError(format!("`{}` is not a number: {e}", n.0)))
}

/// Each find's values, by element.
fn index(fill: &Fill) -> BTreeMap<Name, BTreeMap<Name, Atom>> {
    fill.finds
        .iter()
        .map(|(f, pairs)| (f.clone(), pairs.iter().cloned().collect()))
        .collect()
}

/// One evaluation: the data, a fill and the measures.
struct Env<'a> {
    ev: &'a Evaluator,
    fill: BTreeMap<Name, BTreeMap<Name, Atom>>,
    measures: &'a dyn Measures,
}

/// Kleene `and`: false wins, then the first unknown (V6). Every part is
/// evaluated first, so an error in any part surfaces whatever the others
/// say.
fn and(parts: Vec<Result<Truth, EvalError>>) -> Result<Truth, EvalError> {
    let parts: Vec<Truth> = parts.into_iter().collect::<Result<_, _>>()?;
    let mut unknown = None;
    for p in parts {
        match p {
            Truth::False => return Ok(Truth::False),
            Truth::Unknown(u) => {
                unknown.get_or_insert(u);
            }
            Truth::True => {}
        }
    }
    Ok(unknown.map_or(Truth::True, Truth::Unknown))
}

fn not(t: Truth) -> Truth {
    match t {
        Truth::True => Truth::False,
        Truth::False => Truth::True,
        u @ Truth::Unknown(_) => u,
    }
}

/// Kleene `or`, as `not (and (not ..))`.
fn or(parts: Vec<Result<Truth, EvalError>>) -> Result<Truth, EvalError> {
    and(parts.into_iter().map(|p| p.map(not)).collect()).map(not)
}

fn truth(b: bool) -> Truth {
    if b { Truth::True } else { Truth::False }
}

impl Env<'_> {
    fn formula(&self, f: &Formula, vars: &[(Name, Name)]) -> Result<Truth, EvalError> {
        match f {
            Formula::Forall(b, body) => and(self
                .ev
                .bindings(b)
                .into_iter()
                .map(|bind| self.formula(body, &extend(vars, bind)))
                .collect()),
            Formula::Exists(b, body) => or(self
                .ev
                .bindings(b)
                .into_iter()
                .map(|bind| self.formula(body, &extend(vars, bind)))
                .collect()),
            Formula::And(parts) => and(parts.iter().map(|p| self.formula(p, vars)).collect()),
            Formula::Or(parts) => or(parts.iter().map(|p| self.formula(p, vars)).collect()),
            Formula::Not(inner) => self.formula(inner, vars).map(not),
            Formula::Implies(l, r) => {
                or(vec![self.formula(l, vars).map(not), self.formula(r, vars)])
            }
            Formula::Iff(l, r) => {
                let (l, r) = (self.formula(l, vars)?, self.formula(r, vars)?);
                Ok(match (l, r) {
                    (Truth::Unknown(u), _) | (_, Truth::Unknown(u)) => Truth::Unknown(u),
                    (l, r) => truth(l == r),
                })
            }
            Formula::Rel(name, args) => self.relation(name, args, vars),
            Formula::Cmp(op, l, r) => {
                let (l, r) = match (self.term(l, vars)?, self.term(r, vars)?) {
                    (Err(find), _) | (_, Err(find)) => {
                        return Ok(Truth::Unknown(Unknown::Unanswered(find)));
                    }
                    (Ok(l), Ok(r)) => (l, r),
                };
                compare(*op, &l, &r)
            }
        }
    }

    fn relation(
        &self,
        name: &Name,
        args: &[Expr],
        vars: &[(Name, Name)],
    ) -> Result<Truth, EvalError> {
        let mut elements = Vec::new();
        for a in args {
            match self.term(a, vars)? {
                Ok(Value::Elem(e)) => elements.push(e),
                Ok(other) => {
                    return Err(EvalError(format!(
                        "`{}` takes elements, not {}",
                        name.0,
                        shown(&other)
                    )));
                }
                Err(find) => return Ok(Truth::Unknown(Unknown::Unanswered(find))),
            }
        }
        if let Some((params, body)) = self.ev.defs.get(name) {
            let bound: Vec<(Name, Name)> =
                params.iter().map(|p| p.var.clone()).zip(elements).collect();
            return self.formula(body, &bound);
        }
        let facts = self.ev.facts.get(name);
        Ok(truth(facts.is_some_and(|f| f.contains(&elements))))
    }

    fn term(&self, e: &Expr, vars: &[(Name, Name)]) -> Result<Term, EvalError> {
        match e {
            Expr::Var(x) => {
                if let Some((_, elem)) = vars.iter().rev().find(|(v, _)| v == x) {
                    return Ok(Ok(Value::Elem(elem.clone())));
                }
                Ok(Ok(Value::Func(x.clone())))
            }
            Expr::Num(n) => Ok(Ok(Value::Num(number(n)?))),
            Expr::Apply(f, args) => {
                let [arg] = args.as_slice() else {
                    return Err(EvalError(format!("`{}` takes one argument", f.0)));
                };
                match self.term(arg, vars)? {
                    Ok(v) => self.apply(f, &v),
                    missing => Ok(missing),
                }
            }
            Expr::Arith(op, l, r) => match (self.term(l, vars)?, self.term(r, vars)?) {
                (Err(find), _) | (_, Err(find)) => Ok(Err(find)),
                (Ok(l), Ok(r)) => arith(*op, &l, &r).map(Ok),
            },
        }
    }

    fn apply(&self, f: &Name, arg: &Value) -> Result<Term, EvalError> {
        if self.ev.measures.contains(f) {
            return self.measures.value(f, arg).map(Ok).map_err(EvalError);
        }
        let Value::Elem(e) = arg else {
            return Err(EvalError(format!("`{}` takes an element", f.0)));
        };
        if self.ev.finds.contains(f) {
            return Ok(match self.fill.get(f).and_then(|m| m.get(e)) {
                Some(Atom::Name(v)) => Ok(Value::Elem(v.clone())),
                Some(Atom::Number(v)) => Ok(Value::Num(number(v)?)),
                None => Err(f.clone()),
            });
        }
        match self.ev.funcs.get(f).and_then(|m| m.get(e)) {
            Some(v) => Ok(Ok(Value::Num(v.clone()))),
            None => Err(EvalError(format!("`{}` has no value for `{}`", f.0, e.0))),
        }
    }
}

fn extend(vars: &[(Name, Name)], more: Vec<(Name, Name)>) -> Vec<(Name, Name)> {
    let mut all = vars.to_vec();
    all.extend(more);
    all
}

/// A value as a message names it: `element `ana``, `number 3`.
fn shown(v: &Value) -> String {
    match v {
        Value::Elem(e) => format!("element `{}`", e.0),
        Value::Num(q) => format!("number {q}"),
        Value::Real(i) => format!("real [{}, {}]", i.lo(), i.hi()),
        Value::Func(f) => format!("function `{}`", f.0),
    }
}

/// A real, or a number as the interval enclosing it.
fn interval(v: &Value) -> Result<Interval, EvalError> {
    match v {
        Value::Real(i) => Ok(*i),
        Value::Num(q) => Interval::from_rational(q).map_err(|e| EvalError(format!("{q}: {e}"))),
        other => Err(EvalError(format!("{} is not a number", shown(other)))),
    }
}

fn arith(op: ArithOp, l: &Value, r: &Value) -> Result<Value, EvalError> {
    if let (Value::Num(a), Value::Num(b)) = (l, r) {
        return Ok(Value::Num(match op {
            ArithOp::Add => a.add(b),
            ArithOp::Sub => a.sub(b),
            ArithOp::Mul => a.mul(b),
            ArithOp::Div => a
                .checked_div(b)
                .map_err(|_| EvalError("division by zero".to_owned()))?,
        }));
    }
    let (a, b) = (interval(l)?, interval(r)?);
    Ok(Value::Real(match op {
        ArithOp::Add => a.add(&b),
        ArithOp::Sub => a.sub(&b),
        ArithOp::Mul => a.mul(&b),
        ArithOp::Div => return Err(EvalError("division of reals is not supported".to_owned())),
    }))
}

/// Exact comparison where both sides are exact; with a real, the sign of
/// the difference's interval decides, or the result is undecided (V6).
fn compare(op: CmpOp, l: &Value, r: &Value) -> Result<Truth, EvalError> {
    let order = match (l, r) {
        (Value::Elem(a), Value::Elem(b)) => match op {
            CmpOp::Eq => return Ok(truth(a == b)),
            CmpOp::Ne => return Ok(truth(a != b)),
            _ => return Err(EvalError("elements have no order".to_owned())),
        },
        (Value::Num(a), Value::Num(b)) => a.cmp(b),
        _ => match interval(l)?
            .sub(&interval(r)?)
            .side_of(&Rational::from_integer(0))
        {
            Side::Below => Ordering::Less,
            Side::Above => Ordering::Greater,
            Side::Straddles => return Ok(Truth::Unknown(Unknown::Undecided)),
        },
    };
    Ok(truth(match op {
        CmpOp::Eq => order == Ordering::Equal,
        CmpOp::Ne => order != Ordering::Equal,
        CmpOp::Lt => order == Ordering::Less,
        CmpOp::Le => order != Ordering::Greater,
        CmpOp::Gt => order == Ordering::Greater,
        CmpOp::Ge => order != Ordering::Less,
    }))
}
