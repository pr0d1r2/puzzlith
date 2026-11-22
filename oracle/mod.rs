//! A bounded, sampling oracle: the second method that confirms `canon`
//! (D37). Both formulas are evaluated on the same numbered models; a
//! difference is real, equality is only "on every model tried" (V1, V2).

use crate::exact::Rational;
use crate::syntax::ast::{ArithOp, Binder, CmpOp, Expr, Formula, Name};

pub mod fill;
pub use fill::{Filled, Search, find_fill};

/// The spec node this module implements: its directory name.
pub const NODE: &str = "oracle";

/// How far to look: sort sizes 1..=size, and how many models.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bound {
    /// The largest sort size.
    pub size: u64,
    /// How many models to try.
    pub models: u64,
}

/// What the oracle found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// No model tried tells them apart.
    Equal {
        /// How many models were tried.
        models: u64,
    },
    /// Model `model` gives them different truth values.
    Differ {
        /// The model number.
        model: u64,
        /// The first formula's value there.
        a: bool,
        /// The second's.
        b: bool,
    },
}

/// Whether `a` and `b` agree on every model within `bound`.
pub fn equivalent(a: &Formula, b: &Formula, bound: &Bound) -> Verdict {
    for model in 0..bound.models {
        let (va, vb) = (truth(a, model, bound), truth(b, model, bound));
        if va != vb {
            return Verdict::Differ {
                model,
                a: va,
                b: vb,
            };
        }
    }
    Verdict::Equal {
        models: bound.models,
    }
}

/// `f`'s truth value on model `model`.
pub fn truth(f: &Formula, model: u64, bound: &Bound) -> bool {
    Model {
        number: model,
        size: bound.size.max(1),
    }
    .formula(f, &mut Vec::new())
}

/// SplitMix64's finaliser: one well-mixed word from another.
fn mix(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

struct Model {
    number: u64,
    size: u64,
}

impl Model {
    /// A deterministic word for `tag` applied to `args` in this model.
    fn draw(&self, tag: &str, args: &[Rational]) -> u64 {
        let mut h = mix(self.number);
        for b in tag.bytes().chain(
            args.iter()
                .flat_map(|a| a.to_string().into_bytes().into_iter().chain([b';'])),
        ) {
            h = mix(h ^ u64::from(b));
        }
        h
    }

    /// A small integer, -2..=2.
    fn small(&self, tag: &str, args: &[Rational]) -> Rational {
        let k = i64::try_from(self.draw(tag, args) % 5).unwrap_or(0);
        Rational::from_integer(k - 2)
    }

    fn sort_size(&self, sort: &Name) -> u64 {
        1 + self.draw(&format!("sort {}", sort.0), &[]) % self.size
    }

    fn formula(&self, f: &Formula, vars: &mut Vec<(Name, Rational)>) -> bool {
        match f {
            Formula::Forall(b, body) => self.quantified(b, body, vars, true),
            Formula::Exists(b, body) => self.quantified(b, body, vars, false),
            Formula::And(p) => p.iter().all(|x| self.formula(x, vars)),
            Formula::Or(p) => p.iter().any(|x| self.formula(x, vars)),
            Formula::Not(x) => !self.formula(x, vars),
            Formula::Implies(l, r) => !self.formula(l, vars) || self.formula(r, vars),
            Formula::Iff(l, r) => self.formula(l, vars) == self.formula(r, vars),
            Formula::Rel(name, args) => {
                let values: Vec<Rational> = args.iter().map(|a| self.term(a, vars)).collect();
                self.draw(&format!("rel {}", name.0), &values) & 1 == 1
            }
            Formula::Cmp(op, l, r) => {
                let (l, r) = (self.term(l, vars), self.term(r, vars));
                match op {
                    CmpOp::Eq => l == r,
                    CmpOp::Ne => l != r,
                    CmpOp::Lt => l < r,
                    CmpOp::Le => l <= r,
                    CmpOp::Gt => l > r,
                    CmpOp::Ge => l >= r,
                }
            }
        }
    }

    /// Every binding of the binders, in order; `forall` needs all true,
    /// `exists` one.
    fn quantified(
        &self,
        b: &[Binder],
        body: &Formula,
        vars: &mut Vec<(Name, Rational)>,
        forall: bool,
    ) -> bool {
        let Some((first, rest)) = b.split_first() else {
            return self.formula(body, vars);
        };
        for k in 0..self.sort_size(&first.sort) {
            vars.push((
                first.var.clone(),
                Rational::from_integer(i64::try_from(k).unwrap_or(0)),
            ));
            let v = self.quantified(rest, body, vars, forall);
            vars.pop();
            if v != forall {
                return v;
            }
        }
        forall
    }

    /// Elements are their index in the sort; everything is a rational.
    fn term(&self, e: &Expr, vars: &[(Name, Rational)]) -> Rational {
        match e {
            Expr::Var(x) => match vars.iter().rev().find(|(v, _)| v == x) {
                Some((_, value)) => value.clone(),
                None => self.small(&format!("const {}", x.0), &[]),
            },
            Expr::Num(q) => Rational::parse(&q.0).unwrap_or_else(|_| Rational::from_integer(0)),
            Expr::Apply(f, args) => {
                let values: Vec<Rational> = args.iter().map(|a| self.term(a, vars)).collect();
                self.small(&format!("fn {}", f.0), &values)
            }
            Expr::Arith(op, l, r) => {
                let (l, r) = (self.term(l, vars), self.term(r, vars));
                match op {
                    ArithOp::Add => l.add(&r),
                    ArithOp::Sub => l.sub(&r),
                    ArithOp::Mul => l.mul(&r),
                    ArithOp::Div => l
                        .checked_div(&r)
                        .unwrap_or_else(|_| Rational::from_integer(0)),
                }
            }
        }
    }
}
