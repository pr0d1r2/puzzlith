//! Mirror test for `syntax/parse.rs`: the party files of the spec sketch,
//! and refusals with positions (syntax V3, V4, V5).

use puzzle_notation::syntax::ast::*;
use puzzle_notation::syntax::{
    parse_fill, parse_given, parse_lenses, parse_map, parse_none, parse_puzzle,
};

fn fixture(name: &str) -> String {
    let path = format!("{}/tests/fixtures/party/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn n(s: &str) -> Name {
    Name(s.to_owned())
}

fn var(s: &str) -> Expr {
    Expr::Var(n(s))
}

fn app(f: &str, args: Vec<Expr>) -> Expr {
    Expr::Apply(n(f), args)
}

fn kid(v: &str) -> Binder {
    Binder {
        var: n(v),
        sort: n("Kid"),
    }
}

fn puzzle_text(body: &str) -> String {
    format!("puzzle-notation 1\npuzzle p\n{body}")
}

fn refusal(body: &str) -> Refusal {
    match parse_puzzle("p.puz", &puzzle_text(body)) {
        Ok(p) => panic!("{body:?} parsed: {p:?}"),
        Err(r) => r,
    }
}

#[test]
fn the_party_puzzle_parses() {
    let p = parse_puzzle("party-tables.puz", &fixture("party-tables.puz"))
        .unwrap_or_else(|r| panic!("{r:?}"));
    assert_eq!(p.name, n("party-tables"));
    assert_eq!(p.extends, None);
    let apart = Formula::Forall(
        vec![kid("a"), kid("b")],
        Box::new(Formula::Implies(
            Box::new(Formula::Rel(n("Quarrel"), vec![var("a"), var("b")])),
            Box::new(Formula::Cmp(
                CmpOp::Ne,
                app("seat", vec![var("a")]),
                app("seat", vec![var("b")]),
            )),
        )),
    );
    let kid_to_table = Type::Func(
        Box::new(Type::Sort(n("Kid"))),
        Box::new(Type::Sort(n("Table"))),
    );
    assert_eq!(
        p.decls,
        vec![
            Decl::Sort(n("Kid")),
            Decl::Sort(n("Table")),
            Decl::GivenRel {
                name: n("Quarrel"),
                args: vec![n("Kid"), n("Kid")]
            },
            Decl::GivenFn {
                name: n("noise"),
                from: n("Kid"),
                to: Type::Int
            },
            Decl::Find {
                name: n("seat"),
                from: n("Kid"),
                to: Type::Sort(n("Table"))
            },
            Decl::Rule {
                name: n("apart"),
                body: apart
            },
            Decl::Measure {
                name: n("loudness"),
                input: kid_to_table,
                output: Type::Int,
                exactness: Exactness::Exact,
                by: n("group-max-noise"),
                also: vec![],
            },
            Decl::Goal {
                finds: vec![n("seat")],
                objective: None
            },
            Decl::Target(vec![Formula::Cmp(
                CmpOp::Le,
                app("loudness", vec![var("seat")]),
                Expr::Num(Number("6".to_owned())),
            )]),
        ]
    );
}

#[test]
fn extensions_ladders_defs_and_objectives_parse() {
    let p = parse_puzzle("party-sunny.puz", &fixture("party-sunny.puz"))
        .unwrap_or_else(|r| panic!("{r:?}"));
    assert_eq!(p.extends, Some(n("party-tables")));
    let num = |s: &str| Number(s.to_owned());
    let ladder = Exactness::Ladder(vec![
        Step {
            name: n("f32"),
            within: Some(num("0.001")),
        },
        Step {
            name: n("f64"),
            within: Some(num("1e-9")),
        },
        Step {
            name: n("exact"),
            within: None,
        },
    ]);
    assert!(
        p.decls
            .iter()
            .any(|d| matches!(d, Decl::Measure { exactness, .. } if *exactness == ladder))
    );
    let def = Decl::Def {
        name: n("Apart"),
        params: vec![kid("a"), kid("b")],
        body: Formula::Not(Box::new(Formula::Cmp(
            CmpOp::Eq,
            app("seat", vec![var("a")]),
            app("seat", vec![var("b")]),
        ))),
    };
    assert!(p.decls.contains(&def));
    let goal = Decl::Goal {
        finds: vec![n("seat")],
        objective: Some(Objective::Minimise(n("loudness"))),
    };
    assert!(p.decls.contains(&goal));
    assert!(
        p.decls
            .iter()
            .any(|d| matches!(d, Decl::Target(t) if t.len() == 3))
    );
}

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

#[test]
fn headers_must_match_the_kind() {
    assert!(parse_puzzle("p", "puzzle-notation 1\ngiven p\n").is_err());
    assert!(parse_given("g", "puzzle-notation 1\npuzzle p\n").is_err());
    assert!(parse_puzzle("p", "puzzle-notation 1\n").is_err_and(|r| r.reason.contains("header")));
}

#[test]
fn the_party_given_parses() {
    let g = parse_given("party.given", &fixture("party.given")).unwrap_or_else(|r| panic!("{r:?}"));
    assert_eq!(g.puzzle, n("party-tables"));
    assert_eq!(
        g.lines[0],
        GivenLine::Elements {
            sort: n("Kid"),
            elements: vec![n("ana"), n("ben"), n("cai"), n("dan")]
        }
    );
    assert_eq!(
        g.lines[2],
        GivenLine::Facts {
            rel: n("Quarrel"),
            tuples: vec![
                vec![n("ana"), n("ben")],
                vec![n("ben"), n("cai")],
                vec![n("cai"), n("dan")]
            ],
        }
    );
    let three = Number("3".to_owned());
    assert!(
        matches!(&g.lines[3], GivenLine::Values { func, pairs } if *func == n("noise") && pairs[0] == (n("ana"), three))
    );
    let unary = parse_given("g", "puzzle-notation 1\ngiven p\n  LikesSun = (dan)\n")
        .unwrap_or_else(|r| panic!("{r:?}"));
    assert_eq!(
        unary.lines[0],
        GivenLine::Facts {
            rel: n("LikesSun"),
            tuples: vec![vec![n("dan")]]
        }
    );
}

#[test]
fn the_party_map_parses() {
    let m =
        parse_map("m.map", &fixture("party-to-colouring.map")).unwrap_or_else(|r| panic!("{r:?}"));
    assert_eq!(
        (m.from.clone(), m.to.clone()),
        (n("party-tables"), n("graph-colouring"))
    );
    let elements = Elements::List(vec![
        (n("ana"), n("n1")),
        (n("ben"), n("n2")),
        (n("cai"), n("n3")),
        (n("dan"), n("n4")),
    ]);
    assert_eq!(
        m.lines[0],
        MapLine::Sort {
            from: n("Kid"),
            to: n("Node"),
            elements
        }
    );
    assert_eq!(
        m.lines[2],
        MapLine::Item {
            kind: n("given"),
            from: n("Quarrel"),
            to: n("Edge")
        }
    );
    assert_eq!(m.lines[5], MapLine::Drops(vec![n("noise"), n("loudness")]));
    assert_eq!(m.lines[6], MapLine::Adds(vec![]));
    let same = parse_map(
        "m",
        "puzzle-notation 1\nmap a -> b\n  sort S => T\n    elements same\n",
    )
    .unwrap_or_else(|r| panic!("{r:?}"));
    assert_eq!(
        same.lines[0],
        MapLine::Sort {
            from: n("S"),
            to: n("T"),
            elements: Elements::Same
        }
    );
    assert!(
        parse_map("m", "puzzle-notation 1\nmap a -> b\n  sort S => T\n")
            .is_err_and(|r| r.reason.contains("elements"))
    );
}

#[test]
fn the_party_lenses_and_fill_parse() {
    let shared = format!(
        "{}  share party-tables.Kid = school.Pupil\n",
        fixture("party.lenses")
    );
    let l = parse_lenses("l", &shared).unwrap_or_else(|r| panic!("{r:?}"));
    assert_eq!(
        l.lenses,
        vec![Lens {
            name: n("colouring"),
            via: "party-to-colouring.map".to_owned()
        }]
    );
    assert_eq!(
        l.shares,
        vec![Share {
            left: (n("party-tables"), n("Kid")),
            right: (n("school"), n("Pupil"))
        }]
    );
    let f = parse_fill("f", &fixture("party.fill")).unwrap_or_else(|r| panic!("{r:?}"));
    assert_eq!(f.finds[0].0, n("seat"));
    assert_eq!(f.finds[0].1[1], (n("ben"), Atom::Name(n("blue"))));
    let numeric = parse_fill("f", "puzzle-notation 1\nfill p\n  f = a 3, b -1/2\n")
        .unwrap_or_else(|r| panic!("{r:?}"));
    assert_eq!(
        numeric.finds[0].1[1],
        (n("b"), Atom::Number(Number("-1/2".to_owned())))
    );
}

#[test]
fn every_malformed_declaration_is_refused_with_its_reason() {
    let cases = [
        ("  sort 3\n", "expected a name"),
        (
            "  given w: Kid -> Int\n  given n: Kid -> 3\n",
            "expected a name",
        ),
        ("  (x)\n", "expected a declaration"),
        ("  find f: (Kid -> Kid) -> Int\n", "domain must be a sort"),
        ("  measure m: Int exact by x\n", "a measure has a type"),
        (
            "  measure m: Int -> Int within x by y\n",
            "expected a number",
        ),
        (
            "  measure m: Int -> Int roughly by y\n",
            "expected `exact`, `within` or `ladder`",
        ),
        ("  goal minimise m\n", "names a find before its objective"),
        ("  rule r: forall\n", "expected a name"),
        ("  rule r: and\n", "expected a name"),
        (
            "  measure m: Int -> Int ladder (f32 within x) by y\n",
            "expected a number",
        ),
        ("  goal f, minimise\n", "names a find before its objective"),
    ];
    for (body, reason) in cases {
        let r = refusal(body);
        assert!(r.reason.contains(reason), "{body:?}: {r:?}");
    }
    let header = parse_puzzle("p", "puzzle-notation 1\n  puzzle p\n");
    assert!(header.is_err_and(|r| r.reason.contains("header line is not indented")));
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

#[test]
fn malformed_maps_and_lenses_are_refused() {
    let map = |body: &str| parse_map("m", &format!("puzzle-notation 1\nmap a -> b\n{body}"));
    assert!(map("  colour A => B\n").is_err_and(|r| r.reason.contains("cannot be mapped")));
    assert!(
        map("  sort A => B\n    elements a => 3\n")
            .is_err_and(|r| r.reason.contains("expected a name"))
    );
    let given = parse_given("g", "puzzle-notation 1\ngiven p\n  R = (a, 3)\n");
    assert!(given.is_err_and(|r| r.reason.contains("expected a name")));
    let two = parse_puzzle("p", &puzzle_text("  goal f, g\n")).unwrap_or_else(|r| panic!("{r:?}"));
    assert!(matches!(&two.decls[0], Decl::Goal { finds, .. } if finds.len() == 2));
    let lenses = |body: &str| parse_lenses("l", &format!("puzzle-notation 1\nlenses p\n{body}"));
    assert!(lenses("  lens c via\n").is_err_and(|r| r.reason.contains("file path")));
    assert!(lenses("  lens c via a .map\n").is_err_and(|r| r.reason.contains("no spaces")));
}

#[test]
fn a_no_solution_claim_parses_or_says_why_not() {
    assert_eq!(
        parse_none(
            "n",
            "puzzle-notation 1\nnone graph-colouring\n  exhausted 8\n"
        ),
        Ok(NoSolution {
            puzzle: n("graph-colouring"),
            exhausted: 8
        })
    );
    for (bad, line) in [
        ("puzzle-notation 1\nnone p\n", 2),
        (
            "puzzle-notation 1\nnone p\n  exhausted 8\n  exhausted 9\n",
            4,
        ),
        ("puzzle-notation 1\nnone p\n  exhausted many\n", 3),
        ("puzzle-notation 1\nnone p\n  exhausted 1.5\n", 3),
        ("puzzle-notation 1\nnone p\n  refuted 8\n", 3),
        ("puzzle-notation 1\nfill p\n  exhausted 8\n", 2),
    ] {
        let r = parse_none("n", bad);
        assert!(
            r.as_ref().is_err_and(|r| r.pos.line == line),
            "{bad:?}: {r:?}"
        );
    }
}

#[test]
fn a_measure_names_more_implementations_with_also() {
    let p = parse_puzzle(
        "p",
        "puzzle-notation 1\npuzzle p\n  measure m: (K -> T) -> Int exact by a also b, c\n",
    )
    .unwrap_or_else(|r| panic!("{r:?}"));
    assert!(
        matches!(p.decls.first(), Some(Decl::Measure { by, also, .. }) if by == &n("a") && also == &vec![n("b"), n("c")]),
        "{:?}",
        p.decls
    );
}
