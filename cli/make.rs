//! `puzzlith synth`, `extend`, `show` and `suggest`: files made from others,
//! and the catalogue puzzles one looks like.

use super::*;

/// The search `--tries <n> --ints <lo>..<hi>` asks for.
pub(super) fn search(tries: &str, ints: &str) -> Result<oracle::Search, Stop> {
    let tries = at_least_one("synth", "n", tries)?;
    let refuse = |why: &str| {
        Stop(
            2,
            format!(
                "puzzlith: `synth` needs {why} for --ints, got `{ints}`\nusage:\n{}",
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

pub(super) fn synth(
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
pub(super) fn decl_text(d: &Decl) -> String {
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
pub(super) fn declaration<'a>(chain: &'a [Puzzle], name: &Name) -> Option<&'a Decl> {
    chain
        .iter()
        .flat_map(|p| &p.decls)
        .find(|d| decl_name(d) == Some(name))
}

pub(super) fn decl_name(d: &Decl) -> Option<&Name> {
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

pub(super) fn extend(file: &str) -> Done {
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

pub(super) fn show(file: &str) -> Done {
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

/// Up to three catalogue puzzles that look like `file`, one per line: a
/// hint, never read by a check (D33).
pub(super) fn suggest(file: &str, dir: &str) -> Done {
    crate::suggest::suggest(Path::new(file), Path::new(dir))
        .map(|names| (0, names.iter().map(|n| format!("{n}\n")).collect()))
        .map_err(|why| Stop(2, format!("{why}\n")))
}
