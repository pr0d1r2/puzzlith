//! Canonical form of formulas and the same-formula check behind every
//! mapping (D10, D57): refuses on doubt, never accepts a difference (V1,
//! V2).

use crate::exact::Rational;
use crate::syntax::ast::{ArithOp, Binder, CmpOp, Decl, Expr, Formula, Name, Number, Puzzle};
use crate::syntax::print_formula;
use std::collections::BTreeMap;

/// The spec node this module implements: its directory name.
pub const NODE: &str = "canon";

/// A puzzle's defs by name: parameters and body.
pub type Defs = BTreeMap<Name, (Vec<Binder>, Formula)>;

/// Source name → target name; a name not listed stays as it is.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Renaming(pub BTreeMap<Name, Name>);

/// A formula in canonical form (V3): ordered, printable.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Canon(CF);

/// Why no canonical form exists: a recursive def, or a malformed number.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CanonError(pub String);

/// The verdict of `same`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Same {
    /// The same formula after renaming, up to canonical form.
    Same,
    /// Not shown the same; the reason holds both canonical forms.
    Differs {
        /// What differs.
        reason: String,
    },
}

/// Canonical formulas. Variant order is part of the form: it orders
/// operands deterministically (V4).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum CF {
    Rel(Name, Vec<CT>),
    Cmp(COp, CT, CT),
    Not(Box<CF>),
    And(Vec<CF>),
    Or(Vec<CF>),
    Iff(Box<CF>, Box<CF>),
    Forall(Vec<Name>, Box<CF>),
    Exists(Vec<Name>, Box<CF>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum COp {
    Eq,
    Ne,
    Lt,
    Le,
}

/// Canonical terms; a bound variable is its binding level, outermost 0.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum CT {
    Num(Rational),
    Bound(usize),
    Free(Name),
    Apply(Name, Vec<CT>),
    Add(Vec<CT>),
    Mul(Vec<CT>),
    Sub(Box<CT>, Box<CT>),
    Div(Box<CT>, Box<CT>),
}

/// The defs `p` declares.
pub fn defs(p: &Puzzle) -> Defs {
    p.decls
        .iter()
        .filter_map(|d| match d {
            Decl::Def { name, params, body } => {
                Some((name.clone(), (params.clone(), body.clone())))
            }
            _ => None,
        })
        .collect()
}

/// `f` in canonical form, its defs expanded and its names renamed.
pub fn canonical(f: &Formula, defs: &Defs, renaming: &Renaming) -> Result<Canon, CanonError> {
    let mut c = Converter {
        defs,
        renaming,
        scope: Vec::new(),
        level: 0,
        expanding: Vec::new(),
    };
    c.formula(f).map(Canon)
}

/// Whether `a`, renamed, is `b` up to canonical form; each side expands
/// its own defs.
pub fn same(
    a: &Formula,
    a_defs: &Defs,
    b: &Formula,
    b_defs: &Defs,
    renaming: &Renaming,
) -> Result<Same, CanonError> {
    let ca = canonical(a, a_defs, renaming)?;
    let cb = canonical(b, b_defs, &Renaming::default())?;
    Ok(if ca == cb {
        Same::Same
    } else {
        Same::Differs {
            reason: format!("`{ca}` against `{cb}`"),
        }
    })
}

/// What a name in scope stands for.
#[derive(Clone)]
enum Bind {
    Level(usize),
    Term(CT),
}

struct Converter<'a> {
    defs: &'a Defs,
    renaming: &'a Renaming,
    scope: Vec<(Name, Bind)>,
    level: usize,
    expanding: Vec<Name>,
}

impl Converter<'_> {
    fn rename(&self, n: &Name) -> Name {
        self.renaming.0.get(n).cloned().unwrap_or_else(|| n.clone())
    }

    fn quantifier(&mut self, b: &[Binder], body: &Formula, forall: bool) -> Result<CF, CanonError> {
        let mark = self.scope.len();
        let mut sorts = Vec::new();
        for x in b {
            self.scope.push((x.var.clone(), Bind::Level(self.level)));
            self.level += 1;
            sorts.push(self.rename(&x.sort));
        }
        let inner = self.formula(body);
        self.scope.truncate(mark);
        self.level -= b.len();
        let inner = inner?;
        Ok(match (forall, inner) {
            (true, CF::Forall(more, rest)) => CF::Forall([sorts, more].concat(), rest),
            (false, CF::Exists(more, rest)) => CF::Exists([sorts, more].concat(), rest),
            (true, inner) => CF::Forall(sorts, Box::new(inner)),
            (false, inner) => CF::Exists(sorts, Box::new(inner)),
        })
    }

    fn formula(&mut self, f: &Formula) -> Result<CF, CanonError> {
        Ok(match f {
            Formula::Forall(b, body) => self.quantifier(b, body, true)?,
            Formula::Exists(b, body) => self.quantifier(b, body, false)?,
            Formula::And(parts) => junction(true, self.all(parts)?),
            Formula::Or(parts) => junction(false, self.all(parts)?),
            Formula::Not(inner) => negate(self.formula(inner)?),
            Formula::Implies(l, r) => {
                let l = negate(self.formula(l)?);
                junction(false, vec![l, self.formula(r)?])
            }
            Formula::Iff(l, r) => {
                let mut pair = [self.formula(l)?, self.formula(r)?];
                pair.sort();
                let [a, b] = pair;
                CF::Iff(Box::new(a), Box::new(b))
            }
            Formula::Cmp(op, l, r) => {
                let (l, r) = (self.term(l)?, self.term(r)?);
                match op {
                    CmpOp::Eq => ordered(COp::Eq, l, r),
                    CmpOp::Ne => ordered(COp::Ne, l, r),
                    CmpOp::Lt => CF::Cmp(COp::Lt, l, r),
                    CmpOp::Le => CF::Cmp(COp::Le, l, r),
                    CmpOp::Gt => CF::Cmp(COp::Lt, r, l),
                    CmpOp::Ge => CF::Cmp(COp::Le, r, l),
                }
            }
            Formula::Rel(name, args) => {
                let args = args
                    .iter()
                    .map(|a| self.term(a))
                    .collect::<Result<Vec<_>, _>>()?;
                match self.defs.get(name) {
                    Some((params, body)) => self.expand(name, params, body, args)?,
                    None => CF::Rel(self.rename(name), args),
                }
            }
        })
    }

    fn all(&mut self, parts: &[Formula]) -> Result<Vec<CF>, CanonError> {
        parts.iter().map(|p| self.formula(p)).collect()
    }

    /// A def's body with its parameters bound to the call's arguments.
    fn expand(
        &mut self,
        name: &Name,
        params: &[Binder],
        body: &Formula,
        args: Vec<CT>,
    ) -> Result<CF, CanonError> {
        if self.expanding.contains(name) {
            return Err(CanonError(format!("def `{}` is recursive", name.0)));
        }
        let saved = std::mem::take(&mut self.scope);
        self.scope = params
            .iter()
            .map(|p| p.var.clone())
            .zip(args.into_iter().map(Bind::Term))
            .collect();
        self.expanding.push(name.clone());
        let out = self.formula(body);
        self.expanding.pop();
        self.scope = saved;
        out
    }

    fn term(&mut self, e: &Expr) -> Result<CT, CanonError> {
        Ok(match e {
            Expr::Var(x) => match self.scope.iter().rev().find(|(v, _)| v == x) {
                Some((_, Bind::Level(k))) => CT::Bound(*k),
                Some((_, Bind::Term(t))) => t.clone(),
                None => CT::Free(self.rename(x)),
            },
            Expr::Num(q) => CT::Num(
                Rational::parse(&q.0)
                    .map_err(|e| CanonError(format!("`{}` is not a number: {e}", q.0)))?,
            ),
            Expr::Apply(f, args) => {
                let args = args
                    .iter()
                    .map(|a| self.term(a))
                    .collect::<Result<Vec<_>, _>>()?;
                CT::Apply(self.rename(f), args)
            }
            Expr::Arith(op, l, r) => {
                let (l, r) = (self.term(l)?, self.term(r)?);
                arith(*op, l, r)
            }
        })
    }
}

/// `=` and `!=` with their operands ordered.
fn ordered(op: COp, l: CT, r: CT) -> CF {
    if l <= r {
        CF::Cmp(op, l, r)
    } else {
        CF::Cmp(op, r, l)
    }
}

fn negate(f: CF) -> CF {
    match f {
        CF::Not(inner) => *inner,
        other => CF::Not(Box::new(other)),
    }
}

/// `and` (`true`) or `or`: nested ones of the same kind flattened, parts
/// ordered and deduplicated, a single part standing alone.
fn junction(is_and: bool, parts: Vec<CF>) -> CF {
    let mut flat = Vec::new();
    for p in parts {
        match (is_and, p) {
            (true, CF::And(inner)) | (false, CF::Or(inner)) => flat.extend(inner),
            (_, other) => flat.push(other),
        }
    }
    flat.sort();
    flat.dedup();
    match (flat.len(), is_and) {
        (1, _) => flat.remove(0),
        (_, true) => CF::And(flat),
        (_, false) => CF::Or(flat),
    }
}

/// `+` and `*` flattened, ordered, their constants folded into one;
/// `-` and `/` folded when both sides are constants.
fn arith(op: ArithOp, l: CT, r: CT) -> CT {
    match op {
        ArithOp::Add => fold(true, vec![l, r]),
        ArithOp::Mul => fold(false, vec![l, r]),
        ArithOp::Sub => match (&l, &r) {
            (CT::Num(a), CT::Num(b)) => CT::Num(a.sub(b)),
            _ => CT::Sub(Box::new(l), Box::new(r)),
        },
        ArithOp::Div => match (&l, &r) {
            (CT::Num(a), CT::Num(b)) => a.checked_div(b).map_or_else(
                |_| CT::Div(Box::new(l.clone()), Box::new(r.clone())),
                CT::Num,
            ),
            _ => CT::Div(Box::new(l), Box::new(r)),
        },
    }
}

fn fold(is_add: bool, parts: Vec<CT>) -> CT {
    let unit = Rational::from_integer(i64::from(!is_add));
    let mut constant = unit.clone();
    let mut rest = Vec::new();
    for p in parts {
        match (is_add, p) {
            (true, CT::Add(inner)) | (false, CT::Mul(inner)) => {
                for q in inner {
                    match q {
                        CT::Num(c) => {
                            constant = if is_add {
                                constant.add(&c)
                            } else {
                                constant.mul(&c)
                            }
                        }
                        other => rest.push(other),
                    }
                }
            }
            (_, CT::Num(c)) => {
                constant = if is_add {
                    constant.add(&c)
                } else {
                    constant.mul(&c)
                }
            }
            (_, other) => rest.push(other),
        }
    }
    rest.sort();
    if constant != unit || rest.is_empty() {
        rest.insert(0, CT::Num(constant));
    }
    match rest.len() {
        1 => rest.remove(0),
        _ if is_add => CT::Add(rest),
        _ => CT::Mul(rest),
    }
}

impl Canon {
    /// Back to a formula, bound variables named `x0`, `x1`, .. by level.
    pub fn formula(&self) -> Formula {
        back(&self.0, 0)
    }
}

fn var(level: usize) -> Name {
    Name(format!("x{level}"))
}

fn back(f: &CF, level: usize) -> Formula {
    let quantified = |sorts: &[Name], body: &CF| {
        let binders = sorts
            .iter()
            .enumerate()
            .map(|(k, s)| Binder {
                var: var(level + k),
                sort: s.clone(),
            })
            .collect();
        (binders, Box::new(back(body, level + sorts.len())))
    };
    match f {
        CF::Forall(sorts, body) => {
            let (b, body) = quantified(sorts, body);
            Formula::Forall(b, body)
        }
        CF::Exists(sorts, body) => {
            let (b, body) = quantified(sorts, body);
            Formula::Exists(b, body)
        }
        CF::And(parts) => Formula::And(parts.iter().map(|p| back(p, level)).collect()),
        CF::Or(parts) => Formula::Or(parts.iter().map(|p| back(p, level)).collect()),
        CF::Not(inner) => Formula::Not(Box::new(back(inner, level))),
        CF::Iff(l, r) => Formula::Iff(Box::new(back(l, level)), Box::new(back(r, level))),
        CF::Cmp(op, l, r) => {
            let op = match op {
                COp::Eq => CmpOp::Eq,
                COp::Ne => CmpOp::Ne,
                COp::Lt => CmpOp::Lt,
                COp::Le => CmpOp::Le,
            };
            Formula::Cmp(op, term_back(l), term_back(r))
        }
        CF::Rel(name, args) => Formula::Rel(name.clone(), args.iter().map(term_back).collect()),
    }
}

fn term_back(t: &CT) -> Expr {
    // `fold` leaves at least two parts in a sum or product.
    let chain = |op: ArithOp, parts: &[CT]| {
        let terms = parts.iter().map(term_back);
        terms
            .reduce(|acc, e| Expr::Arith(op, Box::new(acc), Box::new(e)))
            .unwrap_or(Expr::Num(Number(String::new())))
    };
    match t {
        CT::Num(q) => Expr::Num(Number(q.to_string())),
        CT::Bound(k) => Expr::Var(var(*k)),
        CT::Free(n) => Expr::Var(n.clone()),
        CT::Apply(f, args) => Expr::Apply(f.clone(), args.iter().map(term_back).collect()),
        CT::Add(parts) => chain(ArithOp::Add, parts),
        CT::Mul(parts) => chain(ArithOp::Mul, parts),
        CT::Sub(l, r) => Expr::Arith(ArithOp::Sub, Box::new(term_back(l)), Box::new(term_back(r))),
        CT::Div(l, r) => Expr::Arith(ArithOp::Div, Box::new(term_back(l)), Box::new(term_back(r))),
    }
}

impl std::fmt::Display for Canon {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", print_formula(&self.formula()))
    }
}
