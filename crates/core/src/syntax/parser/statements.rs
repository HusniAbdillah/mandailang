//! Statements, except those that define functions and the like.

use std::rc::Rc;

use super::{Opener, Parser};
use crate::diagnostics::{Error, Result, suggest};
use crate::runtime::Value;
use crate::syntax::ast::{BinaryOp, Expr, ExprKind, Range, Sequence, Stmt, StmtKind};
use crate::syntax::lexer::{Keyword, TokenKind};

impl Parser {
    pub(super) fn stmt(&mut self) -> Result<Stmt> {
        self.operators = 0;
        let line = self.line();
        let kind = match self.kind().clone() {
            TokenKind::Keyword(Keyword::Let) => {
                self.advance();
                self.let_stmt("baen", line)?
            }
            TokenKind::Keyword(Keyword::Constant) => {
                self.advance();
                StmtKind::Constant(Box::new(self.let_stmt("totop", line)?))
            }
            TokenKind::Keyword(Keyword::Print) => {
                self.advance();
                self.print_stmt()?
            }
            TokenKind::Keyword(Keyword::Return) => {
                if !self.in_function {
                    return Err(Error::syntax(
                        "mulak hanya boleh di dalam karejo",
                        "Untuk menampilkan nilai, pakai tuliskon.",
                    )
                    .at(line));
                }
                self.advance();
                if self.at_line_end() {
                    return Err(Error::syntax(
                        "mulak harus diikuti nilai",
                        "Tulis nilainya, misalnya mulak hasil.",
                    )
                    .at(line));
                }
                StmtKind::Return(self.expr()?)
            }
            TokenKind::Keyword(Keyword::If) => self.if_stmt(line)?,
            TokenKind::Keyword(Keyword::While) => {
                self.advance();
                let cond = self.expr()?;
                self.expect_line_end()?;
                let body = self.loop_body(Opener::While, line)?;
                self.expect_end();
                StmtKind::While {
                    cond,
                    body,
                    runs_first: false,
                }
            }
            TokenKind::Keyword(Keyword::Repeat) => self.repeat_stmt(line)?,
            TokenKind::Keyword(Keyword::Match) => self.match_stmt(line)?,
            TokenKind::Keyword(Keyword::For) => self.for_stmt(line)?,
            TokenKind::Keyword(word @ (Keyword::Break | Keyword::Continue)) => {
                if self.loops == 0 {
                    return Err(Error::syntax(
                        format!(
                            "{} hanya boleh di dalam satiop, salolot, atau ulaki",
                            word.word()
                        ),
                        "Pindahkan ke dalam perulangan. Di dalam karejo, pakai mulak.",
                    )
                    .at(line));
                }
                self.advance();
                match word {
                    Keyword::Break => StmtKind::Break,
                    _ => StmtKind::Continue,
                }
            }
            TokenKind::Keyword(Keyword::Function) => self.function(line)?,
            TokenKind::Keyword(Keyword::Try) => self.try_stmt(line)?,
            TokenKind::Keyword(Keyword::Shape) => self.shape(line)?,
            TokenKind::Keyword(Keyword::Use) => self.use_stmt(line)?,
            TokenKind::Name(name) => self.name_stmt(&name)?,
            _ => {
                return Err(Error::syntax(
                    format!("baris tidak bisa diawali {}", self.describe()),
                    match self.symbol() {
                        Some("//") => "Komentar diawali dengan #.",
                        Some("+" | "-") => {
                            "Untuk menambah atau mengurangi satu, tulis x++ atau x--."
                        }
                        _ => "Awali dengan perintah seperti baen, tuliskon, anggo, atau satiop.",
                    },
                )
                .at(line));
            }
        };
        Ok(Stmt { line, kind })
    }

    pub(super) fn nested_block(&mut self, opener: Opener, line: u32) -> Result<Vec<Stmt>> {
        self.enter()?;
        let body = self.block(opener, line)?;
        self.depth -= 1;
        Ok(body)
    }

    fn loop_body(&mut self, opener: Opener, line: u32) -> Result<Vec<Stmt>> {
        self.expect_line_end()?;
        self.loops += 1;
        let body = self.nested_block(opener, line)?;
        self.loops -= 1;
        Ok(body)
    }

    /// `ulaki`, a block, and `sidung salolot cond`.
    fn repeat_stmt(&mut self, line: u32) -> Result<StmtKind> {
        self.advance();
        let body = self.loop_body(Opener::Repeat, line)?;
        let end_line = self.line();
        self.expect_end();
        if *self.kind() != TokenKind::Keyword(Keyword::While) {
            return Err(Error::syntax(
                "ulaki harus ditutup dengan syaratnya",
                "Tulis sidung salolot, lalu syarat untuk mengulang lagi.",
            )
            .at(end_line));
        }
        self.advance();
        let cond = self.expr()?;
        Ok(StmtKind::While {
            cond,
            body,
            runs_first: true,
        })
    }

    /// `word`, which is `baen` or `totop`, has been read already.
    fn let_stmt(&mut self, word: &str, line: u32) -> Result<StmtKind> {
        let name = self.name(&format!("{word} nama = nilai"))?;
        if self.symbol() != Some(",") {
            self.expect_assign(word, &name)?;
            return Ok(StmtKind::Let(name, self.expr()?));
        }
        let names = self.more_names(name, &format!("{word} a, b = list"), line)?;
        self.expect_assign(word, &names.join(", "))?;
        Ok(StmtKind::LetMany(names, self.values()?))
    }

    /// The names after `first`, which are separated by commas.
    fn more_names(&mut self, first: Rc<str>, shape: &str, line: u32) -> Result<Vec<Rc<str>>> {
        let mut names = vec![first];
        while self.eat_symbol(",") {
            let name = self.name(shape)?;
            if names.contains(&name) {
                return Err(Error::syntax(
                    format!("nama {name} ditulis dua kali"),
                    "Beri nama berbeda untuk tiap isi list.",
                )
                .at(line));
            }
            names.push(name);
        }
        Ok(names)
    }

    /// One value, or several separated by commas, which make a list.
    pub(super) fn values(&mut self) -> Result<Expr> {
        let first = self.expr()?;
        if self.symbol() != Some(",") {
            return Ok(first);
        }
        let line = first.line;
        let mut items = vec![first];
        while self.eat_symbol(",") {
            items.push(self.expr()?);
        }
        Ok(Expr {
            line,
            kind: ExprKind::List(items),
        })
    }

    /// What follows `tuliskon`. Several values are separated by spaces. After a
    /// comma at the end, the next `tuliskon` goes on in the same line.
    fn print_stmt(&mut self) -> Result<StmtKind> {
        let first = self.expr()?;
        let line = first.line;
        let mut parts = vec![first];
        let mut goes_on = false;
        while self.eat_symbol(",") {
            if self.at_line_end() {
                goes_on = true;
                break;
            }
            parts.push(Expr {
                line,
                kind: ExprKind::Literal(Value::text(" ")),
            });
            parts.push(self.expr()?);
        }
        let shown = if parts.len() == 1 {
            parts.remove(0)
        } else {
            let kind = ExprKind::Template(parts);
            Expr { line, kind }
        };
        Ok(if goes_on {
            StmtKind::Write(shown)
        } else {
            StmtKind::Print(shown)
        })
    }

    fn for_stmt(&mut self, line: u32) -> Result<StmtKind> {
        self.advance();
        let name = self.name("satiop x : list")?;
        let names = self.more_names(name, "satiop a, b : list", line)?;
        if !self.eat_symbol(":") {
            let name = names.join(", ");
            return Err(Error::syntax(
                format!("setelah satiop {name} harus ada tanda \":\""),
                format!("Tulis satiop {name} : list, atau satiop {name} : 0..9."),
            )
            .at(self.line()));
        }
        let start = self.expr()?;
        let sequence = match self.range_symbol() {
            None => Sequence::Items(start),
            Some(inclusive) => Sequence::Range(Range {
                start,
                end: Some(self.expr()?),
                inclusive,
            }),
        };
        let body = self.loop_body(Opener::For, line)?;
        self.expect_end();
        Ok(StmtKind::For {
            names,
            sequence,
            body,
        })
    }

    /// Reads `..` or `..=`; the value tells whether the end is included.
    pub(super) fn range_symbol(&mut self) -> Option<bool> {
        if self.eat_symbol("..") {
            Some(false)
        } else if self.eat_symbol("..=") {
            Some(true)
        } else {
            None
        }
    }

    fn if_stmt(&mut self, line: u32) -> Result<StmtKind> {
        let mut branches = Vec::new();
        let mut otherwise = Vec::new();
        let mut branch_line = line;
        loop {
            self.advance();
            let cond = self.expr()?;
            self.expect_line_end()?;
            branches.push((cond, self.nested_block(Opener::If, branch_line)?));
            if !self.at_else() {
                break;
            }
            branch_line = self.line();
            self.advance();
            self.advance();
            if *self.kind() == TokenKind::Keyword(Keyword::If) {
                continue;
            }
            if !self.at_line_end() {
                return Err(Error::syntax(
                    "anggo inda harus sendirian di barisnya",
                    "Tulis perintahnya di baris berikutnya. Untuk syarat baru: anggo inda anggo.",
                )
                .at(branch_line));
            }
            otherwise = self.nested_block(Opener::Else, branch_line)?;
            break;
        }
        self.expect_end();
        Ok(StmtKind::If {
            branches,
            otherwise,
        })
    }

    fn try_stmt(&mut self, line: u32) -> Result<StmtKind> {
        self.advance();
        self.expect_line_end()?;
        let body = self.nested_block(Opener::Try, line)?;
        if !self.at_rescue() {
            return Err(Error::syntax(
                "cubo ini tidak punya bagian anggo sala",
                "Sebelum sidung, tulis anggo sala e, lalu perintah yang dijalankan jika gagal.",
            )
            .at(line));
        }
        let rescue_line = self.line();
        self.advance();
        self.advance();
        let error = self.name("anggo sala e")?;
        self.expect_line_end()?;
        let rescue = self.nested_block(Opener::Rescue, rescue_line)?;
        self.expect_end();
        Ok(StmtKind::Try {
            body,
            error,
            rescue,
        })
    }

    /// A statement that begins with a name: an assignment or a call.
    fn name_stmt(&mut self, name: &str) -> Result<StmtKind> {
        let line = self.line();
        let continues = match self.ahead(1) {
            TokenKind::Symbol("=" | "[" | "(" | "." | "," | "++" | "--") => true,
            TokenKind::Symbol(s) => assignment(s).is_some(),
            _ => false,
        };
        if !continues {
            let (reason, hint) = match suggest::keyword(name) {
                Some(k) => (
                    format!("\"{name}\" bukan perintah MandaiLang"),
                    format!("Mungkin maksudnya {k}?"),
                ),
                None => (
                    format!("\"{name}\" sendirian bukan perintah"),
                    format!("Tulis {name} = nilai, atau tuliskon {name}."),
                ),
            };
            return Err(Error::syntax(reason, hint).at(line));
        }
        let target = self.postfix()?;
        if self.symbol() == Some(",") {
            return self.assign_many(target, line);
        }
        if let Some(symbol @ ("++" | "--")) = self.symbol() {
            self.advance();
            let one = Expr {
                line,
                kind: ExprKind::Literal(Value::Int(1)),
            };
            let op = match symbol {
                "++" => BinaryOp::Add,
                _ => BinaryOp::Sub,
            };
            return assign(target, Some(op), one).map_err(|e| e.at(line));
        }
        if let Some(op) = self.symbol().and_then(assignment) {
            self.advance();
            let value = self.expr()?;
            return assign(target, Some(op), value).map_err(|e| e.at(line));
        }
        if self.eat_symbol("=") {
            let value = self.expr()?;
            return assign(target, None, value).map_err(|e| e.at(line));
        }
        let hint = match target.kind {
            ExprKind::Call(..) | ExprKind::CallValue(..) => return Ok(StmtKind::Call(target)),
            ExprKind::Index(..) => {
                format!("Tampilkan dengan tuliskon, atau ubah dengan {name}[...] = nilai.")
            }
            _ => "Simpan dengan baen atau tampilkan dengan tuliskon.".into(),
        };
        Err(Error::syntax("nilai ini tidak dipakai untuk apa pun", hint).at(line))
    }

    /// `a, d[0] = b, c`. The values are computed first and wait in variables
    /// that no program can name.
    fn assign_many(&mut self, first: Expr, line: u32) -> Result<StmtKind> {
        let mut targets = vec![first];
        while self.eat_symbol(",") {
            targets.push(self.postfix()?);
        }
        if !self.eat_symbol("=") {
            return Err(Error::syntax(
                "setelah nama-nama ini harus ada tanda =",
                "Contoh untuk menukar isi: a, b = b, a.",
            )
            .at(line));
        }
        let names: Vec<_> = (0..targets.len())
            .map(|i| self.intern(&format!(" {i}")))
            .collect();
        let stmt = |kind| Stmt { line, kind };
        let mut stmts = vec![stmt(StmtKind::LetMany(names.clone(), self.values()?))];
        for (target, name) in targets.into_iter().zip(names) {
            let value = Expr {
                line,
                kind: ExprKind::Name(name),
            };
            stmts.push(stmt(assign(target, None, value).map_err(|e| e.at(line))?));
        }
        Ok(StmtKind::Block(stmts))
    }
}

/// Operators that may be joined to `=`.
const ASSIGNMENTS: [(&str, BinaryOp); 12] = [
    ("+=", BinaryOp::Add),
    ("-=", BinaryOp::Sub),
    ("*=", BinaryOp::Mul),
    ("/=", BinaryOp::Div),
    ("//=", BinaryOp::FloorDiv),
    ("%=", BinaryOp::Rem),
    ("**=", BinaryOp::Pow),
    ("&=", BinaryOp::BitAnd),
    ("|=", BinaryOp::BitOr),
    ("^=", BinaryOp::BitXor),
    ("<<=", BinaryOp::ShiftLeft),
    (">>=", BinaryOp::ShiftRight),
];

/// The statement that stores `value` in `target`.
fn assign(target: Expr, op: Option<BinaryOp>, value: Expr) -> Result<StmtKind> {
    let refuse = |meaning: &str, hint: &str| Err(Error::syntax(meaning, hint));
    match target.kind {
        ExprKind::Name(name) => Ok(match op {
            None => StmtKind::Assign(name, value),
            Some(op) => StmtKind::Update(name, op, value),
        }),
        ExprKind::Index(list, index) => Ok(StmtKind::AssignIndex {
            list: *list,
            index: *index,
            op,
            value,
        }),
        ExprKind::Field(target, name) => Ok(StmtKind::AssignField {
            target: *target,
            name,
            op,
            value,
        }),
        ExprKind::Slice(..) => refuse(
            "potongan list tidak bisa diubah sekaligus",
            "Ubah isinya satu per satu di dalam satiop.",
        ),
        ExprKind::Call(..) | ExprKind::CallValue(..) => refuse(
            "hasil panggilan fungsi tidak bisa diganti",
            "Simpan dulu hasilnya dengan baen, lalu ubah isinya.",
        ),
        _ => refuse(
            "yang di kiri tanda = harus nama, isi list, atau isi bontuk",
            "Contoh: x = 1, d[0] = 1, atau t.x = 1.",
        ),
    }
}

fn assignment(symbol: &str) -> Option<BinaryOp> {
    let found = ASSIGNMENTS.iter().find(|(s, _)| *s == symbol);
    found.map(|(_, op)| *op)
}
