//! Recursive-descent parser with precedence climbing for binary operators.

use std::collections::{BTreeSet, HashSet};
use std::rc::Rc;

use super::ast::{
    BinaryOp, Expr, ExprKind, Function, LogicalOp, Program, Range, Sequence, Stmt, StmtKind,
};
use super::lexer::{Keyword, Token, TokenKind, tokenize};
use crate::diagnostics::{Error, Result, suggest};
use crate::runtime::{Shape, Value};

/// Limit on nested brackets and blocks; keeps the browser stack safe.
const MAX_NESTING: usize = 100;
/// Limit on operators in one statement, for the same reason.
const MAX_OPERATORS: usize = 500;
/// The bytecode stores argument counts in one byte.
const MAX_ARGS: usize = 255;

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

/// Parses one file, whose lines are numbered from `first_line`. The program
/// may still refer to other files; see [`super::link`].
pub(super) fn parse_file(source: &str, first_line: u32) -> Result<Program> {
    let shift = |mut e: Error| {
        e.line += first_line - 1;
        e
    };
    let mut parser = Parser::new(source).map_err(shift)?;
    for token in &mut parser.tokens {
        token.line += first_line - 1;
    }
    parser.program()
}

/// Parses functions that belong to the language itself. They have no lines,
/// so their errors are reported where the program called them.
pub(crate) fn parse_internal(source: &str) -> Program {
    let mut parser = Parser::new(source).expect("the source ships with the language");
    for token in &mut parser.tokens {
        token.line = 0;
    }
    let program = parser.program();
    program.expect("the source ships with the language")
}

/// Input that is a single expression, as a program that prints its value.
pub(super) fn parse_expression(source: &str) -> Option<Program> {
    let expr = Parser::new(source).ok()?.single_expr().ok()?;
    Some(vec![Stmt {
        line: expr.line,
        kind: StmtKind::Show(expr),
    }])
}

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
    depth: usize,
    operators: usize,
    /// Every name so far. Sharing them makes looking up fields faster.
    names: HashSet<Rc<str>>,
    /// Functions and shapes with the lines that define them.
    definitions: Vec<(Rc<str>, u32)>,
    in_function: bool,
    /// Loops around the current statement.
    loops: usize,
    /// For each unnamed function around the current expression, innermost
    /// last, the names it mentions.
    mentioned: Vec<BTreeSet<Rc<str>>>,
}

#[derive(Clone, Copy, PartialEq)]
enum Opener {
    Program,
    If,
    Else,
    While,
    For,
    Function,
    Try,
    Rescue,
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
            Opener::Try => "cubo",
            Opener::Rescue => "anggo sala",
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
            names: HashSet::new(),
            definitions: Vec::new(),
            in_function: false,
            loops: 0,
            mentioned: Vec::new(),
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

    /// The kind of the token `n` places ahead.
    fn ahead(&self, n: usize) -> &TokenKind {
        let last = self.tokens.len() - 1;
        &self.tokens[(self.pos + n).min(last)].kind
    }

    fn at_else(&self) -> bool {
        *self.kind() == TokenKind::Keyword(Keyword::If)
            && *self.ahead(1) == TokenKind::Keyword(Keyword::Inda)
    }

    /// At `anggo sala e`. Nothing else may begin like that.
    fn at_rescue(&self) -> bool {
        *self.kind() == TokenKind::Keyword(Keyword::If)
            && *self.ahead(1) == TokenKind::Keyword(Keyword::False)
            && matches!(self.ahead(2), TokenKind::Name(_))
    }

    fn intern(&mut self, name: &str) -> Rc<str> {
        if let Some(known) = self.names.get(name) {
            return known.clone();
        }
        let name: Rc<str> = name.into();
        self.names.insert(name.clone());
        name
    }

    fn mention(&mut self, name: &Rc<str>) {
        if let Some(names) = self.mentioned.last_mut() {
            names.insert(name.clone());
        }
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
            if self.at_rescue() {
                if opener == Opener::Try {
                    return Ok(items);
                }
                return Err(Error::syntax(
                    "anggo sala ini tidak punya cubo di atasnya",
                    "Tulis cubo sebelum perintah yang mungkin gagal, dan tutup dulu blok di dalamnya dengan sidung.",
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
            TokenKind::Symbol(")" | "]" | "\\)") => {
                "Hapus kurung penutup yang berlebih.".to_string()
            }
            TokenKind::Symbol("{" | "}") => {
                "Blok tidak memakai kurung kurawal; tutup dengan sidung.".to_string()
            }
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
                StmtKind::Print(self.printed()?)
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
            TokenKind::Keyword(Keyword::Try) => self.try_stmt(line)?,
            TokenKind::Keyword(Keyword::Shape) => self.shape(line)?,
            TokenKind::Keyword(Keyword::Use) => self.use_stmt(line)?,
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
        let names = self.more_names(name, "baen a, b = list", line)?;
        self.expect_assign(&names.join(", "))?;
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
    fn values(&mut self) -> Result<Expr> {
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

    /// What `tuliskon` shows. Several values are separated by spaces.
    fn printed(&mut self) -> Result<Expr> {
        let first = self.expr()?;
        if self.symbol() != Some(",") {
            return Ok(first);
        }
        let line = first.line;
        let mut parts = vec![first];
        while self.eat_symbol(",") {
            parts.push(Expr {
                line,
                kind: ExprKind::Literal(Value::text(" ")),
            });
            parts.push(self.expr()?);
        }
        Ok(Expr {
            line,
            kind: ExprKind::Template(parts),
        })
    }

    fn for_stmt(&mut self, line: u32) -> Result<StmtKind> {
        self.advance();
        let name = self.name("ganop x : list")?;
        let names = self.more_names(name, "ganop a, b : list", line)?;
        if !self.eat_symbol(":") {
            let name = names.join(", ");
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
            names,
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

    /// Reads the name of a function or shape, which must be at the top level
    /// and new.
    fn definition(&mut self, word: &str, shape: &str, line: u32) -> Result<Rc<str>> {
        if self.depth > 0 {
            return Err(Error::syntax(
                format!("{word} tidak boleh berada di dalam blok lain"),
                format!("Pindahkan {word} ke luar blok."),
            )
            .at(line));
        }
        self.advance();
        let name = self.name(shape)?;
        if let Some((_, previous)) = self.definitions.iter().find(|(n, _)| *n == name) {
            return Err(Error::syntax(
                format!("{word} {name} sudah dibuat di baris {previous}"),
                "Pakai nama lain untuk salah satunya.",
            )
            .at(line));
        }
        self.definitions.push((name.clone(), line));
        if self.symbol() != Some("(") {
            return Err(Error::syntax(
                format!("setelah {word} {name} harus ada tanda kurung"),
                format!("Tulis {word} {name}() atau {word} {name}(parameter)."),
            )
            .at(line));
        }
        Ok(name)
    }

    /// Names in brackets, of which the opening one has not been read yet.
    fn params(&mut self, line: u32) -> Result<Vec<Rc<str>>> {
        let open_line = self.line();
        self.advance();
        let mut params = Vec::new();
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
        Ok(params)
    }

    fn function(&mut self, line: u32) -> Result<StmtKind> {
        let name = self.definition("karejo", "karejo nama(parameter)", line)?;
        let params = self.params(line)?;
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
            outer: Vec::new(),
        })))
    }

    fn shape(&mut self, line: u32) -> Result<StmtKind> {
        let name = self.definition("bontuk", "bontuk Nama(isi, isi)", line)?;
        let fields = self.params(line)?;
        Ok(StmtKind::Shape(Rc::new(Shape { name, fields })))
    }

    fn use_stmt(&mut self, line: u32) -> Result<StmtKind> {
        if self.depth > 0 {
            return Err(Error::syntax(
                "pake tidak boleh berada di dalam blok lain",
                "Tulis pake di awal file.",
            )
            .at(line));
        }
        self.advance();
        let TokenKind::Text(path) = self.kind() else {
            return Err(Error::syntax(
                "setelah pake harus ada nama file di dalam kutip ganda",
                "Contoh: pake \"bantu.mdlg\"",
            )
            .at(line));
        };
        let path = path.as_str().into();
        self.advance();
        Ok(StmtKind::Use(path))
    }

    /// A statement that begins with a name: an assignment or a call.
    fn name_stmt(&mut self, name: &str) -> Result<StmtKind> {
        let line = self.line();
        let continues = match self.ahead(1) {
            TokenKind::Symbol("=" | "[" | "(" | "." | ",") => true,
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

    fn name(&mut self, shape: &str) -> Result<Rc<str>> {
        let error = match self.kind() {
            TokenKind::Name(n) => {
                let n = n.clone();
                self.advance();
                return Ok(self.intern(&n));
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
            let opener = match closer {
                ")" => "(",
                "]" => "[",
                _ => "{",
            };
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
    /// 0 `sanga`, 1 `dohot`, 2 comparison, 3 `|`, 4 `^`, 5 `&`, 6 `<< >>`,
    /// 7 `+ -`, 8 `* / // %`.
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

    fn postfix(&mut self) -> Result<Expr> {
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
        let params = self.params(line)?;
        if !self.eat_symbol(":") {
            return Err(Error::syntax(
                "setelah parameter fungsi tanpa nama harus ada tanda \":\"",
                SHAPE,
            )
            .at(self.line()));
        }
        self.mentioned.push(BTreeSet::new());
        let value = self.expr()?;
        let mentioned = self.mentioned.pop().expect("pushed above");
        let outer: Vec<_> = mentioned
            .into_iter()
            .filter(|n| !params.contains(n))
            .collect();
        for name in &outer {
            self.mention(name);
        }
        Ok(Function {
            name: Keyword::Function.word().into(),
            params,
            body: vec![Stmt {
                line: value.line,
                kind: StmtKind::Yield(value),
            }],
            line,
            outer,
        })
    }

    /// A text, with the values inside it if there are any.
    fn text(&mut self) -> Result<Expr> {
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

enum Operator {
    Binary(BinaryOp),
    Logical(LogicalOp),
}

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
            "Ubah isinya satu per satu di dalam ganop.",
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
