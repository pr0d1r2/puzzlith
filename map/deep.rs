//! The deep check (D10, D56): each mapped rule, renamed by the map and its
//! defs expanded here, never by `canon`, against its image on the
//! oracle's numbered models.

use crate::oracle::{Bound, Verdict, equivalent};
use crate::syntax::ast::{Binder, Decl, Expr, Formula, Map, MapLine, Name, Puzzle};
use std::collections::BTreeMap;

/// A def's parameters and body.
type Defs = BTreeMap<Name, (Vec<Binder>, Formula)>;

/// Every mapped rule of `map` against its image, on the oracle's models.
pub fn deep(
    map: &Map,
    src: &[&Puzzle],
    dst: &[&Puzzle],
    bound: &Bound,
) -> Result<Vec<(Name, Name, Verdict)>, String> {
    let renaming: BTreeMap<Name, Name> = map
        .lines
        .iter()
        .filter_map(|l| match l {
            MapLine::Sort { from, to, .. } | MapLine::Item { from, to, .. } => {
                Some((from.clone(), to.clone()))
            }
            MapLine::Drops(_) | MapLine::Adds(_) => None,
        })
        .collect();
    let mut out = Vec::new();
    for line in &map.lines {
        let MapLine::Item { kind, from, to } = line else {
            continue;
        };
        if kind.0 != "rule" {
            continue;
        }
        let a = Expander::new(src).rule(from, &map.from)?;
        let b = Expander::new(dst).rule(to, &map.to)?;
        let a = rename(&a, &renaming, &mut Vec::new());
        out.push((from.clone(), to.clone(), equivalent(&a, &b, bound)));
    }
    Ok(out)
}

/// The cli's lines for `verdicts`; any `Differ` is a refusal naming its
/// model and both truth values.
pub fn deep_lines(verdicts: &[(Name, Name, Verdict)], bound: &Bound) -> Result<String, String> {
    let mut out = String::new();
    for (a, b, v) in verdicts {
        match v {
            Verdict::Equal { models } => out.push_str(&format!(
                "deep {} => {} equal {models} models size {}\n",
                a.0, b.0, bound.size
            )),
            Verdict::Differ {
                model,
                a: va,
                b: vb,
            } => {
                return Err(format!(
                    "deep `{}` => `{}`: on model {model} the source rule is {va}, its image {vb}",
                    a.0, b.0
                ));
            }
        }
    }
    Ok(out)
}

/// Expands defs in place; every variable a def binds gets a fresh name,
/// so no argument is captured.
struct Expander {
    defs: Defs,
    rules: BTreeMap<Name, Formula>,
    fresh: usize,
    expanding: Vec<Name>,
}

impl Expander {
    fn new(chain: &[&Puzzle]) -> Self {
        let (mut defs, mut rules) = (Defs::new(), BTreeMap::new());
        for d in chain.iter().flat_map(|p| &p.decls) {
            match d {
                Decl::Def { name, params, body } => {
                    defs.insert(name.clone(), (params.clone(), body.clone()));
                }
                Decl::Rule { name, body } => {
                    rules.insert(name.clone(), body.clone());
                }
                _ => {}
            }
        }
        Self {
            defs,
            rules,
            fresh: 0,
            expanding: Vec::new(),
        }
    }

    fn rule(&mut self, name: &Name, puzzle: &Name) -> Result<Formula, String> {
        let body = self
            .rules
            .get(name)
            .cloned()
            .ok_or_else(|| format!("rule `{}` has no body in `{}`", name.0, puzzle.0))?;
        self.formula(&body, &BTreeMap::new())
    }

    /// `f` with `env` substituted for its free variables and defs expanded.
    fn formula(&mut self, f: &Formula, env: &BTreeMap<Name, Expr>) -> Result<Formula, String> {
        Ok(match f {
            Formula::Forall(b, body) | Formula::Exists(b, body) => {
                let mut inner = env.clone();
                let binders = b
                    .iter()
                    .map(|x| {
                        self.fresh += 1;
                        let var = Name(format!("{}#{}", x.var.0, self.fresh));
                        inner.insert(x.var.clone(), Expr::Var(var.clone()));
                        Binder {
                            var,
                            sort: x.sort.clone(),
                        }
                    })
                    .collect();
                let body = Box::new(self.formula(body, &inner)?);
                match f {
                    Formula::Forall(..) => Formula::Forall(binders, body),
                    _ => Formula::Exists(binders, body),
                }
            }
            Formula::And(p) => Formula::And(self.all(p, env)?),
            Formula::Or(p) => Formula::Or(self.all(p, env)?),
            Formula::Not(x) => Formula::Not(Box::new(self.formula(x, env)?)),
            Formula::Implies(l, r) => Formula::Implies(
                Box::new(self.formula(l, env)?),
                Box::new(self.formula(r, env)?),
            ),
            Formula::Iff(l, r) => Formula::Iff(
                Box::new(self.formula(l, env)?),
                Box::new(self.formula(r, env)?),
            ),
            Formula::Cmp(op, l, r) => Formula::Cmp(*op, subst(l, env), subst(r, env)),
            Formula::Rel(name, args) => {
                let args: Vec<Expr> = args.iter().map(|a| subst(a, env)).collect();
                match self.defs.get(name).cloned() {
                    Some((params, body)) => {
                        if self.expanding.contains(name) {
                            return Err(format!("def `{}` is recursive", name.0));
                        }
                        let bind = params.iter().map(|p| p.var.clone()).zip(args).collect();
                        self.expanding.push(name.clone());
                        let out = self.formula(&body, &bind);
                        self.expanding.pop();
                        out?
                    }
                    None => Formula::Rel(name.clone(), args),
                }
            }
        })
    }

    fn all(&mut self, p: &[Formula], env: &BTreeMap<Name, Expr>) -> Result<Vec<Formula>, String> {
        p.iter().map(|x| self.formula(x, env)).collect()
    }
}

fn subst(e: &Expr, env: &BTreeMap<Name, Expr>) -> Expr {
    match e {
        Expr::Var(x) => env.get(x).cloned().unwrap_or_else(|| e.clone()),
        Expr::Apply(f, args) => {
            Expr::Apply(f.clone(), args.iter().map(|a| subst(a, env)).collect())
        }
        Expr::Num(_) => e.clone(),
        Expr::Arith(op, l, r) => Expr::Arith(*op, Box::new(subst(l, env)), Box::new(subst(r, env))),
    }
}

/// `n` in the target's names, itself when the map leaves it.
fn renamed(ren: &BTreeMap<Name, Name>, n: &Name) -> Name {
    ren.get(n).cloned().unwrap_or_else(|| n.clone())
}

/// `f` in the target's names; bound variables keep theirs.
fn rename(f: &Formula, ren: &BTreeMap<Name, Name>, bound: &mut Vec<Name>) -> Formula {
    let to = |n: &Name| renamed(ren, n);
    match f {
        Formula::Forall(b, body) | Formula::Exists(b, body) => {
            let binders: Vec<Binder> = b
                .iter()
                .map(|x| Binder {
                    var: x.var.clone(),
                    sort: to(&x.sort),
                })
                .collect();
            bound.extend(b.iter().map(|x| x.var.clone()));
            let body = Box::new(rename(body, ren, bound));
            bound.truncate(bound.len() - b.len());
            match f {
                Formula::Forall(..) => Formula::Forall(binders, body),
                _ => Formula::Exists(binders, body),
            }
        }
        Formula::And(p) => Formula::And(p.iter().map(|x| rename(x, ren, bound)).collect()),
        Formula::Or(p) => Formula::Or(p.iter().map(|x| rename(x, ren, bound)).collect()),
        Formula::Not(x) => Formula::Not(Box::new(rename(x, ren, bound))),
        Formula::Implies(l, r) => Formula::Implies(
            Box::new(rename(l, ren, bound)),
            Box::new(rename(r, ren, bound)),
        ),
        Formula::Iff(l, r) => Formula::Iff(
            Box::new(rename(l, ren, bound)),
            Box::new(rename(r, ren, bound)),
        ),
        Formula::Cmp(op, l, r) => Formula::Cmp(*op, term(l, ren, bound), term(r, ren, bound)),
        Formula::Rel(name, args) => {
            Formula::Rel(to(name), args.iter().map(|a| term(a, ren, bound)).collect())
        }
    }
}

fn term(e: &Expr, ren: &BTreeMap<Name, Name>, bound: &[Name]) -> Expr {
    let to = |n: &Name| renamed(ren, n);
    match e {
        Expr::Var(x) if bound.contains(x) => e.clone(),
        Expr::Var(x) => Expr::Var(to(x)),
        Expr::Apply(f, args) => {
            Expr::Apply(to(f), args.iter().map(|a| term(a, ren, bound)).collect())
        }
        Expr::Num(_) => e.clone(),
        Expr::Arith(op, l, r) => Expr::Arith(
            *op,
            Box::new(term(l, ren, bound)),
            Box::new(term(r, ren, bound)),
        ),
    }
}
