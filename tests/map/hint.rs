//! Mirror test for `map/hint.rs`: hints name what the lens dropped (map V10).

use super::*;
use puzzle_notation::map::hint;

#[test]
fn hints_name_what_the_lens_dropped() {
    let (m, _) = lens(&fixture("party-to-colouring.map")).unwrap_or_else(|e| panic!("{e}"));
    let p = puzzle("party-tables.puz");
    let target = p.decls.iter().find_map(|d| {
        if let Decl::Target(t) = d {
            t.first().cloned()
        } else {
            None
        }
    });
    let target: Formula = target.unwrap_or_else(|| panic!("no target"));
    assert_eq!(hint(&m, &target, None), names(&["loudness"]));
    let rule = p.decls.iter().find_map(|d| {
        if let Decl::Rule { body, .. } = d {
            Some(body.clone())
        } else {
            None
        }
    });
    assert_eq!(
        hint(
            &m,
            &rule.unwrap_or_else(|| panic!("no rule")),
            Some(&n("apart"))
        ),
        Vec::<Name>::new()
    );
}

#[test]
fn defs_map_and_hints_see_inside_connectives() {
    let p = check_puzzle(
        "d.puz",
        "puzzle-notation 1\npuzzle d\n  sort K\n  def D(x: K) := x = x\n",
        None,
    )
    .unwrap_or_else(|r| panic!("{r:?}"));
    let text = "puzzle-notation 1\nmap d -> d\n  sort K => K\n    elements same\n  def D => D\n  drops none\n  adds none\n";
    let (m, _) = check(&[&p], &[&p], "m", text).unwrap_or_else(|r| panic!("{r:?}"));
    let rule = puzzle_notation::syntax::parse_puzzle(
        "r",
        "puzzle-notation 1\npuzzle r\n  rule r: A and (B or K)\n",
    )
    .unwrap_or_else(|r| panic!("{r:?}"));
    let Some(Decl::Rule { body, .. }) = rule.decls.first() else {
        panic!()
    };
    assert_eq!(hint(&m, body, None), Vec::<Name>::new());
}
