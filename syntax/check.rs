//! Checks a parse cannot make (T7): names declared before use, arities,
//! sorts, duplicates, reals kept out of rules (V4, V8), and given data
//! that is total and inside its sorts (V9).

use super::ast::*;
use super::lex::{self, Line};
use super::parse::{parse_fill, parse_given, parse_puzzle};
use super::print;
use std::collections::{BTreeMap, BTreeSet};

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
fn body_lines(file: &str, text: &str) -> Result<Vec<u32>, Refusal> {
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

/// Parses given data and checks it fits `puzzles`: the puzzle and, for an
/// extension, the puzzles below it.
pub fn check_given(puzzles: &[&Puzzle], file: &str, text: &str) -> Result<Given, Refusal> {
    let g = parse_given(file, text)?;
    let numbers = body_lines(file, text)?;
    let Some(top) = puzzles.first() else {
        return Err(lex::refuse(
            file,
            2,
            1,
            "no puzzle to check this data against",
        ));
    };
    if g.puzzle != top.name {
        return Err(lex::refuse(
            file,
            2,
            1,
            &format!("this data is for `{}`, not `{}`", g.puzzle.0, top.name.0),
        ));
    }
    let mut data = Data::new(puzzles);
    let lines: Vec<(&GivenLine, u32)> = g.lines.iter().zip(numbers).collect();
    let fail = |line: u32| move |reason: String| lex::refuse(file, line, 3, &reason);
    for &(l, line) in &lines {
        if let GivenLine::Elements { sort, elements } = l {
            data.elements(sort, elements).map_err(fail(line))?;
        }
    }
    for &(l, line) in &lines {
        match l {
            GivenLine::Elements { .. } => Ok(()),
            GivenLine::Facts { rel, tuples } => data.facts(rel, tuples),
            GivenLine::Values { func, pairs } => data.values(func, pairs),
        }
        .map_err(fail(line))?;
    }
    data.complete().map_err(fail(2))?;
    Ok(g)
}

/// Parses a fill and checks it fits `puzzles` and the data it answers:
/// a partial fill passes, its gaps left for the report to call unanswered.
pub fn check_fill(
    puzzles: &[&Puzzle],
    given: &Given,
    file: &str,
    text: &str,
) -> Result<Fill, Refusal> {
    let f = parse_fill(file, text)?;
    let numbers = body_lines(file, text)?;
    let Some(top) = puzzles.first() else {
        return Err(lex::refuse(
            file,
            2,
            1,
            "no puzzle to check this fill against",
        ));
    };
    if f.puzzle != top.name {
        return Err(lex::refuse(
            file,
            2,
            1,
            &format!("this fill is for `{}`, not `{}`", f.puzzle.0, top.name.0),
        ));
    }
    let finds: BTreeMap<&Name, (&Name, &Type)> = puzzles
        .iter()
        .flat_map(|p| &p.decls)
        .filter_map(|d| match d {
            Decl::Find { name, from, to } => Some((name, (from, to))),
            _ => None,
        })
        .collect();
    let sorts: BTreeMap<&Name, &Vec<Name>> = given
        .lines
        .iter()
        .filter_map(|l| match l {
            GivenLine::Elements { sort, elements } => Some((sort, elements)),
            _ => None,
        })
        .collect();
    let member = |e: &Name, sort: &Name| {
        if sorts.get(sort).is_some_and(|all| all.contains(e)) {
            Ok(())
        } else {
            Err(format!("`{}` is not an element of `{}`", e.0, sort.0))
        }
    };
    let mut seen = BTreeSet::new();
    for ((find, pairs), line) in f.finds.iter().zip(numbers) {
        let fail = |reason: String| lex::refuse(file, line, 3, &reason);
        let (from, to) = finds
            .get(find)
            .ok_or_else(|| fail(format!("`{}` is not a find of `{}`", find.0, top.name.0)))?;
        if !seen.insert(find) {
            return Err(fail(format!("`{}` listed twice", find.0)));
        }
        let mut done = BTreeSet::new();
        for (e, v) in pairs {
            member(e, from).map_err(fail)?;
            if !done.insert(e) {
                return Err(fail(format!("`{}` has two values in `{}`", e.0, find.0)));
            }
            value(find, to, e, v).map_err(fail)?;
            if let (Type::Sort(b), Atom::Name(v)) = (to, v) {
                member(v, b).map_err(fail)?;
            }
        }
    }
    Ok(f)
}

/// `v` has the kind `find`'s type `to` wants for element `e`.
fn value(find: &Name, to: &Type, e: &Name, v: &Atom) -> Result<(), String> {
    let into = |want: &str, got: String| {
        format!(
            "`{}` maps into `{}`: `{}` needs {want}, not {got}",
            find.0,
            print::ty(to),
            e.0
        )
    };
    match (to, v) {
        (Type::Sort(_), Atom::Name(_)) => Ok(()),
        (Type::Sort(_), Atom::Number(n)) => Err(into("an element", n.0.clone())),
        (_, Atom::Name(n)) => Err(into("a number", format!("`{}`", n.0))),
        (Type::Int, Atom::Number(n)) if !is_integer(&n.0) => Err(into("an integer", n.0.clone())),
        (_, Atom::Number(_)) => Ok(()),
    }
}

/// Integer text: digits, maybe after a minus.
fn is_integer(text: &str) -> bool {
    let digits = text.strip_prefix('-').unwrap_or(text);
    !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit())
}

/// The declarations given data must fit, and what has been listed so far.
struct Data {
    sorts: Vec<Name>,
    rels: BTreeMap<Name, Vec<Name>>,
    funcs: BTreeMap<Name, (Name, Type)>,
    elements: BTreeMap<Name, BTreeSet<Name>>,
    seen: BTreeSet<Name>,
}

impl Data {
    fn new(puzzles: &[&Puzzle]) -> Self {
        let mut d = Self {
            sorts: Vec::new(),
            rels: BTreeMap::new(),
            funcs: BTreeMap::new(),
            elements: BTreeMap::new(),
            seen: BTreeSet::new(),
        };
        for decl in puzzles.iter().rev().flat_map(|p| &p.decls) {
            match decl {
                Decl::Sort(s) => d.sorts.push(s.clone()),
                Decl::GivenRel { name, args } => {
                    d.rels.insert(name.clone(), args.clone());
                }
                Decl::GivenFn { name, from, to } => {
                    d.funcs.insert(name.clone(), (from.clone(), to.clone()));
                }
                _ => {}
            }
        }
        d
    }

    /// Marks `name` listed, refusing a second line for it.
    fn once(&mut self, name: &Name) -> Result<(), String> {
        if self.seen.insert(name.clone()) {
            Ok(())
        } else {
            Err(format!("`{}` listed twice", name.0))
        }
    }

    fn elements(&mut self, sort: &Name, elements: &[Name]) -> Result<(), String> {
        if !self.sorts.contains(sort) {
            return Err(format!("`{}` is not a declared sort", sort.0));
        }
        self.once(sort)?;
        let mut set = BTreeSet::new();
        for e in elements {
            if !set.insert(e.clone()) {
                return Err(format!("`{}` listed twice in `{}`", e.0, sort.0));
            }
        }
        self.elements.insert(sort.clone(), set);
        Ok(())
    }

    fn member(&self, e: &Name, sort: &Name) -> Result<(), String> {
        if self.elements.get(sort).is_some_and(|s| s.contains(e)) {
            Ok(())
        } else {
            Err(format!("`{}` is not an element of `{}`", e.0, sort.0))
        }
    }

    fn facts(&mut self, rel: &Name, tuples: &[Vec<Name>]) -> Result<(), String> {
        let Some(sorts) = self.rels.get(rel).cloned() else {
            return Err(format!("`{}` is not a given relation", rel.0));
        };
        self.once(rel)?;
        let mut seen = BTreeSet::new();
        for t in tuples {
            if t.len() != sorts.len() {
                return Err(format!("`{}` takes {} arguments", rel.0, sorts.len()));
            }
            t.iter()
                .zip(&sorts)
                .try_for_each(|(e, s)| self.member(e, s))?;
            if !seen.insert(t.clone()) {
                return Err(format!("`{}` fact listed twice", rel.0));
            }
        }
        Ok(())
    }

    fn values(&mut self, func: &Name, pairs: &[(Name, Number)]) -> Result<(), String> {
        let Some((from, to)) = self.funcs.get(func).cloned() else {
            return Err(format!("`{}` is not a given function", func.0));
        };
        self.once(func)?;
        let mut seen = BTreeSet::new();
        for (e, v) in pairs {
            self.member(e, &from)?;
            if !seen.insert(e.clone()) {
                return Err(format!("`{}` listed twice", e.0));
            }
            if to == Type::Int
                && !v
                    .0
                    .trim_start_matches('-')
                    .bytes()
                    .all(|b| b.is_ascii_digit())
            {
                return Err(format!("`{}` is not an integer", v.0));
            }
        }
        let all = self.elements.get(&from).cloned().unwrap_or_default();
        match all.iter().find(|e| !seen.contains(*e)) {
            Some(missing) => Err(format!("`{}` has no value for `{}`", func.0, missing.0)),
            None => Ok(()),
        }
    }

    /// Every sort has its elements line and every function its values.
    fn complete(&self) -> Result<(), String> {
        if let Some(s) = self.sorts.iter().find(|s| !self.seen.contains(*s)) {
            return Err(format!("`{}` has no elements line", s.0));
        }
        match self.funcs.keys().find(|f| !self.seen.contains(*f)) {
            Some(f) => Err(format!("`{}` has no values line", f.0)),
            None => Ok(()),
        }
    }
}
