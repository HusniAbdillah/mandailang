//! Checks that nothing gives a `totop` another value.
//!
//! This happens before the program runs, so the engines need not know about
//! constants: here every `totop` turns into a `baen`.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use super::ast::{Program, Stmt, StmtKind};
use crate::diagnostics::{Error, Result};

/// Checks a whole program and turns its constants into variables. `known` has
/// the constants of earlier input in a REPL, and is brought up to date.
pub fn settle(program: &mut Program, known: &mut HashSet<Rc<str>>) -> Result<()> {
    // Functions may use what the program creates further down, so the top
    // level comes first.
    let mut created = Scope::default();
    for stmt in &*program {
        created.create(stmt)?;
    }
    // Later input may create a name again, as another kind too.
    let earlier = known.iter().map(|name| (name.clone(), true));
    let mut globals = Scope(earlier.collect());
    globals.0.extend(created.0.clone());

    let mut checker = Checker {
        scopes: vec![globals],
    };
    for stmt in program {
        checker.stmt(stmt)?;
    }
    for (name, is_constant) in created.0 {
        if is_constant {
            known.insert(name);
        } else {
            known.remove(&name);
        }
    }
    Ok(())
}

/// The names of a block, and whether each is a constant.
#[derive(Default)]
struct Scope(HashMap<Rc<str>, bool>);

impl Scope {
    /// Adds what a `baen` or `totop` creates.
    fn create(&mut self, stmt: &Stmt) -> Result<()> {
        let (kind, is_constant) = match &stmt.kind {
            StmtKind::Constant(inner) => (&**inner, true),
            kind => (kind, false),
        };
        let names = match kind {
            StmtKind::Let(name, _) => std::slice::from_ref(name),
            StmtKind::LetMany(names, _) => names,
            _ => return Ok(()),
        };
        for name in names {
            let before = self.0.insert(name.clone(), is_constant);
            if before.is_some_and(|was_constant| was_constant || is_constant) {
                return Err(Error::syntax(
                    format!("{name} sudah dibuat di blok ini, padahal nilainya harus tetap"),
                    "Pakai nama lain untuk salah satunya.",
                )
                .at(stmt.line));
            }
        }
        Ok(())
    }

    fn variables<'a>(names: impl IntoIterator<Item = &'a Rc<str>>) -> Self {
        Scope(names.into_iter().map(|n| (n.clone(), false)).collect())
    }
}

struct Checker {
    /// Those around the current statement, innermost last.
    scopes: Vec<Scope>,
}

impl Checker {
    fn block(&mut self, scope: Scope, stmts: &mut [Stmt]) -> Result<()> {
        self.scopes.push(scope);
        for stmt in stmts {
            let scope = self.scopes.last_mut().expect("pushed above");
            scope.create(stmt)?;
            self.stmt(stmt)?;
        }
        self.scopes.pop();
        Ok(())
    }

    /// A statement whose own names are known already.
    fn stmt(&mut self, stmt: &mut Stmt) -> Result<()> {
        let mut blocks = |stmts: &mut [Stmt]| self.block(Scope::default(), stmts);
        match &mut stmt.kind {
            StmtKind::Constant(inner) => {
                let inner = std::mem::replace(&mut **inner, StmtKind::Break);
                stmt.kind = inner;
            }
            StmtKind::Assign(name, _) | StmtKind::Update(name, ..) => {
                let mut scopes = self.scopes.iter().rev();
                if scopes.find_map(|s| s.0.get(name)) == Some(&true) {
                    return Err(Error::syntax(
                        format!("{name} dibuat dengan totop, jadi nilainya tidak bisa diganti"),
                        format!("Jika nilainya perlu berubah, buat dengan baen {name}."),
                    )
                    .at(stmt.line));
                }
            }
            StmtKind::Block(body) | StmtKind::While { body, .. } => blocks(body)?,
            StmtKind::If {
                branches,
                otherwise,
            } => {
                for (_, body) in branches {
                    blocks(body)?;
                }
                blocks(otherwise)?;
            }
            StmtKind::For { names, body, .. } => self.block(Scope::variables(&*names), body)?,
            StmtKind::Try {
                body,
                error,
                rescue,
            } => {
                blocks(body)?;
                self.block(Scope::variables([&*error]), rescue)?;
            }
            StmtKind::Function(f) => {
                let f = Rc::get_mut(f).expect("nothing else refers to it yet");
                self.block(Scope::variables(&f.params), &mut f.body)?;
            }
            _ => {}
        }
        Ok(())
    }
}
