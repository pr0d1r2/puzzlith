//! The reading position in one line's tokens, and the small steps every
//! parser takes with it: peek, eat, expect, refuse at a position (V3, V5).

use super::ast::*;
use super::lex::{self, Line, MAX_DEPTH, Tok, Token};

/// Keywords that are never names, so a formula reads one way only.
pub(super) const RESERVED: [&str; 5] = ["forall", "exists", "and", "or", "not"];

/// Reading position in one line's tokens.
pub(super) struct Cursor<'f> {
    pub(super) file: &'f str,
    pub(super) line: Line,
    pub(super) i: usize,
    pub(super) depth: usize,
}

/// A token as written.
pub(super) fn text_of(tok: &Tok) -> String {
    match tok {
        Tok::Name(s) | Tok::Number(s) => s.clone(),
        Tok::Sym(s) => (*s).to_owned(),
    }
}

impl<'f> Cursor<'f> {
    pub(super) fn new(file: &'f str, line: Line) -> Self {
        Self {
            file,
            line,
            i: 0,
            depth: 0,
        }
    }

    /// A body line, which must sit at `indent`.
    pub(super) fn body(file: &'f str, line: &Line, indent: usize) -> Result<Self, Refusal> {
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

    pub(super) fn peek(&self) -> Option<&Tok> {
        self.line.tokens.get(self.i).map(|t| &t.tok)
    }

    pub(super) fn peek_at(&self, k: usize) -> Option<&Tok> {
        self.line.tokens.get(self.i + k).map(|t| &t.tok)
    }

    /// A refusal at the current token, or just past the last one.
    pub(super) fn fail(&self, reason: &str) -> Refusal {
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

    pub(super) fn found(&self) -> String {
        self.peek().map_or_else(
            || "the end of line".to_owned(),
            |t| format!("`{}`", text_of(t)),
        )
    }

    pub(super) fn end(&self) -> Result<(), Refusal> {
        match self.peek() {
            None => Ok(()),
            Some(_) => Err(self.fail(&format!("expected the end of line, found {}", self.found()))),
        }
    }

    pub(super) fn is_sym(&self, s: &str) -> bool {
        matches!(self.peek(), Some(Tok::Sym(x)) if *x == s)
    }

    pub(super) fn eat_sym(&mut self, s: &str) -> bool {
        let hit = self.is_sym(s);
        self.i += usize::from(hit);
        hit
    }

    pub(super) fn sym(&mut self, s: &str) -> Result<(), Refusal> {
        if self.eat_sym(s) {
            Ok(())
        } else {
            Err(self.fail(&format!("expected `{s}`, found {}", self.found())))
        }
    }

    pub(super) fn is_keyword(&self, k: &str) -> bool {
        matches!(self.peek(), Some(Tok::Name(x)) if x == k)
    }

    pub(super) fn eat_keyword(&mut self, k: &str) -> bool {
        let hit = self.is_keyword(k);
        self.i += usize::from(hit);
        hit
    }

    pub(super) fn keyword(&mut self, k: &str) -> Result<(), Refusal> {
        if self.eat_keyword(k) {
            Ok(())
        } else {
            Err(self.fail(&format!("expected `{k}`, found {}", self.found())))
        }
    }

    pub(super) fn name(&mut self) -> Result<Name, Refusal> {
        match self.peek() {
            Some(Tok::Name(x)) if !RESERVED.contains(&x.as_str()) => {
                let name = Name(x.clone());
                self.i += 1;
                Ok(name)
            }
            _ => Err(self.fail(&format!("expected a name, found {}", self.found()))),
        }
    }

    pub(super) fn number(&mut self) -> Result<Number, Refusal> {
        match self.peek() {
            Some(Tok::Number(x)) => {
                let number = Number(x.clone());
                self.i += 1;
                Ok(number)
            }
            _ => Err(self.fail(&format!("expected a number, found {}", self.found()))),
        }
    }

    pub(super) fn atom(&mut self) -> Result<Atom, Refusal> {
        match self.peek() {
            Some(Tok::Number(_)) => Ok(Atom::Number(self.number()?)),
            _ => Ok(Atom::Name(self.name()?)),
        }
    }

    /// `item, item, ..`: one or more, comma separated.
    pub(super) fn list<T>(
        &mut self,
        mut item: impl FnMut(&mut Self) -> Result<T, Refusal>,
    ) -> Result<Vec<T>, Refusal> {
        let mut out = vec![item(self)?];
        while self.eat_sym(",") {
            out.push(item(self)?);
        }
        Ok(out)
    }

    pub(super) fn names(&mut self) -> Result<Vec<Name>, Refusal> {
        self.list(Self::name)
    }

    /// `p.S`
    pub(super) fn dotted(&mut self) -> Result<(Name, Name), Refusal> {
        let first = self.name()?;
        self.sym(".")?;
        Ok((first, self.name()?))
    }

    /// The rest of the line as written, its tokens touching: a file path.
    pub(super) fn path(&mut self) -> Result<String, Refusal> {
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
    pub(super) fn deeper(&mut self) -> Result<(), Refusal> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            Err(self.fail("nested deeper than 64 levels"))
        } else {
            Ok(())
        }
    }
}
