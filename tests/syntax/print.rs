//! Mirror test for `syntax/print.rs`: canonical layout, round trip (syntax
//! V1, V2) and idempotent `fmt` (root V3).

use proptest::prelude::*;
use puzzle_notation::syntax::ast::*;
use puzzle_notation::syntax::*;

fn fixture(name: &str) -> String {
    let path = format!("{}/tests/fixtures/party/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn formatted(file: &str, text: &str) -> String {
    fmt(file, text).unwrap_or_else(|r| panic!("{file}: {r:?}"))
}

#[test]
fn the_party_files_are_already_canonical() {
    for f in [
        "party-tables.puz",
        "graph-colouring.puz",
        "party-sunny.puz",
        "party.given",
        "party-to-colouring.map",
        "party.lenses",
        "party.fill",
    ] {
        let text = fixture(f);
        assert_eq!(formatted(f, &text), text, "{f}");
    }
}

#[test]
fn fmt_normalises_spacing_and_blank_lines() {
    let messy = "puzzle-notation 1\npuzzle  p\n\n  sort   S\n  rule r:forall x:S.(R(x)and(R(x)))\n";
    let clean = "puzzle-notation 1\npuzzle p\n  sort S\n  rule r: forall x: S. R(x) and R(x)\n";
    assert_eq!(formatted("p", messy), clean);
    assert_eq!(formatted("p", clean), clean);
}

#[test]
fn fmt_keeps_needed_parentheses_only() {
    let text = "puzzle-notation 1\npuzzle p\n  rule r: (A or B) and not (C => D) and (x + y) * z >= 1 - (2 - w)\n  rule q: A => (forall x: S. B(x))\n";
    assert_eq!(formatted("p", text), text);
}

#[test]
fn a_formula_prints_as_a_rule_body() {
    let p = parse_puzzle(
        "p",
        "puzzle-notation 1\npuzzle p\n  rule r: (A or B) and C\n",
    )
    .unwrap_or_else(|r| panic!("{r:?}"));
    let Some(Decl::Rule { body, .. }) = p.decls.first() else {
        panic!("{:?}", p.decls);
    };
    assert_eq!(print_formula(body), "(A or B) and C");
}

#[test]
fn fmt_refuses_what_it_cannot_parse() {
    assert!(
        fmt("x", "puzzle-notation 1\nnonsense p\n").is_err_and(|r| r.reason.contains("header"))
    );
    assert!(fmt("x", "puzzle-notation 2\npuzzle p\n").is_err());
    assert!(fmt("x", "puzzle-notation 1\n(p)\n").is_err_and(|r| r.reason.contains("header")));
    assert!(fmt("x", "puzzle-notation 1\n").is_err_and(|r| r.reason.contains("header")));
}

const NAMES: [&str; 6] = ["a", "b", "Kid", "seat", "x-y", "R2"];

fn name() -> impl Strategy<Value = Name> {
    prop::sample::select(NAMES.to_vec()).prop_map(|s| Name(s.to_owned()))
}

fn number() -> impl Strategy<Value = Number> {
    prop::sample::select(vec!["0", "3", "-2", "7/4", "0.5", "1e-9", "-1/3"])
        .prop_map(|s| Number(s.to_owned()))
}

fn expr() -> impl Strategy<Value = Expr> {
    let leaf = prop_oneof![name().prop_map(Expr::Var), number().prop_map(Expr::Num)];
    leaf.prop_recursive(4, 24, 3, |inner| {
        prop_oneof![
            (name(), prop::collection::vec(inner.clone(), 1..3))
                .prop_map(|(n, a)| Expr::Apply(n, a)),
            (
                prop::sample::select(vec![ArithOp::Add, ArithOp::Sub, ArithOp::Mul, ArithOp::Div]),
                inner.clone(),
                inner
            )
                .prop_map(|(o, l, r)| Expr::Arith(o, Box::new(l), Box::new(r))),
        ]
    })
}

fn binders() -> impl Strategy<Value = Vec<Binder>> {
    prop::collection::vec(
        (name(), name()).prop_map(|(var, sort)| Binder { var, sort }),
        1..3,
    )
}

fn formula() -> impl Strategy<Value = Formula> {
    let cmp = prop::sample::select(vec![
        CmpOp::Eq,
        CmpOp::Ne,
        CmpOp::Lt,
        CmpOp::Le,
        CmpOp::Gt,
        CmpOp::Ge,
    ]);
    let leaf = prop_oneof![
        (cmp, expr(), expr()).prop_map(|(o, l, r)| Formula::Cmp(o, l, r)),
        (name(), prop::collection::vec(expr(), 0..3)).prop_map(|(n, a)| Formula::Rel(n, a)),
    ];
    leaf.prop_recursive(5, 32, 3, |inner| {
        prop_oneof![
            prop::collection::vec(inner.clone(), 2..4).prop_map(Formula::And),
            prop::collection::vec(inner.clone(), 2..4).prop_map(Formula::Or),
            inner.clone().prop_map(|f| Formula::Not(Box::new(f))),
            (inner.clone(), inner.clone())
                .prop_map(|(l, r)| Formula::Implies(Box::new(l), Box::new(r))),
            (inner.clone(), inner.clone())
                .prop_map(|(l, r)| Formula::Iff(Box::new(l), Box::new(r))),
            (binders(), inner.clone()).prop_map(|(b, f)| Formula::Forall(b, Box::new(f))),
            (binders(), inner).prop_map(|(b, f)| Formula::Exists(b, Box::new(f))),
        ]
    })
}

fn ty() -> impl Strategy<Value = Type> {
    let leaf = prop_oneof![
        name().prop_map(Type::Sort),
        Just(Type::Int),
        Just(Type::Rational),
        Just(Type::Real)
    ];
    leaf.prop_recursive(3, 8, 2, |inner| {
        (inner.clone(), inner).prop_map(|(a, b)| Type::Func(Box::new(a), Box::new(b)))
    })
}

fn decl() -> impl Strategy<Value = Decl> {
    let exactness = prop_oneof![
        Just(Exactness::Exact),
        number().prop_map(Exactness::Within),
        prop::collection::vec(
            (name(), prop::option::of(number())).prop_map(|(name, within)| Step { name, within }),
            1..3
        )
        .prop_map(Exactness::Ladder),
    ];
    let objective = prop::option::of(prop_oneof![
        name().prop_map(Objective::Minimise),
        name().prop_map(Objective::Maximise)
    ]);
    prop_oneof![
        name().prop_map(Decl::Sort),
        (name(), prop::collection::vec(name(), 1..3))
            .prop_map(|(name, args)| Decl::GivenRel { name, args }),
        (name(), name(), ty()).prop_map(|(name, from, to)| Decl::GivenFn { name, from, to }),
        (name(), name(), ty()).prop_map(|(name, from, to)| Decl::Find { name, from, to }),
        (name(), formula()).prop_map(|(name, body)| Decl::Rule { name, body }),
        (name(), binders(), formula()).prop_map(|(name, params, body)| Decl::Def {
            name,
            params,
            body
        }),
        (
            name(),
            ty(),
            ty(),
            exactness,
            name(),
            prop::collection::vec(name(), 0..3)
        )
            .prop_map(|(name, input, output, exactness, by, also)| Decl::Measure {
                name,
                input,
                output,
                exactness,
                by,
                also,
            }),
        (prop::collection::vec(name(), 1..3), objective)
            .prop_map(|(finds, objective)| Decl::Goal { finds, objective }),
        prop::collection::vec(formula(), 1..3).prop_map(Decl::Target),
    ]
}

fn puzzle() -> impl Strategy<Value = Puzzle> {
    (
        name(),
        prop::option::of(name()),
        prop::collection::vec(decl(), 0..6),
    )
        .prop_map(|(name, extends, decls)| Puzzle {
            name,
            extends,
            decls,
        })
}

fn given() -> impl Strategy<Value = Given> {
    let line = prop_oneof![
        (name(), prop::collection::vec(name(), 1..4))
            .prop_map(|(sort, elements)| GivenLine::Elements { sort, elements }),
        (
            name(),
            prop::collection::vec(prop::collection::vec(name(), 1..3), 1..3)
        )
            .prop_map(|(rel, tuples)| GivenLine::Facts { rel, tuples }),
        (name(), prop::collection::vec((name(), number()), 1..3))
            .prop_map(|(func, pairs)| GivenLine::Values { func, pairs }),
    ];
    (name(), prop::collection::vec(line, 0..5)).prop_map(|(puzzle, lines)| Given { puzzle, lines })
}

fn map() -> impl Strategy<Value = Map> {
    let elements = prop_oneof![
        Just(Elements::Same),
        prop::collection::vec((name(), name()), 1..3).prop_map(Elements::List)
    ];
    let kind = prop::sample::select(vec!["given", "find", "rule", "measure", "def"])
        .prop_map(|s| Name(s.to_owned()));
    let line = prop_oneof![
        (name(), name(), elements).prop_map(|(from, to, elements)| MapLine::Sort {
            from,
            to,
            elements
        }),
        (kind, name(), name()).prop_map(|(kind, from, to)| MapLine::Item { kind, from, to }),
        prop::collection::vec(name(), 0..3).prop_map(MapLine::Drops),
        prop::collection::vec(name(), 0..3).prop_map(MapLine::Adds),
    ];
    (name(), name(), prop::collection::vec(line, 0..5)).prop_map(|(from, to, lines)| Map {
        from,
        to,
        lines,
    })
}

fn lenses() -> impl Strategy<Value = Lenses> {
    let lens = (
        name(),
        prop::sample::select(vec!["a.map", "../x-y.map", "lenses/b2.map"]),
    )
        .prop_map(|(name, via)| Lens {
            name,
            via: via.to_owned(),
        });
    let share =
        ((name(), name()), (name(), name())).prop_map(|(left, right)| Share { left, right });
    (
        name(),
        prop::collection::vec(lens, 0..3),
        prop::collection::vec(share, 0..2),
    )
        .prop_map(|(puzzle, lenses, shares)| Lenses {
            puzzle,
            lenses,
            shares,
        })
}

fn fill() -> impl Strategy<Value = Fill> {
    let atom = prop_oneof![name().prop_map(Atom::Name), number().prop_map(Atom::Number)];
    let find = (name(), prop::collection::vec((name(), atom), 1..3));
    (name(), prop::collection::vec(find, 0..3)).prop_map(|(puzzle, finds)| Fill { puzzle, finds })
}

proptest! {
    #[test]
    fn puzzles_round_trip(p in puzzle()) {
        let text = print_puzzle(&p);
        prop_assert_eq!(parse_puzzle("p", &text), Ok(p), "{}", text);
        prop_assert_eq!(fmt("p", &text), Ok(text.clone()));
    }

    #[test]
    fn no_solution_claims_round_trip(puzzle in name(), exhausted in 0u64..1_000_000) {
        let n = NoSolution { puzzle, exhausted };
        let text = print_none(&n);
        prop_assert_eq!(parse_none("n", &text), Ok(n), "{}", text);
        prop_assert_eq!(fmt("n", &text), Ok(text.clone()));
    }

    #[test]
    fn givens_maps_lenses_and_fills_round_trip(g in given(), m in map(), l in lenses(), f in fill()) {
        let (gt, mt, lt, ft) = (print_given(&g), print_map(&m), print_lenses(&l), print_fill(&f));
        prop_assert_eq!(parse_given("g", &gt), Ok(g), "{}", gt);
        prop_assert_eq!(parse_map("m", &mt), Ok(m), "{}", mt);
        prop_assert_eq!(parse_lenses("l", &lt), Ok(l), "{}", lt);
        prop_assert_eq!(parse_fill("f", &ft), Ok(f), "{}", ft);
        for text in [&gt, &mt, &lt, &ft] {
            prop_assert_eq!(fmt("x", text), Ok(text.clone()));
        }
    }
}

#[test]
fn a_no_solution_claim_prints_and_formats_canonically() {
    let text = "puzzle-notation 1\nnone graph-colouring\n  exhausted 8\n";
    let n = parse_none("n", text).unwrap_or_else(|r| panic!("{r:?}"));
    assert_eq!(print_none(&n), text);
    assert_eq!(
        formatted(
            "n",
            "puzzle-notation 1\nnone  graph-colouring\n\n  exhausted   8\n"
        ),
        text
    );
}
