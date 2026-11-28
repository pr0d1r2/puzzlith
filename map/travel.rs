//! Data forth in target names, answers back in source names (V2, V4).

use super::*;

/// Each mapped sort's element map, source element to target element.
pub(super) fn element_maps(
    map: &Map,
    given: &Given,
) -> BTreeMap<Name, (Name, BTreeMap<Name, Name>)> {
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

pub(super) fn item_map(map: &Map) -> BTreeMap<Name, Name> {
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
