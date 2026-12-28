//! `karejo`, `bontuk`, and `pake`.

use std::rc::Rc;

use super::{Opener, Parser};
use crate::diagnostics::{Error, Result};
use crate::runtime::Shape;
use crate::syntax::ast::{Function, Stmt, StmtKind};
use crate::syntax::lexer::TokenKind;

impl Parser {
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

    /// Names in brackets, of which the opening one has not been read yet. Those
    /// at the end may have a value for calls that leave them out.
    pub(super) fn params(&mut self, line: u32) -> Result<Params> {
        let open_line = self.line();
        self.advance();
        let mut params: Vec<Rc<str>> = Vec::new();
        let mut defaults = Vec::new();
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
                let value_line = self.line();
                if self.eat_symbol("=") {
                    let kind = StmtKind::Default(p.clone(), self.expr()?);
                    let line = value_line;
                    defaults.push(Stmt { line, kind });
                } else if !defaults.is_empty() {
                    return Err(Error::syntax(
                        format!("parameter {p} harus punya nilai bawaan juga"),
                        "Parameter dengan nilai bawaan ditulis paling akhir.",
                    )
                    .at(value_line));
                }
                params.push(p);
                if !self.eat_symbol(",") {
                    break;
                }
            }
        }
        self.close(")", open_line)?;
        Ok(Params {
            names: params,
            defaults,
        })
    }

    pub(super) fn function(&mut self, line: u32) -> Result<StmtKind> {
        let name = self.definition("karejo", "karejo nama(parameter)", line)?;
        let params = self.params(line)?;
        self.expect_line_end()?;
        self.in_function = true;
        let body = self.nested_block(Opener::Function, line)?;
        self.in_function = false;
        self.expect_end();
        Ok(StmtKind::Function(Rc::new(
            params.function(name, body, line),
        )))
    }

    pub(super) fn shape(&mut self, line: u32) -> Result<StmtKind> {
        let name = self.definition("bontuk", "bontuk Nama(isi, isi)", line)?;
        let params = self.params(line)?;
        if let Some(default) = params.defaults.first() {
            return Err(Error::syntax(
                "isi bontuk tidak bisa punya nilai bawaan",
                "Buat karejo yang mengisinya, misalnya karejo titik(x, y = 0).",
            )
            .at(default.line));
        }
        let fields = params.names;
        Ok(StmtKind::Shape(Rc::new(Shape { name, fields })))
    }

    pub(super) fn use_stmt(&mut self, line: u32) -> Result<StmtKind> {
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
}

/// The parameters of a function.
pub(super) struct Params {
    pub names: Vec<Rc<str>>,
    /// A [`StmtKind::Default`] for each of the last ones.
    defaults: Vec<Stmt>,
}

impl Params {
    pub fn function(self, name: Rc<str>, body: Vec<Stmt>, line: u32) -> Function {
        Function {
            name,
            required: self.names.len() - self.defaults.len(),
            params: self.names,
            body: [self.defaults, body].concat(),
            line,
            outer: Vec::new(),
        }
    }
}
