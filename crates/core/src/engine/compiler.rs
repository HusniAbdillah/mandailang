//! Lowers the syntax tree to bytecode. This step cannot fail: unknown names
//! are reported at run time, after everything before them has run.

use std::rc::Rc;

use super::bytecode::{Entry, Image, Op};
use crate::runtime::{Builtin, Value};
use crate::syntax::{BinaryOp, Expr, ExprKind, LogicalOp, Stmt, StmtKind, declared_names};

/// Appends `program` to `image` and returns the address where it starts.
pub fn compile(program: &[Stmt], image: &mut Image) -> u32 {
    let functions: Vec<_> = program
        .iter()
        .filter_map(|s| match &s.kind {
            StmtKind::Function(f) => Some(f),
            _ => None,
        })
        .collect();

    // Register every function first so calls may precede definitions.
    for f in &functions {
        let slot = image.function(&f.name) as usize;
        image.functions[slot].entry = Some(Entry {
            address: 0,
            params: f.params.len() as u32,
        });
    }
    declared_names(program, &mut image.declared);

    for f in &functions {
        let address = image.code.len() as u32;
        let slot = image.function(&f.name) as usize;
        if let Some(entry) = &mut image.functions[slot].entry {
            entry.address = address;
        }
        let mut compiler = Compiler::new(image, f.params.clone(), 1);
        compiler.stmts(&f.body);
        compiler.emit(Op::ReturnNothing, f.line);
    }

    let start = image.code.len() as u32;
    let mut compiler = Compiler::new(image, Vec::new(), 0);
    compiler.stmts(program);
    let last = program.last().map_or(1, |s| s.line);
    compiler.emit(Op::Halt, last);
    start
}

struct Compiler<'a> {
    image: &'a mut Image,
    /// Names of the live locals; the index is the stack slot.
    locals: Vec<Rc<str>>,
    /// First local of the innermost block.
    block_start: usize,
    /// 0 at the top level, where `baen` creates globals.
    depth: usize,
}

impl<'a> Compiler<'a> {
    fn new(image: &'a mut Image, locals: Vec<Rc<str>>, depth: usize) -> Self {
        Compiler {
            image,
            locals,
            block_start: 0,
            depth,
        }
    }

    fn emit(&mut self, op: Op, line: u32) -> usize {
        self.image.code.push(op);
        self.image.lines.push(line);
        self.image.code.len() - 1
    }

    fn here(&self) -> u32 {
        self.image.code.len() as u32
    }

    /// Points a previously emitted forward jump at the next instruction.
    fn patch(&mut self, at: usize) {
        let here = self.here();
        match &mut self.image.code[at] {
            Op::Jump(t)
            | Op::JumpIfFalse(t)
            | Op::JumpUnless(_, t)
            | Op::JumpUnlessConst(_, _, t)
            | Op::JumpUnlessLocal(_, _, t)
            | Op::AndThen(t)
            | Op::OrElse(t) => *t = here,
            op => unreachable!("cannot patch {op:?}"),
        }
    }

    fn constant(&mut self, value: Value) -> u32 {
        self.image.constants.push(value);
        self.image.constants.len() as u32 - 1
    }

    fn local(&self, name: &Rc<str>) -> Option<u32> {
        self.locals
            .iter()
            .rposition(|n| n == name)
            .map(|i| i as u32)
    }

    fn stmts(&mut self, stmts: &[Stmt]) {
        for s in stmts {
            self.stmt(s);
        }
    }

    fn block(&mut self, stmts: &[Stmt], line: u32) {
        let outer = std::mem::replace(&mut self.block_start, self.locals.len());
        self.depth += 1;
        self.stmts(stmts);
        self.depth -= 1;
        let created = self.locals.len() - self.block_start;
        if created > 0 {
            self.emit(Op::Pop(created as u32), line);
            self.locals.truncate(self.block_start);
        }
        self.block_start = outer;
    }

    fn stmt(&mut self, stmt: &Stmt) {
        let line = stmt.line;
        match &stmt.kind {
            StmtKind::Let(name, value) => {
                self.expr(value);
                if self.depth == 0 {
                    let slot = self.image.global(name);
                    self.emit(Op::DefineGlobal(slot), line);
                } else if let Some(slot) = self.local(name)
                    && slot as usize >= self.block_start
                {
                    self.emit(Op::StoreLocal(slot), line);
                } else {
                    // The value already sits where the new local belongs.
                    self.locals.push(name.clone());
                }
            }
            StmtKind::Assign(name, value) => {
                if self.update(name, value, line) {
                    return;
                }
                self.expr(value);
                let op = match self.local(name) {
                    Some(slot) => Op::StoreLocal(slot),
                    None => Op::StoreGlobal(self.image.global(name)),
                };
                self.emit(op, line);
            }
            StmtKind::AssignIndex { list, index, value } => {
                self.expr(list);
                self.expr(index);
                self.expr(value);
                self.emit(Op::SetIndex, line);
            }
            StmtKind::Print(value) => {
                self.expr(value);
                self.emit(Op::Print, line);
            }
            StmtKind::If {
                cond,
                then,
                otherwise,
            } => {
                let skip = self.condition(cond);
                self.block(then, line);
                if otherwise.is_empty() {
                    self.patch(skip);
                } else {
                    let done = self.emit(Op::Jump(0), line);
                    self.patch(skip);
                    self.block(otherwise, line);
                    self.patch(done);
                }
            }
            StmtKind::While { cond, body } => {
                let start = self.here();
                let exit = self.condition(cond);
                self.block(body, line);
                self.emit(Op::Loop(start), line);
                self.patch(exit);
            }
            // Compiled up front by `compile`.
            StmtKind::Function(_) => {}
            StmtKind::Return(value) => {
                self.expr(value);
                self.emit(Op::Return, line);
            }
            StmtKind::Call(call) => {
                self.call(call);
                self.emit(Op::Pop(1), line);
            }
            StmtKind::Show(value) => {
                if matches!(value.kind, ExprKind::Call(..)) {
                    self.call(value);
                } else {
                    self.expr(value);
                }
                self.emit(Op::Show, line);
            }
        }
    }

    /// Emits a condition and the jump taken when it fails; returns the jump.
    fn condition(&mut self, cond: &Expr) -> usize {
        self.expr(cond);
        if let ExprKind::Binary(op, ..) = cond.kind
            && op.is_comparison()
            && let Some(last) = self.image.code.last_mut()
        {
            *last = match *last {
                Op::BinaryConst(op, c) => Op::JumpUnlessConst(op, c, 0),
                Op::BinaryLocal(op, slot) => Op::JumpUnlessLocal(op, slot, 0),
                _ => Op::JumpUnless(op, 0),
            };
            return self.image.code.len() - 1;
        }
        self.emit(Op::JumpIfFalse(0), cond.line)
    }

    /// Emits `x = x op constant` as one instruction if `value` has that form.
    fn update(&mut self, name: &Rc<str>, value: &Expr, line: u32) -> bool {
        let ExprKind::Binary(op, left, right) = &value.kind else {
            return false;
        };
        let (ExprKind::Name(source), ExprKind::Literal(constant)) = (&left.kind, &right.kind)
        else {
            return false;
        };
        // Errors in the parts must still be reported on their own lines.
        if source != name || left.line != line || value.line != line {
            return false;
        }
        let c = self.constant(constant.clone());
        let op = match self.local(name) {
            Some(slot) => Op::UpdateLocal(*op, slot, c),
            None => Op::UpdateGlobal(*op, self.image.global(name), c),
        };
        self.emit(op, line);
        true
    }

    /// Emits a binary operation whose left side is already on the stack.
    fn binary(&mut self, op: BinaryOp, right: &Expr, line: u32) {
        let fused = match &right.kind {
            ExprKind::Literal(value) => Op::BinaryConst(op, self.constant(value.clone())),
            ExprKind::Name(name) => match self.local(name) {
                Some(slot) => Op::BinaryLocal(op, slot),
                None => return self.plain_binary(op, right, line),
            },
            _ => return self.plain_binary(op, right, line),
        };
        self.emit(fused, line);
    }

    fn plain_binary(&mut self, op: BinaryOp, right: &Expr, line: u32) {
        self.expr(right);
        self.emit(Op::Binary(op), line);
    }

    /// Emits a call without requiring that it returns a value.
    fn call(&mut self, call: &Expr) {
        let ExprKind::Call(name, args) = &call.kind else {
            unreachable!("the parser only builds call statements from calls");
        };
        for a in args {
            self.expr(a);
        }
        let count = args.len() as u8;
        let op = match Builtin::from_name(name) {
            Some(b) if !self.image.has_function(name) => Op::CallBuiltin(b, count),
            _ => Op::Call {
                function: self.image.function(name),
                args: count,
            },
        };
        self.emit(op, call.line);
    }

    fn expr(&mut self, expr: &Expr) {
        let line = expr.line;
        match &expr.kind {
            ExprKind::Literal(value) => {
                let c = self.constant(value.clone());
                self.emit(Op::Const(c), line);
            }
            ExprKind::Name(name) => {
                let op = match self.local(name) {
                    Some(slot) => Op::LoadLocal(slot),
                    None => Op::LoadGlobal(self.image.global(name)),
                };
                self.emit(op, line);
            }
            ExprKind::List(items) => {
                for i in items {
                    self.expr(i);
                }
                self.emit(Op::MakeList(items.len() as u32), line);
            }
            ExprKind::Index(list, index) => {
                self.expr(list);
                self.expr(index);
                self.emit(Op::GetIndex, line);
            }
            ExprKind::Call(name, _) => {
                self.call(expr);
                let c = self.constant(Value::text(&**name));
                self.emit(Op::RequireValue(c), line);
            }
            ExprKind::Ask(prompt) => {
                let c = self.constant(Value::Text(prompt.clone()));
                self.emit(Op::Ask(c), line);
            }
            ExprKind::Neg(e) => {
                self.expr(e);
                self.emit(Op::Neg, line);
            }
            ExprKind::Not(e) => {
                self.expr(e);
                self.emit(Op::Not, line);
            }
            ExprKind::Binary(op, a, b) => {
                self.expr(a);
                self.binary(*op, b, line);
            }
            ExprKind::Logical(op, a, b) => {
                self.expr(a);
                let skip = self.emit(
                    match op {
                        LogicalOp::And => Op::AndThen(0),
                        LogicalOp::Or => Op::OrElse(0),
                    },
                    line,
                );
                self.expr(b);
                if !always_bool(b) {
                    self.emit(Op::AssertBool, line);
                }
                self.patch(skip);
            }
        }
    }
}

/// Whether an expression can only produce a boolean, or fail trying.
fn always_bool(expr: &Expr) -> bool {
    match &expr.kind {
        ExprKind::Literal(value) => matches!(value, Value::Bool(_)),
        ExprKind::Binary(op, ..) => op.is_comparison(),
        ExprKind::Not(_) | ExprKind::Logical(..) => true,
        _ => false,
    }
}
