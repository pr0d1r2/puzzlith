//! Mirror test for `syntax/ast.rs`: the seam types, built from outside the
//! crate as `canon`, `eval` and `map` will build them.

use puzzle_notation::syntax::ast::{
    Binder, CmpOp, Decl, Expr, Formula, Name, Pos, Puzzle, Refusal,
};

fn n(s: &str) -> Name {
    Name(s.to_owned())
}

#[test]
fn the_party_rule_is_expressible() {
    let apart = Formula::Forall(
        vec![
            Binder {
                var: n("a"),
                sort: n("Kid"),
            },
            Binder {
                var: n("b"),
                sort: n("Kid"),
            },
        ],
        Box::new(Formula::Implies(
            Box::new(Formula::Rel(
                n("Quarrel"),
                vec![Expr::Var(n("a")), Expr::Var(n("b"))],
            )),
            Box::new(Formula::Cmp(
                CmpOp::Ne,
                Expr::Apply(n("seat"), vec![Expr::Var(n("a"))]),
                Expr::Apply(n("seat"), vec![Expr::Var(n("b"))]),
            )),
        )),
    );
    let puzzle = Puzzle {
        name: n("party-tables"),
        extends: None,
        decls: vec![
            Decl::Sort(n("Kid")),
            Decl::Rule {
                name: n("apart"),
                body: apart,
            },
        ],
    };
    assert_eq!(puzzle.decls.len(), 2);
}

#[test]
fn a_refusal_names_file_and_position() {
    let r = Refusal {
        file: "a.puz".to_owned(),
        pos: Pos { line: 3, col: 7 },
        reason: "x".to_owned(),
    };
    assert!(r.pos < Pos { line: 3, col: 8 });
}

#[test]
fn atoms_are_ordered() {
    use puzzle_notation::syntax::ast::{Atom, Number};
    let mut v = [
        Atom::Number(Number("3".to_owned())),
        Atom::Name(n("blue")),
        Atom::Name(n("red")),
    ];
    v.sort();
    assert_eq!(v[0], Atom::Name(n("blue")));
}

#[test]
fn atoms_read_as_written() {
    use puzzle_notation::syntax::ast::{Atom, Number};
    assert_eq!(Atom::Name(n("red")).text(), "red");
    assert_eq!(Atom::Number(Number("-1/2".to_owned())).text(), "-1/2");
}
