//! Mirror test for `syntax/formula.rs`: precedence and grouping.

use crate::parse::*;
use puzzle_notation::syntax::ast::*;
use puzzle_notation::syntax::*;

#[test]
fn precedence_and_grouping() {
    let rule = |text: &str| match parse_puzzle("p", &puzzle_text(&format!("  rule r: {text}\n"))) {
        Ok(Puzzle { decls, .. }) => match decls.into_iter().next() {
            Some(Decl::Rule { body, .. }) => body,
            other => panic!("{other:?}"),
        },
        Err(r) => panic!("{text:?}: {r:?}"),
    };
    let a = || Formula::Rel(n("A"), vec![]);
    let b = || Formula::Rel(n("B"), vec![]);
    let c = || Formula::Rel(n("C"), vec![]);
    assert_eq!(
        rule("A or B and C"),
        Formula::Or(vec![a(), Formula::And(vec![b(), c()])])
    );
    assert_eq!(
        rule("A => B => C"),
        Formula::Implies(
            Box::new(a()),
            Box::new(Formula::Implies(Box::new(b()), Box::new(c())))
        )
    );
    assert_eq!(
        rule("(A and B) and C"),
        Formula::And(vec![Formula::And(vec![a(), b()]), c()])
    );
    assert_eq!(
        rule("not A and B"),
        Formula::And(vec![Formula::Not(Box::new(a())), b()])
    );
    let sum = Expr::Arith(
        ArithOp::Sub,
        Box::new(Expr::Arith(
            ArithOp::Sub,
            Box::new(var("x")),
            Box::new(var("y")),
        )),
        Box::new(var("z")),
    );
    assert_eq!(
        rule("x - y - z = 0"),
        Formula::Cmp(CmpOp::Eq, sum, Expr::Num(Number("0".to_owned())))
    );
    let grouped = Expr::Arith(
        ArithOp::Mul,
        Box::new(Expr::Arith(
            ArithOp::Add,
            Box::new(var("x")),
            Box::new(var("y")),
        )),
        Box::new(var("z")),
    );
    assert_eq!(
        rule("(x + y) * z >= 1"),
        Formula::Cmp(CmpOp::Ge, grouped, Expr::Num(Number("1".to_owned())))
    );
}

#[test]
fn objectives_iff_division_and_grouped_terms_parse() {
    let p = parse_puzzle(
        "p",
        &puzzle_text("  goal f maximise m\n  measure m: Int -> Int within 1/2 by y\n  rule r: A <=> (f(x)) / 2 <= 3\n"),
    )
    .unwrap_or_else(|r| panic!("{r:?}"));
    assert!(
        matches!(&p.decls[0], Decl::Goal { objective: Some(Objective::Maximise(m)), .. } if *m == n("m"))
    );
    assert!(
        matches!(&p.decls[1], Decl::Measure { exactness: Exactness::Within(q), .. } if q.0 == "1/2")
    );
    let Decl::Rule {
        body: Formula::Iff(_, right),
        ..
    } = &p.decls[2]
    else {
        panic!("{:?}", p.decls[2]);
    };
    assert!(matches!(
        &**right,
        Formula::Cmp(CmpOp::Le, Expr::Arith(ArithOp::Div, _, _), _)
    ));
}
