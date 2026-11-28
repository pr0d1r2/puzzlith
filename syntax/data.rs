//! Given data and fills checked against their puzzle (T7, V9): elements
//! inside their sorts, facts and values total and listed once, fill values
//! of the type their find maps into.

use super::ast::*;
use super::check::body_lines;
use super::lex;
use super::parse::{parse_fill, parse_given};
use super::print;
use std::collections::{BTreeMap, BTreeSet};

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
pub(super) fn value(find: &Name, to: &Type, e: &Name, v: &Atom) -> Result<(), String> {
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
pub(super) fn is_integer(text: &str) -> bool {
    let digits = text.strip_prefix('-').unwrap_or(text);
    !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit())
}

/// The declarations given data must fit, and what has been listed so far.
pub(super) struct Data {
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
