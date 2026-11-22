//! Mirror test for `syntax/lex.rs` (syntax V3, V5, V6).

use puzzle_notation::syntax::ast::Pos;
use puzzle_notation::syntax::lex::{self, Tok};

fn toks(content: &str) -> Vec<Tok> {
    lex::tokens("t", 1, 1, content)
        .unwrap_or_else(|r| panic!("{content:?}: {r:?}"))
        .into_iter()
        .map(|t| t.tok)
        .collect()
}

fn refused(content: &str) -> String {
    match lex::tokens("t", 3, 3, content) {
        Ok(t) => panic!("{content:?} lexed: {t:?}"),
        Err(r) => format!("{}:{}:{}: {}", r.file, r.pos.line, r.pos.col, r.reason),
    }
}

fn name(s: &str) -> Tok {
    Tok::Name(s.to_owned())
}

fn num(s: &str) -> Tok {
    Tok::Number(s.to_owned())
}

#[test]
fn names_keep_inner_dashes() {
    assert_eq!(
        toks("puzzle party-tables"),
        vec![name("puzzle"), name("party-tables")]
    );
    assert_eq!(toks("x_1"), vec![name("x_1")]);
}

#[test]
fn a_rule_lexes_into_symbols() {
    assert_eq!(
        toks("rule apart: forall a: Kid. Q(a) => s(a) != s(b)"),
        vec![
            name("rule"),
            name("apart"),
            Tok::Sym(":"),
            name("forall"),
            name("a"),
            Tok::Sym(":"),
            name("Kid"),
            Tok::Sym("."),
            name("Q"),
            Tok::Sym("("),
            name("a"),
            Tok::Sym(")"),
            Tok::Sym("=>"),
            name("s"),
            Tok::Sym("("),
            name("a"),
            Tok::Sym(")"),
            Tok::Sym("!="),
            name("s"),
            Tok::Sym("("),
            name("b"),
            Tok::Sym(")"),
        ]
    );
}

#[test]
fn numbers_in_every_form() {
    assert_eq!(
        toks("3 7/4 0.001 1e-9 2.5e3"),
        vec![
            num("3"),
            num("7/4"),
            num("0.001"),
            num("1e-9"),
            num("2.5e3")
        ]
    );
    assert_eq!(toks("x <= -2"), vec![name("x"), Tok::Sym("<="), num("-2")]);
    assert_eq!(toks("-2 < x"), vec![num("-2"), Tok::Sym("<"), name("x")]);
    assert_eq!(
        toks("f(-1)"),
        vec![name("f"), Tok::Sym("("), num("-1"), Tok::Sym(")")]
    );
}

#[test]
fn binary_minus_is_spaced() {
    assert_eq!(toks("a - b"), vec![name("a"), Tok::Sym("-"), name("b")]);
    assert_eq!(toks("a - 3"), vec![name("a"), Tok::Sym("-"), num("3")]);
    assert!(refused("a -b").contains("minus"));
    assert!(refused("(a)-b").contains("minus"));
}

#[test]
fn refusals_name_file_line_and_column() {
    assert_eq!(
        refused("a # note"),
        "t:3:5: comments are not part of the notation"
    );
    assert_eq!(refused("a\tb"), "t:3:4: a tab; use spaces");
    assert!(refused("tea\u{e9}").starts_with("t:3:6: "));
    assert!(refused("a ? b").starts_with("t:3:5: "));
}

#[test]
fn files_start_with_the_version_line() {
    let ok = lex::lines(
        "f.puz",
        "puzzle-notation 1\npuzzle p\n  sort S\n\n  sort T\n",
    );
    let lines = ok.unwrap_or_else(|r| panic!("{r:?}"));
    assert_eq!(lines.len(), 3);
    assert_eq!((lines[0].number, lines[0].indent), (2, 0));
    assert_eq!((lines[2].number, lines[2].indent), (5, 2));
    let bad = lex::lines("f.puz", "puzzle-notation 2\npuzzle p\n");
    assert!(bad.is_err_and(|r| r.pos == Pos { line: 1, col: 1 } && r.reason.contains("version")));
    assert!(lex::lines("f.puz", "").is_err());
    assert!(lex::lines("f.puz", "puzzle-notation 1\r\npuzzle p\r\n").is_err());
    let cr = lex::lines("f.puz", "puzzle-notation 1\npuzzle p\r\n");
    assert!(cr.is_err_and(|r| r.pos == Pos { line: 2, col: 9 } && r.reason.contains("carriage")));
}

#[test]
fn indentation_is_even_spaces() {
    let r = lex::lines("f", "puzzle-notation 1\npuzzle p\n   sort S\n");
    assert!(r.is_err_and(|r| r.pos.line == 3 && r.reason.contains("indent")));
}

#[test]
fn files_past_the_limit_are_refused_unread() {
    let big = format!("{}\n{}", lex::VERSION_LINE, "x".repeat(lex::MAX_BYTES));
    assert!(lex::lines("big", &big).is_err_and(|r| r.reason.contains("16 MiB")));
}
