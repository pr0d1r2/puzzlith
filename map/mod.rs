//! Mapping checks (D10, D18, D20, D30, D40, D41, D46): what a lens keeps,
//! drops and adds, its direction, data forth and answers back, and hints.

pub mod compose;
pub mod deep;
pub mod hint;
pub mod travel;
pub use compose::compose;
pub use deep::{deep, deep_lines};

use crate::canon::{self, Renaming, Same};
use crate::syntax::ast::{
    Atom, Decl, Elements, Expr, Fill, Formula, Given, GivenLine, Map, MapLine, Name, Number,
    Puzzle, Refusal, Type,
};
use crate::syntax::{lex, parse_map};
use std::collections::{BTreeMap, BTreeSet};

pub use hint::hint;
use hint::mentions;
pub use travel::{back, forth};

/// The spec node this module implements: its directory name.
pub const NODE: &str = "map";

/// How a lens relates to its source (V7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// Drops no rule and adds none.
    Exact,
    /// Only drops rules: every source solution is a lens solution.
    Relaxation,
    /// Only adds rules: every lens solution that maps back solves the source.
    Restriction,
    /// Drops and adds rules.
    Mixed,
}

/// What a checked mapping keeps, drops and adds, by name (D13).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapReport {
    /// Source items mapped, in source order.
    pub keeps: Vec<Name>,
    /// Source items dropped, as the map lists them.
    pub drops: Vec<Name>,
    /// Target items added, as the map lists them.
    pub adds: Vec<Name>,
    /// Derived from dropped and added rules, never declared.
    pub direction: Direction,
}

/// Parses `text` and checks it maps `src` onto `dst`; each slice top first.
pub fn check(
    src: &[&Puzzle],
    dst: &[&Puzzle],
    file: &str,
    text: &str,
) -> Result<(Map, MapReport), Refusal> {
    let m = parse_map(file, text)?;
    let numbers: Vec<u32> = lex::lines(file, text)?
        .iter()
        .skip(1)
        .filter(|l| l.indent == 2)
        .map(|l| l.number)
        .collect();
    let header = |reason: String| lex::refuse(file, 2, 1, &reason);
    let (Some(s0), Some(d0)) = (src.first(), dst.first()) else {
        return Err(header("a map needs both puzzles".to_owned()));
    };
    if m.from != s0.name || m.to != d0.name {
        return Err(header(format!(
            "this maps `{}` to `{}`, not `{}` to `{}`",
            m.from.0, m.to.0, s0.name.0, d0.name.0
        )));
    }
    let mut c = Checker::new(src, dst, &s0.name, &d0.name);
    for (line, &number) in m.lines.iter().zip(&numbers) {
        c.line(line).map_err(|r| lex::refuse(file, number, 3, &r))?;
    }
    c.complete().map_err(header)?;
    for (line, &number) in m.lines.iter().zip(&numbers) {
        c.same_rule(line)
            .map_err(|r| lex::refuse(file, number, 3, &r))?;
    }
    let report = c.report();
    Ok((m, report))
}

/// A puzzle chain's named items, base first, with their kinds.
fn items<'a>(puzzles: &[&'a Puzzle]) -> Vec<(&'a Name, &'static str, &'a Decl)> {
    puzzles
        .iter()
        .rev()
        .flat_map(|p| &p.decls)
        .filter_map(|d| {
            let (name, kind) = match d {
                Decl::Sort(n) => (n, "sort"),
                Decl::GivenRel { name, .. } | Decl::GivenFn { name, .. } => (name, "given"),
                Decl::Find { name, .. } => (name, "find"),
                Decl::Rule { name, .. } => (name, "rule"),
                Decl::Def { name, .. } => (name, "def"),
                Decl::Measure { name, .. } => (name, "measure"),
                Decl::Goal { .. } | Decl::Target(_) => return None,
            };
            Some((name, kind, d))
        })
        .collect()
}

fn defs_of(puzzles: &[&Puzzle]) -> canon::Defs {
    puzzles.iter().rev().flat_map(|p| canon::defs(p)).collect()
}

struct Checker<'a> {
    src: Vec<(&'a Name, &'static str, &'a Decl)>,
    dst: Vec<(&'a Name, &'static str, &'a Decl)>,
    src_name: Name,
    dst_name: Name,
    src_defs: canon::Defs,
    dst_defs: canon::Defs,
    goals: Vec<Name>,
    /// What the source's targets mention; a target never travels (V7).
    targeted: BTreeSet<Name>,
    mapped: BTreeMap<Name, Name>,
    mapped_to: BTreeSet<Name>,
    elements: BTreeMap<Name, Elements>,
    drops: Vec<Name>,
    adds: Vec<Name>,
}

impl<'a> Checker<'a> {
    fn new(src: &[&'a Puzzle], dst: &[&'a Puzzle], src_name: &Name, dst_name: &Name) -> Self {
        let goals = src
            .iter()
            .flat_map(|p| &p.decls)
            .filter_map(|d| {
                if let Decl::Goal { finds, .. } = d {
                    Some(finds.clone())
                } else {
                    None
                }
            })
            .flatten()
            .collect();
        let mut targeted = BTreeSet::new();
        for d in src.iter().flat_map(|p| &p.decls) {
            if let Decl::Target(parts) = d {
                parts.iter().for_each(|f| mentions(f, &mut targeted));
            }
        }
        Self {
            src: items(src),
            dst: items(dst),
            src_name: src_name.clone(),
            dst_name: dst_name.clone(),
            src_defs: defs_of(src),
            dst_defs: defs_of(dst),
            goals,
            targeted,
            mapped: BTreeMap::new(),
            mapped_to: BTreeSet::new(),
            elements: BTreeMap::new(),
            drops: Vec::new(),
            adds: Vec::new(),
        }
    }

    fn kind(list: &[(&Name, &'static str, &Decl)], name: &Name) -> Option<&'static str> {
        list.iter().find(|(n, ..)| *n == name).map(|(_, k, _)| *k)
    }

    /// `name` must be a `kind` in `list`, the puzzle called `puzzle`.
    fn expect(
        list: &[(&Name, &'static str, &Decl)],
        puzzle: &Name,
        name: &Name,
        kind: &str,
    ) -> Result<(), String> {
        match Self::kind(list, name) {
            None => Err(format!("`{}` is not in `{}`", name.0, puzzle.0)),
            Some(k) if k == kind => Ok(()),
            Some(k) => Err(format!("`{}` is a {k}, not a {kind}", name.0)),
        }
    }

    fn map(&mut self, kind: &str, from: &Name, to: &Name) -> Result<(), String> {
        Self::expect(&self.src, &self.src_name, from, kind)?;
        Self::expect(&self.dst, &self.dst_name, to, kind)?;
        if self.mapped.insert(from.clone(), to.clone()).is_some() {
            return Err(format!("`{}` is mapped twice", from.0));
        }
        self.mapped_to.insert(to.clone());
        Ok(())
    }

    fn line(&mut self, line: &MapLine) -> Result<(), String> {
        match line {
            MapLine::Sort { from, to, elements } => {
                self.map("sort", from, to)?;
                if let Elements::List(pairs) = elements {
                    let mut seen = BTreeSet::new();
                    for (a, _) in pairs {
                        if !seen.insert(a) {
                            return Err(format!("`{}` is mapped twice", a.0));
                        }
                    }
                }
                self.elements.insert(from.clone(), elements.clone());
                Ok(())
            }
            MapLine::Item { kind, from, to } => self.map(&kind.0, from, to),
            MapLine::Drops(names) => {
                for n in names {
                    if Self::kind(&self.src, n).is_none() {
                        return Err(format!("`{}` is not in `{}`", n.0, self.src_name.0));
                    }
                }
                self.drops.extend(names.iter().cloned());
                Ok(())
            }
            MapLine::Adds(names) => {
                for n in names {
                    if Self::kind(&self.dst, n).is_none() {
                        return Err(format!("`{}` is not in `{}`", n.0, self.dst_name.0));
                    }
                }
                self.adds.extend(names.iter().cloned());
                Ok(())
            }
        }
    }

    /// Whether `sort`'s element map sends two elements to one.
    fn many_to_one(&self, sort: &Name) -> bool {
        match self.elements.get(sort) {
            Some(Elements::List(pairs)) => {
                let targets: BTreeSet<&Name> = pairs.iter().map(|(_, b)| b).collect();
                targets.len() < pairs.len()
            }
            _ => false,
        }
    }

    fn complete(&self) -> Result<(), String> {
        for goal in self.goals.iter().filter(|g| self.mapped.contains_key(*g)) {
            if let Some((
                _,
                _,
                Decl::Find {
                    to: Type::Sort(b), ..
                },
            )) = self.src.iter().find(|(n, ..)| *n == goal)
                && self.many_to_one(b)
            {
                return Err(format!(
                    "`{}` must map one-to-one: goal find `{}` comes back through it",
                    b.0, goal.0
                ));
            }
        }
        for (name, kind, _) in &self.src {
            let mapped = self.mapped.contains_key(*name);
            let dropped = self.drops.contains(name);
            if !mapped && !dropped {
                return Err(format!(
                    "`{}` is neither mapped nor dropped: map it, or list it in `drops`",
                    name.0
                ));
            }
            if mapped && dropped && *kind != "sort" {
                return Err(format!("`{}` is both mapped and dropped", name.0));
            }
            if *kind == "sort" && self.many_to_one(name) && !dropped {
                return Err(format!(
                    "`{}` maps elements many-to-one; list it in `drops` too",
                    name.0
                ));
            }
        }
        for (name, ..) in &self.dst {
            if !self.mapped_to.contains(*name) && !self.adds.contains(name) {
                return Err(format!(
                    "`{}` is neither mapped to nor added: map a source item to it, or list it in `adds`",
                    name.0
                ));
            }
        }
        Ok(())
    }

    fn renaming(&self) -> Renaming {
        Renaming(self.mapped.clone())
    }

    fn body<'b>(list: &'b [(&Name, &'static str, &'b Decl)], name: &Name) -> Option<&'b Formula> {
        list.iter().find_map(|(.., d)| match d {
            Decl::Rule { name: n, body } | Decl::Def { name: n, body, .. } if n == name => {
                Some(body)
            }
            _ => None,
        })
    }

    /// A mapped rule or def must be the same formula after renaming (V5).
    fn same_rule(&self, line: &MapLine) -> Result<(), String> {
        let MapLine::Item { kind, from, to } = line else {
            return Ok(());
        };
        if kind.0 != "rule" && kind.0 != "def" {
            return Ok(());
        }
        let pair = Self::body(&self.src, from).zip(Self::body(&self.dst, to));
        pair.map_or(Ok(()), |(a, b)| {
            match canon::same(a, &self.src_defs, b, &self.dst_defs, &self.renaming())
                .map_err(|e| e.0)?
            {
                Same::Same => Ok(()),
                Same::Differs { reason } => Err(format!(
                    "`{}` is not the same {} as `{}`: {reason}",
                    from.0, kind.0, to.0
                )),
            }
        })
    }

    fn report(&self) -> MapReport {
        let is_rule =
            |list: &[(&Name, &'static str, &Decl)], n: &Name| Self::kind(list, n) == Some("rule");
        // A dropped rule, or a dropped measure a target needs, lets more
        // fills through (V7).
        let dropped = self.drops.iter().any(|n| {
            is_rule(&self.src, n)
                || (Self::kind(&self.src, n) == Some("measure") && self.targeted.contains(n))
        });
        let added = self.adds.iter().any(|n| is_rule(&self.dst, n));
        let direction = match (dropped, added) {
            (false, false) => Direction::Exact,
            (true, false) => Direction::Relaxation,
            (false, true) => Direction::Restriction,
            (true, true) => Direction::Mixed,
        };
        MapReport {
            keeps: self
                .src
                .iter()
                .filter(|(n, ..)| self.mapped.contains_key(*n))
                .map(|(n, ..)| (*n).clone())
                .collect(),
            drops: self.drops.clone(),
            adds: self.adds.clone(),
            direction,
        }
    }
}

/// The names extension `b` adds to its base `a` (V8).
pub fn extension(b: &Puzzle, a: &Puzzle) -> Result<Vec<Name>, String> {
    if b.extends.as_ref() != Some(&a.name) {
        return Err(format!("`{}` does not extend `{}`", b.name.0, a.name.0));
    }
    let base: BTreeSet<&Name> = items(&[a]).into_iter().map(|(n, ..)| n).collect();
    let mut added = Vec::new();
    for (n, ..) in items(&[b]) {
        if base.contains(n) {
            return Err(format!("`{}` changes `{}` of its base", b.name.0, n.0));
        }
        added.push(n.clone());
    }
    Ok(added)
}
