//! Reference interpreter that walks the syntax tree directly.
//!
//! It favours clarity over speed. The tests run every program through both
//! this and the virtual machine and require identical behaviour, and the
//! benchmark uses it as the baseline.

use std::collections::HashMap;
use std::rc::Rc;

use crate::MAX_CALL_DEPTH;
use crate::diagnostics::{Error, Result, suggest};
use crate::runtime::{BUILTINS, Builtin, Rng, Value, ops, sequence};
use crate::syntax::{
    Expr, ExprKind, Function, LogicalOp, Program, Range, Sequence, Stmt, StmtKind, declared_names,
};

/// What the interpreter needs from its surroundings.
pub trait Host {
    fn write(&mut self, text: &str);
    /// `None` means there is no more input.
    fn read_line(&mut self) -> Option<String>;
}

type Scope = HashMap<Rc<str>, Value>;

enum Flow {
    Next,
    Break,
    Continue,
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
    /// Calls nest on the native stack here, so the tests lower this from
    /// [`MAX_CALL_DEPTH`], in both engines alike.
    pub max_depth: usize,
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
            max_depth: MAX_CALL_DEPTH,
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
            match self.stmt(s)? {
                Flow::Next => {}
                flow => return Ok(flow),
            }
        }
        Ok(Flow::Next)
    }

    fn block(&mut self, stmts: &[Stmt]) -> Result<Flow> {
        self.block_with(Scope::new(), stmts)
    }

    fn block_with(&mut self, scope: Scope, stmts: &[Stmt]) -> Result<Flow> {
        self.scopes.push(scope);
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
            StmtKind::LetMany(names, value) => {
                let list = self.expr(value)?;
                let items = sequence::unpack(&list, names.len()).map_err(|e| e.at(stmt.line))?;
                let scope = self.scopes.last_mut().unwrap_or(&mut self.globals);
                scope.extend(names.iter().cloned().zip(items));
            }
            StmtKind::Update(name, op, value) => {
                let right = self.expr(value)?;
                let Some(slot) = self.lookup(name) else {
                    return Err(self.undefined_variable(name).at(stmt.line));
                };
                ops::update(slot, *op, &right).map_err(|e| e.at(stmt.line))?;
            }
            StmtKind::Assign(name, value) => {
                let v = self.expr(value)?;
                match self.lookup(name) {
                    Some(slot) => *slot = v,
                    None => return Err(self.undefined_variable(name).at(stmt.line)),
                }
            }
            StmtKind::AssignIndex {
                list,
                index,
                op,
                value,
            } => {
                let list = self.expr(list)?;
                let index = self.expr(index)?;
                let value = self.expr(value)?;
                match op {
                    Some(op) => sequence::update(&list, &index, *op, &value),
                    None => sequence::set(&list, &index, value),
                }
                .map_err(|e| e.at(stmt.line))?;
            }
            StmtKind::Print(value) => {
                let v = self.expr(value)?;
                self.host.write(&format!("{v}\n"));
            }
            StmtKind::If {
                branches,
                otherwise,
            } => {
                for (cond, body) in branches {
                    if self.condition(cond)? {
                        return self.block(body);
                    }
                }
                return self.block(otherwise);
            }
            StmtKind::While { cond, body } => {
                while self.condition(cond)? {
                    match self.block(body)? {
                        Flow::Next | Flow::Continue => {}
                        Flow::Break => break,
                        flow @ Flow::Return(_) => return Ok(flow),
                    }
                }
            }
            StmtKind::For {
                name,
                sequence,
                body,
            } => return self.for_loop(name, sequence, body, stmt.line),
            StmtKind::Break => return Ok(Flow::Break),
            StmtKind::Continue => return Ok(Flow::Continue),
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

    fn for_loop(
        &mut self,
        name: &Rc<str>,
        sequence: &Sequence,
        body: &[Stmt],
        line: u32,
    ) -> Result<Flow> {
        let at = |e: Error| e.at(line);
        let round = |tree: &mut Self, item: Value| {
            tree.block_with(Scope::from([(name.clone(), item)]), body)
        };
        match sequence {
            Sequence::Items(items) => {
                let items = self.expr(items)?;
                let mut cursor = 0;
                while let Some(item) = sequence::next_item(&items, &mut cursor).map_err(at)? {
                    match round(self, item)? {
                        Flow::Next | Flow::Continue => {}
                        Flow::Break => break,
                        flow @ Flow::Return(_) => return Ok(flow),
                    }
                }
            }
            Sequence::Range(Range {
                start,
                end,
                inclusive,
            }) => {
                let start = self.expr(start)?;
                let end = self.expr(end.as_ref().expect("the parser requires an end here"))?;
                let (first, count) = sequence::range(&start, &end, *inclusive).map_err(at)?;
                for step in 0..count {
                    match round(self, Value::Int(first + step))? {
                        Flow::Next | Flow::Continue => {}
                        Flow::Break => break,
                        flow @ Flow::Return(_) => return Ok(flow),
                    }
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
        if self.depth >= self.max_depth {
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
            _ => Value::Nothing,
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
                sequence::get(&list, &index).map_err(at)?
            }
            ExprKind::Slice(target, range) => {
                let target = self.expr(target)?;
                let start = self.expr(&range.start)?;
                let end = range.end.as_ref().map(|e| self.expr(e)).transpose()?;
                sequence::slice(&target, &start, end.as_ref(), range.inclusive).map_err(at)?
            }
            ExprKind::Call(name, _) => match self.call(expr)? {
                Value::Nothing => {
                    let builtin = !self.functions.contains_key(name);
                    return Err(at(ops::missing_value(name, builtin)));
                }
                v => v,
            },
            ExprKind::Ask(prompt) => {
                self.host.write(prompt.as_str());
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
