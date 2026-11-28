//! `puzzle check` in its forms, and `puzzle fmt`.

use super::*;

pub(super) fn check(file: &str, given: Option<&str>) -> Done {
    let path = Path::new(file);
    if file.ends_with(".map") {
        let (_, report) = load_map(path, None)?;
        let direction = format!("{:?}", report.direction).to_lowercase();
        return Ok((
            0,
            format!(
                "keeps {}\ndrops {}\nadds {}\ndirection {direction}\n",
                names(&report.keeps),
                names(&report.drops),
                names(&report.adds)
            ),
        ));
    }
    let (puzzles, _) = chain(path)?;
    if let Some(g) = given {
        check_given(&refs(&puzzles), g, &read(Path::new(g))?).map_err(refused(1))?;
    }
    Ok((0, "ok\n".to_owned()))
}

/// `check` of a map, then each mapped rule against its image on the
/// oracle's models, within the bound given (D10, D56).
pub(super) fn check_deep(file: &str, size: &str, models: &str) -> Done {
    let bound = Bound {
        size: at_least_one("check", "size", size)?,
        models: at_least_one("check", "models", models)?,
    };
    let (_, checked) = check(file, None)?;
    let path = Path::new(file);
    let ((m, dst, _), _) = load_map(path, None)?;
    let (src, _) = chain(&dir(path).join(format!("{}.puz", m.from.0)))?;
    let lines = map::deep(&m, &refs(&src), &refs(&dst), &bound)
        .and_then(|v| map::deep_lines(&v, &bound))
        .map_err(refusal)?;
    Ok((0, checked + &lines))
}

/// The local allowlist, `$XDG_CONFIG_HOME/puzzle-notation/measures`, when
/// it exists; its processes start in the background (measure V8).
pub(super) fn allowlist() -> Result<Registry, Stop> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_default();
    let path = base.join("puzzle-notation").join("measures");
    if !path.exists() {
        return Ok(Registry::default());
    }
    let file = path.display().to_string();
    Registry::from_allowlist(&file, &read(&path)?, Priority::Background)
        .map_err(|e| Stop(2, format!("{e}\n")))
}

/// Every `<p>.puz` in `dir` with its `.given` and `.fill`: each measure
/// call its targets make, rerun by every implementation (D36, D38).
pub(super) fn cross_check(dir: &str) -> Done {
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
        .map_err(|e| Stop(2, format!("{dir}: {e}\n")))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "puz"))
        .collect();
    files.sort();
    let mut out = String::new();
    for puz in files {
        let (puzzles, _) = chain(&puz)?;
        let chain = refs(&puzzles);
        let side = |ext: &str| puz.with_extension(ext);
        let given_path = side("given");
        let given = check_given(
            &chain,
            &given_path.display().to_string(),
            &read(&given_path)?,
        )
        .map_err(refused(1))?;
        let fill_path = side("fill");
        let fill = fill(&fill_path, &chain, &given)?;
        let reg = catalogue(allowlist()?, &puzzles);
        let ctx = Context {
            given: &given,
            fill: &fill,
        };
        let bound = measure::Bound::new(&reg, &chain, ctx, 0);
        let ev = Evaluator::new(&chain, &given).map_err(eval_refusal)?;
        for d in chain.iter().flat_map(|p| &p.decls) {
            if let Decl::Target(parts) = d {
                for f in parts {
                    ev.formula(f, &fill, &bound).map_err(eval_refusal)?;
                }
            }
        }
        let calls = bound.calls();
        for d in chain.iter().flat_map(|p| &p.decls) {
            let Decl::Measure {
                name,
                by,
                also,
                exactness,
                ..
            } = d
            else {
                continue;
            };
            let impls = std::iter::once(by)
                .chain(also)
                .map(|i| {
                    reg.get(i)
                        .ok_or_else(|| Stop(2, format!("no implementation `{}`\n", i.0)))
                })
                .collect::<Result<Vec<_>, _>>()?;
            for call in calls.iter().filter(|c| &c.measure == name) {
                let conf = measure::cross(&impls, &ctx, std::slice::from_ref(&call.arg), exactness)
                    .map_err(|e| Stop(1, format!("{}: {}: {e}\n", puz.display(), name.0)))?;
                let word = match conf {
                    Confirmation::Confirmed => "confirmed",
                    Confirmation::Single => "single",
                };
                out.push_str(&format!(
                    "cross {} {} {word}\n",
                    puzzles.first().map_or("", |p| p.name.0.as_str()),
                    name.0
                ));
            }
        }
    }
    Ok((0, out))
}

/// An evaluation's refusal, exit 1.
pub(super) fn eval_refusal(e: EvalError) -> Stop {
    refusal(e.0)
}

/// A check's refusal, exit 1.
pub(super) fn refusal(e: String) -> Stop {
    Stop(1, format!("{e}\n"))
}

/// A checked map, its target chain and that chain's file texts.
pub(super) type Lens = (Map, Vec<Puzzle>, Vec<String>);

/// A map file checked against its puzzles, found by name beside it; the
/// source chain may be given already.
pub(super) fn load_map(path: &Path, src: Option<&[Puzzle]>) -> Result<(Lens, MapReport), Stop> {
    let file = path.display().to_string();
    let text = read(path)?;
    let header = parse_map(&file, &text).map_err(refused(2))?;
    let here = dir(path);
    // Over an extension, a lens maps from a puzzle further down the chain
    // (D30): it is checked against the chain from that puzzle down.
    let owned;
    let src = match src.and_then(|s| {
        s.iter()
            .position(|p| p.name == header.from)
            .and_then(|at| s.get(at..))
    }) {
        Some(s) => s,
        None => {
            owned = chain(&here.join(format!("{}.puz", header.from.0)))?.0;
            &owned
        }
    };
    let (dst, dst_texts) = chain(&here.join(format!("{}.puz", header.to.0)))?;
    let (m, report) = map::check(&refs(src), &refs(&dst), &file, &text).map_err(refused(1))?;
    Ok(((m, dst, dst_texts), report))
}

pub(super) fn fmt(file: &str, check_only: bool) -> Done {
    let path = Path::new(file);
    let text = read(path)?;
    // A report's format belongs to `lens`, which reads it back (D58).
    let report = text
        .lines()
        .nth(1)
        .is_some_and(|l| l.split_whitespace().next() == Some("report"));
    let canonical = if report {
        lens::fmt_report(file, &text)
    } else {
        syntax::fmt(file, &text)
    }
    .map_err(refused(2))?;
    if canonical == text {
        return Ok((0, String::new()));
    }
    if check_only {
        return Err(Stop(
            1,
            format!("{file}: not in canonical layout; run `puzzle fmt`\n"),
        ));
    }
    write(path, &canonical)?;
    Ok((0, String::new()))
}
