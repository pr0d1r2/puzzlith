//! Mapping checks (D10, D18, D20, D30, D40, D41, D46): what a lens keeps,
//! drops and adds, its direction, data forth and answers back, and hints.

pub mod compose;
pub mod deep;
pub use compose::compose;
pub use deep::{deep, deep_lines};

use crate::canon::{self, Renaming, Same};
use crate::syntax::ast::{
    Atom, Decl, Elements, Expr, Fill, Formula, Given, GivenLine, Map, MapLine, Name, Number,
    Puzzle, Refusal, Type,
};
use crate::syntax::{lex, parse_map};
use std::collections::{BTreeMap, BTreeSet};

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

/// Each mapped sort's element map, source element to target element.
fn element_maps(map: &Map, given: &Given) -> BTreeMap<Name, (Name, BTreeMap<Name, Name>)> {
    let elements: BTreeMap<&Name, &Vec<Name>> = given
        .lines
        .iter()
        .filter_map(|l| {
            if let GivenLine::Elements { sort, elements } = l {
                Some((sort, elements))
            } else {
                None
            }
        })
        .collect();
    map.lines
        .iter()
        .filter_map(|l| match l {
            MapLine::Sort {
                from,
                to,
                elements: Elements::Same,
            } => {
                let all = elements
                    .get(from)
                    .map(|e| e.iter().map(|x| (x.clone(), x.clone())).collect())
                    .unwrap_or_default();
                Some((from.clone(), (to.clone(), all)))
            }
            MapLine::Sort {
                from,
                to,
                elements: Elements::List(pairs),
            } => Some((from.clone(), (to.clone(), pairs.iter().cloned().collect()))),
            MapLine::Item { .. } | MapLine::Drops(_) | MapLine::Adds(_) => None,
        })
        .collect()
}

fn item_map(map: &Map) -> BTreeMap<Name, Name> {
    map.lines
        .iter()
        .filter_map(|l| {
            if let MapLine::Item { from, to, .. } = l {
                Some((from.clone(), to.clone()))
            } else {
                None
            }
        })
        .collect()
}

/// Source data in the target's names.
pub fn forth(map: &Map, src: &[&Puzzle], given: &Given) -> Result<Given, String> {
    let sorts = element_maps(map, given);
    let items = item_map(map);
    let arg_sorts: BTreeMap<&Name, Vec<Name>> = src
        .iter()
        .flat_map(|p| &p.decls)
        .filter_map(|d| match d {
            Decl::GivenRel { name, args } => Some((name, args.clone())),
            Decl::GivenFn { name, from, .. } => Some((name, vec![from.clone()])),
            _ => None,
        })
        .collect();
    let element = |sort: &Name, e: &Name| -> Result<Name, String> {
        sorts
            .get(sort)
            .and_then(|(_, m)| m.get(e))
            .cloned()
            .ok_or_else(|| {
                format!(
                    "`{e}` of `{sort}` is in the data but not in the map: add `{e} => <element>` to the `elements` of `sort {sort}`",
                    e = e.0,
                    sort = sort.0
                )
            })
    };
    let mut lines = Vec::new();
    for line in &given.lines {
        match line {
            GivenLine::Elements { sort, elements } => {
                let Some((to, _)) = sorts.get(sort) else {
                    continue;
                };
                let mut out: Vec<Name> = Vec::new();
                for e in elements {
                    let t = element(sort, e)?;
                    if !out.contains(&t) {
                        out.push(t);
                    }
                }
                lines.push(GivenLine::Elements {
                    sort: to.clone(),
                    elements: out,
                });
            }
            GivenLine::Facts { rel, tuples } => {
                let (Some(to), Some(argsorts)) = (items.get(rel), arg_sorts.get(rel)) else {
                    continue;
                };
                let mut out: Vec<Vec<Name>> = Vec::new();
                for t in tuples {
                    let mapped = t
                        .iter()
                        .zip(argsorts)
                        .map(|(e, s)| element(s, e))
                        .collect::<Result<Vec<_>, _>>()?;
                    if !out.contains(&mapped) {
                        out.push(mapped);
                    }
                }
                lines.push(GivenLine::Facts {
                    rel: to.clone(),
                    tuples: out,
                });
            }
            GivenLine::Values { func, pairs } => {
                let (Some(to), Some(argsorts)) = (items.get(func), arg_sorts.get(func)) else {
                    continue;
                };
                let from = argsorts.first().ok_or("a function without a domain")?;
                let mut out: Vec<(Name, Number)> = Vec::new();
                for (e, v) in pairs {
                    let t = element(from, e)?;
                    match out.iter().find(|(x, _)| *x == t) {
                        Some((_, w)) if w != v => {
                            return Err(format!("`{}` gets two values of `{}`", t.0, func.0));
                        }
                        Some(_) => {}
                        None => out.push((t, v.clone())),
                    }
                }
                lines.push(GivenLine::Values {
                    func: to.clone(),
                    pairs: out,
                });
            }
        }
    }
    Ok(Given {
        puzzle: map.to.clone(),
        lines,
    })
}

/// A target fill in the source's names, for the source's goal finds.
pub fn back(map: &Map, src: &[&Puzzle], given: &Given, fill: &Fill) -> Result<Fill, String> {
    let sorts = element_maps(map, given);
    let items = item_map(map);
    let given_elements: BTreeMap<&Name, &Vec<Name>> = given
        .lines
        .iter()
        .filter_map(|l| {
            if let GivenLine::Elements { sort, elements } = l {
                Some((sort, elements))
            } else {
                None
            }
        })
        .collect();
    let goals: Vec<&Name> = src
        .iter()
        .flat_map(|p| &p.decls)
        .filter_map(|d| {
            if let Decl::Goal { finds, .. } = d {
                Some(finds)
            } else {
                None
            }
        })
        .flatten()
        .collect();
    let mut finds = Vec::new();
    for d in src.iter().rev().flat_map(|p| &p.decls) {
        let Decl::Find { name, from, to } = d else {
            continue;
        };
        let Some(target) = items.get(name).filter(|_| goals.contains(&name)) else {
            continue;
        };
        let answer: BTreeMap<&Name, &Atom> = fill
            .finds
            .iter()
            .filter(|(f, _)| f == target)
            .flat_map(|(_, p)| p.iter().map(|(a, b)| (a, b)))
            .collect();
        let domain = sorts.get(from).map(|(_, m)| m);
        let inverse: Option<(&Name, BTreeMap<&Name, &Name>)> = match to {
            Type::Sort(b) => Some((
                b,
                sorts
                    .get(b)
                    .map(|(_, m)| m.iter().map(|(x, y)| (y, x)).collect())
                    .unwrap_or_default(),
            )),
            _ => None,
        };
        let mut pairs = Vec::new();
        for e in given_elements.get(from).copied().unwrap_or(&Vec::new()) {
            let Some(e2) = domain.and_then(|m| m.get(e)) else {
                continue;
            };
            let Some(v) = answer.get(e2) else { continue };
            let value = match (v, &inverse) {
                (Atom::Name(v), Some((b, inv))) => Atom::Name(
                    (*inv.get(v).ok_or_else(|| {
                        format!(
                            "the answer `{}` has no way back: no `{}` element maps to it",
                            v.0, b.0
                        )
                    })?)
                    .clone(),
                ),
                (v, _) => (*v).clone(),
            };
            pairs.push((e.clone(), value));
        }
        if !pairs.is_empty() {
            finds.push((name.clone(), pairs));
        }
    }
    Ok(Fill {
        puzzle: map.from.clone(),
        finds,
    })
}

/// What a failing part mentions that the map drops (V10).
pub fn hint(map: &Map, failing: &Formula, rule: Option<&Name>) -> Vec<Name> {
    let mut mentioned = BTreeSet::new();
    mentions(failing, &mut mentioned);
    if let Some(r) = rule {
        mentioned.insert(r.clone());
    }
    let drops: Vec<&Name> = map
        .lines
        .iter()
        .filter_map(|l| {
            if let MapLine::Drops(d) = l {
                Some(d)
            } else {
                None
            }
        })
        .flatten()
        .collect();
    drops
        .into_iter()
        .filter(|d| mentioned.contains(*d))
        .cloned()
        .collect()
}

fn mentions(f: &Formula, out: &mut BTreeSet<Name>) {
    match f {
        Formula::Forall(_, b) | Formula::Exists(_, b) | Formula::Not(b) => mentions(b, out),
        Formula::And(p) | Formula::Or(p) => p.iter().for_each(|x| mentions(x, out)),
        Formula::Implies(l, r) | Formula::Iff(l, r) => {
            mentions(l, out);
            mentions(r, out);
        }
        Formula::Rel(n, args) => {
            out.insert(n.clone());
            args.iter().for_each(|a| term_mentions(a, out));
        }
        Formula::Cmp(_, l, r) => {
            term_mentions(l, out);
            term_mentions(r, out);
        }
    }
}

fn term_mentions(e: &Expr, out: &mut BTreeSet<Name>) {
    match e {
        Expr::Var(n) => {
            out.insert(n.clone());
        }
        Expr::Num(_) => {}
        Expr::Apply(n, args) => {
            out.insert(n.clone());
            args.iter().for_each(|a| term_mentions(a, out));
        }
        Expr::Arith(_, l, r) => {
            term_mentions(l, out);
            term_mentions(r, out);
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
