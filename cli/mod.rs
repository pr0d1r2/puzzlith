//! The `puzzle` command: a thin layer over the modules (D22). Files in,
//! printed results out, exit codes from the root (root V8).

use crate::eval::{EvalError, Evaluator};
use crate::lens::{self, LensInput, Original};
use crate::map::{self, MapReport};
use crate::measure::{
    self, Confirmation, Context, GroupMax, IntervalIou, Priority, Registry, Tanimoto,
};
use crate::oracle::{self, Bound};
use crate::syntax::ast::{Decl, Exactness, Fill, Given, Map, MapLine, Name, Puzzle, Refusal};
use crate::syntax::{
    self, check_fill, check_given, check_puzzle, parse_fill, parse_lenses, parse_map, parse_none,
    parse_puzzle, print_fill, print_given, print_puzzle,
};
use crate::synth as synthetic;
use std::io::Write;
use std::path::{Path, PathBuf};

/// The spec node this module implements: its directory name.
pub const NODE: &str = "cli";

/// Every form of every command, with what it does: `help` prints them
/// and an argument error shows its command's.
const FORMS: [(&str, &str, &str); 12] = [
    (
        "check",
        "<x.puz> [<x.given>]",
        "check a puzzle, and its data if given",
    ),
    ("check", "<m.map>", "check a mapping: kept, dropped, added"),
    (
        "check",
        "--deep <size> <models> <m.map>",
        "also run the bounded solver on small domains",
    ),
    (
        "check",
        "--cross <dir>",
        "rerun every measure call by every implementation",
    ),
    (
        "fmt",
        "[--check] <file>",
        "rewrite in canonical layout, or only check it",
    ),
    (
        "split",
        "<l.lenses> <x.given> <out-dir>",
        "write one brief per lens",
    ),
    (
        "gather",
        "<l.lenses> <x.given> <results-dir>",
        "check the answers, print the report",
    ),
    (
        "synth",
        "<x.puz> <size> <seed> <out-dir>",
        "write a given and a planted fill",
    ),
    (
        "synth",
        "--tries <n> --ints <lo>..<hi> <x.puz> <size> <seed> <out-dir>",
        "search any puzzle for a fill; write it and its given",
    ),
    (
        "extend",
        "<m.map>",
        "print an extension skeleton from the map's adds",
    ),
    ("show", "<m.map>", "print source and target side by side"),
    ("help", "", "print this"),
];

/// The forms of `only`, or of every command, one per line, purposes aligned.
fn forms(only: Option<&str>) -> String {
    let row = |c: &str, args: &str| format!("puzzle {c} {args}").trim_end().to_owned();
    // One width for all, so a command's forms are lines of the whole usage.
    let width = FORMS
        .iter()
        .map(|(c, a, _)| row(c, a).len())
        .max()
        .unwrap_or(0);
    FORMS
        .iter()
        .filter(|(c, ..)| only.is_none_or(|o| o == *c))
        .map(|(c, args, purpose)| format!("  {:width$}   {purpose}\n", row(c, args)))
        .collect()
}

/// The whole usage, as `help` prints it.
fn usage() -> String {
    format!("usage: puzzle <command> <arguments>\n{}", forms(None))
}

/// Why `args` ran nothing: an unknown command, or a known one whose
/// arguments fit none of its forms.
fn misuse(args: &[&str]) -> Stop {
    let Some((cmd, rest)) = args.split_first() else {
        return Stop(2, usage());
    };
    if !FORMS.iter().any(|(c, ..)| c == cmd) {
        return Stop(2, format!("puzzle: unknown command `{cmd}`\n{}", usage()));
    }
    let got = if rest.is_empty() {
        "no arguments".to_owned()
    } else {
        format!(": {}", rest.join(" "))
    };
    let with = if rest.is_empty() { " " } else { "" };
    Stop(
        2,
        format!(
            "puzzle: `{cmd}` cannot run with{with}{got}\nusage:\n{}",
            forms(Some(cmd))
        ),
    )
}

/// Why a command stopped: its exit code and what to print on stderr.
struct Stop(u8, String);

type Done = Result<(u8, String), Stop>;

/// Runs the command `args` (without the program name); returns its exit
/// code.
pub fn run(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    let a: Vec<&str> = args.iter().map(String::as_str).collect();
    let result = match a.as_slice() {
        ["check", "--deep", size, models, file] if file.ends_with(".map") => {
            check_deep(file, size, models)
        }
        ["check", "--cross", dir] => cross_check(dir),
        ["check", file] => check(file, None),
        ["check", file, given] => check(file, Some(given)),
        ["fmt", "--check", file] => fmt(file, true),
        ["fmt", file] if *file != "--check" => fmt(file, false),
        ["split", lenses, given, dir] => split(lenses, given, dir),
        ["gather", lenses, given, dir] => gather(lenses, given, dir),
        ["synth", file, size, seed, dir] => synth(file, size, seed, None, dir),
        [
            "synth",
            "--tries",
            tries,
            "--ints",
            ints,
            file,
            size,
            seed,
            dir,
        ] => search(tries, ints).and_then(|s| synth(file, size, seed, Some(&s), dir)),
        ["extend", file] => extend(file),
        ["show", file] => show(file),
        ["help"] => Ok((0, usage())),
        _ => Err(misuse(&a)),
    };
    let (code, text, problem) = match result {
        Ok((code, text)) => (code, text, String::new()),
        Err(Stop(code, msg)) => (code, String::new(), msg),
    };
    // A closed pipe is not the command's verdict; the code still is.
    let _ = out.write_all(text.as_bytes());
    let _ = err.write_all(problem.as_bytes());
    code
}

fn read(path: &Path) -> Result<String, Stop> {
    std::fs::read_to_string(path).map_err(|e| {
        Stop(
            2,
            format!("{}: cannot read it: {}\n", path.display(), plain(&e)),
        )
    })
}

/// An I/O error in words: "no such file or directory", not "No such file
/// or directory (os error 2)".
fn plain(e: &std::io::Error) -> String {
    let text = e.to_string();
    let text = text.split(" (os error").next().unwrap_or(&text);
    let mut chars = text.chars();
    chars
        .next()
        .map(|c| c.to_lowercase().chain(chars).collect())
        .unwrap_or_default()
}

fn write(path: &Path, text: &str) -> Result<(), Stop> {
    std::fs::write(path, text).map_err(|e| {
        Stop(
            2,
            format!("{}: cannot write it: {}\n", path.display(), plain(&e)),
        )
    })
}

/// A refusal as `file:line:col: reason`, with its exit code.
fn refused(code: u8) -> impl Fn(Refusal) -> Stop {
    move |r| {
        Stop(
            code,
            format!("{}:{}:{}: {}\n", r.file, r.pos.line, r.pos.col, r.reason),
        )
    }
}

/// The fill at `path`, parsed (exit 2) and checked against `chain` and the
/// data it answers (exit 1), refused at its line either way (root V14).
fn fill(path: &Path, chain: &[&Puzzle], given: &Given) -> Result<Fill, Stop> {
    let (file, text) = (path.display().to_string(), read(path)?);
    parse_fill(&file, &text).map_err(refused(2))?;
    check_fill(chain, given, &file, &text).map_err(refused(1))
}

fn dir(path: &Path) -> PathBuf {
    // `x.puz` has the parent `""`, which joins as the working directory.
    path.parent().map(Path::to_path_buf).unwrap_or_default()
}

/// A puzzle file and the chain below it, top first, each found by name
/// beside the file that names it. A file that does not parse exits 2; one
/// that parses but fails its checks exits 1.
fn chain(path: &Path) -> Result<(Vec<Puzzle>, Vec<String>), Stop> {
    let file = path.display().to_string();
    let text = read(path)?;
    let parsed = parse_puzzle(&file, &text).map_err(refused(2))?;
    let (mut below, mut texts) = match &parsed.extends {
        Some(base) => chain(&dir(path).join(format!("{}.puz", base.0)))?,
        None => (Vec::new(), Vec::new()),
    };
    let top = check_puzzle(&file, &text, below.first()).map_err(refused(1))?;
    below.insert(0, top);
    texts.insert(0, text);
    Ok((below, texts))
}

fn refs(v: &[Puzzle]) -> Vec<&Puzzle> {
    v.iter().collect()
}

fn names(n: &[Name]) -> String {
    if n.is_empty() {
        return "none".to_owned();
    }
    let parts: Vec<&str> = n.iter().map(|x| x.0.as_str()).collect();
    parts.join(", ")
}

fn check(file: &str, given: Option<&str>) -> Done {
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
fn check_deep(file: &str, size: &str, models: &str) -> Done {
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
fn allowlist() -> Result<Registry, Stop> {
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
fn cross_check(dir: &str) -> Done {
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
fn eval_refusal(e: EvalError) -> Stop {
    refusal(e.0)
}

/// A check's refusal, exit 1.
fn refusal(e: String) -> Stop {
    Stop(1, format!("{e}\n"))
}

/// A checked map, its target chain and that chain's file texts.
type Lens = (Map, Vec<Puzzle>, Vec<String>);

/// A map file checked against its puzzles, found by name beside it; the
/// source chain may be given already.
fn load_map(path: &Path, src: Option<&[Puzzle]>) -> Result<(Lens, MapReport), Stop> {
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

fn fmt(file: &str, check_only: bool) -> Done {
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

/// One lens of a lens set, loaded and checked.
struct Loaded {
    name: Name,
    via: String,
    map: Map,
    report: MapReport,
    dst: Vec<Puzzle>,
    dst_texts: Vec<String>,
    brief: Given,
}

/// The lens set's puzzle chain, its checked data and every lens.
fn load(lenses: &str, given: &str) -> Result<(Vec<Puzzle>, Given, Vec<Loaded>), Stop> {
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

fn split(lenses: &str, given: &str, out_dir: &str) -> Done {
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

/// The built-in catalogue: `group-max-<f>`, `tanimoto-<R>` and
/// `interval-iou`, for every implementation the puzzles name that way.
fn registry(puzzles: &[Puzzle]) -> Registry {
    catalogue(Registry::default(), puzzles)
}

/// `r` with the catalogue's implementations of `puzzles`' measures added.
fn catalogue(mut r: Registry, puzzles: &[Puzzle]) -> Registry {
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

fn gather(lenses: &str, given: &str, results: &str) -> Done {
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
fn none_claim(results: &str, l: &Loaded, answered: bool) -> Result<Option<u64>, Stop> {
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

/// Argument `what` of `cmd` as a whole number of at least 1.
fn at_least_one(cmd: &str, what: &str, text: &str) -> Result<u64, Stop> {
    match number(cmd, what, text)? {
        0 => Err(Stop(
            2,
            format!(
                "puzzle: `{cmd}` needs at least 1 for <{what}>, got `{text}`\nusage:\n{}",
                forms(Some(cmd))
            ),
        )),
        n => Ok(n),
    }
}

/// Argument `what` of `cmd` as a whole number.
fn number(cmd: &str, what: &str, text: &str) -> Result<u64, Stop> {
    text.parse().map_err(|_| {
        Stop(
            2,
            format!(
                "puzzle: `{cmd}` needs a whole number for <{what}>, got `{text}`\nusage:\n{}",
                forms(Some(cmd))
            ),
        )
    })
}

/// The search `--tries <n> --ints <lo>..<hi>` asks for.
fn search(tries: &str, ints: &str) -> Result<oracle::Search, Stop> {
    let tries = at_least_one("synth", "n", tries)?;
    let refuse = |why: &str| {
        Stop(
            2,
            format!(
                "puzzle: `synth` needs {why} for --ints, got `{ints}`\nusage:\n{}",
                forms(Some("synth"))
            ),
        )
    };
    let ends = ints
        .split_once("..")
        .and_then(|(lo, hi)| lo.parse::<i64>().ok().zip(hi.parse::<i64>().ok()));
    match ends {
        None => Err(refuse("<lo>..<hi>")),
        Some((lo, hi)) if lo > hi => Err(refuse("<lo> no more than <hi>")),
        Some(ints) => Ok(oracle::Search { ints, tries }),
    }
}

fn synth(
    file: &str,
    size: &str,
    seed: &str,
    search: Option<&oracle::Search>,
    out_dir: &str,
) -> Done {
    let (size, seed) = (
        number("synth", "size", size)?,
        number("synth", "seed", seed)?,
    );
    let (puzzles, _) = chain(Path::new(file))?;
    // `chain` returns the file's own puzzle first, always.
    let top = &puzzles[0];
    let made = match search {
        None => synthetic::synth(top, size, seed),
        Some(s) => synthetic::generic(top, size, seed, s),
    };
    let (given, fill) = made.map_err(|e| Stop(1, format!("{file}: {e}\n")))?;
    let out = Path::new(out_dir);
    std::fs::create_dir_all(out).map_err(|e| Stop(2, format!("{out_dir}: {e}\n")))?;
    write(
        &out.join(format!("{}.given", top.name.0)),
        &print_given(&given),
    )?;
    write(
        &out.join(format!("{}.fill", top.name.0)),
        &print_fill(&fill),
    )?;
    Ok((0, String::new()))
}

/// One declaration as a puzzle line, without its indent.
fn decl_text(d: &Decl) -> String {
    let p = Puzzle {
        name: Name(String::new()),
        extends: None,
        decls: vec![d.clone()],
    };
    print_puzzle(&p)
        .lines()
        .last()
        .unwrap_or_default()
        .trim_start()
        .to_owned()
}

/// The declaration of `name` in a chain.
fn declaration<'a>(chain: &'a [Puzzle], name: &Name) -> Option<&'a Decl> {
    chain
        .iter()
        .flat_map(|p| &p.decls)
        .find(|d| decl_name(d) == Some(name))
}

fn decl_name(d: &Decl) -> Option<&Name> {
    match d {
        Decl::Sort(n) => Some(n),
        Decl::GivenRel { name, .. }
        | Decl::GivenFn { name, .. }
        | Decl::Find { name, .. }
        | Decl::Rule { name, .. }
        | Decl::Def { name, .. }
        | Decl::Measure { name, .. } => Some(name),
        Decl::Goal { .. } | Decl::Target(_) => None,
    }
}

fn extend(file: &str) -> Done {
    let ((m, dst, _), report) = load_map(Path::new(file), None)?;
    let decls = report
        .adds
        .iter()
        .filter_map(|a| declaration(&dst, a).cloned())
        .collect();
    let skeleton = Puzzle {
        name: Name(format!("{}-extended", m.from.0)),
        extends: Some(m.from.clone()),
        decls,
    };
    Ok((0, print_puzzle(&skeleton)))
}

fn show(file: &str) -> Done {
    let path = Path::new(file);
    let header = parse_map(file, &read(path)?).map_err(refused(2))?;
    let (src, _) = chain(&dir(path).join(format!("{}.puz", header.from.0)))?;
    let ((m, dst, _), report) = load_map(path, Some(&src))?;
    let mut out = String::new();
    for line in &m.lines {
        let (from, to) = match line {
            MapLine::Sort { from, to, .. } | MapLine::Item { from, to, .. } => (from, to),
            MapLine::Drops(_) | MapLine::Adds(_) => continue,
        };
        let side =
            |chain: &[Puzzle], n: &Name| declaration(chain, n).map(decl_text).unwrap_or_default();
        out.push_str(&format!("{}  =>  {}\n", side(&src, from), side(&dst, to)));
    }
    out.push_str(&format!(
        "drops {}\nadds {}\n",
        names(&report.drops),
        names(&report.adds)
    ));
    Ok((0, out))
}
