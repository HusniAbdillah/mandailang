//! Reference interpreter that walks the syntax tree directly.
//!
//! It favours clarity over speed. The tests run every program through both
//! this and the virtual machine and require identical behaviour, and the
//! benchmark uses it as the baseline.

use std::collections::HashMap;
use std::rc::Rc;

use super::compiler::internal;
use crate::MAX_CALL_DEPTH;
use crate::diagnostics::{Error, Result, suggest};
use crate::runtime::{Builtin, Shape, Target, Value, World, collection, ops, sequence};
use crate::syntax::{
    Expr, ExprKind, Function, LogicalOp, Program, Range, Sequence, Sources, Stmt, StmtKind,
    declared_names, parse_internal,
};

/// What the interpreter needs from its surroundings.
pub trait Host {
    fn write(&mut self, text: &str);
    /// `None` means there is no more input.
    fn read_line(&mut self) -> Option<String>;
}

type Scope = HashMap<Rc<str>, Value>;

#[derive(Clone)]
enum Definition {
    /// Index into [`Interpreter::table`].
    Code(u32),
    Shape(Rc<Shape>),
}

struct Code {
    function: Rc<Function>,
    /// For an unnamed function: the outer variables it takes along.
    captured: Vec<Rc<str>>,
}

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
    definitions: HashMap<Rc<str>, Definition>,
    /// Every function so far, those of the prelude first.
    table: Vec<Code>,
    declared: Vec<Rc<str>>,
    depth: usize,
    /// Calls nest on the native stack here, so the tests lower this from
    /// [`MAX_CALL_DEPTH`], in both engines alike.
    pub max_depth: usize,
    pub world: World,
    pub sources: Sources,
}

impl<'h> Interpreter<'h> {
    pub fn new(host: &'h mut dyn Host, seed: u64) -> Self {
        let mut table = Vec::new();
        for s in parse_internal(include_str!("prelude.mdlg")) {
            if let StmtKind::Function(function) = s.kind {
                let captured = Vec::new();
                table.push(Code { function, captured });
            }
        }
        Interpreter {
            host,
            globals: Scope::new(),
            scopes: Vec::new(),
            definitions: HashMap::new(),
            table,
            declared: Vec::new(),
            depth: 0,
            max_depth: MAX_CALL_DEPTH,
            world: World::new(seed),
            sources: Sources::default(),
        }
    }

    pub fn run(&mut self, program: &Program) -> Result<()> {
        declared_names(program, &mut self.declared);
        for s in program {
            match &s.kind {
                StmtKind::Function(f) => {
                    let code = self.register(f, Vec::new);
                    self.definitions
                        .insert(f.name.clone(), Definition::Code(code));
                }
                StmtKind::Shape(shape) => {
                    let definition = Definition::Shape(shape.clone());
                    self.definitions.insert(shape.name.clone(), definition);
                }
                _ => {}
            }
        }
        let result = self.stmts(program);
        result.map(|_| ()).map_err(|e| self.sources.place(e))
    }

    /// The number of a function, which stays the same however often its
    /// definition is reached.
    fn register(&mut self, f: &Rc<Function>, captured: impl FnOnce() -> Vec<Rc<str>>) -> u32 {
        let known = self.table.iter().position(|c| Rc::ptr_eq(&c.function, f));
        known.unwrap_or_else(|| {
            self.table.push(Code {
                function: f.clone(),
                captured: captured(),
            });
            self.table.len() - 1
        }) as u32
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

    fn local(&self, name: &str) -> Option<&Value> {
        self.scopes.iter().rev().find_map(|scope| scope.get(name))
    }

    /// The function called `name` as a value.
    fn function_value(&self, name: &Rc<str>) -> Option<Value> {
        let target = match self.definitions.get(name) {
            Some(Definition::Code(code)) => Target::Slot(*code),
            Some(Definition::Shape(shape)) => Target::Constructor(shape.clone()),
            None => Target::Builtin(Builtin::from_name(name)?),
        };
        Some(Value::function(name.clone(), target, Vec::new()))
    }

    fn undefined_variable(&self, name: &Rc<str>) -> Error {
        if self.function_value(name).is_some() {
            return ops::not_a_variable(name);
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
            StmtKind::AssignField {
                target,
                name,
                op,
                value,
            } => {
                let target = self.expr(target)?;
                let value = self.expr(value)?;
                match op {
                    Some(op) => collection::update_field(&target, name, *op, &value),
                    None => collection::set_field(&target, name, value),
                }
                .map_err(|e| e.at(stmt.line))?;
            }
            StmtKind::Block(stmts) => return self.block(stmts),
            StmtKind::Print(value) => {
                let v = self.expr(value)?;
                self.host.write(&format!("{v}\n"));
            }
            StmtKind::Write(value) => {
                let v = self.expr(value)?;
                self.host.write(&v.to_string());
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
            StmtKind::While {
                cond,
                body,
                runs_first,
            } => {
                let mut runs_first = *runs_first;
                while std::mem::take(&mut runs_first) || self.condition(cond)? {
                    match self.block(body)? {
                        Flow::Next | Flow::Continue => {}
                        Flow::Break => break,
                        flow @ Flow::Return(_) => return Ok(flow),
                    }
                }
            }
            StmtKind::For {
                names,
                sequence,
                body,
            } => return self.for_loop(names, sequence, body, stmt.line),
            StmtKind::Break => return Ok(Flow::Break),
            StmtKind::Continue => return Ok(Flow::Continue),
            StmtKind::Try {
                body,
                error,
                rescue,
            } => {
                return self.block(body).or_else(|e| {
                    let e = Value::error(&self.sources.place(e));
                    self.block_with(Scope::from([(error.clone(), e)]), rescue)
                });
            }
            StmtKind::Default(name, value) => {
                if matches!(self.lookup(name), Some(Value::Nothing)) {
                    let v = self.expr(value)?;
                    *self.lookup(name).expect("it is a parameter") = v;
                }
            }
            StmtKind::Function(_) | StmtKind::Shape(_) => {}
            StmtKind::Use(_) | StmtKind::Constant(_) => {
                unreachable!("the linker replaces these")
            }
            StmtKind::Yield(value) => return Ok(Flow::Return(self.expr_or_call(value)?)),
            StmtKind::Return(value) => return Ok(Flow::Return(self.expr(value)?)),
            StmtKind::Call(call) => {
                self.call(call)?;
            }
            StmtKind::Show(value) => {
                let v = self.expr_or_call(value)?;
                if !matches!(v, Value::Nothing) {
                    self.host.write(&format!("{v}\n"));
                }
            }
        }
        Ok(Flow::Next)
    }

    fn for_loop(
        &mut self,
        names: &[Rc<str>],
        sequence: &Sequence,
        body: &[Stmt],
        line: u32,
    ) -> Result<Flow> {
        let at = |e: Error| e.at(line);
        let round = |tree: &mut Self, item: Value| {
            let scope: Scope = match names {
                [name] => Scope::from([(name.clone(), item)]),
                _ => {
                    let items = sequence::unpack(&item, names.len()).map_err(at)?;
                    names.iter().cloned().zip(items).collect()
                }
            };
            tree.block_with(scope, body)
        };
        match sequence {
            Sequence::Items(items) => {
                let mut items = self.expr(items)?;
                let mut cursor = 0;
                let pairs = names.len() > 1;
                while let Some(item) =
                    sequence::next_item(&mut items, &mut cursor, pairs).map_err(at)?
                {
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

    /// Evaluates an expression. If it is a call, it need not return a value.
    fn expr_or_call(&mut self, expr: &Expr) -> Result<Value> {
        if expr.callee().is_some() {
            self.call(expr)
        } else {
            self.expr(expr)
        }
    }

    fn call(&mut self, call: &Expr) -> Result<Value> {
        let result = match &call.kind {
            ExprKind::Call(name, args) => {
                let variable = self.lookup(name).cloned();
                let args = self.exprs(args)?;
                self.call_name(name, variable, args, call.line)
            }
            ExprKind::CallValue(callee, args) => {
                let callee = self.expr(callee)?;
                let args = self.exprs(args)?;
                self.call_value(&callee, args)
            }
            _ => unreachable!("the parser only builds call statements from calls"),
        };
        // Errors from inside the function already carry their own line.
        result.map_err(|e| if e.line == 0 { e.at(call.line) } else { e })
    }

    /// A variable that holds a function goes before a function of that name.
    fn call_name(
        &mut self,
        name: &Rc<str>,
        variable: Option<Value>,
        args: Vec<Value>,
        line: u32,
    ) -> Result<Value> {
        if let Some(callee @ Value::Function(_)) = &variable {
            return self.call_value(callee, args);
        }
        match self.definitions.get(name).cloned() {
            Some(Definition::Code(code)) => return self.call_code(code, args, &[]),
            Some(Definition::Shape(shape)) => return collection::construct(&shape, args),
            None => {}
        }
        let builtin = match line {
            // Only the prelude has no lines.
            0 => Builtin::internal(name).or_else(|| Builtin::from_name(name)),
            _ => Builtin::from_name(name),
        };
        if let Some(builtin) = builtin {
            return self.call_builtin(builtin, args);
        }
        match variable {
            Some(value) => Err(ops::not_callable(&value)),
            None => Err(self.undefined(name)),
        }
    }

    fn call_value(&mut self, callee: &Value, args: Vec<Value>) -> Result<Value> {
        let Value::Function(callee) = callee else {
            return Err(ops::not_callable(callee));
        };
        match &callee.target {
            Target::Slot(code) => self.call_code(*code, args, &callee.captured),
            Target::Builtin(builtin) => self.call_builtin(*builtin, args),
            Target::Constructor(shape) => collection::construct(shape, args),
        }
    }

    fn call_builtin(&mut self, builtin: Builtin, args: Vec<Value>) -> Result<Value> {
        match internal(builtin, args.len()) {
            Some(code) => self.call_code(code, args, &[]),
            None => builtin.call(&args, &mut self.world),
        }
    }

    fn call_code(&mut self, code: u32, mut args: Vec<Value>, captured: &[Value]) -> Result<Value> {
        let code = &self.table[code as usize];
        let f = code.function.clone();
        if args.len() < f.required || args.len() > f.params.len() {
            let (fewest, most) = (f.required, f.params.len());
            return Err(Error::arity(&f.name, fewest, most, args.len()));
        }
        // The function gives these their values itself.
        args.resize(f.params.len(), Value::Nothing);
        if self.depth >= self.max_depth {
            return Err(Error::call_depth(&f.name));
        }
        self.depth += 1;
        let params = f.params.iter().cloned().zip(args);
        let captured = code.captured.iter().cloned().zip(captured.iter().cloned());
        let locals = params.chain(captured).collect();
        let caller = std::mem::replace(&mut self.scopes, vec![locals]);
        let flow = self.stmts(&f.body);
        self.scopes = caller;
        self.depth -= 1;
        Ok(match flow? {
            Flow::Return(v) => v,
            _ => Value::Nothing,
        })
    }

    fn exprs(&mut self, exprs: &[Expr]) -> Result<Vec<Value>> {
        exprs.iter().map(|e| self.expr(e)).collect()
    }

    fn expr(&mut self, expr: &Expr) -> Result<Value> {
        let at = |e: Error| e.at(expr.line);
        Ok(match &expr.kind {
            ExprKind::Literal(v) => v.clone(),
            ExprKind::Name(name) => match self.lookup(name) {
                Some(v) => v.clone(),
                None => match self.function_value(name) {
                    Some(function) => function,
                    None => return Err(at(self.undefined(name))),
                },
            },
            ExprKind::List(items) => Value::list(self.exprs(items)?),
            ExprKind::Map(entries) => {
                let mut pairs = Vec::new();
                for (key, value) in entries {
                    pairs.push((self.expr(key)?, self.expr(value)?));
                }
                let pairs = pairs
                    .into_iter()
                    .map(|(key, value)| Ok((collection::key(&key)?, value)));
                Value::map(pairs.collect::<Result<_>>().map_err(at)?)
            }
            ExprKind::Set(items) => {
                let items = self.exprs(items)?;
                let keys: Result<_> = items.iter().map(collection::key).collect();
                Value::set(keys.map_err(at)?)
            }
            ExprKind::Template(parts) => {
                let parts = self.exprs(parts)?;
                ops::concat(&parts).map_err(at)?
            }
            ExprKind::Field(target, name) => {
                let target = self.expr(target)?;
                collection::get_field(&target, name).map_err(at)?
            }
            ExprKind::Lambda(function) => {
                let taken: Vec<_> = function
                    .outer
                    .iter()
                    .filter_map(|name| Some((name.clone(), self.local(name)?.clone())))
                    .collect();
                let (names, values) = taken.into_iter().unzip();
                let code = self.register(function, || names);
                Value::function(function.name.clone(), Target::Slot(code), values)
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
            ExprKind::Call(..) | ExprKind::CallValue(..) => match self.call(expr)? {
                Value::Nothing => {
                    let name = expr.callee().expect("this is a call");
                    let builtin =
                        Builtin::from_name(name).is_some() && !self.definitions.contains_key(name);
                    return Err(at(ops::missing_value(name, builtin)));
                }
                v => v,
            },
            ExprKind::Choice(choice) => {
                let picked = if self.condition(&choice.cond)? {
                    &choice.value
                } else {
                    &choice.otherwise
                };
                self.expr(picked)?
            }
            ExprKind::Ask(prompt) => {
                let prompt = self.expr(prompt)?;
                self.host.write(&prompt.to_string());
                match self.host.read_line() {
                    Some(line) => Value::text(line),
                    None => return Err(at(Error::input_exhausted())),
                }
            }
            ExprKind::Neg(e) => ops::negate(&self.expr(e)?).map_err(at)?,
            ExprKind::Invert(e) => ops::invert(&self.expr(e)?).map_err(at)?,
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
                    Value::bool(left)
                } else {
                    let right = self.expr(b)?;
                    Value::bool(ops::truthy(&right).map_err(at)?)
                }
            }
        })
    }
}
