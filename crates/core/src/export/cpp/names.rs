//! Which C++ variable or function a name stands for.

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use super::Writer;
use super::builtins::runner;
use super::spelling::{ident, quoted};
use crate::diagnostics::{Error, Result, suggest};
use crate::runtime::{Builtin, Shape, ops};
use crate::syntax::{Function, Program, StmtKind, declared_names};

/// What the program defines outside of its functions and blocks.
#[derive(Default)]
pub struct Names {
    globals: BTreeSet<Rc<str>>,
    functions: BTreeMap<Rc<str>, Rc<Function>>,
    shapes: BTreeMap<Rc<str>, Rc<Shape>>,
    /// Every name anywhere, for hints about misspelled ones.
    declared: Vec<Rc<str>>,
}

impl Names {
    pub fn new(program: &Program) -> Self {
        let mut names = Names::default();
        declared_names(program, &mut names.declared);
        for stmt in program {
            match &stmt.kind {
                StmtKind::Let(name, _) => names.globals.extend([name.clone()]),
                StmtKind::LetMany(many, _) => names.globals.extend(many.iter().cloned()),
                StmtKind::Function(f) => names.functions.extend([(f.name.clone(), f.clone())]),
                StmtKind::Shape(s) => names.shapes.extend([(s.name.clone(), s.clone())]),
                _ => {}
            }
        }
        names
    }

    pub fn globals(&self) -> impl Iterator<Item = &Rc<str>> {
        self.globals.iter()
    }

    pub fn is_global(&self, name: &str) -> bool {
        self.globals.contains(name)
    }

    pub fn functions(&self) -> Vec<Rc<Function>> {
        self.functions.values().cloned().collect()
    }

    pub fn shapes(&self) -> impl Iterator<Item = &Rc<Shape>> {
        self.shapes.values()
    }

    pub fn function(&self, name: &str) -> Option<&Rc<Function>> {
        self.functions.get(name)
    }

    pub fn is_shape(&self, name: &str) -> bool {
        self.shapes.contains_key(name)
    }

    /// The built-in function `name`, unless the program defines its own.
    pub fn builtin(&self, name: &str) -> Option<Builtin> {
        let is_own = self.functions.contains_key(name) || self.is_shape(name);
        Builtin::from_name(name).filter(|_| !is_own)
    }

    pub fn undefined_hint(&self, name: &str) -> String {
        suggest::for_name(name, self.declared.iter().map(|n| &**n))
    }
}

/// Where a name leads.
pub enum Place {
    Local(String),
    /// Whether it certainly has a value by now.
    Global(String, bool),
    Nowhere,
}

impl Writer {
    /// Gives a new local its C++ name. Blocks can hide a variable while they
    /// still use it, as in `baen x = x + 1`, so every variable gets its own.
    pub fn declare(&mut self, name: &Rc<str>) -> String {
        let ident = ident(name);
        let count = self.body.counts.entry(ident.clone()).or_default();
        *count += 1;
        let unique = match *count {
            1 => format!("v_{ident}"),
            n => format!("v{n}_{ident}"),
        };
        let scope = self.body.scopes.last_mut().expect("locals are in a block");
        scope.insert(name.clone(), unique.clone());
        unique
    }

    pub fn is_local(&self, name: &str) -> bool {
        self.body.scopes.iter().any(|s| s.contains_key(name))
    }

    pub fn place(&mut self, name: &Rc<str>) -> Place {
        if let Some(local) = self.body.scopes.iter().rev().find_map(|s| s.get(name)) {
            return Place::Local(local.clone());
        }
        if !self.names.globals.contains(name) {
            return Place::Nowhere;
        }
        if self.body.is_function {
            self.declarations.shared.insert(name.clone());
        }
        let certain = !self.body.is_function && self.assigned.contains(name);
        Place::Global(format!("g_{}", ident(name)), certain)
    }

    /// The function called `name` as a value.
    pub fn function_value(&mut self, name: &Rc<str>, line: u32) -> Result<Option<String>> {
        if let Some(builtin) = self.names.builtin(name) {
            self.use_builtin(builtin, line)?;
        } else if self.names.function(name).is_none() && !self.names.is_shape(name) {
            return Ok(None);
        }
        self.declarations.values.insert(name.clone());
        Ok(Some(format!("fn_{}", ident(name))))
    }

    /// The function called `name`, for when a variable of that name has no
    /// value or holds no function.
    pub fn other_function(&mut self, name: &Rc<str>) -> Option<String> {
        // A variable may well have the name of a function that C++ lacks.
        self.function_value(name, 0).unwrap_or_default()
    }

    /// Notes that the program uses a built-in function.
    pub fn use_builtin(&mut self, builtin: Builtin, line: u32) -> Result<()> {
        if runner(builtin).is_none() {
            return Err(Error::not_in_cpp(builtin.name()).at(line));
        }
        self.declarations.builtins.insert(builtin.name(), builtin);
        Ok(())
    }

    /// A variable to assign to. The flag tells whether finding it can fail.
    pub fn target(&mut self, name: &Rc<str>, line: u32) -> (String, bool) {
        let is_function = self.names.function(name).is_some()
            || self.names.is_shape(name)
            || self.names.builtin(name).is_some();
        let hint = if is_function {
            ops::not_a_variable(name).hint
        } else {
            self.names.undefined_hint(name)
        };
        match self.place(name) {
            Place::Local(v) | Place::Global(v, true) => (v, false),
            Place::Global(v, false) => (known(&v, name, &hint, line), true),
            Place::Nowhere => (known("missing", name, &hint, line), true),
        }
    }
}

/// A global that must have a value by now.
pub fn known(global: &str, name: &str, hint: &str, line: u32) -> String {
    let (name, hint) = (quoted(name), quoted(hint));
    format!("known({global}, {name}, {hint}, {line})")
}
