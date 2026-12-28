//! Expressions, by the precedence of their operators.

use std::collections::BTreeSet;
use std::rc::Rc;

use super::Parser;
use crate::diagnostics::{Error, Result};
use crate::runtime::Value;
use crate::syntax::ast::{
    BinaryOp, Choice, Expr, ExprKind, Function, LogicalOp, Range, Stmt, StmtKind,
};
use crate::syntax::lexer::{Keyword, TokenKind};

impl Parser {
    pub(super) fn expr(&mut self) -> Result<Expr> {
        self.enter()?;
        let e = self.level(0)?;
        self.depth -= 1;
        Ok(e)
    }

    /// Binding levels, loosest first:
    /// 0 `sanga`, 1 `dohot`, 2 comparison, 3 `|`, 4 `^`, 5 `&`, 6 `<< >>`,
    /// 7 `+ -`, 8 `* / // %`.
    pub(super) fn level(&mut self, min_level: u8) -> Result<Expr> {
        let mut left = self.unary()?;
        loop {
            let Some((op, level)) = self.peek_operator() else {
                return Ok(left);
            };
            if level < min_level {
                return Ok(left);
            }
            let line = self.line();
            self.count_operator()?;
            self.advance();
            let right = self.level(level + 1)?;
            let (lhs, right) = (Box::new(left), Box::new(right));
            left = Expr {
                line,
                kind: match op {
                    Operator::Logical(l) => ExprKind::Logical(l, lhs, right),
                    Operator::Binary(b) => ExprKind::Binary(b, lhs, right),
                },
            };
            // Comparisons do not chain: a < b < c is an error.
            if level == 2 && self.peek_operator().is_some_and(|(_, t)| t == 2) {
                return Err(self.unexpected());
            }
        }
    }

    pub(super) fn count_operator(&mut self) -> Result<()> {
        self.operators += 1;
        if self.operators > MAX_OPERATORS {
            return Err(Error::syntax(
                format!("satu perintah memuat lebih dari {MAX_OPERATORS} operator"),
                "Pecah hitungannya menjadi beberapa variabel.",
            )
            .at(self.line()));
        }
        Ok(())
    }

    fn peek_operator(&self) -> Option<(Operator, u8)> {
        use Operator::{Binary as B, Logical as L};
        Some(match self.kind() {
            TokenKind::Keyword(Keyword::Or) => (L(LogicalOp::Or), 0),
            TokenKind::Keyword(Keyword::And) => (L(LogicalOp::And), 1),
            TokenKind::Symbol(s) => match *s {
                "==" => (B(BinaryOp::Eq), 2),
                "!=" => (B(BinaryOp::Ne), 2),
                "<" => (B(BinaryOp::Lt), 2),
                "<=" => (B(BinaryOp::Le), 2),
                ">" => (B(BinaryOp::Gt), 2),
                ">=" => (B(BinaryOp::Ge), 2),
                "|" => (B(BinaryOp::BitOr), 3),
                "^" => (B(BinaryOp::BitXor), 4),
                "&" => (B(BinaryOp::BitAnd), 5),
                "<<" => (B(BinaryOp::ShiftLeft), 6),
                ">>" => (B(BinaryOp::ShiftRight), 6),
                "+" => (B(BinaryOp::Add), 7),
                "-" => (B(BinaryOp::Sub), 7),
                "*" => (B(BinaryOp::Mul), 8),
                "/" => (B(BinaryOp::Div), 8),
                "//" => (B(BinaryOp::FloorDiv), 8),
                "%" => (B(BinaryOp::Rem), 8),
                _ => return None,
            },
            _ => return None,
        })
    }

    fn unary(&mut self) -> Result<Expr> {
        let line = self.line();
        let kind = match self.symbol() {
            Some("-") => ExprKind::Neg,
            Some("!") => ExprKind::Not,
            Some("~") => ExprKind::Invert,
            _ => return self.power(),
        };
        self.advance();
        let e = Box::new(self.power()?);
        Ok(Expr {
            line,
            kind: kind(e),
        })
    }

    /// `**` binds tighter than a minus on its left but not on its right, and
    /// groups from the right: `-2 ** -3 ** 2` is `-(2 ** (-(3 ** 2)))`.
    fn power(&mut self) -> Result<Expr> {
        let base = self.postfix()?;
        if self.symbol() != Some("**") {
            return Ok(base);
        }
        let line = self.line();
        self.count_operator()?;
        self.advance();
        self.enter()?;
        let exponent = self.unary()?;
        self.depth -= 1;
        Ok(Expr {
            line,
            kind: ExprKind::Binary(BinaryOp::Pow, Box::new(base), Box::new(exponent)),
        })
    }

    pub(super) fn postfix(&mut self) -> Result<Expr> {
        let mut e = self.primary()?;
        while let Some(symbol @ ("[" | "(" | ".")) = self.symbol() {
            let line = self.line();
            self.count_operator()?;
            self.advance();
            let kind = match symbol {
                "[" => {
                    let kind = self.subscript(Box::new(e))?;
                    self.close("]", line)?;
                    kind
                }
                "(" => ExprKind::CallValue(Box::new(e), self.arguments(Vec::new(), line)?),
                _ => {
                    let name = self.name("nilai.nama")?;
                    let open_line = self.line();
                    if self.eat_symbol("(") {
                        self.mention(&name);
                        ExprKind::Call(name, self.arguments(vec![e], open_line)?)
                    } else {
                        ExprKind::Field(Box::new(e), name)
                    }
                }
            };
            e = Expr { line, kind };
        }
        Ok(e)
    }

    /// The rest of a call after its opening bracket. `args` holds what comes
    /// before the arguments in the brackets.
    fn arguments(&mut self, mut args: Vec<Expr>, line: u32) -> Result<Vec<Expr>> {
        args.extend(self.expr_list(")", line)?);
        if args.len() > MAX_ARGS {
            return Err(Error::syntax(
                format!("satu panggilan memuat lebih dari {MAX_ARGS} argumen"),
                "Kumpulkan argumennya dalam sebuah list.",
            )
            .at(line));
        }
        Ok(args)
    }

    /// `karejo(x): x * 2`, of which the first word has been read.
    fn lambda(&mut self, line: u32) -> Result<Function> {
        const SHAPE: &str = "Bentuknya: karejo(x): x * 2. Fungsi yang lebih panjang ditulis di luar, lalu dipakai lewat namanya.";
        if self.symbol() != Some("(") {
            return Err(Error::syntax("di sini perlu fungsi tanpa nama", SHAPE).at(line));
        }
        self.mentioned.push(BTreeSet::new());
        let params = self.params(line)?;
        if !self.eat_symbol(":") {
            return Err(Error::syntax(
                "setelah parameter fungsi tanpa nama harus ada tanda \":\"",
                SHAPE,
            )
            .at(self.line()));
        }
        let value = self.expr()?;
        let mentioned = self.mentioned.pop().expect("pushed above");
        let outer: Vec<_> = mentioned
            .into_iter()
            .filter(|n| !params.names.contains(n))
            .collect();
        for name in &outer {
            self.mention(name);
        }
        let body = vec![Stmt {
            line: value.line,
            kind: StmtKind::Yield(value),
        }];
        Ok(Function {
            outer,
            ..params.function(Keyword::Function.word().into(), body, line)
        })
    }

    /// `anggo cond: value anggo inda: other`, of which the first word has been
    /// read. More conditions may follow with `anggo inda anggo`.
    fn choice(&mut self) -> Result<Choice> {
        const SHAPE: &str = "Bentuknya: anggo syarat: nilai anggo inda: nilai_lain.";
        let missing = |parser: &Self, what: &str| Err(Error::syntax(what, SHAPE).at(parser.line()));
        let cond = self.expr()?;
        if !self.eat_symbol(":") {
            return missing(self, "setelah syarat harus ada tanda \":\" dan nilainya");
        }
        let value = self.expr()?;
        if !self.at_else() {
            return missing(self, "pilihan nilai ini belum punya anggo inda");
        }
        self.advance();
        self.advance();
        let otherwise = if *self.kind() == TokenKind::Keyword(Keyword::If) {
            self.enter()?;
            let line = self.line();
            self.advance();
            let kind = ExprKind::Choice(Box::new(self.choice()?));
            self.depth -= 1;
            Expr { line, kind }
        } else if self.eat_symbol(":") {
            self.expr()?
        } else {
            return missing(
                self,
                "setelah anggo inda harus ada tanda \":\" dan nilainya",
            );
        };
        Ok(Choice {
            cond,
            value,
            otherwise,
        })
    }

    /// A text, with the values inside it if there are any.
    pub(super) fn text(&mut self) -> Result<Expr> {
        let line = self.line();
        let mut parts = Vec::new();
        while let TokenKind::Text(t) = self.kind() {
            if !t.is_empty() {
                let kind = ExprKind::Literal(Value::text(t.as_str()));
                parts.push(Expr { line, kind });
            }
            self.advance();
            if !self.eat_symbol("\\(") {
                break;
            }
            parts.push(self.expr()?);
            if !self.eat_symbol("\\)") {
                return Err(self.unexpected());
            }
        }
        let is_plain = |parts: &[Expr]| {
            matches!(
                parts,
                [Expr {
                    kind: ExprKind::Literal(Value::Text(_)),
                    ..
                }]
            )
        };
        if is_plain(&parts) {
            return Ok(parts.remove(0));
        }
        let kind = if parts.is_empty() {
            ExprKind::Literal(Value::text(""))
        } else {
            ExprKind::Template(parts)
        };
        Ok(Expr { line, kind })
    }

    /// `{}`, `{key: value}`, or `{a, b}`, of which the first bracket has been
    /// read.
    fn braces(&mut self, line: u32) -> Result<ExprKind> {
        if self.eat_symbol("}") {
            return Ok(ExprKind::Map(Vec::new()));
        }
        let first = self.expr()?;
        if self.symbol() != Some(":") {
            let mut items = vec![first];
            if self.eat_symbol(",") {
                items.extend(self.expr_list("}", line)?);
            } else {
                self.close("}", line)?;
            }
            return Ok(ExprKind::Set(items));
        }
        let mut entries = Vec::new();
        let mut key = first;
        loop {
            if !self.eat_symbol(":") {
                return Err(Error::syntax(
                    "tiap isi map harus berupa kunci: nilai",
                    "Contoh: {\"a\": 1, \"b\": 2}.",
                )
                .at(self.line()));
            }
            entries.push((key, self.expr()?));
            if !self.eat_symbol(",") {
                break;
            }
            key = self.expr()?;
        }
        self.close("}", line)?;
        Ok(ExprKind::Map(entries))
    }

    /// What stands between `[` and `]`: an index or a range.
    fn subscript(&mut self, target: Box<Expr>) -> Result<ExprKind> {
        let line = self.line();
        let start = if matches!(self.symbol(), Some(".." | "..=")) {
            Expr {
                line,
                kind: ExprKind::Literal(Value::Int(0)),
            }
        } else {
            self.expr()?
        };
        let Some(inclusive) = self.range_symbol() else {
            return Ok(ExprKind::Index(target, Box::new(start)));
        };
        let open = !inclusive && self.symbol() == Some("]");
        let range = Range {
            start,
            end: if open { None } else { Some(self.expr()?) },
            inclusive,
        };
        Ok(ExprKind::Slice(target, Box::new(range)))
    }

    fn primary(&mut self) -> Result<Expr> {
        let line = self.line();
        let kind = match self.kind().clone() {
            TokenKind::Int(n) => {
                self.advance();
                ExprKind::Literal(Value::Int(n))
            }
            TokenKind::Float(n) => {
                self.advance();
                ExprKind::Literal(Value::float(n))
            }
            TokenKind::Text(_) => return self.text(),
            TokenKind::Keyword(Keyword::True) => {
                self.advance();
                ExprKind::Literal(Value::bool(true))
            }
            TokenKind::Keyword(Keyword::False) => {
                self.advance();
                ExprKind::Literal(Value::bool(false))
            }
            TokenKind::Keyword(Keyword::Null) => {
                self.advance();
                ExprKind::Literal(Value::Null)
            }
            TokenKind::Keyword(Keyword::Function) => {
                self.advance();
                ExprKind::Lambda(Rc::new(self.lambda(line)?))
            }
            TokenKind::Keyword(Keyword::If) => {
                self.advance();
                ExprKind::Choice(Box::new(self.choice()?))
            }
            TokenKind::Keyword(Keyword::Ask) => {
                self.advance();
                match self.kind() {
                    TokenKind::Text(_) => ExprKind::Ask(Box::new(self.text()?)),
                    // `sapai nama` and `sapai("...")` are likely slips; anything
                    // else belongs to the code around a bare `sapai`.
                    TokenKind::Int(_)
                    | TokenKind::Float(_)
                    | TokenKind::Name(_)
                    | TokenKind::Symbol("(") => {
                        return Err(Error::syntax(
                            "setelah sapai hanya boleh ada teks pertanyaan",
                            "Contoh: baen nama = sapai \"Ise goarmu? \"",
                        )
                        .at(line));
                    }
                    _ => {
                        let kind = ExprKind::Literal(Value::text(""));
                        ExprKind::Ask(Box::new(Expr { line, kind }))
                    }
                }
            }
            TokenKind::Name(n) => {
                self.advance();
                let name = self.intern(&n);
                self.mention(&name);
                let open_line = self.line();
                if self.eat_symbol("(") {
                    ExprKind::Call(name, self.arguments(Vec::new(), open_line)?)
                } else {
                    ExprKind::Name(name)
                }
            }
            TokenKind::Symbol("(") => {
                self.advance();
                let e = self.expr()?;
                self.close(")", line)?;
                return Ok(e);
            }
            TokenKind::Symbol("[") => {
                self.advance();
                ExprKind::List(self.expr_list("]", line)?)
            }
            TokenKind::Symbol("{") => {
                self.advance();
                self.braces(line)?
            }
            kind => {
                let mut error = Error::syntax(
                    format!("di sini perlu nilai, tetapi ada {}", self.describe()),
                    match kind {
                        TokenKind::Symbol("-" | "!" | "~") => {
                            "Taruh bagian kanannya di dalam kurung."
                        }
                        TokenKind::Keyword(Keyword::Inda) => "Untuk membalik benar/salah, pakai !.",
                        _ => "Lengkapi dengan angka, teks, atau nama variabel.",
                    },
                )
                .at(line);
                error.incomplete = kind == TokenKind::Eof && self.has_open_bracket();
                return Err(error);
            }
        };
        Ok(Expr { line, kind })
    }

    fn has_open_bracket(&self) -> bool {
        let mut n = 0i32;
        for t in &self.tokens {
            match t.kind {
                TokenKind::Symbol("(" | "[" | "{") => n += 1,
                TokenKind::Symbol(")" | "]" | "}") => n -= 1,
                _ => {}
            }
        }
        n > 0
    }

    /// Comma-separated expressions up to the closing bracket.
    fn expr_list(&mut self, closer: &'static str, open_line: u32) -> Result<Vec<Expr>> {
        let mut items = Vec::new();
        if self.symbol() != Some(closer) {
            loop {
                items.push(self.expr()?);
                if !self.eat_symbol(",") {
                    break;
                }
            }
        }
        self.close(closer, open_line)?;
        Ok(items)
    }
}

/// Limit on operators in one statement, for the same reason.
const MAX_OPERATORS: usize = 500;

/// The bytecode stores argument counts in one byte.
const MAX_ARGS: usize = 255;

enum Operator {
    Binary(BinaryOp),
    Logical(LogicalOp),
}
