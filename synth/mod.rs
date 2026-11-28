//! Synthetic given data with planted answers (D45, D56): the answer is
//! drawn first, the data built around it, and both checked.

use crate::eval::{Evaluator, NoMeasures, Outcome, Truth};
use crate::measure::{Bound, Context, GroupMax, Registry};
use crate::oracle::{Filled, find_fill};
use crate::syntax::ast::{Atom, Decl, Fill, Given, GivenLine, Name, Number, Puzzle, Type};

/// The spec node this module implements: its directory name.
pub const NODE: &str = "synth";

/// SplitMix64, as the spec writes it: one seed, one stream, everywhere.
#[derive(Debug, Clone)]
pub struct SplitMix64 {
    x: u64,
}

impl SplitMix64 {
    /// A stream from `seed`.
    pub fn new(seed: u64) -> Self {
        Self { x: seed }
    }

    /// The next word.
    pub fn next_u64(&mut self) -> u64 {
        self.x = self.x.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.x;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A word below `n` (`n` > 0).
    pub fn below(&mut self, n: u64) -> u64 {
        self.next_u64() % n.max(1)
    }
}

fn n(s: String) -> Name {
    Name(s)
}

fn names(prefix: &str, count: u64) -> Vec<Name> {
    (1..=count).map(|i| n(format!("{prefix}{i}"))).collect()
}

/// Given data and a planted fill for catalogue puzzle `p`.
pub fn synth(p: &Puzzle, size: u64, seed: u64) -> Result<(Given, Fill), String> {
    if size == 0 {
        return Err("size must be at least 1".to_owned());
    }
    let mut r = SplitMix64::new(seed);
    let (given, fill) = match p.name.0.as_str() {
        "party-tables" => party(&mut r, size),
        "graph-colouring" => colouring(&mut r, size),
        other => {
            return Err(format!(
                "`{other}` has no built-in generator: `synth` plants answers for `party-tables` and `graph-colouring` only; for any other puzzle, add `--tries <n> --ints <lo>..<hi>` to search for a fill"
            ));
        }
    };
    verify(p, &given, &fill)?;
    Ok((given, fill))
}

/// Data drawn from `seed` for any puzzle, then the oracle's first fill,
/// checked like a planted one (V2, V3).
pub fn generic(
    p: &Puzzle,
    size: u64,
    seed: u64,
    search: &crate::oracle::Search,
) -> Result<(Given, Fill), String> {
    if size == 0 {
        return Err("size must be at least 1".to_owned());
    }
    let mut r = SplitMix64::new(seed);
    let mut elements: Vec<(Name, Vec<Name>)> = Vec::new();
    let mut lines = Vec::new();
    for d in &p.decls {
        match d {
            Decl::Sort(s) => {
                let these = names(&s.0.to_lowercase(), size);
                lines.push(GivenLine::Elements {
                    sort: s.clone(),
                    elements: these.clone(),
                });
                elements.push((s.clone(), these));
            }
            Decl::GivenRel { name, args } => {
                let mut kept = Vec::new();
                for tuple in tuples(args, &elements)? {
                    if r.below(2) == 0 {
                        kept.push(tuple);
                    }
                }
                lines.extend(facts(&name.0, kept));
            }
            Decl::GivenFn { name, from, to } => {
                if !matches!(to, Type::Int | Type::Rational | Type::Real) {
                    return Err(format!(
                        "given `{}` maps into a sort; only numbers are drawn",
                        name.0
                    ));
                }
                let (lo, hi) = search.ints;
                let width = u64::try_from(i128::from(hi) - i128::from(lo) + 1).unwrap_or(1);
                let mut pairs = Vec::new();
                for e in sort_elements(from, &elements)? {
                    let v = i128::from(lo) + i128::from(r.below(width));
                    pairs.push((e.clone(), Number(v.to_string())));
                }
                lines.push(GivenLine::Values {
                    func: name.clone(),
                    pairs,
                });
            }
            _ => {}
        }
    }
    let given = Given {
        puzzle: p.name.clone(),
        lines,
    };
    let fill = match find_fill(&[p], &given, search)? {
        Filled::Found { fill, .. } => fill,
        Filled::Exhausted { tried } => {
            return Err(format!("seed {seed}: all {tried} candidates fail a rule"));
        }
        Filled::Stopped { tried } => {
            let seen = if tried == 1 {
                "candidate".to_owned()
            } else {
                format!("{tried} candidates")
            };
            return Err(format!(
                "seed {seed}: no fill in the first {seen}; allow more tries"
            ));
        }
    };
    verify(p, &given, &fill)?;
    Ok((given, fill))
}

fn sort_elements<'e>(sort: &Name, elements: &'e [(Name, Vec<Name>)]) -> Result<&'e [Name], String> {
    elements
        .iter()
        .find(|(s, _)| s == sort)
        .map(|(_, e)| e.as_slice())
        .ok_or_else(|| format!("sort `{}` is used before it is declared", sort.0))
}

/// Every tuple over `args`' sorts, the last place turning fastest.
fn tuples(args: &[Name], elements: &[(Name, Vec<Name>)]) -> Result<Vec<Vec<Name>>, String> {
    let mut out: Vec<Vec<Name>> = vec![Vec::new()];
    for a in args {
        let these = sort_elements(a, elements)?;
        out = out
            .into_iter()
            .flat_map(|t| {
                these.iter().map(move |e| {
                    let mut t = t.clone();
                    t.push(e.clone());
                    t
                })
            })
            .collect();
    }
    Ok(out)
}

/// Draws a colour per element, then edges only between different colours.
fn planted(
    r: &mut SplitMix64,
    elements: &[Name],
    colours: &[Name],
) -> (Vec<(Name, Name)>, Vec<Vec<Name>>) {
    let count = u64::try_from(colours.len()).unwrap_or(1);
    let assignment: Vec<(Name, Name)> = elements
        .iter()
        .map(|e| {
            // `below(count)` is an index into `colours`, by construction.
            let k = usize::try_from(r.below(count)).unwrap_or_default();
            (e.clone(), colours[k].clone())
        })
        .collect();
    let mut edges = Vec::new();
    for (i, (a, ca)) in assignment.iter().enumerate() {
        for (b, cb) in assignment.iter().skip(i + 1) {
            if ca != cb && r.below(2) == 0 {
                edges.push(vec![a.clone(), b.clone()]);
            }
        }
    }
    (assignment, edges)
}

fn fill_of(puzzle: &str, find: &str, assignment: Vec<(Name, Name)>) -> Fill {
    let pairs = assignment
        .into_iter()
        .map(|(e, c)| (e, Atom::Name(c)))
        .collect();
    Fill {
        puzzle: n(puzzle.to_owned()),
        finds: vec![(n(find.to_owned()), pairs)],
    }
}

fn facts(rel: &str, tuples: Vec<Vec<Name>>) -> Option<GivenLine> {
    (!tuples.is_empty()).then(|| GivenLine::Facts {
        rel: n(rel.to_owned()),
        tuples,
    })
}

/// Kids at two tables, quarrels only across tables, noise capped so no
/// table's sum passes 6.
fn party(r: &mut SplitMix64, size: u64) -> (Given, Fill) {
    let (kids, tables) = (names("k", size), names("t", 2));
    let (seats, quarrels) = planted(r, &kids, &tables);
    let mut sums = [0_u64; 2];
    let mut noise = Vec::new();
    for (kid, table) in &seats {
        let t = usize::from(tables.first() != Some(table));
        let v = r.below(3);
        let v = if sums.get(t).copied().unwrap_or(0) + v > 6 {
            0
        } else {
            v
        };
        if let Some(s) = sums.get_mut(t) {
            *s += v;
        }
        noise.push((kid.clone(), Number(v.to_string())));
    }
    let mut lines = vec![
        GivenLine::Elements {
            sort: n("Kid".to_owned()),
            elements: kids,
        },
        GivenLine::Elements {
            sort: n("Table".to_owned()),
            elements: tables,
        },
    ];
    lines.extend(facts("Quarrel", quarrels));
    lines.push(GivenLine::Values {
        func: n("noise".to_owned()),
        pairs: noise,
    });
    (
        Given {
            puzzle: n("party-tables".to_owned()),
            lines,
        },
        fill_of("party-tables", "seat", seats),
    )
}

/// Nodes in three colours, edges only across colours.
fn colouring(r: &mut SplitMix64, size: u64) -> (Given, Fill) {
    let (nodes, colours) = (names("v", size), names("c", 3));
    let (paint, edges) = planted(r, &nodes, &colours);
    let mut lines = vec![
        GivenLine::Elements {
            sort: n("Node".to_owned()),
            elements: nodes,
        },
        GivenLine::Elements {
            sort: n("Colour".to_owned()),
            elements: colours,
        },
    ];
    lines.extend(facts("Edge", edges));
    (
        Given {
            puzzle: n("graph-colouring".to_owned()),
            lines,
        },
        fill_of("graph-colouring", "paint", paint),
    )
}

/// Every rule holds and every target passes on the planted fill (V2).
pub fn verify(p: &Puzzle, given: &Given, fill: &Fill) -> Result<(), String> {
    let ev = Evaluator::new(&[p], given).map_err(|e| e.0)?;
    let mut registry = Registry::default();
    for d in &p.decls {
        if let Decl::Measure { by, .. } = d
            && let Some(weight) = by.0.strip_prefix("group-max-")
        {
            registry.register(
                by.clone(),
                Box::new(GroupMax {
                    weight: n(weight.to_owned()),
                }),
            );
        }
    }
    let bound = Bound::new(&registry, &[p], Context { given, fill }, 0);
    for d in &p.decls {
        let ok = match d {
            Decl::Rule { name, .. } => {
                ev.rule(name, fill, &NoMeasures).map_err(|e| e.0)? == Outcome::Holds
            }
            Decl::Target(parts) => parts
                .iter()
                .map(|f| ev.formula(f, fill, &bound).map_err(|e| e.0))
                .collect::<Result<Vec<_>, _>>()?
                .iter()
                .all(|t| *t == Truth::True),
            _ => true,
        };
        if !ok {
            return Err("the planted fill fails its own puzzle".to_owned());
        }
    }
    Ok(())
}
