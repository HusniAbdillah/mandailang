//! Reference interpreter that walks the syntax tree directly.
//!
//! It favours clarity over speed. The tests run every program through both
//! this and the virtual machine and require identical behaviour, and the
//! benchmark uses it as the baseline.

use std::collections::HashMap;
use std::rc::Rc;

use crate::MAX_CALL_DEPTH;
use crate::diagnostics::{Error, Result, suggest};
use crate::runtime::{BUILTINS, Builtin, Rng, Value, ops};
use crate::syntax::{Expr, ExprKind, Function, LogicalOp, Program, Stmt, StmtKind, declared_names};

/// What the interpreter needs from its surroundings.
pub trait Host {
    fn write(&mut self, text: &str);
    /// `None` means there is no more input.
    fn read_line(&mut self) -> Option<String>;
}

type Scope = HashMap<Rc<str>, Value>;

enum Flow {
    Next,
    Return(Value),
}

pub struct Interpreter<'h> {
    host: &'h mut dyn Host,
    globals: Scope,
    /// Block scopes of the running function, innermost last.
    scopes: Vec<Scope>,
    functions: HashMap<Rc<str>, Rc<Function>>,
    declared: Vec<Rc<str>>,
    depth: usize,
    rng: Rng,
}

impl<'h> Interpreter<'h> {
    pub fn new(host: &'h mut dyn Host, seed: u64) -> Self {
        Interpreter {
            host,
            globals: Scope::new(),
            scopes: Vec::new(),
            functions: HashMap::new(),
            declared: Vec::new(),
            depth: 0,
            rng: Rng::new(seed),
        }
    }

    pub fn run(&mut self, program: &Program) -> Result<()> {
        declared_names(program, &mut self.declared);
        for s in program {
            if let StmtKind::Function(f) = &s.kind {
                self.functions.insert(f.name.clone(), f.clone());
            }
        }
        self.stmts(program).map(|_| ())
    }

    fn stmts(&mut self, stmts: &[Stmt]) -> Result<Flow> {
        for s in stmts {
            if let Flow::Return(v) = self.stmt(s)? {
                return Ok(Flow::Return(v));
            }
        }
        Ok(Flow::Next)
    }

    fn block(&mut self, stmts: &[Stmt]) -> Result<Flow> {
        self.scopes.push(Scope::new());
        let flow = self.stmts(stmts);
        self.scopes.pop();
        flow
    }

    fn lookup(&mut self, name: &str) -> Option<&mut Value> {
        for scope in self.scopes.iter_mut().rev() {
            if let Some(v) = scope.get_mut(name) {
                return Some(v);
            }
        }
        self.globals.get_mut(name)
    }

    fn undefined_variable(&self, name: &str) -> Error {
        if self.functions.contains_key(name) || BUILTINS.iter().any(|(n, ..)| *n == name) {
            return Error::undefined_name(
                name,
                format!("{name} adalah fungsi; panggil dengan {name}(...)."),
            );
        }
        self.undefined(name)
    }

    fn undefined(&self, name: &str) -> Error {
        let declared = self.declared.iter().map(|n| &**n);
        Error::undefined_name(name, suggest::for_name(name, declared))
    }

    fn condition(&mut self, cond: &Expr) -> Result<bool> {
        let v = self.expr(cond)?;
        ops::truthy(&v).map_err(|e| e.at(cond.line))
    }

    fn stmt(&mut self, stmt: &Stmt) -> Result<Flow> {
        match &stmt.kind {
            StmtKind::Let(name, value) => {
                let v = self.expr(value)?;
                let scope = self.scopes.last_mut().unwrap_or(&mut self.globals);
                scope.insert(name.clone(), v);
            }
            StmtKind::Assign(name, value) => {
                let v = self.expr(value)?;
                match self.lookup(name) {
                    Some(slot) => *slot = v,
                    None => return Err(self.undefined_variable(name).at(stmt.line)),
                }
            }
            StmtKind::AssignIndex { list, index, value } => {
                let list = self.expr(list)?;
                let index = self.expr(index)?;
                let value = self.expr(value)?;
                ops::set_index(&list, &index, value).map_err(|e| e.at(stmt.line))?;
            }
            StmtKind::Print(value) => {
                let v = self.expr(value)?;
                self.host.write(&format!("{v}\n"));
            }
            StmtKind::If {
                cond,
                then,
                otherwise,
            } => {
                let branch = if self.condition(cond)? {
                    then
                } else {
                    otherwise
                };
                return self.block(branch);
            }
            StmtKind::While { cond, body } => {
                while self.condition(cond)? {
                    if let Flow::Return(v) = self.block(body)? {
                        return Ok(Flow::Return(v));
                    }
                }
            }
            StmtKind::Function(_) => {}
            StmtKind::Return(value) => return Ok(Flow::Return(self.expr(value)?)),
            StmtKind::Call(call) => {
                self.call(call)?;
            }
            StmtKind::Show(value) => {
                let v = if matches!(value.kind, ExprKind::Call(..)) {
                    self.call(value)?
                } else {
                    self.expr(value)?
                };
                if !matches!(v, Value::Nothing) {
                    self.host.write(&format!("{v}\n"));
                }
            }
        }
        Ok(Flow::Next)
    }

    fn call(&mut self, call: &Expr) -> Result<Value> {
        let ExprKind::Call(name, args) = &call.kind else {
            unreachable!("the parser only builds call statements from calls");
        };
        let args = args
            .iter()
            .map(|a| self.expr(a))
            .collect::<Result<Vec<_>>>()?;
        self.invoke(name, args).map_err(|e| {
            // Errors from inside the function already carry their own line.
            if e.line == 0 { e.at(call.line) } else { e }
        })
    }

    fn invoke(&mut self, name: &str, args: Vec<Value>) -> Result<Value> {
        let Some(f) = self.functions.get(name).cloned() else {
            return match Builtin::from_name(name) {
                Some(b) => b.call(&args, &mut self.rng),
                None => Err(self.undefined(name)),
            };
        };
        if f.params.len() != args.len() {
            return Err(Error::arity(name, f.params.len(), args.len()));
        }
        if self.depth >= MAX_CALL_DEPTH {
            return Err(Error::call_depth(name));
        }
        self.depth += 1;
        let locals = f.params.iter().cloned().zip(args).collect();
        let caller = std::mem::replace(&mut self.scopes, vec![locals]);
        let flow = self.stmts(&f.body);
        self.scopes = caller;
        self.depth -= 1;
        Ok(match flow? {
            Flow::Return(v) => v,
            Flow::Next => Value::Nothing,
        })
    }

    fn expr(&mut self, expr: &Expr) -> Result<Value> {
        let at = |e: Error| e.at(expr.line);
        Ok(match &expr.kind {
            ExprKind::Literal(v) => v.clone(),
            ExprKind::Name(name) => match self.lookup(name) {
                Some(v) => v.clone(),
                None => return Err(at(self.undefined_variable(name))),
            },
            ExprKind::List(items) => {
                Value::list(items.iter().map(|i| self.expr(i)).collect::<Result<_>>()?)
            }
            ExprKind::Index(list, index) => {
                let list = self.expr(list)?;
                let index = self.expr(index)?;
                ops::get_index(&list, &index).map_err(at)?
            }
            ExprKind::Call(name, _) => match self.call(expr)? {
                Value::Nothing => return Err(at(ops::missing_value(name))),
                v => v,
            },
            ExprKind::Ask(prompt) => {
                self.host.write(prompt);
                match self.host.read_line() {
                    Some(line) => Value::text(line),
                    None => return Err(at(Error::input_exhausted())),
                }
            }
            ExprKind::Neg(e) => ops::negate(&self.expr(e)?).map_err(at)?,
            ExprKind::Not(e) => ops::not(&self.expr(e)?).map_err(at)?,
            ExprKind::Binary(op, a, b) => {
                let a = self.expr(a)?;
                let b = self.expr(b)?;
                ops::binary(*op, &a, &b).map_err(at)?
            }
            ExprKind::Logical(op, a, b) => {
                let left = self.expr(a)?;
                let left = ops::truthy(&left).map_err(at)?;
                if left == (*op == LogicalOp::Or) {
                    Value::Bool(left)
                } else {
                    let right = self.expr(b)?;
                    Value::Bool(ops::truthy(&right).map_err(at)?)
                }
            }
        })
    }
}
