//! Composition (D20, V9): `A -> B` then `B -> C` is `A -> C`, every
//! step's drops and adds kept.

use crate::syntax::ast::{Elements, Map, MapLine, Name};

/// `m1` then `m2`, as one map from `m1`'s source to `m2`'s target. Drops
/// are named in the source: `m1`'s own, and every item whose image `m2`
/// drops. Adds are named in the target: `m2`'s own, and every image of
/// what `m1` adds. Nothing cancels (V9).
pub fn compose(m1: &Map, m2: &Map) -> Result<Map, String> {
    if m1.to != m2.from {
        return Err(format!(
            "`{}` maps into `{}`, but the next map starts at `{}`",
            m1.from.0, m1.to.0, m2.from.0
        ));
    }
    let dropped2 = listed(m2, true);
    let added1 = listed(m1, false);
    let mut lines = Vec::new();
    let mut drops = listed(m1, true);
    for line in &m1.lines {
        let (a, b) = match line {
            MapLine::Sort { from, to, .. } | MapLine::Item { from, to, .. } => (from, to),
            MapLine::Drops(_) | MapLine::Adds(_) => continue,
        };
        let image = m2.lines.iter().find_map(|next| chain(line, next, b));
        if let Some(chained) = &image {
            lines.push(chained.clone()?);
        }
        if dropped2.contains(b) {
            drops.push(a.clone());
        } else if image.is_none() {
            return Err(format!(
                "`{}` maps `{}` to `{}`, which the next map neither maps nor drops",
                m1.from.0, a.0, b.0
            ));
        }
    }
    let mut adds = listed(m2, false);
    for l in &m2.lines {
        if let MapLine::Sort { from, to, .. } | MapLine::Item { from, to, .. } = l
            && added1.contains(from)
        {
            adds.push(to.clone());
        }
    }
    lines.push(MapLine::Drops(dedup(drops)));
    lines.push(MapLine::Adds(dedup(adds)));
    Ok(Map {
        from: m1.from.clone(),
        to: m2.to.clone(),
        lines,
    })
}

/// Every name a map's `drops` (or `adds`) lines list, in order.
fn listed(m: &Map, drops: bool) -> Vec<Name> {
    m.lines
        .iter()
        .flat_map(|l| match (l, drops) {
            (MapLine::Drops(n), true) | (MapLine::Adds(n), false) => n.clone(),
            _ => Vec::new(),
        })
        .collect()
}

/// `line` then `next`, as one line, when `next` is the line of the same
/// kind that maps `b` onward.
fn chain(line: &MapLine, next: &MapLine, b: &Name) -> Option<Result<MapLine, String>> {
    match (line, next) {
        (
            MapLine::Sort {
                from, elements: e1, ..
            },
            MapLine::Sort {
                from: via,
                to,
                elements: e2,
            },
        ) if via == b => Some(elements(e1, e2).map(|elements| MapLine::Sort {
            from: from.clone(),
            to: to.clone(),
            elements,
        })),
        (
            MapLine::Item { kind, from, .. },
            MapLine::Item {
                kind: k2,
                from: via,
                to,
            },
        ) if k2 == kind && via == b => Some(Ok(MapLine::Item {
            kind: kind.clone(),
            from: from.clone(),
            to: to.clone(),
        })),
        _ => None,
    }
}

/// Element correspondences, one after the other.
fn elements(e1: &Elements, e2: &Elements) -> Result<Elements, String> {
    Ok(match (e1, e2) {
        (Elements::Same, Elements::Same) => Elements::Same,
        (Elements::List(l), Elements::Same) | (Elements::Same, Elements::List(l)) => {
            Elements::List(l.clone())
        }
        (Elements::List(l1), Elements::List(l2)) => Elements::List(
            l1.iter()
                .map(|(a, b)| {
                    l2.iter()
                        .find(|(x, _)| x == b)
                        .map(|(_, c)| (a.clone(), c.clone()))
                        .ok_or_else(|| format!("element `{}` is not carried by the next map", b.0))
                })
                .collect::<Result<_, _>>()?,
        ),
    })
}

/// First occurrences only, in order.
fn dedup(names: Vec<Name>) -> Vec<Name> {
    let mut out: Vec<Name> = Vec::new();
    for n in names {
        if !out.contains(&n) {
            out.push(n);
        }
    }
    out
}
