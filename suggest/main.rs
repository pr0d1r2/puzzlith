//! Optional lens-suggestion companion; outside the core (D33).
//!
//! `puzzle-suggest <file.puz> <catalogue-dir>` prints up to three
//! catalogue puzzles whose structure looks closest, one name per line.
//! The output is a hint for the owner: no check reads it (V1, V2).

use puzzle_notation::syntax::ast::{Decl, Expr, Formula, Puzzle, Type};
use puzzle_notation::syntax::parse_puzzle;
use std::path::Path;
use std::process::ExitCode;

/// How many names one run prints.
const SHOWN: usize = 3;

/// Weight of what a lens must keep (sorts, relations, finds, rules, defs
/// and their formulas) over what a lens may drop (number givens, measures,
/// objectives, targets): a lens's target shares the first, not the second.
const KEPT: u64 = 4;

/// How deep an `extends` chain is followed (a cycle ends here).
const CHAIN: usize = 64;

/// Name-blind structure counts (V3), one slot per feature of suggest §I.
type Embedding = [u64; 23];

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(names) => {
            for n in names {
                println!("{n}");
            }
            ExitCode::SUCCESS
        }
        Err(reason) => {
            eprintln!("puzzle-suggest: {reason}");
            ExitCode::from(2)
        }
    }
}

fn run(args: &[String]) -> Result<Vec<String>, String> {
    let [input, dir] = args else {
        return Err("usage: puzzle-suggest <file.puz> <catalogue-dir>".to_owned());
    };
    let puzzle = load(Path::new(input))?;
    let catalogue = catalogue(Path::new(dir))?;
    let target = embed(&puzzle, &catalogue);
    let mut scored: Vec<(Embedding, &str)> = catalogue
        .iter()
        .filter(|p| p.name != puzzle.name)
        .map(|p| (embed(p, &catalogue), p.name.0.as_str()))
        .collect();
    scored.sort_by(|(a, an), (b, bn)| closer(&target, b, a).then_with(|| an.cmp(bn)));
    Ok(scored
        .into_iter()
        .take(SHOWN)
        .map(|(_, n)| n.to_owned())
        .collect())
}

fn load(path: &Path) -> Result<Puzzle, String> {
    let file = path.display().to_string();
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("{file}: cannot read it: {}", plain(&e)))?;
    parse_puzzle(&file, &text)
        .map_err(|r| format!("{}:{}:{}: {}", r.file, r.pos.line, r.pos.col, r.reason))
}

/// Every top-level `*.puz` of `dir`, in path order.
fn catalogue(dir: &Path) -> Result<Vec<Puzzle>, String> {
    let entries = std::fs::read_dir(dir)
        .map_err(|e| format!("{}: cannot read it: {}", dir.display(), plain(&e)))?;
    let mut paths: Vec<_> = entries
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_file() && p.extension().is_some_and(|x| x == "puz"))
        .collect();
    paths.sort();
    paths.iter().map(|p| load(p)).collect()
}

/// An I/O error in words, without its `(os error N)` tail.
fn plain(e: &std::io::Error) -> String {
    let text = e.to_string();
    let text = text.split(" (os error").next().unwrap_or(&text);
    let mut chars = text.chars();
    chars
        .next()
        .map(|c| c.to_lowercase().chain(chars).collect())
        .unwrap_or_default()
}

/// The counts of `p` plus those of its `extends` chain found in `catalogue`.
fn embed(p: &Puzzle, catalogue: &[Puzzle]) -> Embedding {
    let mut e = [0; 23];
    let mut next = Some(p);
    for _ in 0..CHAIN {
        let Some(q) = next else { break };
        count(q, &mut e);
        next = q
            .extends
            .as_ref()
            .and_then(|base| catalogue.iter().find(|c| &c.name == base));
    }
    e
}

fn count(p: &Puzzle, e: &mut Embedding) {
    e[22] += KEPT * u64::from(p.extends.is_some());
    for d in &p.decls {
        match d {
            Decl::Sort(_) => e[0] += KEPT,
            Decl::GivenRel { args, .. } => e[args.len().clamp(1, 3)] += KEPT,
            Decl::GivenFn { to, .. } => e[4 + kind(to)] += 1,
            Decl::Find { to, .. } => e[7 + kind(to)] += KEPT,
            Decl::Rule { body, .. } => {
                e[10] += KEPT;
                formula(body, KEPT, e);
            }
            Decl::Def { body, .. } => {
                e[11] += KEPT;
                formula(body, KEPT, e);
            }
            Decl::Measure { .. } => e[12] += 1,
            Decl::Goal { objective, .. } => e[13] += u64::from(objective.is_some()),
            Decl::Target(parts) => {
                for f in parts {
                    e[14] += 1;
                    formula(f, 1, e);
                }
            }
        }
    }
}

/// 0 for a number type, 1 for a sort, 2 for anything else.
fn kind(t: &Type) -> usize {
    match t {
        Type::Int | Type::Rational | Type::Real => 0,
        Type::Sort(_) => 1,
        Type::Func(..) => 2,
    }
}

fn formula(f: &Formula, w: u64, e: &mut Embedding) {
    match f {
        Formula::Forall(bs, body) | Formula::Exists(bs, body) => {
            let slot = if matches!(f, Formula::Forall(..)) {
                15
            } else {
                16
            };
            e[slot] += w * bs.len() as u64;
            formula(body, w, e);
        }
        Formula::And(fs) | Formula::Or(fs) => {
            e[17] += w;
            fs.iter().for_each(|g| formula(g, w, e));
        }
        Formula::Not(g) => {
            e[17] += w;
            formula(g, w, e);
        }
        Formula::Implies(a, b) | Formula::Iff(a, b) => {
            e[18] += w;
            formula(a, w, e);
            formula(b, w, e);
        }
        Formula::Cmp(op, a, b) => {
            use puzzle_notation::syntax::ast::CmpOp::{Eq, Ne};
            e[if matches!(op, Eq | Ne) { 19 } else { 20 }] += w;
            expr(a, w, e);
            expr(b, w, e);
        }
        Formula::Rel(_, args) => args.iter().for_each(|x| expr(x, w, e)),
    }
}

fn expr(x: &Expr, w: u64, e: &mut Embedding) {
    match x {
        Expr::Var(_) | Expr::Num(_) => {}
        Expr::Apply(_, args) => args.iter().for_each(|a| expr(a, w, e)),
        Expr::Arith(_, a, b) => {
            e[21] += w;
            expr(a, w, e);
            expr(b, w, e);
        }
    }
}

/// How `a` compares with `b` by cosine to `t`, exactly: `dot(t,a)² · |b|²`
/// against `dot(t,b)² · |a|²`. A zero vector scores 0.
fn closer(t: &Embedding, a: &Embedding, b: &Embedding) -> std::cmp::Ordering {
    let dot = |x: &Embedding, y: &Embedding| -> u128 {
        x.iter().zip(y).map(|(p, q)| u128::from(p * q)).sum()
    };
    let (na, nb) = (dot(a, a), dot(b, b));
    let score = |x: &Embedding, n: u128| if n == 0 { 0 } else { dot(t, x).pow(2) };
    (score(a, na) * nb.max(1)).cmp(&(score(b, nb) * na.max(1)))
}
