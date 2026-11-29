//! The `puzzlith` command: a thin layer over the modules (D22). Files in,
//! printed results out, exit codes from the root (root V8).

use crate::eval::{EvalError, Evaluator};
use crate::lens::{self, LensInput, Original};
use crate::map::{self, MapReport};
use crate::measure::{
    self, Confirmation, Context, GroupMax, IntervalIou, Passing, Priority, Registry, Tanimoto,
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

mod check;
mod make;
mod session;
use check::*;
use make::*;
use session::*;

/// The spec node this module implements: its directory name.
pub const NODE: &str = "cli";

/// Every form of every command, with what it does: `help` prints them
/// and an argument error shows its command's.
const FORMS: [(&str, &str, &str); 13] = [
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
    (
        "suggest",
        "<x.puz> <catalogue-dir>",
        "name up to 3 catalogue puzzles that look closest",
    ),
    ("help", "", "print this"),
];

/// The forms of `only`, or of every command, one per line, purposes aligned.
fn forms(only: Option<&str>) -> String {
    let row = |c: &str, args: &str| format!("puzzlith {c} {args}").trim_end().to_owned();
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
    format!("usage: puzzlith <command> <arguments>\n{}", forms(None))
}

/// Why `args` ran nothing: an unknown command, or a known one whose
/// arguments fit none of its forms.
fn misuse(args: &[&str]) -> Stop {
    let Some((cmd, rest)) = args.split_first() else {
        return Stop(2, usage());
    };
    if !FORMS.iter().any(|(c, ..)| c == cmd) {
        return Stop(2, format!("puzzlith: unknown command `{cmd}`\n{}", usage()));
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
            "puzzlith: `{cmd}` cannot run with{with}{got}\nusage:\n{}",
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
        ["suggest", file, dir] => suggest(file, dir),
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

/// Argument `what` of `cmd` as a whole number of at least 1.
fn at_least_one(cmd: &str, what: &str, text: &str) -> Result<u64, Stop> {
    match number(cmd, what, text)? {
        0 => Err(Stop(
            2,
            format!(
                "puzzlith: `{cmd}` needs at least 1 for <{what}>, got `{text}`\nusage:\n{}",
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
                "puzzlith: `{cmd}` needs a whole number for <{what}>, got `{text}`\nusage:\n{}",
                forms(Some(cmd))
            ),
        )
    })
}
