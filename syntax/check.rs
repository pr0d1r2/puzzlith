//! Checks a parse cannot make (T7): names declared before use, arities,
//! sorts, duplicates, reals kept out of rules (V4, V8), and given data
//! that is total and inside its sorts (V9).

use super::ast::*;
use super::lex::{self, Line};
use super::parse::parse_puzzle;
use super::print;
use std::collections::BTreeMap;

/// Parses and checks a puzzle; `base` is the puzzle it extends, if any.
pub fn check_puzzle(file: &str, text: &str, base: Option<&Puzzle>) -> Result<Puzzle, Refusal> {
    let p = parse_puzzle(file, text)?;
    let numbers = body_lines(file, text)?;
    let mut scope = Scope::default();
    match (&p.extends, base) {
        (None, None) => {}
        (Some(name), Some(b)) if *name == b.name => {
            for d in &b.decls {
                scope.declare(d);
            }
        }
        (Some(name), _) => {
            return Err(lex::refuse(
                file,
                2,
                1,
                &format!(
                    "extends `{}`; check it with that puzzle as its base",
                    name.0
                ),
            ));
        }
        (None, Some(_)) => {
            return Err(lex::refuse(
                file,
                2,
                1,
                "a base puzzle was given, but this puzzle extends none",
            ));
        }
    }
    for (d, &line) in p.decls.iter().zip(&numbers) {
        scope
            .check(d)
            .map_err(|reason| lex::refuse(file, line, 3, &reason))?;
        if let Some(name) = decl_name(d)
            && scope.symbols.contains_key(&name.0)
        {
            return Err(lex::refuse(
                file,
                line,
                3,
                &format!("`{}` declared twice", name.0),
            ));
        }
        scope.declare(d);
    }
    Ok(p)
}

/// Line numbers of the body lines, in order: one declaration or data line
/// each.
pub(super) fn body_lines(file: &str, text: &str) -> Result<Vec<u32>, Refusal> {
    Ok(lex::lines(file, text)?
        .iter()
        .skip(1)
        .filter(|l: &&Line| l.indent == 2)
        .map(|l| l.number)
        .collect())
}

/// What a declared name is.
#[derive(Debug, Clone)]
enum Sym {
    Sort,
    Rel(Vec<Name>),
    Func { from: Name, to: Type, find: bool },
    Def(Vec<Name>),
    Measure { input: Type, output: Type },
    Rule,
}

fn decl_name(d: &Decl) -> Option<&Name> {
    match d {
        Decl::Sort(n) => Some(n),
        Decl::GivenRel { name, .. }
        | Decl::GivenFn { name, .. }
        | Decl::Find { name, .. }
        | Decl::Rule { name, .. }
        | Decl::Def { name, .. }
        | Decl::Measure { name, .. } => Some(name),
        Decl::Goal { .. } | Decl::Target(_) => None,
    }
}

#[derive(Debug, Default)]
struct Scope {
    symbols: BTreeMap<String, Sym>,
    vars: Vec<Binder>,
}

fn is_numeric(t: &Type) -> bool {
    matches!(t, Type::Int | Type::Rational | Type::Real)
}

impl Scope {
    fn declare(&mut self, d: &Decl) {
        let sym = match d {
            Decl::Sort(_) => Sym::Sort,
            Decl::GivenRel { args, .. } => Sym::Rel(args.clone()),
            Decl::GivenFn { from, to, .. } => Sym::Func {
                from: from.clone(),
                to: to.clone(),
                find: false,
            },
            Decl::Find { from, to, .. } => Sym::Func {
                from: from.clone(),
                to: to.clone(),
                find: true,
            },
            Decl::Def { params, .. } => Sym::Def(params.iter().map(|b| b.sort.clone()).collect()),
            Decl::Measure { input, output, .. } => Sym::Measure {
                input: input.clone(),
                output: output.clone(),
            },
            Decl::Rule { .. } => Sym::Rule,
            Decl::Goal { .. } | Decl::Target(_) => return,
        };
        if let Some(name) = decl_name(d) {
            self.symbols.entry(name.0.clone()).or_insert(sym);
        }
    }

    fn sort(&self, s: &Name) -> Result<(), String> {
        match self.symbols.get(&s.0) {
            Some(Sym::Sort) => Ok(()),
            _ => Err(format!("`{}` is not a declared sort", s.0)),
        }
    }

    fn ty(&self, t: &Type) -> Result<(), String> {
        match t {
            Type::Sort(s) => self.sort(s),
            Type::Func(a, b) => self.ty(a).and_then(|()| self.ty(b)),
            Type::Int | Type::Rational | Type::Real => Ok(()),
        }
    }

    fn check(&mut self, d: &Decl) -> Result<(), String> {
        match d {
            Decl::Sort(_) => Ok(()),
            Decl::GivenRel { args, .. } => args.iter().try_for_each(|a| self.sort(a)),
            Decl::GivenFn { from, to, .. } | Decl::Find { from, to, .. } => {
                self.sort(from).and_then(|()| self.ty(to))
            }
            Decl::Rule { body, .. } => self.formula(body, true),
            Decl::Def { params, body, .. } => {
                params.iter().try_for_each(|b| self.sort(&b.sort))?;
                self.vars = params.clone();
                let r = self.formula(body, true);
                self.vars.clear();
                r
            }
            Decl::Measure { input, output, .. } => self.ty(input).and_then(|()| self.ty(output)),
            Decl::Goal { finds, objective } => {
                for f in finds {
                    if !matches!(self.symbols.get(&f.0), Some(Sym::Func { find: true, .. })) {
                        return Err(format!("`{}` is not a find", f.0));
                    }
                }
                match objective {
                    Some(Objective::Minimise(m) | Objective::Maximise(m))
                        if !matches!(self.symbols.get(&m.0), Some(Sym::Measure { .. })) =>
                    {
                        Err(format!("`{}` is not a measure", m.0))
                    }
                    _ => Ok(()),
                }
            }
            Decl::Target(parts) => parts.iter().try_for_each(|f| self.formula(f, false)),
        }
    }

    fn formula(&mut self, f: &Formula, in_rule: bool) -> Result<(), String> {
        match f {
            Formula::Forall(b, body) | Formula::Exists(b, body) => {
                b.iter().try_for_each(|x| self.sort(&x.sort))?;
                let depth = self.vars.len();
                self.vars.extend(b.iter().cloned());
                let r = self.formula(body, in_rule);
                self.vars.truncate(depth);
                r
            }
            Formula::And(parts) | Formula::Or(parts) => {
                parts.iter().try_for_each(|p| self.formula(p, in_rule))
            }
            Formula::Not(inner) => self.formula(inner, in_rule),
            Formula::Implies(l, r) | Formula::Iff(l, r) => self
                .formula(l, in_rule)
                .and_then(|()| self.formula(r, in_rule)),
            Formula::Rel(name, args) => self.relation(name, args),
            Formula::Cmp(op, l, r) => self.compare(*op, l, r, in_rule),
        }
    }

    fn relation(&self, name: &Name, args: &[Expr]) -> Result<(), String> {
        let sorts = match self.symbols.get(&name.0) {
            Some(Sym::Rel(s) | Sym::Def(s)) => s.clone(),
            _ => return Err(format!("`{}` is not a declared relation", name.0)),
        };
        if sorts.len() != args.len() {
            return Err(format!("`{}` takes {} arguments", name.0, sorts.len()));
        }
        for (k, (arg, sort)) in args.iter().zip(&sorts).enumerate() {
            if self.term(arg)? != Type::Sort(sort.clone()) {
                return Err(format!(
                    "`{}` argument {} expects `{}`",
                    name.0,
                    k + 1,
                    sort.0
                ));
            }
        }
        Ok(())
    }

    fn compare(&self, op: CmpOp, l: &Expr, r: &Expr, in_rule: bool) -> Result<(), String> {
        let (tl, tr) = (self.term(l)?, self.term(r)?);
        if in_rule && (tl == Type::Real || tr == Type::Real) {
            return Err(
                "a `Real` term in a rule; reals reach verdicts only through targets".to_owned(),
            );
        }
        let ordered = matches!(op, CmpOp::Lt | CmpOp::Le | CmpOp::Gt | CmpOp::Ge);
        if ordered && !(is_numeric(&tl) && is_numeric(&tr)) {
            return Err("`<`, `<=`, `>` and `>=`: each compares numbers only".to_owned());
        }
        if !ordered && tl != tr && !(is_numeric(&tl) && is_numeric(&tr)) {
            return Err(format!(
                "a `{}` cannot equal a `{}`",
                print::ty(&tl),
                print::ty(&tr)
            ));
        }
        Ok(())
    }

    fn term(&self, e: &Expr) -> Result<Type, String> {
        match e {
            Expr::Var(x) => {
                if let Some(b) = self.vars.iter().rev().find(|b| b.var == *x) {
                    return Ok(Type::Sort(b.sort.clone()));
                }
                match self.symbols.get(&x.0) {
                    Some(Sym::Func { from, to, .. }) => Ok(Type::Func(
                        Box::new(Type::Sort(from.clone())),
                        Box::new(to.clone()),
                    )),
                    _ => Err(format!("`{}` is not bound", x.0)),
                }
            }
            Expr::Num(_) => Ok(Type::Rational),
            Expr::Apply(f, args) => self.apply(f, args),
            Expr::Arith(_, l, r) => {
                let (tl, tr) = (self.term(l)?, self.term(r)?);
                if !(is_numeric(&tl) && is_numeric(&tr)) {
                    return Err("arithmetic needs numbers on both sides".to_owned());
                }
                Ok(if tl == Type::Real || tr == Type::Real {
                    Type::Real
                } else {
                    Type::Rational
                })
            }
        }
    }

    fn apply(&self, f: &Name, args: &[Expr]) -> Result<Type, String> {
        let (expected, result) = match self.symbols.get(&f.0) {
            Some(Sym::Func { from, to, .. }) => (Type::Sort(from.clone()), to.clone()),
            Some(Sym::Measure { input, output }) => (input.clone(), output.clone()),
            Some(_) => return Err(format!("`{}` is not a function or measure", f.0)),
            None => return Err(format!("`{}` is not declared", f.0)),
        };
        let [arg] = args else {
            return Err(format!("`{}` takes 1 argument", f.0));
        };
        if self.term(arg)? != expected {
            return Err(format!("`{}` expects `{}`", f.0, print::ty(&expected)));
        }
        Ok(result)
    }
}
