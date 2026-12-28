//! Joins the files of a program and remembers which line came from where.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::{fs, io};

use super::ast::{Program, StmtKind};
use super::constants;
use super::parser::{parse_expression, parse_file};
use crate::diagnostics::{Error, Result};

/// Lines of used files are numbered from here on, clear of the main program.
const FIRST_LINE: u32 = 1 << 24;

/// The files that `pake` brought in so far. All lines of a program share one
/// numbering; this turns them back into a file and a line in it.
#[derive(Debug, Default)]
pub struct Sources {
    /// The main program, which is not read again if another file uses it.
    pub main: Option<PathBuf>,
    files: Vec<File>,
    /// What earlier input to a REPL created with `totop`.
    constants: HashSet<Rc<str>>,
}

#[derive(Debug)]
struct File {
    /// As written after `pake`.
    name: Rc<str>,
    path: PathBuf,
    first_line: u32,
    lines: u32,
}

impl Sources {
    fn next_line(&self) -> u32 {
        self.files
            .last()
            .map_or(FIRST_LINE, |f| f.first_line + f.lines)
    }

    /// The first line and the name of every used file, in the order of lines.
    pub(crate) fn starts(&self) -> impl Iterator<Item = (u32, &str)> {
        self.files.iter().map(|f| (f.first_line, &*f.name))
    }

    /// Names the file an error is in and counts its line from the start of
    /// that file.
    pub fn place(&self, mut error: Error) -> Error {
        if error.file.is_none()
            && let Some(file) = self.files.iter().rfind(|f| f.first_line <= error.line)
        {
            error.line -= file.first_line - 1;
            error.file = Some(file.name.clone());
        }
        error
    }
}

/// Parses one file without looking for the files it uses.
pub fn check(source: &str) -> Result<()> {
    parse_file(source, 1).map(|_| ())
}

/// Parses a program that stands alone.
pub fn parse(source: &str) -> Result<Program> {
    parse_with(source, None, &mut Sources::default())
}

/// Parses a program together with the files it uses, which are looked up from
/// `directory`. Without one there are no files. A file is only read once.
pub fn parse_with(
    source: &str,
    directory: Option<&Path>,
    sources: &mut Sources,
) -> Result<Program> {
    let known = sources.files.len();
    let mut program = Program::new();
    let result = parse_file(source, 1).and_then(|statements| {
        append(statements, directory, sources, &mut program)?;
        check_definitions(&program, sources)?;
        constants::settle(&mut program, &mut sources.constants)
    });
    result.map(|()| program).map_err(|e| {
        let error = sources.place(e);
        // What did not become part of the program may be tried again.
        sources.files.truncate(known);
        error
    })
}

/// Like [`parse_with`], but input that is a single expression prints its value.
pub fn parse_repl(
    source: &str,
    directory: Option<&Path>,
    sources: &mut Sources,
) -> Result<Program> {
    parse_expression(source).map_or_else(|| parse_with(source, directory, sources), Ok)
}

fn append(
    statements: Program,
    directory: Option<&Path>,
    sources: &mut Sources,
    program: &mut Program,
) -> Result<()> {
    for stmt in statements {
        let StmtKind::Use(name) = &stmt.kind else {
            program.push(stmt);
            continue;
        };
        let Some(directory) = directory else {
            let error = Error::unavailable("pake hanya bisa dipakai lewat perintah mdl");
            return Err(error.at(stmt.line));
        };
        let fail = |e: io::Error| Error::file(name, &e).at(stmt.line);
        let path = fs::canonicalize(directory.join(&**name)).map_err(fail)?;
        let mut known = sources.files.iter().map(|f| &f.path).chain(&sources.main);
        if known.any(|known| *known == path) {
            continue;
        }
        let source = fs::read_to_string(&path).map_err(fail)?;
        let first_line = sources.next_line();
        sources.files.push(File {
            name: name.clone(),
            path: path.clone(),
            first_line,
            lines: source.lines().count() as u32 + 1,
        });
        let statements = parse_file(&source, first_line)?;
        append(statements, path.parent(), sources, program)?;
    }
    Ok(())
}

/// Within one file the parser has checked this already.
fn check_definitions(program: &Program, sources: &Sources) -> Result<()> {
    let mut known: std::collections::HashMap<&str, u32> = std::collections::HashMap::new();
    for stmt in program {
        let name = match &stmt.kind {
            StmtKind::Function(f) => &f.name,
            StmtKind::Shape(shape) => &shape.name,
            _ => continue,
        };
        if let Some(line) = known.insert(name, stmt.line) {
            let first = sources.place(Error::syntax("", "").at(line));
            let file = first
                .file
                .map_or("program utama".into(), |f| format!("file {f}"));
            return Err(Error::syntax(
                format!("{name} sudah dibuat di {file} baris {}", first.line),
                "Pakai nama lain untuk salah satunya.",
            )
            .at(stmt.line));
        }
    }
    Ok(())
}
