//! Reading a report back (D58: it parses like any other file) and its
//! canonical layout (lens T9).

use crate::syntax::ast::{Name, Pos, Refusal};
use crate::syntax::lex::{MAX_BYTES, VERSION_LINE};

/// A report as text: its lens blocks line by line, then the closing lines.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReportFile {
    /// `report <puzzle>`
    pub puzzle: Name,
    /// One block per lens, in file order.
    pub lenses: Vec<ReportLens>,
    /// What follows `conflicts`.
    pub conflicts: String,
    /// What follows `dominates`.
    pub dominates: String,
    /// The `exit` code.
    pub exit: u8,
    /// The lines under `values`, if any.
    pub values: Vec<String>,
}

/// One `lens <name>` block: its lines after the name, spaces collapsed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReportLens {
    /// `lens <name>`
    pub name: Name,
    /// `via ..` through `resolved` | `unresolved` | `impossible`.
    pub lines: Vec<String>,
}

/// The first lines of every lens block, in this order.
const OPENING: [&str; 6] = ["via", "checked", "direction", "keeps", "drops", "adds"];

/// The lines a lens block may hold after its opening.
const MIDDLE: [&str; 7] = [
    "concepts",
    "answered",
    "unanswered",
    "rule",
    "target",
    "hint",
    "no",
];

/// The verdicts that close a lens block.
const VERDICTS: [&str; 3] = ["resolved", "unresolved", "impossible"];

/// The closing lines, in order, after the lens blocks.
const CLOSING: [&str; 3] = ["conflicts", "dominates", "exit"];

fn refuse(file: &str, line: u32, col: u32, reason: &str) -> Refusal {
    Refusal {
        file: file.to_owned(),
        pos: Pos { line, col },
        reason: reason.to_owned(),
    }
}

/// Where the reader is.
enum At {
    /// Among lens blocks; the open one, if any.
    Lenses(Option<ReportLens>),
    /// Expecting closing line `k` of `CLOSING`.
    Closing(usize),
    /// After `exit`; `true` once `values` began.
    Done(bool),
}

/// Parses a report, refusing at the line and column that breaks its shape.
pub fn parse_report(file: &str, text: &str) -> Result<ReportFile, Refusal> {
    let fail = |line, col, reason: &str| refuse(file, line, col, reason);
    if text.len() > MAX_BYTES {
        return Err(fail(1, 1, "file is over the 16 MiB limit"));
    }
    let mut lines = (1u32..).zip(text.lines());
    if lines.next().map(|(_, l)| l) != Some(VERSION_LINE) {
        return Err(fail(1, 1, &format!("line 1 must be `{VERSION_LINE}`")));
    }
    let header = lines
        .next()
        .map(|(_, l)| l.split_whitespace().collect::<Vec<_>>());
    let puzzle = match header.as_deref() {
        Some(["report", name]) => Name((*name).to_owned()),
        Some(words) => {
            let found = words.join(" ");
            return Err(fail(
                2,
                1,
                &format!("expected `report <puzzle>`, found `{found}`"),
            ));
        }
        None => {
            return Err(fail(
                2,
                1,
                "expected `report <puzzle>`, found the end of the file",
            ));
        }
    };
    let mut r = ReportFile {
        puzzle,
        lenses: Vec::new(),
        conflicts: String::new(),
        dominates: String::new(),
        exit: 0,
        values: Vec::new(),
    };
    let mut at = At::Lenses(None);
    let mut last = 2;
    for (n, raw) in lines {
        last = n;
        if raw.contains('\t') {
            return Err(fail(n, 1, "a tab; use spaces"));
        }
        let words: Vec<&str> = raw.split_whitespace().collect();
        let Some((&key, rest)) = words.split_first() else {
            continue;
        };
        let content = words.join(" ");
        let rest = rest.join(" ");
        match raw.len() - raw.trim_start().len() {
            2 => {
                if let At::Lenses(open) = &mut at {
                    if let Some(l) = open.take() {
                        return Err(unended(file, n, &l));
                    }
                    if key == "lens" {
                        if rest.is_empty() {
                            return Err(fail(n, 3, "`lens` needs a name"));
                        }
                        *open = Some(ReportLens {
                            name: Name(rest),
                            lines: Vec::new(),
                        });
                        continue;
                    }
                    if r.lenses.is_empty() {
                        return Err(fail(n, 3, "a report has at least one lens"));
                    }
                    at = At::Closing(0);
                }
                match &mut at {
                    At::Closing(k) => {
                        if key != CLOSING[*k] {
                            let want = CLOSING[*k];
                            return Err(fail(
                                n,
                                3,
                                &format!("expected `{want}`, found `{content}`"),
                            ));
                        }
                        match *k {
                            0 => r.conflicts = rest,
                            1 => r.dominates = rest,
                            _ => {
                                r.exit =
                                    rest.parse().ok().filter(|c| *c <= 5).ok_or_else(|| {
                                        fail(
                                            n,
                                            3,
                                            &format!(
                                                "`exit` takes a code from 0 to 5, found `{rest}`"
                                            ),
                                        )
                                    })?;
                                at = At::Done(false);
                                continue;
                            }
                        }
                        *k += 1;
                    }
                    At::Done(values) if !*values && content == "values" => *values = true,
                    _ => return Err(fail(n, 3, "nothing may follow `exit` but `values`")),
                }
            }
            4 => match &mut at {
                At::Lenses(Some(l)) => {
                    let k = l.lines.len();
                    let fits = match OPENING.get(k) {
                        Some(want) if key != *want => {
                            let (name, want) = (&l.name.0, want);
                            return Err(fail(
                                n,
                                5,
                                &format!(
                                    "lens `{name}` must go on with `{want}`, found `{content}`"
                                ),
                            ));
                        }
                        Some(_) => true,
                        None => MIDDLE.contains(&key) || VERDICTS.contains(&key),
                    };
                    if !fits {
                        return Err(fail(
                            n,
                            5,
                            &format!("`{key}` is not a line of a lens block"),
                        ));
                    }
                    l.lines.push(content);
                    if VERDICTS.contains(&key) {
                        r.lenses.push(l.clone());
                        at = At::Lenses(None);
                    }
                }
                At::Done(true) => r.values.push(content),
                _ => {
                    return Err(fail(
                        n,
                        5,
                        "a line of 4 spaces belongs to a lens block or `values`",
                    ));
                }
            },
            _ => return Err(fail(n, 1, "indent by 2 or 4 spaces")),
        }
    }
    match at {
        At::Done(_) => Ok(r),
        At::Lenses(Some(l)) => Err(unended(file, last + 1, &l)),
        _ => Err(fail(last + 1, 1, "the report ends before its `exit` line")),
    }
}

/// A lens block that stopped before its verdict.
fn unended(file: &str, line: u32, l: &ReportLens) -> Refusal {
    refuse(
        file,
        line,
        3,
        &format!(
            "lens `{}` ends without `resolved`, `unresolved` or `impossible`",
            l.name.0
        ),
    )
}

/// The canonical text of a report.
pub fn print_report_file(r: &ReportFile) -> String {
    let mut out = format!("{VERSION_LINE}\nreport {}\n", r.puzzle.0);
    for l in &r.lenses {
        out.push_str(&format!("  lens {}\n", l.name.0));
        for line in &l.lines {
            out.push_str(&format!("    {line}\n"));
        }
    }
    out.push_str(&format!(
        "  conflicts {}\n  dominates {}\n  exit {}\n",
        r.conflicts, r.dominates, r.exit
    ));
    if !r.values.is_empty() {
        out.push_str("  values\n");
        for v in &r.values {
            out.push_str(&format!("    {v}\n"));
        }
    }
    out
}

/// `parse_report` then `print_report_file`.
pub fn fmt_report(file: &str, text: &str) -> Result<String, Refusal> {
    parse_report(file, text).map(|r| print_report_file(&r))
}
