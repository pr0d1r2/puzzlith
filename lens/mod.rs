//! `split` and `gather` (D9, D13, D14, D47, D49, D53, D58): briefs out,
//! fills back, verdicts on the original, the report and its exit code.

pub mod impossible;
mod judge;
pub mod report;
pub mod share;
use judge::judge;
pub use report::{ReportFile, ReportLens, fmt_report, parse_report, print_report_file};
pub use share::check_shares;

use crate::eval::{Evaluator, NoMeasures, Outcome, Truth, Unknown, Value};
use crate::map::{self, Direction, MapReport};
use crate::measure::{Bound, Context, Output, Registry};
use crate::syntax::ast::{
    Atom, Decl, Expr, Fill, Formula, Given, GivenLine, Map, MapLine, Name, Puzzle, Type,
};
use crate::syntax::lex::VERSION_LINE;
use crate::syntax::print_formula;
use std::collections::{BTreeMap, BTreeSet};

/// The spec node this module implements: its directory name.
pub const NODE: &str = "lens";

/// The problem every lens is judged on.
pub struct Original<'a> {
    /// The checked puzzle chain, top first: an extension, then its base.
    pub puzzles: Vec<&'a Puzzle>,
    /// Its given data.
    pub given: &'a Given,
    /// Implementations of its measures.
    pub registry: &'a Registry,
}

/// One lens and what its session returned.
pub struct LensInput<'a> {
    /// The lens name.
    pub name: Name,
    /// Its mapping file, as the lens set wrote it.
    pub via: String,
    /// Its checked mapping.
    pub map: &'a Map,
    /// What the mapping keeps, drops and adds.
    pub report: &'a MapReport,
    /// The lens puzzle chain, top first.
    pub puzzles: Vec<&'a Puzzle>,
    /// The data its session was given.
    pub brief: &'a Given,
    /// The session's fill, if it returned one.
    pub fill: Option<&'a Fill>,
    /// The exhausted count of the session's `.none` claim, if it made one.
    pub refuted: Option<u64>,
}

/// What `gather` found, ready to print (D58).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    puzzle: Name,
    lenses: Vec<LensReport>,
    conflicts: Vec<String>,
    dominates: Vec<(Name, Name)>,
    values: Vec<String>,
    exit: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct LensReport {
    name: Name,
    via: String,
    checked: Name,
    direction: Direction,
    report: MapReport,
    concepts: Vec<Name>,
    /// Per goal find, the original's elements it leaves without a value.
    answered: Vec<(Name, Vec<Name>)>,
    lines: Vec<String>,
    hints: Vec<Name>,
    resolved: bool,
    grades: Vec<u8>,
    undecided: bool,
    failed: bool,
    fill: Fill,
    /// The checked `.none` count and whether it proves the original has
    /// no solution.
    refuted: Option<(u64, bool)>,
}

/// A lens's data, translated through its map.
pub fn brief(map: &Map, src: &[&Puzzle], given: &Given) -> Result<Given, String> {
    map::forth(map, src, given)
}

/// Maps every fill back and judges it on the original.
pub fn gather(original: &Original<'_>, lenses: &[LensInput<'_>]) -> Result<Report, String> {
    let top = original.puzzles.first().ok_or("no original puzzle")?;
    let ev = Evaluator::new(&original.puzzles, original.given).map_err(|e| e.0)?;
    let mut reports = Vec::new();
    let mut values = Vec::new();
    for lens in lenses {
        reports.push(judge(original, &ev, lens, &top.name, &mut values)?);
    }
    let conflicts = conflicts(original, &reports);
    let mut dominates = Vec::new();
    for a in &reports {
        for b in &reports {
            let ge = a.grades.len() == b.grades.len()
                && a.grades.iter().zip(&b.grades).all(|(x, y)| x >= y);
            if a.name != b.name && ge && a.grades != b.grades {
                dominates.push((a.name.clone(), b.name.clone()));
            }
        }
    }
    let proven = reports
        .iter()
        .find(|r| matches!(r.refuted, Some((_, true))));
    if let (Some(none), Some(solved)) = (proven, reports.iter().find(|r| r.resolved)) {
        return Err(format!(
            "contradiction: lens `{}` resolves the original, lens `{}` proves it has no solution",
            solved.name.0, none.name.0
        ));
    }
    let exit = if proven.is_some() {
        4
    } else if reports.iter().any(|r| r.resolved) {
        0
    } else if reports.iter().any(|r| r.undecided && !r.failed) {
        5
    } else {
        3
    };
    Ok(Report {
        puzzle: top.name.clone(),
        lenses: reports,
        conflicts,
        dominates,
        values,
        exit,
    })
}

/// The puzzle chain from the map's source down: what answers come back to.
fn base_chain<'a>(original: &Original<'a>, map: &Map) -> Result<Vec<&'a Puzzle>, String> {
    let at = original
        .puzzles
        .iter()
        .position(|p| p.name == map.from)
        .ok_or_else(|| {
            format!(
                "the map is from `{}`, which the original does not include",
                map.from.0
            )
        })?;
    Ok(original.puzzles.get(at..).unwrap_or_default().to_vec())
}

/// The names declared above the map's source: an extension's concepts.
fn concepts(original: &Original<'_>, map: &Map) -> Result<Vec<Name>, String> {
    let mut out = Vec::new();
    let above = original
        .puzzles
        .windows(2)
        .take_while(|w| w.first().is_some_and(|b| b.name != map.from));
    for (b, a) in above.filter_map(|w| w.first().zip(w.last())) {
        out.extend(map::extension(b, a)?);
    }
    Ok(out)
}

/// The elements of each sort in some given data.
fn elements(g: &Given) -> BTreeMap<&Name, &Vec<Name>> {
    g.lines
        .iter()
        .filter_map(|l| {
            if let GivenLine::Elements { sort, elements } = l {
                Some((sort, elements))
            } else {
                None
            }
        })
        .collect()
}

fn names(n: &[Name]) -> String {
    if n.is_empty() {
        return "none".to_owned();
    }
    let parts: Vec<&str> = n.iter().map(|x| x.0.as_str()).collect();
    parts.join(", ")
}

/// Gaps two lenses filled differently, each fill listed, none chosen (V7).
fn conflicts(original: &Original<'_>, reports: &[LensReport]) -> Vec<String> {
    let domains = elements(original.given);
    let mut out = Vec::new();
    let finds: Vec<(&Name, &Name)> = original
        .puzzles
        .iter()
        .rev()
        .flat_map(|p| &p.decls)
        .filter_map(|d| {
            if let Decl::Find { name, from, .. } = d {
                Some((name, from))
            } else {
                None
            }
        })
        .collect();
    for (find, from) in finds {
        for e in domains.get(from).copied().unwrap_or(&Vec::new()) {
            let answers: Vec<(&Name, &Atom)> = reports
                .iter()
                .filter_map(|r| {
                    r.fill
                        .finds
                        .iter()
                        .find(|(f, _)| f == find)
                        .and_then(|(_, p)| p.iter().find(|(x, _)| x == e))
                        .map(|(_, v)| (&r.name, v))
                })
                .collect();
            let distinct: BTreeSet<&Atom> = answers.iter().map(|(_, v)| *v).collect();
            if distinct.len() > 1 {
                let each: Vec<String> = answers
                    .iter()
                    .map(|(l, v)| format!("{} {}", l.0, v.text()))
                    .collect();
                out.push(format!("{}({}): {}", find.0, e.0, each.join(", ")));
            }
        }
    }
    out
}

fn direction(d: Direction) -> &'static str {
    match d {
        Direction::Exact => "exact",
        Direction::Relaxation => "relaxation",
        Direction::Restriction => "restriction",
        Direction::Mixed => "mixed",
    }
}

/// The report in the notation.
pub fn print_report(r: &Report) -> String {
    let mut out = format!("{VERSION_LINE}\nreport {}\n", r.puzzle.0);
    for l in &r.lenses {
        out.push_str(&format!(
            "  lens {}\n    via {}\n    checked {}\n    direction {}\n",
            l.name.0,
            l.via,
            l.checked.0,
            direction(l.direction)
        ));
        out.push_str(&format!(
            "    keeps {}\n    drops {}\n    adds {}\n",
            names(&l.report.keeps),
            names(&l.report.drops),
            names(&l.report.adds)
        ));
        if !l.concepts.is_empty() {
            out.push_str(&format!("    concepts dropped {}\n", names(&l.concepts)));
        }
        for (f, missing) in &l.answered {
            out.push_str(&match missing.as_slice() {
                [] => format!("    answered {}\n", f.0),
                _ => format!("    unanswered {} missing {}\n", f.0, first_ten(missing)),
            });
        }
        for line in &l.lines {
            out.push_str(&format!("    {line}\n"));
        }
        if !l.hints.is_empty() {
            out.push_str(&format!("    hint {}\n", names(&l.hints)));
        }
        if let Some((n, _)) = l.refuted {
            out.push_str(&format!("    no solution certified exhausted {n}\n"));
        }
        out.push_str(match (l.resolved, l.refuted) {
            (_, Some((_, true))) => "    impossible\n",
            (true, _) => "    resolved\n",
            _ => "    unresolved\n",
        });
    }
    let conflicts = if r.conflicts.is_empty() {
        "none".to_owned()
    } else {
        r.conflicts.join("; ")
    };
    out.push_str(&format!("  conflicts {conflicts}\n"));
    let dom: Vec<String> = r
        .dominates
        .iter()
        .map(|(a, b)| format!("{} over {}", a.0, b.0))
        .collect();
    out.push_str(&format!(
        "  dominates {}\n",
        if dom.is_empty() {
            "none".to_owned()
        } else {
            dom.join(", ")
        }
    ));
    out.push_str(&format!("  exit {}\n", r.exit));
    if !r.values.is_empty() {
        out.push_str("  values\n");
        for v in &r.values {
            out.push_str(&format!("    {v}\n"));
        }
    }
    out
}

/// The first ten of `names`, then how many more there are.
fn first_ten(names: &[Name]) -> String {
    let shown: Vec<&str> = names.iter().take(10).map(|n| n.0.as_str()).collect();
    match names.len().saturating_sub(10) {
        0 => shown.join(", "),
        more => format!("{} and {more} more", shown.join(", ")),
    }
}

/// The exit code `gather` ends with (root V8).
pub fn exit_code(r: &Report) -> u8 {
    r.exit
}
