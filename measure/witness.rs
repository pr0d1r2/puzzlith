//! Witnesses (D42, V7): an answer's evidence, decided by a checker far
//! simpler than whatever produced it.

use crate::eval::{Evaluator, NoMeasures, Outcome};
use crate::exact::Rational;
use crate::oracle::{Filled, Search, find_fill};
use crate::syntax::ast::{Decl, Fill, Given, Name, Puzzle, Type};
use crate::syntax::parse_fill;
use serde_json::Value as Json;
use std::collections::BTreeSet;

/// A witness, by kind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Witness {
    /// A fill that solves the puzzle.
    Assignment(Fill),
    /// "No solution": the oracle's odometer has exactly this many
    /// candidates and every one fails a rule.
    Exhausted(u64),
    /// Matched positions of two labelled structures.
    Alignment(Vec<(usize, usize)>),
}

impl Witness {
    /// The `witness` object of a measure's wire value.
    pub fn from_json(v: &Json) -> Result<Self, String> {
        if let Some(n) = v.get("exhausted") {
            return n
                .as_u64()
                .map(Self::Exhausted)
                .ok_or_else(|| format!("`exhausted` {n} is not a count"));
        }
        if let Some(text) = v.get("assignment").and_then(Json::as_str) {
            return parse_fill("witness", text)
                .map(Self::Assignment)
                .map_err(|r| format!("assignment: {}", r.reason));
        }
        let pairs = v
            .get("alignment")
            .and_then(Json::as_array)
            .ok_or_else(|| format!("{v} is no witness kind: assignment, exhausted, alignment"))?;
        pairs
            .iter()
            .map(|p| match p.as_array().map(Vec::as_slice) {
                Some([i, j]) => i.as_u64().zip(j.as_u64()),
                _ => None,
            })
            .map(|p| {
                p.and_then(|(i, j)| usize::try_from(i).ok().zip(usize::try_from(j).ok()))
                    .ok_or_else(|| format!("alignment {v}: a pair is two positions"))
            })
            .collect::<Result<_, _>>()
            .map(Self::Alignment)
    }
}

/// Every rule of `chain` holds on `fill` over `given`.
pub fn check_assignment(chain: &[&Puzzle], given: &Given, fill: &Fill) -> Result<(), String> {
    let ev = Evaluator::new(chain, given).map_err(|e| e.0)?;
    for d in chain.iter().flat_map(|p| &p.decls) {
        if let Decl::Rule { name, .. } = d {
            match ev.rule(name, fill, &NoMeasures).map_err(|e| e.0)? {
                Outcome::Holds => {}
                Outcome::Fails { .. } => return Err(format!("rule `{}` fails", name.0)),
                Outcome::Unanswered { find } => {
                    return Err(format!("rule `{}` waits on `{}`", name.0, find.0));
                }
            }
        }
    }
    Ok(())
}

/// Every find is finite and all `n` candidates fail a rule.
pub fn check_exhausted(chain: &[&Puzzle], given: &Given, n: u64) -> Result<(), String> {
    for d in chain.iter().flat_map(|p| &p.decls) {
        if let Decl::Find { name, to, .. } = d
            && !matches!(to, Type::Sort(_))
        {
            return Err(format!(
                "find `{}` is not finite: only finds into a sort have a whole odometer",
                name.0
            ));
        }
    }
    let search = Search {
        ints: (0, 0),
        tries: n,
    };
    match find_fill(chain, given, &search)? {
        Filled::Exhausted { tried } if tried == n => Ok(()),
        Filled::Exhausted { tried } => Err(format!("the odometer has {tried} candidates, not {n}")),
        Filled::Stopped { tried } => Err(format!("{tried} candidates are not all of them")),
        Filled::Found { tried, .. } => Err(format!("candidate {tried} solves it")),
    }
}

/// `pairs` align equal labels of `a` and `b` one to one, and their score
/// `k / (|a| + |b| - k)` is `claimed`.
pub fn check_alignment(
    a: &[Name],
    b: &[Name],
    pairs: &[(usize, usize)],
    claimed: &Rational,
) -> Result<(), String> {
    let (mut left, mut right) = (BTreeSet::new(), BTreeSet::new());
    for &(i, j) in pairs {
        let (Some(x), Some(y)) = (a.get(i), b.get(j)) else {
            return Err(format!("pair ({i}, {j}) is out of range"));
        };
        if x != y {
            return Err(format!("`{}` is aligned with `{}`", x.0, y.0));
        }
        if !left.insert(i) || !right.insert(j) {
            return Err(format!("pair ({i}, {j}) uses a position twice"));
        }
    }
    let int = |x: usize| Rational::from_integer(i64::try_from(x).unwrap_or(i64::MAX));
    let k = pairs.len();
    let union = a.len() + b.len() - k;
    let score = int(k).checked_div(&int(union)).unwrap_or_else(|_| int(0));
    if &score == claimed {
        Ok(())
    } else {
        Err(format!("the pairs score {score}, not {claimed}"))
    }
}
