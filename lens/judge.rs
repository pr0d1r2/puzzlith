//! One lens judged on the original: its fill checked against the brief,
//! sent back, then every rule and target of the original evaluated (V2, V3).

use super::*;

/// A fill names its puzzle, fills only its finds and stays in its brief
/// (V2).
pub(super) fn check_fill(lens: &LensInput<'_>, fill: &Fill) -> Result<(), String> {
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

/// Every name a formula mentions: relations, functions, finds, measures.
pub(super) fn formula_names(f: &Formula, out: &mut BTreeSet<Name>) {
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

pub(super) fn expr_names(e: &Expr, out: &mut BTreeSet<Name>) {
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

pub(super) fn shown(v: &Value) -> String {
    match v {
        Value::Elem(n) | Value::Func(n) => n.0.clone(),
        other => format!("{other:?}"),
    }
}

/// One lens: its fill checked and brought back, every rule and target
/// component of the original judged on it.
pub(super) fn judge(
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
            let mut at: Vec<String> = Vec::new();
            for c in bound.calls() {
                if let Output::Exact(q) = &c.output {
                    let one = format!("{}({}) = {q}", c.measure.0, shown(&c.arg));
                    if !at.contains(&one) {
                        at.push(one);
                    }
                }
            }
            let at = if at.is_empty() {
                String::new()
            } else {
                format!(" at {}", at.join(", "))
            };
            lines.push(format!(
                "target {} {verdict} {exactness} single step {}{at}",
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
