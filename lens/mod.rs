//! `split` and `gather` (D9, D13, D14, D47, D49, D53, D58): briefs out,
//! fills back, verdicts on the original, the report and its exit code.

pub mod impossible;
pub mod report;
pub mod share;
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

/// A fill names its puzzle, fills only its finds and stays in its brief
/// (V2).
fn check_fill(lens: &LensInput<'_>, fill: &Fill) -> Result<(), String> {
    let top = lens.puzzles.first().ok_or("a lens without a puzzle")?;
    if fill.puzzle != top.name {
        return Err(format!(
            "lens `{}`: the fill names `{}`, not `{}`",
            lens.name.0, fill.puzzle.0, top.name.0
        ));
    }
    let finds: BTreeMap<&Name, (&Name, &Type)> = lens
        .puzzles
        .iter()
        .flat_map(|p| &p.decls)
        .filter_map(|d| {
            if let Decl::Find { name, from, to } = d {
                Some((name, (from, to)))
            } else {
                None
            }
        })
        .collect();
    let sorts = elements(lens.brief);
    let member = |e: &Name, sort: &Name| -> Result<(), String> {
        if sorts.get(sort).is_some_and(|all| all.contains(e)) {
            Ok(())
        } else {
            Err(format!(
                "lens `{}`: `{}` is not an element of `{}`",
                lens.name.0, e.0, sort.0
            ))
        }
    };
    for (find, pairs) in &fill.finds {
        let (from, to) = finds.get(find).ok_or_else(|| {
            format!(
                "lens `{}`: `{}` is not a find of `{}`",
                lens.name.0, find.0, top.name.0
            )
        })?;
        for (e, v) in pairs {
            member(e, from)?;
            if let (Type::Sort(b), Atom::Name(v)) = (to, v) {
                member(v, b)?;
            }
        }
    }
    Ok(())
}

fn names(n: &[Name]) -> String {
    if n.is_empty() {
        return "none".to_owned();
    }
    let parts: Vec<&str> = n.iter().map(|x| x.0.as_str()).collect();
    parts.join(", ")
}

/// Every name a formula mentions: relations, functions, finds, measures.
fn formula_names(f: &Formula, out: &mut BTreeSet<Name>) {
    let term = |e: &Expr, out: &mut BTreeSet<Name>| expr_names(e, out);
    match f {
        Formula::Forall(_, b) | Formula::Exists(_, b) | Formula::Not(b) => formula_names(b, out),
        Formula::And(p) | Formula::Or(p) => p.iter().for_each(|x| formula_names(x, out)),
        Formula::Implies(l, r) | Formula::Iff(l, r) => {
            formula_names(l, out);
            formula_names(r, out);
        }
        Formula::Rel(n, args) => {
            out.insert(n.clone());
            args.iter().for_each(|a| term(a, out));
        }
        Formula::Cmp(_, l, r) => {
            term(l, out);
            term(r, out);
        }
    }
}

fn expr_names(e: &Expr, out: &mut BTreeSet<Name>) {
    match e {
        Expr::Num(_) => {}
        Expr::Var(n) => {
            out.insert(n.clone());
        }
        Expr::Apply(n, args) => {
            out.insert(n.clone());
            args.iter().for_each(|a| expr_names(a, out));
        }
        Expr::Arith(_, l, r) => {
            expr_names(l, out);
            expr_names(r, out);
        }
    }
}

fn shown(v: &Value) -> String {
    match v {
        Value::Elem(n) | Value::Func(n) => n.0.clone(),
        other => format!("{other:?}"),
    }
}

/// One lens: its fill checked and brought back, every rule and target
/// component of the original judged on it.
fn judge(
    original: &Original<'_>,
    ev: &Evaluator,
    lens: &LensInput<'_>,
    checked: &Name,
    values: &mut Vec<String>,
) -> Result<LensReport, String> {
    let chain = base_chain(original, lens.map)?;
    let empty = Fill {
        puzzle: lens.map.to.clone(),
        finds: Vec::new(),
    };
    let fill = lens.fill.unwrap_or(&empty);
    check_fill(lens, fill)?;
    let back = map::back(lens.map, &chain, original.given, fill)?;
    let concepts = concepts(original, lens.map)?;
    let mut hinted = lens.map.clone();
    hinted.lines.push(MapLine::Drops(concepts.clone()));
    let decls: Vec<&Decl> = original
        .puzzles
        .iter()
        .rev()
        .flat_map(|p| &p.decls)
        .collect();
    let domains = elements(original.given);
    let mut answered = Vec::new();
    for d in &decls {
        if let Decl::Goal { finds, .. } = d {
            for f in finds {
                let from = decls.iter().find_map(|d| {
                    if let Decl::Find { name, from, .. } = d {
                        (name == f).then_some(from)
                    } else {
                        None
                    }
                });
                let given: Vec<&Name> = back
                    .finds
                    .iter()
                    .filter(|(x, _)| x == f)
                    .flat_map(|(_, p)| p.iter().map(|(e, _)| e))
                    .collect();
                let missing: Vec<Name> = from
                    .and_then(|s| domains.get(s))
                    .into_iter()
                    .flat_map(|es| es.iter())
                    .filter(|e| !given.contains(e))
                    .cloned()
                    .collect();
                answered.push((f.clone(), missing));
            }
        }
    }
    let (mut lines, mut hints, mut grades) = (Vec::new(), Vec::new(), Vec::new());
    let (mut undecided, mut failed) = (false, false);
    let hint = |f: &Formula, rule: Option<&Name>, hints: &mut Vec<Name>| {
        for h in map::hint(&hinted, f, rule) {
            if !hints.contains(&h) {
                hints.push(h);
            }
        }
    };
    for d in &decls {
        let Decl::Rule { name, body } = d else {
            continue;
        };
        let (text, grade) = match ev.rule(name, &back, &NoMeasures).map_err(|e| e.0)? {
            Outcome::Holds => ("holds".to_owned(), 2),
            Outcome::Fails { binding } => {
                let b: Vec<String> = binding
                    .iter()
                    .map(|(v, e)| format!("{}={}", v.0, e.0))
                    .collect();
                hint(body, Some(name), &mut hints);
                (format!("fails {}", b.join(", ")), 0)
            }
            Outcome::Unanswered { find } => (format!("unanswered {}", find.0), 0),
        };
        failed |= grade == 0;
        grades.push(grade);
        lines.push(format!("rule {} {text}", name.0));
    }
    let measures: BTreeSet<&Name> = decls
        .iter()
        .filter_map(|d| {
            if let Decl::Measure { name, .. } = d {
                Some(name)
            } else {
                None
            }
        })
        .collect();
    let ctx = Context {
        given: original.given,
        fill: &back,
    };
    let missing: BTreeSet<Name> = answered
        .iter()
        .filter(|(_, m)| !m.is_empty())
        .map(|(f, _)| f.clone())
        .collect();
    for d in &decls {
        let Decl::Target(parts) = d else { continue };
        for part in parts {
            let mut named = BTreeSet::new();
            formula_names(part, &mut named);
            if let Some(gap) = named.intersection(&missing).next() {
                failed = true;
                grades.push(0);
                lines.push(format!(
                    "target {} unanswered {}",
                    print_formula(part),
                    gap.0
                ));
                continue;
            }
            let used: Vec<&Name> = named.iter().filter(|n| measures.contains(n)).collect();
            let steps = used
                .iter()
                .map(|m| Bound::new(original.registry, &original.puzzles, ctx, 0).steps(m))
                .max()
                .unwrap_or(1);
            let mut step = 0;
            let (truth, bound) = loop {
                let bound = Bound::new(original.registry, &original.puzzles, ctx, step);
                let truth = ev.formula(part, &back, &bound).map_err(|e| e.0)?;
                if truth != Truth::Unknown(Unknown::Undecided) || step + 1 >= steps {
                    break (truth, bound);
                }
                step += 1;
            };
            let within = bound.calls().iter().find_map(|c| c.within.clone());
            for c in bound.calls() {
                if let (Some(_), Output::Float(x)) = (&c.within, &c.output) {
                    values.push(format!(
                        "{} {}({}) {x}",
                        lens.name.0,
                        c.measure.0,
                        shown(&c.arg)
                    ));
                }
            }
            let (verdict, grade) = match truth {
                Truth::True => ("pass", 2),
                Truth::False => ("fail", 0),
                Truth::Unknown(Unknown::Undecided) => ("undecided", 1),
                Truth::Unknown(Unknown::Unanswered(_)) => ("unanswered", 0),
            };
            if grade == 0 {
                hint(part, None, &mut hints);
            }
            failed |= grade == 0;
            undecided |= grade == 1;
            grades.push(grade);
            let exactness =
                within.map_or_else(|| "exact".to_owned(), |q| format!("within {}", q.0));
            lines.push(format!(
                "target {} {verdict} {exactness} single step {}",
                print_formula(part),
                step + 1
            ));
        }
    }
    let resolved = !failed && !undecided && answered.iter().all(|(_, m)| m.is_empty());
    Ok(LensReport {
        name: lens.name.clone(),
        via: lens.via.clone(),
        checked: checked.clone(),
        direction: lens.report.direction,
        report: lens.report.clone(),
        concepts,
        answered,
        lines,
        hints,
        resolved,
        grades,
        undecided,
        failed,
        fill: back,
        refuted: impossible::impossible(lens)?
            .zip(lens.refuted)
            .map(|(i, n)| (n, i)),
    })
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
