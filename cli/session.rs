//! `puzzlith split` and `puzzlith gather`: briefs out, fills back in (lens).

use super::*;

/// One lens of a lens set, loaded and checked.
pub(super) struct Loaded {
    name: Name,
    via: String,
    map: Map,
    report: MapReport,
    dst: Vec<Puzzle>,
    dst_texts: Vec<String>,
    brief: Given,
}

/// The lens set's puzzle chain, its checked data and every lens.
pub(super) fn load(lenses: &str, given: &str) -> Result<(Vec<Puzzle>, Given, Vec<Loaded>), Stop> {
    let path = Path::new(lenses);
    let set = parse_lenses(lenses, &read(path)?).map_err(refused(2))?;
    let here = dir(path);
    let (src, _) = chain(&here.join(format!("{}.puz", set.puzzle.0)))?;
    let data = check_given(&refs(&src), given, &read(Path::new(given))?).map_err(refused(1))?;
    let mut out = Vec::new();
    for l in &set.lenses {
        let via = here.join(&l.via);
        let ((map, dst, dst_texts), report) = load_map(&via, Some(&src))?;
        let brief = lens::brief(&map, &refs(&src), &data)
            .map_err(|e| Stop(1, format!("{}: lens `{}`: {e}\n", via.display(), l.name.0)))?;
        out.push(Loaded {
            name: l.name.clone(),
            via: l.via.clone(),
            map,
            report,
            dst,
            dst_texts,
            brief,
        });
    }
    let mut sides: Vec<(Vec<&Puzzle>, &Given)> = vec![(refs(&src), &data)];
    sides.extend(out.iter().map(|l| (refs(&l.dst), &l.brief)));
    let sides: Vec<(&[&Puzzle], &Given)> = sides.iter().map(|(c, g)| (c.as_slice(), *g)).collect();
    lens::check_shares(&set.shares, &sides).map_err(|e| Stop(1, format!("{lenses}: {e}\n")))?;
    Ok((src, data, out))
}

pub(super) fn split(lenses: &str, given: &str, out_dir: &str) -> Done {
    let (_, _, loaded) = load(lenses, given)?;
    for l in &loaded {
        let brief_dir = Path::new(out_dir).join(&l.name.0);
        std::fs::create_dir_all(&brief_dir)
            .map_err(|e| Stop(2, format!("{}: {e}\n", brief_dir.display())))?;
        for (p, text) in l.dst.iter().zip(&l.dst_texts) {
            write(&brief_dir.join(format!("{}.puz", p.name.0)), text)?;
        }
        write(
            &brief_dir.join(format!("{}.given", l.brief.puzzle.0)),
            &print_given(&l.brief),
        )?;
    }
    Ok((0, String::new()))
}

/// The built-in catalogue: `group-max-<f>`, `tanimoto-<R>`, `passing-<R>`
/// and `interval-iou`, for every implementation the puzzles name that way.
pub(super) fn registry(puzzles: &[Puzzle]) -> Registry {
    catalogue(Registry::default(), puzzles)
}

/// `r` with the catalogue's implementations of `puzzles`' measures added.
pub(super) fn catalogue(mut r: Registry, puzzles: &[Puzzle]) -> Registry {
    for d in puzzles.iter().flat_map(|p| &p.decls) {
        let Decl::Measure {
            by,
            exactness,
            also,
            ..
        } = d
        else {
            continue;
        };
        let mut impls = vec![by.clone()];
        impls.extend(also.iter().cloned());
        if let Exactness::Ladder(steps) = exactness {
            impls.extend(steps.iter().map(|s| s.name.clone()));
        }
        for i in impls {
            let m: Box<dyn measure::Measure> = if let Some(w) = i.0.strip_prefix("group-max-") {
                Box::new(GroupMax {
                    weight: Name(w.to_owned()),
                })
            } else if let Some(rel) = i.0.strip_prefix("tanimoto-") {
                Box::new(Tanimoto {
                    rel: Name(rel.to_owned()),
                })
            } else if let Some(rel) = i.0.strip_prefix("passing-") {
                Box::new(Passing {
                    rel: Name(rel.to_owned()),
                })
            } else if i.0 == "interval-iou" {
                Box::new(IntervalIou {
                    start: Name("start".to_owned()),
                    end: Name("end".to_owned()),
                })
            } else {
                continue;
            };
            r.register(i.clone(), m);
        }
    }
    r
}

pub(super) fn gather(lenses: &str, given: &str, results: &str) -> Done {
    let (src, data, loaded) = load(lenses, given)?;
    let mut fills: Vec<Option<Fill>> = Vec::new();
    let mut refuted: Vec<Option<u64>> = Vec::new();
    for l in &loaded {
        let path = Path::new(results).join(format!("{}.fill", l.name.0));
        fills.push(match path.exists() {
            true => Some(fill(&path, &refs(&l.dst), &l.brief)?),
            false => None,
        });
        refuted.push(none_claim(
            results,
            l,
            fills.last().is_some_and(Option::is_some),
        )?);
    }
    let reg = registry(&src);
    let original = Original {
        puzzles: refs(&src),
        given: &data,
        registry: &reg,
    };
    let inputs: Vec<LensInput<'_>> = loaded
        .iter()
        .zip(&fills)
        .zip(&refuted)
        .map(|((l, f), r)| LensInput {
            name: l.name.clone(),
            via: l.via.clone(),
            map: &l.map,
            report: &l.report,
            puzzles: refs(&l.dst),
            brief: &l.brief,
            fill: f.as_ref(),
            refuted: *r,
        })
        .collect();
    let report = lens::gather(&original, &inputs).map_err(refusal)?;
    Ok((lens::exit_code(&report), lens::print_report(&report)))
}

/// The exhausted count of lens `l`'s `<results>/<lens>.none`, if any: a
/// claim about the lens puzzle, never beside an answer.
pub(super) fn none_claim(results: &str, l: &Loaded, answered: bool) -> Result<Option<u64>, Stop> {
    let path = Path::new(results).join(format!("{}.none", l.name.0));
    if !path.exists() {
        return Ok(None);
    }
    let file = path.display().to_string();
    let claim = parse_none(&file, &read(&path)?).map_err(refused(2))?;
    let lens = l.dst.first().map(|p| &p.name);
    if answered || lens != Some(&claim.puzzle) {
        return Err(Stop(
            2,
            format!(
                "{file}: a claim of none is about lens `{}`'s own puzzle, and never beside its fill\n",
                l.name.0
            ),
        ));
    }
    Ok(Some(claim.exhausted))
}
