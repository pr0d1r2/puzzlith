//! Mirror test for `syntax/cursor.rs`: refusals at a position, and nesting
//! past 64 refused (syntax V3, V5).

use crate::parse::*;
use puzzle_notation::syntax::*;

#[test]
fn refusals_carry_positions() {
    let r = refusal("  sort S\n  colour S\n");
    assert_eq!((r.pos.line, r.pos.col, r.file.as_str()), (4, 3, "p.puz"));
    assert!(r.reason.contains("colour"));
    assert_eq!(refusal("  rule r: A(x\n").pos.line, 3);
    assert!(refusal("  rule r: A <=> B <=> C\n").reason.contains("<=>"));
    assert!(refusal("  rule r: 1 + 2\n").reason.contains("formula"));
    assert!(refusal("  sort S T\n").reason.contains("end of line"));
    assert!(refusal("    sort S\n").reason.contains("indent"));
    assert!(refusal("  find f: Int\n").reason.contains("->"));
}

#[test]
fn nesting_past_64_is_refused() {
    let deep = format!("  rule r: {}A{}\n", "(".repeat(70), ")".repeat(70));
    assert!(refusal(&deep).reason.contains("64"));
    let ok = format!("  rule r: {}A{}\n", "(".repeat(20), ")".repeat(20));
    assert!(parse_puzzle("p", &puzzle_text(&ok)).is_ok());
}
