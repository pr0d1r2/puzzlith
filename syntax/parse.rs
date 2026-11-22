//! Parsers for every file kind (T2, T3): tokens to the AST of `ast`,
//! refusing with file, line and column (V3), nesting no deeper than 64
//! (V5).

use super::ast::*;
use super::lex::{self, Line, MAX_DEPTH, Tok, Token};

/// Keywords that are never names, so a formula reads one way only.
const RESERVED: [&str; 5] = ["forall", "exists", "and", "or", "not"];

/// A `.puz` file.
pub fn parse_puzzle(file: &str, text: &str) -> Result<Puzzle, Refusal> {
    let (header, body) = split(file, text)?;
    let mut h = Cursor::new(file, header);
    h.keyword("puzzle")?;
    let name = h.name()?;
    let extends = if h.eat_keyword("extends") {
        Some(h.name()?)
    } else {
        None
    };
    h.end()?;
    let mut decls = Vec::new();
    for line in body {
        let mut c = Cursor::body(file, &line, 2)?;
        decls.push(c.decl()?);
        c.end()?;
    }
    Ok(Puzzle {
        name,
        extends,
        decls,
    })
}

/// A `.given` file.
pub fn parse_given(file: &str, text: &str) -> Result<Given, Refusal> {
    let (header, body) = split(file, text)?;
    let puzzle = header_name(file, header, "given")?;
    let mut lines = Vec::new();
    for line in body {
        let mut c = Cursor::body(file, &line, 2)?;
        lines.push(c.given_line()?);
        c.end()?;
    }
    Ok(Given { puzzle, lines })
}

/// A `.map` file.
pub fn parse_map(file: &str, text: &str) -> Result<Map, Refusal> {
    let (header, body) = split(file, text)?;
    let mut h = Cursor::new(file, header);
    h.keyword("map")?;
    let from = h.name()?;
    h.sym("->")?;
    let to = h.name()?;
    h.end()?;
    let mut lines = Vec::new();
    let mut rest = body.iter().peekable();
    while let Some(line) = rest.next() {
        let mut c = Cursor::body(file, line, 2)?;
        let parsed = c.map_line()?;
        c.end()?;
        lines.push(match parsed {
            MapLine::Sort { from, to, .. } => {
                let next = rest.next().filter(|l| l.indent == 4).ok_or_else(|| {
                    lex::refuse(
                        file,
                        line.number,
                        3,
                        "a `sort` line needs an `elements` line below it, indented 4",
                    )
                })?;
                let mut e = Cursor::body(file, next, 4)?;
                let elements = e.elements()?;
                e.end()?;
                MapLine::Sort { from, to, elements }
            }
            other => other,
        });
    }
    Ok(Map { from, to, lines })
}

/// A `.lenses` file.
pub fn parse_lenses(file: &str, text: &str) -> Result<Lenses, Refusal> {
    let (header, body) = split(file, text)?;
    let puzzle = header_name(file, header, "lenses")?;
    let (mut lenses, mut shares) = (Vec::new(), Vec::new());
    for line in body {
        let mut c = Cursor::body(file, &line, 2)?;
        if c.eat_keyword("lens") {
            let name = c.name()?;
            c.keyword("via")?;
            lenses.push(Lens {
                name,
                via: c.path()?,
            });
        } else {
            c.keyword("share")?;
            let left = c.dotted()?;
            c.sym("=")?;
            shares.push(Share {
                left,
                right: c.dotted()?,
            });
        }
        c.end()?;
    }
    Ok(Lenses {
        puzzle,
        lenses,
        shares,
    })
}

/// A `.fill` file.
pub fn parse_fill(file: &str, text: &str) -> Result<Fill, Refusal> {
    let (header, body) = split(file, text)?;
    let puzzle = header_name(file, header, "fill")?;
    let mut finds = Vec::new();
    for line in body {
        let mut c = Cursor::body(file, &line, 2)?;
        let name = c.name()?;
        c.sym("=")?;
        let pairs = c.list(|c| Ok((c.name()?, c.atom()?)))?;
        c.end()?;
        finds.push((name, pairs));
    }
    Ok(Fill { puzzle, finds })
}

/// A `.none` file: `none <puzzle>`, then `exhausted <n>`.
pub fn parse_none(file: &str, text: &str) -> Result<NoSolution, Refusal> {
    let (header, body) = split(file, text)?;
    let at = header.number;
    let puzzle = header_name(file, header, "none")?;
    let mut lines = body.into_iter();
    let Some(line) = lines.next() else {
        return Err(lex::refuse(file, at, 1, "expected `exhausted <n>`"));
    };
    if let Some(extra) = lines.next() {
        return Err(lex::refuse(
            file,
            extra.number,
            3,
            "a claim has exactly one `exhausted` line",
        ));
    }
    let number = line.number;
    let mut c = Cursor::body(file, &line, 2)?;
    c.keyword("exhausted")?;
    let n = c.number()?;
    c.end()?;
    let exhausted =
        n.0.parse()
            .map_err(|_| lex::refuse(file, number, 13, &format!("`{}` is not a count", n.0)))?;
    Ok(NoSolution { puzzle, exhausted })
}

/// The header line and the body lines of a file.
fn split(file: &str, text: &str) -> Result<(Line, Vec<Line>), Refusal> {
    let mut lines = lex::lines(file, text)?.into_iter();
    let header = lines.next().ok_or_else(|| {
        lex::refuse(
            file,
            2,
            1,
            "a header line is missing after the version line",
        )
    })?;
    if header.indent != 0 {
        return Err(lex::refuse(
            file,
            header.number,
            1,
            "the header line is not indented",
        ));
    }
    Ok((header, lines.collect()))
}

/// `<keyword> <name>` alone on the header line.
fn header_name(file: &str, header: Line, keyword: &str) -> Result<Name, Refusal> {
    let mut h = Cursor::new(file, header);
    h.keyword(keyword)?;
    let name = h.name()?;
    h.end()?;
    Ok(name)
}

/// Reading position in one line's tokens.
struct Cursor<'f> {
    file: &'f str,
    line: Line,
    i: usize,
    depth: usize,
}

impl<'f> Cursor<'f> {
    fn new(file: &'f str, line: Line) -> Self {
        Self {
            file,
            line,
            i: 0,
            depth: 0,
        }
    }

    /// A body line, which must sit at `indent`.
    fn body(file: &'f str, line: &Line, indent: usize) -> Result<Self, Refusal> {
        if line.indent != indent {
            return Err(lex::refuse(
                file,
                line.number,
                1,
                &format!("indent this line by {indent} spaces"),
            ));
        }
        Ok(Self::new(file, line.clone()))
    }

    fn peek(&self) -> Option<&Tok> {
        self.line.tokens.get(self.i).map(|t| &t.tok)
    }

    fn peek_at(&self, k: usize) -> Option<&Tok> {
        self.line.tokens.get(self.i + k).map(|t| &t.tok)
    }

    /// A refusal at the current token, or just past the last one.
    fn fail(&self, reason: &str) -> Refusal {
        let pos = match self.line.tokens.get(self.i) {
            Some(t) => t.pos,
            None => self.line.tokens.last().map_or(
                Pos {
                    line: self.line.number,
                    col: 1,
                },
                |t| Pos {
                    line: t.pos.line,
                    col: t
                        .pos
                        .col
                        .saturating_add(u32::try_from(text_of(&t.tok).len()).unwrap_or(0)),
                },
            ),
        };
        Refusal {
            file: self.file.to_owned(),
            pos,
            reason: reason.to_owned(),
        }
    }

    fn found(&self) -> String {
        self.peek().map_or_else(
            || "the end of line".to_owned(),
            |t| format!("`{}`", text_of(t)),
        )
    }

    fn end(&self) -> Result<(), Refusal> {
        match self.peek() {
            None => Ok(()),
            Some(_) => Err(self.fail(&format!("expected the end of line, found {}", self.found()))),
        }
    }

    fn is_sym(&self, s: &str) -> bool {
        matches!(self.peek(), Some(Tok::Sym(x)) if *x == s)
    }

    fn eat_sym(&mut self, s: &str) -> bool {
        let hit = self.is_sym(s);
        self.i += usize::from(hit);
        hit
    }

    fn sym(&mut self, s: &str) -> Result<(), Refusal> {
        if self.eat_sym(s) {
            Ok(())
        } else {
            Err(self.fail(&format!("expected `{s}`, found {}", self.found())))
        }
    }

    fn is_keyword(&self, k: &str) -> bool {
        matches!(self.peek(), Some(Tok::Name(x)) if x == k)
    }

    fn eat_keyword(&mut self, k: &str) -> bool {
        let hit = self.is_keyword(k);
        self.i += usize::from(hit);
        hit
    }

    fn keyword(&mut self, k: &str) -> Result<(), Refusal> {
        if self.eat_keyword(k) {
            Ok(())
        } else {
            Err(self.fail(&format!("expected `{k}`, found {}", self.found())))
        }
    }

    fn name(&mut self) -> Result<Name, Refusal> {
        match self.peek() {
            Some(Tok::Name(x)) if !RESERVED.contains(&x.as_str()) => {
                let name = Name(x.clone());
                self.i += 1;
                Ok(name)
            }
            _ => Err(self.fail(&format!("expected a name, found {}", self.found()))),
        }
    }

    fn number(&mut self) -> Result<Number, Refusal> {
        match self.peek() {
            Some(Tok::Number(x)) => {
                let number = Number(x.clone());
                self.i += 1;
                Ok(number)
            }
            _ => Err(self.fail(&format!("expected a number, found {}", self.found()))),
        }
    }

    fn atom(&mut self) -> Result<Atom, Refusal> {
        match self.peek() {
            Some(Tok::Number(_)) => Ok(Atom::Number(self.number()?)),
            _ => Ok(Atom::Name(self.name()?)),
        }
    }

    /// `item, item, ..`: one or more, comma separated.
    fn list<T>(
        &mut self,
        mut item: impl FnMut(&mut Self) -> Result<T, Refusal>,
    ) -> Result<Vec<T>, Refusal> {
        let mut out = vec![item(self)?];
        while self.eat_sym(",") {
            out.push(item(self)?);
        }
        Ok(out)
    }

    fn names(&mut self) -> Result<Vec<Name>, Refusal> {
        self.list(Self::name)
    }

    /// `p.S`
    fn dotted(&mut self) -> Result<(Name, Name), Refusal> {
        let first = self.name()?;
        self.sym(".")?;
        Ok((first, self.name()?))
    }

    /// The rest of the line as written, its tokens touching: a file path.
    fn path(&mut self) -> Result<String, Refusal> {
        let tokens: &[Token] = self.line.tokens.get(self.i..).unwrap_or_default();
        let Some(first) = tokens.first() else {
            return Err(self.fail("expected a file path"));
        };
        let mut out = String::new();
        let mut col = first.pos.col;
        for t in tokens {
            if t.pos.col != col {
                return Err(Refusal {
                    file: self.file.to_owned(),
                    pos: t.pos,
                    reason: "a file path has no spaces".to_owned(),
                });
            }
            let text = text_of(&t.tok);
            out.push_str(&text);
            col = col.saturating_add(u32::try_from(text.len()).unwrap_or(0));
        }
        self.i += tokens.len();
        Ok(out)
    }

    /// Enters one level of nesting; past 64 is refused (root V5).
    fn deeper(&mut self) -> Result<(), Refusal> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            Err(self.fail("nested deeper than 64 levels"))
        } else {
            Ok(())
        }
    }

    fn decl(&mut self) -> Result<Decl, Refusal> {
        let kind = match self.peek() {
            Some(Tok::Name(k)) => k.clone(),
            _ => return Err(self.fail(&format!("expected a declaration, found {}", self.found()))),
        };
        self.i += 1;
        match kind.as_str() {
            "sort" => Ok(Decl::Sort(self.name()?)),
            "given" => self.given_decl(),
            "find" => {
                let name = self.name()?;
                self.sym(":")?;
                let (from, to) = self.arrow()?;
                Ok(Decl::Find { name, from, to })
            }
            "rule" => {
                let name = self.name()?;
                self.sym(":")?;
                Ok(Decl::Rule {
                    name,
                    body: self.formula()?,
                })
            }
            "def" => self.def(),
            "measure" => self.measure(),
            "goal" => self.goal(),
            "target" => Ok(Decl::Target(self.list(Self::formula)?)),
            _ => {
                self.i -= 1;
                Err(self.fail(&format!("`{kind}` is not a declaration")))
            }
        }
    }

    fn given_decl(&mut self) -> Result<Decl, Refusal> {
        let name = self.name()?;
        if self.eat_sym("(") {
            let args = self.names()?;
            self.sym(")")?;
            return Ok(Decl::GivenRel { name, args });
        }
        self.sym(":")?;
        let (from, to) = self.arrow()?;
        Ok(Decl::GivenFn { name, from, to })
    }

    /// `S -> T`, a function from a sort.
    fn arrow(&mut self) -> Result<(Name, Type), Refusal> {
        let at = self.i;
        match self.ty()? {
            Type::Func(from, to) => match *from {
                Type::Sort(s) => Ok((s, *to)),
                _ => {
                    self.i = at;
                    Err(self.fail("the domain must be a sort"))
                }
            },
            _ => {
                self.i = at;
                Err(self.fail("expected a function type `S -> T`"))
            }
        }
    }

    /// `A -> B`, right-associative; `Int`, `Rational`, `Real` or a sort.
    fn ty(&mut self) -> Result<Type, Refusal> {
        self.deeper()?;
        let left = if self.eat_sym("(") {
            let t = self.ty()?;
            self.sym(")")?;
            t
        } else {
            match self.name()? {
                Name(n) if n == "Int" => Type::Int,
                Name(n) if n == "Rational" => Type::Rational,
                Name(n) if n == "Real" => Type::Real,
                sort => Type::Sort(sort),
            }
        };
        let t = if self.eat_sym("->") {
            Type::Func(Box::new(left), Box::new(self.ty()?))
        } else {
            left
        };
        self.depth -= 1;
        Ok(t)
    }

    fn binders(&mut self) -> Result<Vec<Binder>, Refusal> {
        self.list(|c| {
            let var = c.name()?;
            c.sym(":")?;
            Ok(Binder {
                var,
                sort: c.name()?,
            })
        })
    }

    fn def(&mut self) -> Result<Decl, Refusal> {
        let name = self.name()?;
        self.sym("(")?;
        let params = self.binders()?;
        self.sym(")")?;
        self.sym(":=")?;
        Ok(Decl::Def {
            name,
            params,
            body: self.formula()?,
        })
    }

    fn measure(&mut self) -> Result<Decl, Refusal> {
        let name = self.name()?;
        self.sym(":")?;
        let at = self.i;
        let (input, output) = match self.ty()? {
            Type::Func(i, o) => (*i, *o),
            _ => {
                self.i = at;
                return Err(self.fail("a measure has a type `A -> B`"));
            }
        };
        let exactness = self.exactness()?;
        self.keyword("by")?;
        let by = self.name()?;
        let also = if self.eat_keyword("also") {
            self.list(Self::name)?
        } else {
            Vec::new()
        };
        Ok(Decl::Measure {
            name,
            input,
            output,
            exactness,
            by,
            also,
        })
    }

    fn exactness(&mut self) -> Result<Exactness, Refusal> {
        if self.eat_keyword("exact") {
            return Ok(Exactness::Exact);
        }
        if self.eat_keyword("within") {
            return Ok(Exactness::Within(self.number()?));
        }
        if !self.eat_keyword("ladder") {
            return Err(self.fail(&format!(
                "expected `exact`, `within` or `ladder`, found {}",
                self.found()
            )));
        }
        self.sym("(")?;
        let steps = self.list(|c| {
            let name = c.name()?;
            let within = if c.eat_keyword("within") {
                Some(c.number()?)
            } else {
                None
            };
            Ok(Step { name, within })
        })?;
        self.sym(")")?;
        Ok(Exactness::Ladder(steps))
    }

    fn goal(&mut self) -> Result<Decl, Refusal> {
        let finds = self.list(|c| {
            if c.is_keyword("minimise") || c.is_keyword("maximise") {
                Err(c.fail("a goal names a find before its objective"))
            } else {
                c.name()
            }
        })?;
        let objective = if self.eat_keyword("minimise") {
            Some(Objective::Minimise(self.name()?))
        } else if self.eat_keyword("maximise") {
            Some(Objective::Maximise(self.name()?))
        } else {
            None
        };
        Ok(Decl::Goal { finds, objective })
    }

    fn given_line(&mut self) -> Result<GivenLine, Refusal> {
        let head = self.name()?;
        self.sym("=")?;
        if self.is_sym("(") {
            let tuples = self.list(|c| {
                c.sym("(")?;
                let t = c.names()?;
                c.sym(")")?;
                Ok(t)
            })?;
            return Ok(GivenLine::Facts { rel: head, tuples });
        }
        if matches!(self.peek_at(1), Some(Tok::Number(_))) {
            let pairs = self.list(|c| Ok((c.name()?, c.number()?)))?;
            return Ok(GivenLine::Values { func: head, pairs });
        }
        Ok(GivenLine::Elements {
            sort: head,
            elements: self.names()?,
        })
    }

    fn map_line(&mut self) -> Result<MapLine, Refusal> {
        if self.eat_keyword("drops") {
            return Ok(MapLine::Drops(self.none_or_names()?));
        }
        if self.eat_keyword("adds") {
            return Ok(MapLine::Adds(self.none_or_names()?));
        }
        let kind = self.name()?;
        let from = self.name()?;
        self.sym("=>")?;
        let to = self.name()?;
        match kind.0.as_str() {
            "sort" => Ok(MapLine::Sort {
                from,
                to,
                elements: Elements::Same,
            }),
            "given" | "find" | "rule" | "measure" | "def" => Ok(MapLine::Item { kind, from, to }),
            _ => Err(lex::refuse(
                self.file,
                self.line.number,
                3,
                &format!("`{}` cannot be mapped", kind.0),
            )),
        }
    }

    fn none_or_names(&mut self) -> Result<Vec<Name>, Refusal> {
        if self.eat_keyword("none") {
            Ok(Vec::new())
        } else {
            self.names()
        }
    }

    fn elements(&mut self) -> Result<Elements, Refusal> {
        self.keyword("elements")?;
        if self.eat_keyword("same") {
            return Ok(Elements::Same);
        }
        Ok(Elements::List(self.list(|c| {
            let a = c.name()?;
            c.sym("=>")?;
            Ok((a, c.name()?))
        })?))
    }

    /// The loosest level: `<=>`, which does not chain.
    fn formula(&mut self) -> Result<Formula, Refusal> {
        self.deeper()?;
        let left = self.implies()?;
        let f = if self.eat_sym("<=>") {
            let right = self.implies()?;
            if self.is_sym("<=>") {
                return Err(self.fail("`<=>` does not chain; add parentheses"));
            }
            Formula::Iff(Box::new(left), Box::new(right))
        } else {
            left
        };
        self.depth -= 1;
        Ok(f)
    }

    /// `=>`, right-associative.
    fn implies(&mut self) -> Result<Formula, Refusal> {
        let left = self.or()?;
        if self.eat_sym("=>") {
            self.deeper()?;
            let right = self.implies()?;
            self.depth -= 1;
            return Ok(Formula::Implies(Box::new(left), Box::new(right)));
        }
        Ok(left)
    }

    fn or(&mut self) -> Result<Formula, Refusal> {
        let mut parts = vec![self.and()?];
        while self.eat_keyword("or") {
            parts.push(self.and()?);
        }
        Ok(if parts.len() == 1 {
            parts.remove(0)
        } else {
            Formula::Or(parts)
        })
    }

    fn and(&mut self) -> Result<Formula, Refusal> {
        let mut parts = vec![self.not()?];
        while self.eat_keyword("and") {
            parts.push(self.not()?);
        }
        Ok(if parts.len() == 1 {
            parts.remove(0)
        } else {
            Formula::And(parts)
        })
    }

    fn not(&mut self) -> Result<Formula, Refusal> {
        if self.eat_keyword("not") {
            self.deeper()?;
            let inner = self.not()?;
            self.depth -= 1;
            return Ok(Formula::Not(Box::new(inner)));
        }
        for (keyword, forall) in [("forall", true), ("exists", false)] {
            if self.eat_keyword(keyword) {
                let binders = self.binders()?;
                self.sym(".")?;
                let body = Box::new(self.formula()?);
                return Ok(if forall {
                    Formula::Forall(binders, body)
                } else {
                    Formula::Exists(binders, body)
                });
            }
        }
        self.atom_formula()
    }

    /// `( formula )`, a comparison, or a relation applied to arguments.
    fn atom_formula(&mut self) -> Result<Formula, Refusal> {
        if self.is_sym("(") {
            let (at, depth) = (self.i, self.depth);
            self.i += 1;
            let group = self.formula().and_then(|f| self.sym(")").map(|()| f));
            match group {
                Ok(f) if !self.at_term_operator() => return Ok(f),
                Err(e) if e.reason.contains("64") => return Err(e),
                _ => (self.i, self.depth) = (at, depth),
            }
        }
        let at = self.i;
        let left = self.expr()?;
        if let Some(op) = self.cmp_op() {
            let right = self.expr()?;
            return Ok(Formula::Cmp(op, left, right));
        }
        match left {
            Expr::Apply(name, args) => Ok(Formula::Rel(name, args)),
            Expr::Var(name) => Ok(Formula::Rel(name, Vec::new())),
            _ => {
                self.i = at;
                Err(self
                    .fail("a term is not a formula; compare it with `=`, `<=` or another operator"))
            }
        }
    }

    /// Whether a comparison or arithmetic operator follows: then a
    /// parenthesised group was a term, not a formula.
    fn at_term_operator(&self) -> bool {
        matches!(
            self.peek(),
            Some(Tok::Sym(
                "=" | "!=" | "<" | "<=" | ">" | ">=" | "+" | "-" | "*" | "/"
            ))
        )
    }

    fn cmp_op(&mut self) -> Option<CmpOp> {
        let op = match self.peek()? {
            Tok::Sym("=") => CmpOp::Eq,
            Tok::Sym("!=") => CmpOp::Ne,
            Tok::Sym("<") => CmpOp::Lt,
            Tok::Sym("<=") => CmpOp::Le,
            Tok::Sym(">") => CmpOp::Gt,
            Tok::Sym(">=") => CmpOp::Ge,
            _ => return None,
        };
        self.i += 1;
        Some(op)
    }

    /// `+` and `-`, left-associative.
    fn expr(&mut self) -> Result<Expr, Refusal> {
        self.deeper()?;
        let mut left = self.term()?;
        loop {
            let op = if self.eat_sym("+") {
                ArithOp::Add
            } else if self.eat_sym("-") {
                ArithOp::Sub
            } else {
                break;
            };
            left = Expr::Arith(op, Box::new(left), Box::new(self.term()?));
        }
        self.depth -= 1;
        Ok(left)
    }

    /// `*` and `/`, left-associative.
    fn term(&mut self) -> Result<Expr, Refusal> {
        let mut left = self.factor()?;
        loop {
            let op = if self.eat_sym("*") {
                ArithOp::Mul
            } else if self.eat_sym("/") {
                ArithOp::Div
            } else {
                break;
            };
            left = Expr::Arith(op, Box::new(left), Box::new(self.factor()?));
        }
        Ok(left)
    }

    fn factor(&mut self) -> Result<Expr, Refusal> {
        if self.eat_sym("(") {
            let e = self.expr()?;
            self.sym(")")?;
            return Ok(e);
        }
        if let Some(Tok::Number(_)) = self.peek() {
            return Ok(Expr::Num(self.number()?));
        }
        let name = self.name()?;
        if self.eat_sym("(") {
            let args = self.list(Self::expr)?;
            self.sym(")")?;
            return Ok(Expr::Apply(name, args));
        }
        Ok(Expr::Var(name))
    }
}

/// A token as written.
fn text_of(tok: &Tok) -> String {
    match tok {
        Tok::Name(s) | Tok::Number(s) => s.clone(),
        Tok::Sym(s) => (*s).to_owned(),
    }
}
