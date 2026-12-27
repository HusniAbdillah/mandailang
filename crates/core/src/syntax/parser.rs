//! Recursive-descent parser with precedence climbing for binary operators.

use std::rc::Rc;

use super::ast::{
    BinaryOp, Expr, ExprKind, Function, LogicalOp, Program, Range, Sequence, Stmt, StmtKind,
};
use super::lexer::{Keyword, Token, TokenKind, tokenize};
use crate::diagnostics::{Error, Result, suggest};
use crate::runtime::Value;

/// Limit on nested brackets and blocks; keeps the browser stack safe.
const MAX_NESTING: usize = 100;
/// Limit on operators in one statement, for the same reason.
const MAX_OPERATORS: usize = 500;
/// The bytecode stores argument counts in one byte.
const MAX_ARGS: usize = 255;

/// Operators that may be joined to `=`.
const ASSIGNMENTS: [(&str, BinaryOp); 7] = [
    ("+=", BinaryOp::Add),
    ("-=", BinaryOp::Sub),
    ("*=", BinaryOp::Mul),
    ("/=", BinaryOp::Div),
    ("//=", BinaryOp::FloorDiv),
    ("%=", BinaryOp::Rem),
    ("**=", BinaryOp::Pow),
];

pub fn parse(source: &str) -> Result<Program> {
    Parser::new(source)?.program()
}

/// Like [`parse`], but input that is a single expression prints its value.
pub fn parse_repl(source: &str) -> Result<Program> {
    if let Ok(mut p) = Parser::new(source)
        && let Ok(e) = p.single_expr()
    {
        return Ok(vec![Stmt {
            line: e.line,
            kind: StmtKind::Show(e),
        }]);
    }
    parse(source)
}

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
    depth: usize,
    operators: usize,
    functions: Vec<(Rc<str>, u32)>,
    in_function: bool,
    /// Loops around the current statement.
    loops: usize,
}

#[derive(Clone, Copy, PartialEq)]
enum Opener {
    Program,
    If,
    Else,
    While,
    For,
    Function,
}

impl Opener {
    fn word(self) -> &'static str {
        match self {
            Opener::Program => "",
            Opener::If => "anggo",
            Opener::Else => "anggo inda",
            Opener::While => "salolot",
            Opener::For => "ganop",
            Opener::Function => "karejo",
        }
    }
}

impl Parser {
    fn new(source: &str) -> Result<Self> {
        Ok(Parser {
            tokens: tokenize(source)?,
            pos: 0,
            depth: 0,
            operators: 0,
            functions: Vec::new(),
            in_function: false,
            loops: 0,
        })
    }

    fn kind(&self) -> &TokenKind {
        &self.tokens[self.pos].kind
    }

    fn line(&self) -> u32 {
        self.tokens[self.pos].line
    }

    fn advance(&mut self) {
        if self.pos + 1 < self.tokens.len() {
            self.pos += 1;
        }
    }

    fn symbol(&self) -> Option<&'static str> {
        match self.kind() {
            TokenKind::Symbol(s) => Some(s),
            _ => None,
        }
    }

    fn eat_symbol(&mut self, s: &str) -> bool {
        let found = self.symbol() == Some(s);
        if found {
            self.advance();
        }
        found
    }

    fn at_line_end(&self) -> bool {
        matches!(self.kind(), TokenKind::Newline | TokenKind::Eof)
    }

    fn at_else(&self) -> bool {
        *self.kind() == TokenKind::Keyword(Keyword::If)
            && self
                .tokens
                .get(self.pos + 1)
                .is_some_and(|t| t.kind == TokenKind::Keyword(Keyword::Inda))
    }

    fn skip_newlines(&mut self) {
        while *self.kind() == TokenKind::Newline {
            self.advance();
        }
    }

    fn describe(&self) -> String {
        match self.kind() {
            TokenKind::Int(n) => format!("angka {n}"),
            TokenKind::Float(n) => format!("angka {n}"),
            TokenKind::Text(t) => format!("teks \"{t}\""),
            TokenKind::Name(n) => format!("\"{n}\""),
            TokenKind::Keyword(k) => format!("kata kunci {}", k.word()),
            TokenKind::Symbol(s) => format!("tanda \"{s}\""),
            TokenKind::Newline => "akhir baris".to_string(),
            TokenKind::Eof => "akhir program".to_string(),
        }
    }

    fn enter(&mut self) -> Result<()> {
        self.depth += 1;
        if self.depth > MAX_NESTING {
            return Err(Error::syntax(
                format!("kurung atau blok bertingkat lebih dari {MAX_NESTING} tingkat"),
                "Pecah menjadi beberapa variabel atau fungsi.",
            )
            .at(self.line()));
        }
        Ok(())
    }

    fn program(&mut self) -> Result<Program> {
        self.block(Opener::Program, 0)
    }

    fn single_expr(&mut self) -> Result<Expr> {
        self.skip_newlines();
        let e = self.expr()?;
        self.skip_newlines();
        if *self.kind() == TokenKind::Eof {
            Ok(e)
        } else {
            Err(self.unexpected())
        }
    }

    /// Reads statements up to the block terminator, which is left unconsumed.
    fn block(&mut self, opener: Opener, open_line: u32) -> Result<Vec<Stmt>> {
        let mut items = Vec::new();
        loop {
            self.skip_newlines();
            let line = self.line();
            if *self.kind() == TokenKind::Eof {
                if opener == Opener::Program {
                    return Ok(items);
                }
                let mut error = Error::syntax(
                    format!("blok {} belum ditutup", opener.word()),
                    "Tambahkan sidung di akhir blok itu.",
                );
                error.message = "inda adong sidung".into();
                return Err(error.at(open_line).incomplete());
            }
            if *self.kind() == TokenKind::Keyword(Keyword::End) {
                if opener == Opener::Program {
                    return Err(Error::syntax(
                        "sidung ini tidak menutup blok apa pun",
                        "Hapus sidung ini, atau periksa blok di atasnya.",
                    )
                    .at(line));
                }
                return Ok(items);
            }
            if self.at_else() {
                if opener == Opener::If {
                    return Ok(items);
                }
                let reason = if opener == Opener::Else {
                    "anggo inda tanpa syarat harus menjadi yang terakhir"
                } else {
                    "anggo inda ini tidak punya anggo di atasnya"
                };
                return Err(Error::syntax(
                    reason,
                    "Tulis anggo inda di antara anggo dan sidung-nya.",
                )
                .at(line));
            }
            items.push(self.stmt()?);
            self.expect_line_end()?;
            self.advance();
        }
    }

    /// Something is left over after a complete construct.
    fn unexpected(&self) -> Error {
        let hint = match self.kind() {
            TokenKind::Symbol("=") => "Untuk membandingkan, pakai == bukan =.".to_string(),
            TokenKind::Symbol("==" | "!=" | "<" | "<=" | ">" | ">=") => {
                "Satu perbandingan hanya punya dua sisi; sambung dengan dohot.".to_string()
            }
            TokenKind::Symbol(")" | "]") => "Hapus kurung penutup yang berlebih.".to_string(),
            TokenKind::Symbol(":") => {
                "Hapus \":\"; isi blok cukup ditulis di baris berikutnya.".to_string()
            }
            TokenKind::Symbol(".." | "..=") => {
                "Rentang seperti 0..9 dipakai di ganop atau di dalam [ ].".to_string()
            }
            TokenKind::Name(n) => match suggest::keyword(n) {
                Some(k) => format!("Mungkin maksudnya {k}?"),
                None => "Satu baris hanya berisi satu perintah.".to_string(),
            },
            _ => "Satu baris hanya berisi satu perintah.".to_string(),
        };
        Error::syntax(
            format!("ada {} yang tidak pada tempatnya", self.describe()),
            hint,
        )
        .at(self.line())
    }

    fn expect_line_end(&mut self) -> Result<()> {
        if self.at_line_end() {
            Ok(())
        } else {
            Err(self.unexpected())
        }
    }

    fn expect_end(&mut self) {
        debug_assert_eq!(*self.kind(), TokenKind::Keyword(Keyword::End));
        self.advance();
    }

    fn stmt(&mut self) -> Result<Stmt> {
        self.operators = 0;
        let line = self.line();
        let kind = match self.kind().clone() {
            TokenKind::Keyword(Keyword::Let) => {
                self.advance();
                self.let_stmt(line)?
            }
            TokenKind::Keyword(Keyword::Print) => {
                self.advance();
                StmtKind::Print(self.expr()?)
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
                StmtKind::While { cond, body }
            }
            TokenKind::Keyword(Keyword::For) => self.for_stmt(line)?,
            TokenKind::Keyword(word @ (Keyword::Break | Keyword::Continue)) => {
                if self.loops == 0 {
                    return Err(Error::syntax(
                        format!("{} hanya boleh di dalam ganop atau salolot", word.word()),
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
            TokenKind::Name(name) => self.name_stmt(&name)?,
            _ => {
                return Err(Error::syntax(
                    format!("baris tidak bisa diawali {}", self.describe()),
                    match self.symbol() {
                        Some("//") => "Komentar diawali dengan #.",
                        _ => "Awali dengan perintah seperti baen, tuliskon, anggo, atau ganop.",
                    },
                )
                .at(line));
            }
        };
        Ok(Stmt { line, kind })
    }

    fn nested_block(&mut self, opener: Opener, line: u32) -> Result<Vec<Stmt>> {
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
        self.expect_end();
        Ok(body)
    }

    /// `baen` has been read already.
    fn let_stmt(&mut self, line: u32) -> Result<StmtKind> {
        let name = self.name("baen nama = nilai")?;
        if self.symbol() != Some(",") {
            self.expect_assign(&name)?;
            return Ok(StmtKind::Let(name, self.expr()?));
        }
        let mut names = vec![name];
        while self.eat_symbol(",") {
            let name = self.name("baen a, b = list")?;
            if names.contains(&name) {
                return Err(Error::syntax(
                    format!("nama {name} ditulis dua kali"),
                    "Beri nama berbeda untuk tiap isi list.",
                )
                .at(line));
            }
            names.push(name);
        }
        self.expect_assign(&names.join(", "))?;
        Ok(StmtKind::LetMany(names, self.expr()?))
    }

    fn for_stmt(&mut self, line: u32) -> Result<StmtKind> {
        self.advance();
        let name = self.name("ganop x : list")?;
        if !self.eat_symbol(":") {
            return Err(Error::syntax(
                format!("setelah ganop {name} harus ada tanda \":\""),
                format!("Tulis ganop {name} : list, atau ganop {name} : 0..9."),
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
        Ok(StmtKind::For {
            name,
            sequence,
            body,
        })
    }

    /// Reads `..` or `..=`; the value tells whether the end is included.
    fn range_symbol(&mut self) -> Option<bool> {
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

    fn function(&mut self, line: u32) -> Result<StmtKind> {
        if self.depth > 0 {
            return Err(Error::syntax(
                "karejo tidak boleh berada di dalam blok lain",
                "Pindahkan karejo ke luar blok.",
            )
            .at(line));
        }
        self.advance();
        let name = self.name("karejo nama(parameter)")?;
        if let Some((_, previous)) = self.functions.iter().find(|(n, _)| *n == name) {
            return Err(Error::syntax(
                format!("karejo {name} sudah dibuat di baris {previous}"),
                "Pakai nama lain untuk salah satunya.",
            )
            .at(line));
        }
        self.functions.push((name.clone(), line));
        let open_line = self.line();
        if !self.eat_symbol("(") {
            return Err(Error::syntax(
                format!("setelah karejo {name} harus ada tanda kurung"),
                format!("Tulis karejo {name}() atau karejo {name}(parameter)."),
            )
            .at(line));
        }
        let mut params: Vec<Rc<str>> = Vec::new();
        if self.symbol() != Some(")") {
            loop {
                let p = self.name("karejo nama(a, b)")?;
                if params.contains(&p) {
                    return Err(Error::syntax(
                        format!("parameter {p} ditulis dua kali"),
                        "Beri nama berbeda untuk tiap parameter.",
                    )
                    .at(line));
                }
                params.push(p);
                if !self.eat_symbol(",") {
                    break;
                }
            }
        }
        self.close(")", open_line)?;
        self.expect_line_end()?;
        self.in_function = true;
        let body = self.nested_block(Opener::Function, line)?;
        self.in_function = false;
        self.expect_end();
        Ok(StmtKind::Function(Rc::new(Function {
            name,
            params,
            body,
            line,
        })))
    }

    fn name_stmt(&mut self, name: &str) -> Result<StmtKind> {
        let line = self.line();
        let next = &self.tokens[self.pos + 1].kind;
        match next {
            TokenKind::Symbol("=") => {
                self.advance();
                self.advance();
                Ok(StmtKind::Assign(name.into(), self.expr()?))
            }
            TokenKind::Symbol(s) if assignment(s).is_some() => {
                let op = assignment(s).expect("checked by the guard");
                self.advance();
                self.advance();
                Ok(StmtKind::Update(name.into(), op, self.expr()?))
            }
            TokenKind::Symbol("[") => self.index_stmt(name),
            TokenKind::Symbol("(") => {
                let e = self.postfix()?;
                if matches!(e.kind, ExprKind::Call(..)) {
                    Ok(StmtKind::Call(e))
                } else {
                    Err(Error::syntax(
                        "nilai ini tidak dipakai untuk apa pun",
                        "Simpan dengan baen atau tampilkan dengan tuliskon.",
                    )
                    .at(line))
                }
            }
            _ => {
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
                Err(Error::syntax(reason, hint).at(line))
            }
        }
    }

    /// `d[i] = nilai` or `d[i] += nilai`.
    fn index_stmt(&mut self, name: &str) -> Result<StmtKind> {
        let line = self.line();
        let target = self.postfix()?;
        let op = self.symbol().and_then(assignment);
        if op.is_some() {
            self.advance();
        } else if !self.eat_symbol("=") {
            return Err(Error::syntax(
                "nilai ini tidak dipakai untuk apa pun",
                format!("Tampilkan dengan tuliskon, atau ubah dengan {name}[...] = nilai."),
            )
            .at(line));
        }
        let ExprKind::Index(list, index) = target.kind else {
            return Err(Error::syntax(
                "potongan list tidak bisa diubah sekaligus",
                "Ubah isinya satu per satu di dalam ganop.",
            )
            .at(line));
        };
        Ok(StmtKind::AssignIndex {
            list: *list,
            index: *index,
            op,
            value: self.expr()?,
        })
    }

    fn name(&mut self, shape: &str) -> Result<Rc<str>> {
        let error = match self.kind() {
            TokenKind::Name(n) => {
                let n: Rc<str> = n.as_str().into();
                self.advance();
                return Ok(n);
            }
            TokenKind::Keyword(k) => Error::syntax(
                format!(
                    "\"{}\" adalah kata kunci, tidak bisa menjadi nama",
                    k.word()
                ),
                format!("Pakai nama lain, misalnya {}_1.", k.word()),
            ),
            _ => Error::syntax(
                format!("di sini perlu nama, tetapi ada {}", self.describe()),
                format!("Bentuknya: {shape}."),
            ),
        };
        Err(error.at(self.line()))
    }

    fn expect_assign(&mut self, name: &str) -> Result<()> {
        if self.eat_symbol("=") {
            return Ok(());
        }
        Err(Error::syntax(
            format!("setelah {name} harus ada tanda ="),
            format!("Tulis baen {name} = nilai."),
        )
        .at(self.line()))
    }

    fn close(&mut self, closer: &str, open_line: u32) -> Result<()> {
        if self.eat_symbol(closer) {
            return Ok(());
        }
        let at_end = *self.kind() == TokenKind::Eof;
        // A forgotten bracket only surfaces on a later line, but the line to
        // fix is the one that opened it.
        if at_end || self.line() > open_line {
            let opener = if closer == ")" { "(" } else { "[" };
            let error = Error::syntax(
                format!("kurung \"{opener}\" belum ditutup"),
                format!("Tambahkan \"{closer}\" pasangannya."),
            )
            .at(open_line);
            return Err(if at_end { error.incomplete() } else { error });
        }
        Err(self.unexpected())
    }

    fn expr(&mut self) -> Result<Expr> {
        self.enter()?;
        let e = self.level(0)?;
        self.depth -= 1;
        Ok(e)
    }

    /// Binding levels, loosest first:
    /// 0 `sanga`, 1 `dohot`, 2 comparison, 3 `+ -`, 4 `* / // %`.
    fn level(&mut self, min_level: u8) -> Result<Expr> {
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

    fn count_operator(&mut self) -> Result<()> {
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
                "+" => (B(BinaryOp::Add), 3),
                "-" => (B(BinaryOp::Sub), 3),
                "*" => (B(BinaryOp::Mul), 4),
                "/" => (B(BinaryOp::Div), 4),
                "//" => (B(BinaryOp::FloorDiv), 4),
                "%" => (B(BinaryOp::Rem), 4),
                _ => return None,
            },
            _ => return None,
        })
    }

    fn unary(&mut self) -> Result<Expr> {
        let line = self.line();
        if self.eat_symbol("-") {
            let e = Box::new(self.power()?);
            return Ok(Expr {
                line,
                kind: ExprKind::Neg(e),
            });
        }
        if self.eat_symbol("!") {
            let e = Box::new(self.power()?);
            return Ok(Expr {
                line,
                kind: ExprKind::Not(e),
            });
        }
        self.power()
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

    fn postfix(&mut self) -> Result<Expr> {
        let mut e = self.primary()?;
        while self.symbol() == Some("[") {
            let line = self.line();
            self.count_operator()?;
            self.advance();
            let kind = self.subscript(Box::new(e))?;
            self.close("]", line)?;
            e = Expr { line, kind };
        }
        Ok(e)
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
                ExprKind::Literal(Value::Float(n))
            }
            TokenKind::Text(t) => {
                self.advance();
                ExprKind::Literal(Value::text(t))
            }
            TokenKind::Keyword(Keyword::True) => {
                self.advance();
                ExprKind::Literal(Value::Bool(true))
            }
            TokenKind::Keyword(Keyword::False) => {
                self.advance();
                ExprKind::Literal(Value::Bool(false))
            }
            TokenKind::Keyword(Keyword::Ask) => {
                self.advance();
                match self.kind().clone() {
                    TokenKind::Text(t) => {
                        self.advance();
                        ExprKind::Ask(Rc::new(t.into()))
                    }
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
                    _ => ExprKind::Ask(Rc::new("".into())),
                }
            }
            TokenKind::Name(n) => {
                self.advance();
                if self.symbol() == Some("(") {
                    let open_line = self.line();
                    self.advance();
                    let args = self.expr_list(")", open_line)?;
                    if args.len() > MAX_ARGS {
                        return Err(Error::syntax(
                            format!("panggilan {n}(...) memuat lebih dari {MAX_ARGS} argumen"),
                            "Kumpulkan argumennya dalam sebuah list.",
                        )
                        .at(line));
                    }
                    ExprKind::Call(n.into(), args)
                } else {
                    ExprKind::Name(n.into())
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
            kind => {
                let mut error = Error::syntax(
                    format!("di sini perlu nilai, tetapi ada {}", self.describe()),
                    match kind {
                        TokenKind::Symbol("-" | "!") => "Taruh bagian kanannya di dalam kurung.",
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
                TokenKind::Symbol("(" | "[") => n += 1,
                TokenKind::Symbol(")" | "]") => n -= 1,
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

enum Operator {
    Binary(BinaryOp),
    Logical(LogicalOp),
}

fn assignment(symbol: &str) -> Option<BinaryOp> {
    let found = ASSIGNMENTS.iter().find(|(s, _)| *s == symbol);
    found.map(|(_, op)| *op)
}
