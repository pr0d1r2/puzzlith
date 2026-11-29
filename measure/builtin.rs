//! The catalogue's built-in measures, all exact: the loudest table, the
//! least Tanimoto similarity and the least interval overlap of a pairing.

use super::*;

/// The largest per-group sum of given function `weight` when a find groups
/// the elements (the party's `table-noise`: loudest table). Exact.
pub struct GroupMax {
    /// The given function summed.
    pub weight: Name,
}

impl Measure for GroupMax {
    fn eval_batch(&self, ctx: &Context<'_>, args: &[Value]) -> Result<Vec<Output>, String> {
        let weights: BTreeMap<&Name, Rational> = ctx
            .given
            .lines
            .iter()
            .find_map(|l| match l {
                GivenLine::Values { func, pairs } if *func == self.weight => Some(pairs),
                _ => None,
            })
            .ok_or_else(|| format!("no values for `{}`", self.weight.0))?
            .iter()
            .map(|(e, v)| {
                Rational::parse(&v.0)
                    .map(|r| (e, r))
                    .map_err(|x| format!("`{}` of `{}` is `{}`: {x}", self.weight.0, e.0, v.0))
            })
            .collect::<Result<_, _>>()?;
        args.iter()
            .map(|a| self.loudest(ctx, &weights, a))
            .collect()
    }
}

impl GroupMax {
    /// The largest group sum under the find `arg` names.
    fn loudest(
        &self,
        ctx: &Context<'_>,
        weights: &BTreeMap<&Name, Rational>,
        arg: &Value,
    ) -> Result<Output, String> {
        let (find, pairs) = filled(ctx, arg, "GroupMax")?;
        let mut sums: BTreeMap<&Atom, Rational> = BTreeMap::new();
        for (element, group) in pairs {
            let w = weights
                .get(element)
                .ok_or_else(|| format!("`{}` has no `{}`", element.0, self.weight.0))?;
            let total = sums
                .entry(group)
                .or_insert_with(|| Rational::from_integer(0));
            *total = total.add(w);
        }
        sums.into_values()
            .max()
            .map(Output::Exact)
            .ok_or_else(|| format!("`{}` groups nothing", find.0))
    }
}

/// A find's name and its filled pairs.
pub(super) type Filled<'c> = (&'c Name, &'c [(Name, Atom)]);

/// The find `arg` names and its filled pairs.
pub(super) fn filled<'c>(ctx: &Context<'c>, arg: &Value, who: &str) -> Result<Filled<'c>, String> {
    let Value::Func(find) = arg else {
        return Err(format!("`{who}` takes a find"));
    };
    ctx.fill
        .finds
        .iter()
        .find(|(f, _)| f == find)
        .map(|(f, p)| (f, p.as_slice()))
        .ok_or_else(|| format!("`{}` is not filled", find.0))
}

/// The least of `score` over the pairs of the find `arg`, `X -> X`.
pub(super) fn least_pair(
    ctx: &Context<'_>,
    arg: &Value,
    who: &str,
    score: impl Fn(&Name, &Name) -> Result<Rational, String>,
) -> Result<Output, String> {
    let (find, pairs) = filled(ctx, arg, who)?;
    let mut least: Option<Rational> = None;
    for (x, y) in pairs {
        let Atom::Name(y) = y else {
            return Err(format!("`{}` maps `{}` to a number", find.0, x.0));
        };
        let s = score(x, y)?;
        least = Some(least.map_or(s.clone(), |l| l.min(s)));
    }
    least
        .map(Output::Exact)
        .ok_or_else(|| format!("`{}` pairs nothing", find.0))
}

/// The least Tanimoto similarity over the pairs of a find `X -> X`, each
/// element's fingerprint drawn from given relation `rel` (T9). Exact.
pub struct Tanimoto {
    /// The relation `rel(x, p)` whose second places fingerprint `x`.
    pub rel: Name,
}

impl Measure for Tanimoto {
    fn eval_batch(&self, ctx: &Context<'_>, args: &[Value]) -> Result<Vec<Output>, String> {
        let tuples = ctx
            .given
            .lines
            .iter()
            .find_map(|l| match l {
                GivenLine::Facts { rel, tuples } if *rel == self.rel => Some(tuples),
                _ => None,
            })
            .ok_or_else(|| format!("no facts for `{}`", self.rel.0))?;
        let places: Vec<&Name> = tuples
            .iter()
            .filter_map(|t| t.get(1))
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect();
        let fp = |x: &Name| -> Vec<i64> {
            places
                .iter()
                .map(|p| {
                    i64::from(
                        tuples
                            .iter()
                            .any(|t| t.first() == Some(x) && t.get(1) == Some(p)),
                    )
                })
                .collect()
        };
        args.iter()
            .map(|a| {
                least_pair(ctx, a, "Tanimoto", |x, y| {
                    tanimoto(&fp(x), &fp(y)).map_err(|_| {
                        format!("`{}` and `{}` have no `{}` facts", x.0, y.0, self.rel.0)
                    })
                })
            })
            .collect()
    }
}

/// The least interval IoU over the pairs of a find `X -> X`, each element's
/// interval `[start x, end x]` from two given integer functions (T9). Exact.
pub struct IntervalIou {
    /// The given function of each interval's start.
    pub start: Name,
    /// The given function of each interval's end.
    pub end: Name,
}

impl Measure for IntervalIou {
    fn eval_batch(&self, ctx: &Context<'_>, args: &[Value]) -> Result<Vec<Output>, String> {
        let (start, end) = (integers(ctx, &self.start)?, integers(ctx, &self.end)?);
        let span = |x: &Name| -> Result<(i64, i64), String> {
            let at = |m: &BTreeMap<&Name, i64>, f: &Name| {
                m.get(x)
                    .copied()
                    .ok_or_else(|| format!("`{}` has no `{}`", x.0, f.0))
            };
            Ok((at(&start, &self.start)?, at(&end, &self.end)?))
        };
        args.iter()
            .map(|a| {
                least_pair(ctx, a, "IntervalIou", |x, y| {
                    interval_iou(span(x)?, span(y)?)
                        .map_err(|e| format!("`{}` and `{}`: {e}", x.0, y.0))
                })
            })
            .collect()
    }
}

/// The integer values of given function `func`.
pub(super) fn integers<'c>(
    ctx: &Context<'c>,
    func: &Name,
) -> Result<BTreeMap<&'c Name, i64>, String> {
    ctx.given
        .lines
        .iter()
        .find_map(|l| match l {
            GivenLine::Values { func: f, pairs } if f == func => Some(pairs),
            _ => None,
        })
        .ok_or_else(|| format!("no values for `{}`", func.0))?
        .iter()
        .map(|(e, v)| {
            v.0.parse::<i64>()
                .map(|i| (e, i))
                .map_err(|_| format!("`{}` {} is not an integer", func.0, v.0))
        })
        .collect()
}

/// Tanimoto similarity of two 0/1 fingerprints, `c / (a + b - c)`, exact
/// (D32, V9).
pub fn tanimoto(a: &[i64], b: &[i64]) -> Result<Rational, ExactError> {
    let c = exact_dot(a, b)?;
    let union = exact_dot(a, a)? + exact_dot(b, b)? - &c;
    Rational::new(c, union)
}

/// Overlap over union of two closed integer intervals, exact.
pub fn interval_iou(a: (i64, i64), b: (i64, i64)) -> Result<Rational, ExactError> {
    if a.0 > a.1 || b.0 > b.1 {
        return Err(ExactError::NotFinite);
    }
    let len = |x: (i64, i64)| BigInt::from(x.1) - BigInt::from(x.0);
    let overlap = (BigInt::from(a.1.min(b.1)) - BigInt::from(a.0.max(b.0))).max(BigInt::from(0));
    let union = len(a) + len(b) - &overlap;
    Rational::new(overlap, union)
}

/// The share of the pairs `(x, y)` of a find whose fact `rel(x, y)` holds:
/// how many slots pass their gate (T11). Exact.
pub struct Passing {
    /// The relation that says which `(x, y)` pass.
    pub rel: Name,
}

impl Measure for Passing {
    fn eval_batch(&self, ctx: &Context<'_>, args: &[Value]) -> Result<Vec<Output>, String> {
        let tuples = ctx
            .given
            .lines
            .iter()
            .find_map(|l| match l {
                GivenLine::Facts { rel, tuples } if *rel == self.rel => Some(tuples),
                _ => None,
            })
            .ok_or_else(|| format!("no facts for `{}`", self.rel.0))?;
        args.iter()
            .map(|a| {
                let (find, pairs) = filled(ctx, a, "Passing")?;
                let mut pass = 0_u64;
                for (x, y) in pairs {
                    let Atom::Name(y) = y else {
                        return Err(format!("`{}` maps `{}` to a number", find.0, x.0));
                    };
                    pass += u64::from(
                        tuples
                            .iter()
                            .any(|t| t.as_slice() == [x.clone(), y.clone()]),
                    );
                }
                let share = Rational::new(BigInt::from(pass), BigInt::from(pairs.len()));
                // 0 / 0 only when the find is empty.
                share
                    .map(Output::Exact)
                    .map_err(|_| format!("`{}` pairs nothing", find.0))
            })
            .collect()
    }
}
