//! Mirror test for `lens/report.rs`: a report parses like any other file
//! (D58, lens T9, root V3).

use puzzle_notation::lens::{fmt_report, parse_report};
use std::path::Path;

fn catalogue_reports() -> Vec<(String, String)> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("catalogue");
    let mut out: Vec<(String, String)> = std::fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("{e}"))
        .map(|e| e.unwrap_or_else(|e| panic!("{e}")).path())
        .filter(|p| p.extension().is_some_and(|x| x == "report"))
        .map(|p| {
            let text = std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{e}"));
            (p.display().to_string(), text)
        })
        .collect();
    out.sort();
    out
}

#[test]
fn every_gathered_report_parses_and_is_already_canonical() {
    let reports = catalogue_reports();
    assert_eq!(reports.len(), 6);
    for (file, text) in reports {
        let r = parse_report(&file, &text).unwrap_or_else(|e| panic!("{e:?}"));
        assert!(!r.lenses.is_empty(), "{file}");
        assert_eq!(fmt_report(&file, &text), Ok(text), "{file}");
    }
}

const PARTY: &str = "puzzle-notation 1\nreport party-tables\n  lens colouring\n    via party-to-colouring.map\n    checked party-tables\n    direction exact\n    keeps Kid, Table, Quarrel, seat, apart\n    drops noise, loudness\n    adds none\n    answered seat\n    rule apart holds\n    resolved\n  conflicts none\n  dominates none\n  exit 0\n";

#[test]
fn the_parts_are_read_back() {
    let r = parse_report("r", PARTY).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(r.puzzle.0, "party-tables");
    assert_eq!(r.lenses.len(), 1);
    assert_eq!(r.lenses[0].name.0, "colouring");
    assert_eq!(
        r.lenses[0].lines.first().map(String::as_str),
        Some("via party-to-colouring.map")
    );
    assert_eq!(
        r.lenses[0].lines.last().map(String::as_str),
        Some("resolved")
    );
    assert_eq!(
        (r.conflicts.as_str(), r.dominates.as_str(), r.exit),
        ("none", "none", 0)
    );
    assert!(r.values.is_empty());
    let with_values = PARTY.to_owned() + "  values\n    calm(seat) 0.75 within 0.001\n";
    let r = parse_report("r", &with_values).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(r.values, ["calm(seat) 0.75 within 0.001"]);
    assert_eq!(fmt_report("r", &with_values), Ok(with_values.clone()));
}

#[test]
fn fmt_collapses_spaces_and_keeps_the_rest() {
    let messy = PARTY
        .replace("report party-tables", "report   party-tables")
        .replace("rule apart holds", "rule  apart   holds  ")
        .replace("  conflicts", "\n  conflicts");
    assert_eq!(fmt_report("r", &messy), Ok(PARTY.to_owned()));
}

#[test]
fn a_broken_report_is_refused_where_it_breaks() {
    let cases = [
        (PARTY.replace("puzzle-notation 1", "puzzle-notation 2"), "r:1:1: line 1 must be `puzzle-notation 1`"),
        (PARTY.replace("report party-tables", "fill party-tables"), "r:2:1: expected `report <puzzle>`, found `fill party-tables`"),
        (PARTY.replace("    via party-to-colouring.map\n", ""), "r:4:5: lens `colouring` must go on with `via`, found `checked party-tables`"),
        (PARTY.replace("    rule apart holds\n", "    banana 3\n"), "r:11:5: `banana` is not a line of a lens block"),
        (PARTY.replace("    resolved\n", ""), "r:12:3: lens `colouring` ends without `resolved`, `unresolved` or `impossible`"),
        (PARTY.replace("  exit 0\n", "  exit maybe\n"), "r:15:3: `exit` takes a code from 0 to 5, found `maybe`"),
        (PARTY.replace("  exit 0\n", ""), "r:15:1: the report ends before its `exit` line"),
        (PARTY.replace("  dominates none\n", ""), "r:14:3: expected `dominates`, found `exit 0`"),
        (PARTY.replace("    answered seat\n", "   answered seat\n"), "r:10:1: indent by 2 or 4 spaces"),
        (PARTY.replace("    answered seat\n", "\tanswered seat\n"), "r:10:1: a tab; use spaces"),
        (PARTY.replace("  exit 0\n", "  exit 0\n  exit 0\n"), "r:16:3: nothing may follow `exit` but `values`"),
        (PARTY.replace("  lens colouring\n", "  lens\n"), "r:3:3: `lens` needs a name"),
        (PARTY.replace("  lens colouring\n", "    stray\n  lens colouring\n"), "r:3:5: a line of 4 spaces belongs to a lens block or `values`"),
        ("puzzle-notation 1\n".to_owned(), "r:2:1: expected `report <puzzle>`, found the end of the file"),
        (PARTY[..PARTY.find("    resolved").unwrap_or(0)].to_owned(), "r:12:3: lens `colouring` ends without `resolved`, `unresolved` or `impossible`"),
        (format!("{PARTY}{}", " ".repeat(16 * 1024 * 1024)), "r:1:1: file is over the 16 MiB limit"),
        (PARTY.replace("  lens colouring\n    via party-to-colouring.map\n    checked party-tables\n    direction exact\n    keeps Kid, Table, Quarrel, seat, apart\n    drops noise, loudness\n    adds none\n    answered seat\n    rule apart holds\n    resolved\n", ""), "r:3:3: a report has at least one lens"),
    ];
    for (text, says) in cases {
        let got = parse_report("r", &text)
            .map(|r| format!("{r:?}"))
            .map_err(|e| format!("{}:{}:{}: {}", e.file, e.pos.line, e.pos.col, e.reason));
        assert_eq!(got, Err(says.to_owned()), "{text}");
    }
}
