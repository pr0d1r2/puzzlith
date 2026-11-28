//! Formulas and terms (T2), loosest first as syntax §I lists them:
//! `<=>`, `=>`, `or`, `and`, `not`, comparison, `+ -`, `* /`.

use super::ast::*;
use super::cursor::Cursor;
use super::lex::Tok;

impl<'f> Cursor<'f> {
    /// The loosest level: `<=>`, which does not chain.
    pub(super) fn formula(&mut self) -> Result<Formula, Refusal> {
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
    pub(super) fn implies(&mut self) -> Result<Formula, Refusal> {
        let left = self.or()?;
        if self.eat_sym("=>") {
            self.deeper()?;
            let right = self.implies()?;
            self.depth -= 1;
            return Ok(Formula::Implies(Box::new(left), Box::new(right)));
        }
        Ok(left)
    }

    pub(super) fn or(&mut self) -> Result<Formula, Refusal> {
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

    pub(super) fn and(&mut self) -> Result<Formula, Refusal> {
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

    pub(super) fn not(&mut self) -> Result<Formula, Refusal> {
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
    pub(super) fn atom_formula(&mut self) -> Result<Formula, Refusal> {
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
    pub(super) fn at_term_operator(&self) -> bool {
        matches!(
            self.peek(),
            Some(Tok::Sym(
                "=" | "!=" | "<" | "<=" | ">" | ">=" | "+" | "-" | "*" | "/"
            ))
        )
    }

    pub(super) fn cmp_op(&mut self) -> Option<CmpOp> {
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
    pub(super) fn expr(&mut self) -> Result<Expr, Refusal> {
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
    pub(super) fn term(&mut self) -> Result<Expr, Refusal> {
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

    pub(super) fn factor(&mut self) -> Result<Expr, Refusal> {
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
