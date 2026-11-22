//! The canonical printer (T4): one layout per AST, so `parse(print(x)) =
//! x` (V1) and `fmt` is idempotent (V2, root V3).

use super::ast::*;
use super::lex::{self, Tok, VERSION_LINE};
use super::parse::{parse_fill, parse_given, parse_lenses, parse_map, parse_none, parse_puzzle};

/// A puzzle in canonical layout.
pub fn print_puzzle(p: &Puzzle) -> String {
    let mut header = format!("puzzle {}", p.name.0);
    if let Some(base) = &p.extends {
        header.push_str(&format!(" extends {}", base.0));
    }
    file(&header, p.decls.iter().map(decl))
}

/// Given data in canonical layout.
pub fn print_given(g: &Given) -> String {
    let line = |l: &GivenLine| match l {
        GivenLine::Elements { sort, elements } => format!("  {} = {}", sort.0, names(elements)),
        GivenLine::Facts { rel, tuples } => {
            let t: Vec<String> = tuples.iter().map(|t| format!("({})", names(t))).collect();
            format!("  {} = {}", rel.0, t.join(", "))
        }
        GivenLine::Values { func, pairs } => {
            let p: Vec<String> = pairs
                .iter()
                .map(|(n, v)| format!("{} {}", n.0, v.0))
                .collect();
            format!("  {} = {}", func.0, p.join(", "))
        }
    };
    file(&format!("given {}", g.puzzle.0), g.lines.iter().map(line))
}

/// A mapping in canonical layout.
pub fn print_map(m: &Map) -> String {
    let line = |l: &MapLine| match l {
        MapLine::Sort { from, to, elements } => {
            let e = match elements {
                Elements::Same => "same".to_owned(),
                Elements::List(pairs) => {
                    let p: Vec<String> = pairs
                        .iter()
                        .map(|(a, b)| format!("{} => {}", a.0, b.0))
                        .collect();
                    p.join(", ")
                }
            };
            format!("  sort {} => {}\n    elements {e}", from.0, to.0)
        }
        MapLine::Item { kind, from, to } => format!("  {} {} => {}", kind.0, from.0, to.0),
        MapLine::Drops(n) => format!("  drops {}", none_or(n)),
        MapLine::Adds(n) => format!("  adds {}", none_or(n)),
    };
    file(
        &format!("map {} -> {}", m.from.0, m.to.0),
        m.lines.iter().map(line),
    )
}

/// A lens set in canonical layout: its lenses, then its shares.
pub fn print_lenses(l: &Lenses) -> String {
    let lenses = l
        .lenses
        .iter()
        .map(|x| format!("  lens {} via {}", x.name.0, x.via));
    let shares = l.shares.iter().map(|s| {
        format!(
            "  share {}.{} = {}.{}",
            s.left.0.0, s.left.1.0, s.right.0.0, s.right.1.0
        )
    });
    file(&format!("lenses {}", l.puzzle.0), lenses.chain(shares))
}

/// A no-solution claim in canonical layout.
pub fn print_none(n: &NoSolution) -> String {
    file(
        &format!("none {}", n.puzzle.0),
        std::iter::once(format!("  exhausted {}", n.exhausted)),
    )
}

/// A fill in canonical layout.
pub fn print_fill(f: &Fill) -> String {
    let line = |(find, pairs): &(Name, Vec<(Name, Atom)>)| {
        let p: Vec<String> = pairs
            .iter()
            .map(|(n, a)| match a {
                Atom::Name(v) => format!("{} {}", n.0, v.0),
                Atom::Number(v) => format!("{} {}", n.0, v.0),
            })
            .collect();
        format!("  {} = {}", find.0, p.join(", "))
    };
    file(&format!("fill {}", f.puzzle.0), f.finds.iter().map(line))
}

/// One formula in canonical layout, as a rule body prints.
pub fn print_formula(f: &Formula) -> String {
    formula(f, 0)
}

/// Any notation file in canonical layout, its kind read from the header.
pub fn fmt(file: &str, text: &str) -> Result<String, Refusal> {
    let lines = lex::lines(file, text)?;
    let kind = match lines.first().and_then(|l| l.tokens.first()).map(|t| &t.tok) {
        Some(Tok::Name(k)) => k.clone(),
        _ => String::new(),
    };
    match kind.as_str() {
        "puzzle" => parse_puzzle(file, text).map(|p| print_puzzle(&p)),
        "given" => parse_given(file, text).map(|g| print_given(&g)),
        "map" => parse_map(file, text).map(|m| print_map(&m)),
        "lenses" => parse_lenses(file, text).map(|l| print_lenses(&l)),
        "fill" => parse_fill(file, text).map(|f| print_fill(&f)),
        "none" => parse_none(file, text).map(|n| print_none(&n)),
        _ => Err(lex::refuse(
            file,
            2,
            1,
            "expected a header: `puzzle`, `given`, `map`, `lenses`, `fill` or `none`",
        )),
    }
}

/// Version line, header and body lines, each ending in a newline.
fn file(header: &str, body: impl Iterator<Item = String>) -> String {
    let mut out = format!("{VERSION_LINE}\n{header}\n");
    for line in body {
        out.push_str(&line);
        out.push('\n');
    }
    out
}

fn names(n: &[Name]) -> String {
    let n: Vec<&str> = n.iter().map(|x| x.0.as_str()).collect();
    n.join(", ")
}

fn none_or(n: &[Name]) -> String {
    if n.is_empty() {
        "none".to_owned()
    } else {
        names(n)
    }
}

fn decl(d: &Decl) -> String {
    let body = match d {
        Decl::Sort(s) => format!("sort {}", s.0),
        Decl::GivenRel { name, args } => format!("given {}({})", name.0, names(args)),
        Decl::GivenFn { name, from, to } => format!("given {}: {} -> {}", name.0, from.0, ty(to)),
        Decl::Find { name, from, to } => format!("find {}: {} -> {}", name.0, from.0, ty(to)),
        Decl::Rule { name, body } => format!("rule {}: {}", name.0, formula(body, 0)),
        Decl::Def { name, params, body } => {
            format!(
                "def {}({}) := {}",
                name.0,
                binders(params),
                formula(body, 0)
            )
        }
        Decl::Measure {
            name,
            input,
            output,
            exactness: e,
            by,
            also,
        } => {
            let t = Type::Func(Box::new(input.clone()), Box::new(output.clone()));
            let also = if also.is_empty() {
                String::new()
            } else {
                format!(" also {}", names(also))
            };
            format!(
                "measure {}: {} {} by {}{also}",
                name.0,
                ty(&t),
                exactness(e),
                by.0
            )
        }
        Decl::Goal { finds, objective } => {
            let o = match objective {
                None => String::new(),
                Some(Objective::Minimise(m)) => format!(" minimise {}", m.0),
                Some(Objective::Maximise(m)) => format!(" maximise {}", m.0),
            };
            format!("goal {}{o}", names(finds))
        }
        Decl::Target(parts) => {
            let p: Vec<String> = parts.iter().map(|f| formula(f, 0)).collect();
            format!("target {}", p.join(", "))
        }
    };
    format!("  {body}")
}

fn exactness(e: &Exactness) -> String {
    match e {
        Exactness::Exact => "exact".to_owned(),
        Exactness::Within(q) => format!("within {}", q.0),
        Exactness::Ladder(steps) => {
            let s: Vec<String> = steps
                .iter()
                .map(|s| match &s.within {
                    Some(q) => format!("{} within {}", s.name.0, q.0),
                    None => s.name.0.clone(),
                })
                .collect();
            format!("ladder ({})", s.join(", "))
        }
    }
}

/// A type; a function on the left of `->` is grouped, since `->` is
/// right-associative.
pub(super) fn ty(t: &Type) -> String {
    match t {
        Type::Sort(s) => s.0.clone(),
        Type::Int => "Int".to_owned(),
        Type::Rational => "Rational".to_owned(),
        Type::Real => "Real".to_owned(),
        Type::Func(a, b) => match **a {
            Type::Func(..) => format!("({}) -> {}", ty(a), ty(b)),
            _ => format!("{} -> {}", ty(a), ty(b)),
        },
    }
}

fn binders(b: &[Binder]) -> String {
    let b: Vec<String> = b
        .iter()
        .map(|b| format!("{}: {}", b.var.0, b.sort.0))
        .collect();
    b.join(", ")
}

/// Binding strength, loosest first: `<=>` 1, `=>` 2, `or` 3, `and` 4,
/// `not` 5, atoms 6. A quantifier is 0: grouped anywhere but a top
/// level, because its body runs to the end of its group.
fn level(f: &Formula) -> u8 {
    match f {
        Formula::Forall(..) | Formula::Exists(..) => 0,
        Formula::Iff(..) => 1,
        Formula::Implies(..) => 2,
        Formula::Or(..) => 3,
        Formula::And(..) => 4,
        Formula::Not(..) => 5,
        Formula::Cmp(..) | Formula::Rel(..) => 6,
    }
}

/// `f`, grouped when it binds looser than `min` requires.
fn formula(f: &Formula, min: u8) -> String {
    let text = match f {
        Formula::Forall(b, body) => format!("forall {}. {}", binders(b), formula(body, 0)),
        Formula::Exists(b, body) => format!("exists {}. {}", binders(b), formula(body, 0)),
        Formula::Iff(l, r) => format!("{} <=> {}", formula(l, 2), formula(r, 2)),
        Formula::Implies(l, r) => format!("{} => {}", formula(l, 3), formula(r, 2)),
        Formula::Or(parts) => joined(parts, " or ", 4),
        Formula::And(parts) => joined(parts, " and ", 5),
        Formula::Not(inner) => format!("not {}", formula(inner, 5)),
        Formula::Cmp(op, l, r) => format!("{} {} {}", expr(l, 0), cmp(*op), expr(r, 0)),
        Formula::Rel(name, args) if args.is_empty() => name.0.clone(),
        Formula::Rel(name, args) => format!("{}({})", name.0, exprs(args)),
    };
    if level(f) < min {
        format!("({text})")
    } else {
        text
    }
}

fn joined(parts: &[Formula], sep: &str, min: u8) -> String {
    let p: Vec<String> = parts.iter().map(|f| formula(f, min)).collect();
    p.join(sep)
}

fn cmp(op: CmpOp) -> &'static str {
    match op {
        CmpOp::Eq => "=",
        CmpOp::Ne => "!=",
        CmpOp::Lt => "<",
        CmpOp::Le => "<=",
        CmpOp::Gt => ">",
        CmpOp::Ge => ">=",
    }
}

fn exprs(args: &[Expr]) -> String {
    let a: Vec<String> = args.iter().map(|e| expr(e, 0)).collect();
    a.join(", ")
}

/// A term, grouped when it binds looser than `min`: `+ -` 1, `* /` 2,
/// atoms 3. Operators are left-associative, so a right operand at the
/// same level is grouped.
fn expr(e: &Expr, min: u8) -> String {
    let (text, level) = match e {
        Expr::Var(n) => (n.0.clone(), 3),
        Expr::Num(q) => (q.0.clone(), 3),
        Expr::Apply(n, args) => (format!("{}({})", n.0, exprs(args)), 3),
        Expr::Arith(op, l, r) => {
            let (sym, level) = match op {
                ArithOp::Add => ("+", 1),
                ArithOp::Sub => ("-", 1),
                ArithOp::Mul => ("*", 2),
                ArithOp::Div => ("/", 2),
            };
            (
                format!("{} {sym} {}", expr(l, level), expr(r, level + 1)),
                level,
            )
        }
    };
    if level < min {
        format!("({text})")
    } else {
        text
    }
}
