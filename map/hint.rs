//! Hints: what a failing part mentions that the lens dropped (V10).

use super::*;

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

pub(super) fn mentions(f: &Formula, out: &mut BTreeSet<Name>) {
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

pub(super) fn term_mentions(e: &Expr, out: &mut BTreeSet<Name>) {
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
