//! A bounded search for a fill (D56): every candidate in one fixed order,
//! each checked by `eval`, so a `Found` fill holds every rule (V4, V5).

use crate::eval::{Evaluator, NoMeasures, Outcome};
use crate::syntax::ast::{Atom, Decl, Fill, Given, GivenLine, Name, Number, Puzzle, Type};

/// How far to search: the integers an `Int` or `Rational` find may take,
/// and how many candidates to check. Both explicit (D2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Search {
    /// Integer values `lo..=hi`.
    pub ints: (i64, i64),
    /// The most candidates to check.
    pub tries: u64,
}

/// What the search found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Filled {
    /// A fill every rule holds on, the `tried`-th candidate.
    Found {
        /// The fill.
        fill: Fill,
        /// Candidates checked, this one included.
        tried: u64,
    },
    /// Every candidate fails a rule.
    Exhausted {
        /// Candidates checked: all of them.
        tried: u64,
    },
    /// `tries` spent before the candidates ran out.
    Stopped {
        /// Candidates checked.
        tried: u64,
    },
}

/// The first fill, in the fixed candidate order, that every rule of
/// `puzzles` (top first) holds on over `given`.
pub fn find_fill(puzzles: &[&Puzzle], given: &Given, search: &Search) -> Result<Filled, String> {
    let top = puzzles.first().ok_or("no puzzle to fill")?;
    let ev = Evaluator::new(puzzles, given).map_err(|e| e.0)?;
    let mut finds = Vec::new();
    let mut slots = Vec::new();
    for d in puzzles.iter().flat_map(|p| &p.decls) {
        if let Decl::Find { name, from, to } = d {
            let values = domain(name, to, given, search.ints)?;
            for e in elements(from, given)? {
                slots.push((finds.len(), e.clone(), values.clone()));
            }
            finds.push(name.clone());
        }
    }
    let rules: Vec<&Name> = puzzles
        .iter()
        .flat_map(|p| &p.decls)
        .filter_map(|d| match d {
            Decl::Rule { name, .. } => Some(name),
            _ => None,
        })
        .collect();
    if slots.iter().any(|(_, _, values)| values.is_empty()) {
        return Ok(Filled::Exhausted { tried: 0 });
    }
    let mut digits = vec![0_usize; slots.len()];
    let mut tried = 0;
    loop {
        if tried == search.tries {
            return Ok(Filled::Stopped { tried });
        }
        tried += 1;
        let mut lines: Vec<(Name, Vec<(Name, Atom)>)> =
            finds.iter().map(|f| (f.clone(), Vec::new())).collect();
        for ((find, e, values), &k) in slots.iter().zip(&digits) {
            if let (Some((_, pairs)), Some(v)) = (lines.get_mut(*find), values.get(k)) {
                pairs.push((e.clone(), v.clone()));
            }
        }
        let fill = Fill {
            puzzle: top.name.clone(),
            finds: lines,
        };
        if holds(&ev, &rules, &fill)? {
            return Ok(Filled::Found { fill, tried });
        }
        if !advance(&mut digits, &slots) {
            return Ok(Filled::Exhausted { tried });
        }
    }
}

/// Every rule holds on `fill`.
fn holds(ev: &Evaluator, rules: &[&Name], fill: &Fill) -> Result<bool, String> {
    for name in rules {
        if ev.rule(name, fill, &NoMeasures).map_err(|e| e.0)? != Outcome::Holds {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Turns the odometer one step, last digit fastest; false once it wraps.
fn advance(digits: &mut [usize], slots: &[(usize, Name, Vec<Atom>)]) -> bool {
    for (d, (_, _, values)) in digits.iter_mut().zip(slots).rev() {
        *d += 1;
        if *d < values.len() {
            return true;
        }
        *d = 0;
    }
    false
}

/// A sort's elements, in given order.
fn elements<'g>(sort: &Name, given: &'g Given) -> Result<&'g [Name], String> {
    given
        .lines
        .iter()
        .find_map(|l| match l {
            GivenLine::Elements { sort: s, elements } if s == sort => Some(elements.as_slice()),
            _ => None,
        })
        .ok_or_else(|| format!("sort `{}` has no elements in the given", sort.0))
}

/// The values a find may take.
fn domain(
    find: &Name,
    to: &Type,
    given: &Given,
    (lo, hi): (i64, i64),
) -> Result<Vec<Atom>, String> {
    match to {
        Type::Sort(s) => Ok(elements(s, given)?
            .iter()
            .cloned()
            .map(Atom::Name)
            .collect()),
        Type::Int | Type::Rational => Ok((lo..=hi)
            .map(|i| Atom::Number(Number(i.to_string())))
            .collect()),
        Type::Real | Type::Func(..) => Err(format!(
            "find `{}` takes Real or a function; rules are exact (root V10)",
            find.0
        )),
    }
}
