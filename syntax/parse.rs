//! Parsers for every file kind (T2, T3): tokens to the AST of `ast`,
//! refusing with file, line and column (V3), nesting no deeper than 64
//! (V5).

use super::ast::*;
use super::cursor::Cursor;
use super::lex::{self, Line, Tok};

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

impl<'f> Cursor<'f> {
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

    pub(super) fn binders(&mut self) -> Result<Vec<Binder>, Refusal> {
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
}
