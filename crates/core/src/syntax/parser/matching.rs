//! `ligi` with its `cocok`: running the block whose values match.

use super::{Opener, Parser};
use crate::diagnostics::{Error, Result};
use crate::syntax::ast::{BinaryOp, Expr, ExprKind, LogicalOp, Stmt, StmtKind};
use crate::syntax::lexer::{Keyword, TokenKind};

/// Holds the value being compared. No program can have this name.
const SUBJECT: &str = " ligi";

impl Parser {
    /// The value is computed once and waits in a variable, so that each
    /// `cocok` becomes the condition of an `anggo`.
    pub(super) fn match_stmt(&mut self, line: u32) -> Result<StmtKind> {
        self.advance();
        let subject = self.expr()?;
        self.expect_line_end()?;
        self.skip_newlines();
        if *self.kind() != TokenKind::Keyword(Keyword::Case) {
            let error = Error::syntax(
                "setelah ligi harus ada cocok",
                "Tulis cocok dan nilainya di baris berikutnya.",
            )
            .at(line);
            let at_end = *self.kind() == TokenKind::Eof;
            return Err(if at_end { error.incomplete() } else { error });
        }

        let mut branches = Vec::new();
        while *self.kind() == TokenKind::Keyword(Keyword::Case) {
            let line = self.line();
            self.advance();
            let cond = self.patterns(line)?;
            self.expect_line_end()?;
            branches.push((cond, self.nested_block(Opener::Case, line)?));
        }
        let mut otherwise = Vec::new();
        if self.at_else() {
            let line = self.line();
            self.advance();
            self.advance();
            self.expect_line_end()?;
            otherwise = self.nested_block(Opener::Else, line)?;
        }
        self.expect_end();

        let name = self.intern(SUBJECT);
        let stmt = |kind| Stmt { line, kind };
        Ok(StmtKind::Block(vec![
            stmt(StmtKind::Let(name, subject)),
            stmt(StmtKind::If {
                branches,
                otherwise,
            }),
        ]))
    }

    /// Values and ranges after `cocok`, as a condition that holds if one of
    /// them matches.
    fn patterns(&mut self, line: u32) -> Result<Expr> {
        let mut cond = self.pattern(line)?;
        while self.eat_symbol(",") {
            let other = self.pattern(line)?;
            let kind = ExprKind::Logical(LogicalOp::Or, Box::new(cond), Box::new(other));
            cond = Expr { line, kind };
        }
        Ok(cond)
    }

    fn pattern(&mut self, line: u32) -> Result<Expr> {
        self.count_operator()?;
        let name = self.intern(SUBJECT);
        let compare = |op, value| {
            let kind = ExprKind::Name(name.clone());
            let subject = Box::new(Expr { line, kind });
            let kind = ExprKind::Binary(op, subject, Box::new(value));
            Expr { line, kind }
        };
        let value = self.expr()?;
        let Some(inclusive) = self.range_symbol() else {
            return Ok(compare(BinaryOp::Eq, value));
        };
        let end = self.expr()?;
        let below = if inclusive {
            BinaryOp::Le
        } else {
            BinaryOp::Lt
        };
        let sides = (compare(BinaryOp::Ge, value), compare(below, end));
        let kind = ExprKind::Logical(LogicalOp::And, Box::new(sides.0), Box::new(sides.1));
        Ok(Expr { line, kind })
    }

    pub(super) fn stray_case(&self, opener: Opener) -> Error {
        let reason = if opener == Opener::Else {
            "cocok harus ditulis sebelum anggo inda"
        } else {
            "cocok ini tidak punya ligi di atasnya"
        };
        let hint = "Tulis ligi dan nilainya, lalu cocok untuk tiap kemungkinan. Tutup dulu blok di dalamnya dengan sidung.";
        Error::syntax(reason, hint).at(self.line())
    }
}
