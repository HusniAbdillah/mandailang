//! Recursive-descent parser with precedence climbing for binary operators.

mod definitions;
mod expressions;
mod matching;
mod statements;

use std::collections::{BTreeSet, HashSet};
use std::rc::Rc;

use super::ast::{Expr, Program, Stmt, StmtKind};
use super::lexer::{Keyword, Token, TokenKind, tokenize};
use crate::diagnostics::{Error, Result, suggest};

/// Limit on nested brackets and blocks; keeps the browser stack safe.
const MAX_NESTING: usize = 100;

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
    Case,
    While,
    Repeat,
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
            Opener::Case => "cocok",
            Opener::While => "salolot",
            Opener::Repeat => "ulaki",
            Opener::For => "satiop",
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
                if matches!(opener, Opener::If | Opener::Case) {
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
            if *self.kind() == TokenKind::Keyword(Keyword::Case) {
                if opener == Opener::Case {
                    return Ok(items);
                }
                return Err(self.stray_case(opener));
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
                "Satu perbandingan hanya punya dua sisi. Sambung dengan dohot.".to_string()
            }
            TokenKind::Symbol(")" | "]" | "\\)") => {
                "Hapus kurung penutup yang berlebih.".to_string()
            }
            TokenKind::Symbol("{" | "}") => {
                "Blok tidak memakai kurung kurawal. Tutup dengan sidung.".to_string()
            }
            TokenKind::Symbol(s @ ("++" | "--")) => {
                format!("Tulis {s} di baris sendiri, misalnya x{s}, bukan di dalam hitungan.")
            }
            TokenKind::Symbol(":") => {
                "Hapus \":\"; isi blok cukup ditulis di baris berikutnya.".to_string()
            }
            TokenKind::Symbol(".." | "..=") => {
                "Rentang seperti 0..9 dipakai di satiop atau di dalam [ ].".to_string()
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

    /// `word` is the keyword that began the statement.
    fn expect_assign(&mut self, word: &str, name: &str) -> Result<()> {
        if self.eat_symbol("=") {
            return Ok(());
        }
        Err(Error::syntax(
            format!("setelah {name} harus ada tanda ="),
            format!("Tulis {word} {name} = nilai."),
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
}
