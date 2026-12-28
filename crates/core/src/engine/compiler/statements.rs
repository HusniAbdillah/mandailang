//! Statements and the variables of their blocks.

use std::rc::Rc;

use super::Compiler;
use crate::engine::bytecode::{Op, Operand, Place};
use crate::runtime::Value;
use crate::syntax::{BinaryOp, Expr, ExprKind, Stmt, StmtKind};

impl<'a> Compiler<'a> {
    pub(super) fn stmts(&mut self, stmts: &[Stmt]) {
        for s in stmts {
            self.stmt(s);
        }
    }

    pub(super) fn block(&mut self, stmts: &[Stmt], line: u32) {
        self.block_with(&[], stmts, line);
    }

    /// `first` names the values that are on the stack when the block begins.
    pub(super) fn block_with(&mut self, first: &[Rc<str>], stmts: &[Stmt], line: u32) {
        let outer = std::mem::replace(&mut self.block_start, self.locals.len());
        self.locals.extend_from_slice(first);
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

    pub(super) fn stmt(&mut self, stmt: &Stmt) {
        let line = stmt.line;
        match &stmt.kind {
            StmtKind::Let(name, value) => {
                self.expr(value);
                if self.depth == 0 {
                    let slot = self.image.global(name);
                    self.emit(Op::DefineGlobal(slot), line);
                    self.assigned.insert(name.clone());
                } else if let Some(slot) = self.local_in_block(name) {
                    self.emit(Op::StoreLocal(slot), line);
                } else {
                    // The value already sits where the new local belongs.
                    self.locals.push(name.clone());
                }
            }
            StmtKind::LetMany(names, value) => self.let_many(names, value, line),
            StmtKind::Assign(name, value) => {
                if self.assign_in_place(name, value, line) {
                    return;
                }
                self.expr(value);
                let op = match self.local(name) {
                    Some(slot) => Op::StoreLocal(slot),
                    None => Op::StoreGlobal(self.image.global(name)),
                };
                self.emit(op, line);
            }
            StmtKind::Update(name, op, value) => self.update(name, *op, value, line),
            StmtKind::AssignIndex {
                list,
                index,
                op,
                value,
            } => {
                let operands = self.assignment(list, index, value, line);
                self.emit(
                    match (op, operands) {
                        (None, None) => Op::SetIndex,
                        (None, Some((list, index))) => Op::SetIndexBoth(list, index),
                        (Some(op), None) => Op::UpdateIndex(*op),
                        (Some(op), Some((list, index))) => Op::UpdateIndexBoth(*op, list, index),
                    },
                    line,
                );
            }
            StmtKind::AssignField {
                target,
                name,
                op,
                value,
            } => {
                self.expr(target);
                self.expr(value);
                let name = self.image.name(name);
                self.emit(
                    match op {
                        Some(op) => Op::UpdateField(*op, name),
                        None => Op::SetField(name),
                    },
                    line,
                );
            }
            StmtKind::Block(stmts) => self.block(stmts, line),
            StmtKind::Print(value) => {
                self.expr(value);
                self.emit(Op::Print, line);
            }
            StmtKind::Write(value) => {
                self.expr(value);
                self.emit(Op::Write, line);
            }
            StmtKind::If {
                branches,
                otherwise,
            } => {
                let mut done = Vec::new();
                for (i, (cond, body)) in branches.iter().enumerate() {
                    let skip = self.condition(cond);
                    self.block(body, line);
                    if i + 1 < branches.len() || !otherwise.is_empty() {
                        done.push(self.emit(Op::Jump(0), line));
                    }
                    self.patch(skip);
                }
                self.block(otherwise, line);
                for jump in done {
                    self.patch(jump);
                }
            }
            StmtKind::While {
                cond,
                body,
                runs_first,
            } => {
                let first = runs_first.then(|| self.emit(Op::Jump(0), line));
                let start = self.begin_loop();
                let exit = self.condition(cond);
                if let Some(first) = first {
                    self.patch(first);
                }
                let inside = self.here();
                self.block(body, line);
                match self.image.code[exit] {
                    Op::JumpUnlessBoth(op, a, b, _) if exit == start as usize => {
                        self.emit(Op::LoopWhile(op, a, b, inside), cond.line)
                    }
                    _ => self.emit(Op::Loop(start), line),
                };
                self.patch(exit);
                self.end_loop();
            }
            StmtKind::For {
                names,
                sequence,
                body,
            } => self.for_loop(names, sequence, body, line),
            StmtKind::Break => {
                self.drop_loop_locals(line);
                let exit = self.emit(Op::Jump(0), line);
                self.current_loop().exits.push(exit);
            }
            StmtKind::Continue => {
                self.drop_loop_locals(line);
                let start = self.current_loop().start;
                self.emit(Op::Loop(start), line);
            }
            StmtKind::Try {
                body,
                error,
                rescue,
            } => {
                let handler = self.emit(Op::Try(0), line);
                self.tries += 1;
                self.block(body, line);
                self.tries -= 1;
                self.emit(Op::EndTry(1), line);
                let done = self.emit(Op::Jump(0), line);
                self.patch(handler);
                self.block_with(std::slice::from_ref(error), rescue, line);
                self.patch(done);
            }
            // Compiled up front by `compile`.
            StmtKind::Function(_) | StmtKind::Shape(_) => {}
            StmtKind::Use(_) | StmtKind::Constant(_) => {
                unreachable!("the linker replaces these")
            }
            StmtKind::Default(name, value) => {
                let slot = self.local(name).expect("it is a parameter");
                let given = self.emit(Op::JumpIfGiven(slot, 0), line);
                self.expr(value);
                self.emit(Op::StoreLocal(slot), line);
                self.patch(given);
            }
            StmtKind::Return(value) => {
                let operand = self.operand(value, line);
                if operand.is_none() {
                    self.expr(value);
                }
                self.end_tries(self.tries, line);
                self.emit(operand.map_or(Op::Return, Op::ReturnOperand), line);
            }
            StmtKind::Yield(value) => {
                self.expr_or_call(value);
                self.emit(Op::Return, line);
            }
            StmtKind::Call(call) => {
                self.call(call);
                self.emit(Op::Pop(1), line);
            }
            StmtKind::Show(value) => {
                self.expr_or_call(value);
                self.emit(Op::Show, line);
            }
        }
    }

    /// Emits an expression. If it is a call, it need not return a value.
    fn expr_or_call(&mut self, expr: &Expr) {
        if expr.callee().is_some() {
            self.call(expr);
        } else {
            self.expr(expr);
        }
    }

    pub(super) fn end_tries(&mut self, count: u32, line: u32) {
        if count > 0 {
            self.emit(Op::EndTry(count), line);
        }
    }

    /// Emits a condition and the jump taken when it fails; returns the jump.
    pub(super) fn condition(&mut self, cond: &Expr) -> usize {
        let line = cond.line;
        if let ExprKind::Binary(op, left, right) = &cond.kind
            && op.is_comparison()
        {
            return match self.sides(left, right, line) {
                (Some(a), Some(b)) => self.emit(Op::JumpUnlessBoth(*op, a, b, 0), line),
                (None, Some(b)) => self.emit(Op::JumpUnlessRight(*op, b, 0), line),
                _ => self.emit(Op::JumpUnless(*op, 0), line),
            };
        }
        self.expr(cond);
        self.emit(Op::JumpIfFalse(0), line)
    }

    fn let_many(&mut self, names: &[Rc<str>], value: &Expr, line: u32) {
        if self.depth == 0 {
            self.expr(value);
            self.emit(Op::Unpack(names.len() as u32), line);
            for name in names.iter().rev() {
                let slot = self.image.global(name);
                self.emit(Op::DefineGlobal(slot), line);
            }
            self.assigned.extend(names.iter().cloned());
            return;
        }
        // The values can stay where they are computed if every name is new.
        if let ExprKind::List(items) = &value.kind
            && items.len() == names.len()
            && names.iter().all(|n| self.local_in_block(n).is_none())
        {
            let first = self.locals.len();
            for item in items {
                self.expr(item);
                self.locals.push("".into());
            }
            self.locals.truncate(first);
            self.locals.extend_from_slice(names);
            return;
        }
        // Reserve room below the value for the names that are new. They stay
        // unnamed until the value, which may use outer variables, is computed.
        let mut reserved = Vec::new();
        for name in names {
            let slot = self.local_in_block(name);
            reserved.push(slot.unwrap_or_else(|| {
                let c = self.constant(Value::Nothing);
                self.emit(Op::Const(c), line);
                self.locals.push("".into());
                self.locals.len() as u32 - 1
            }));
        }
        self.expr(value);
        self.emit(Op::Unpack(names.len() as u32), line);
        for (name, slot) in names.iter().zip(reserved).rev() {
            self.emit(Op::StoreLocal(slot), line);
            self.locals[slot as usize] = name.clone();
        }
    }

    fn update(&mut self, name: &Rc<str>, op: BinaryOp, value: &Expr, line: u32) {
        let target = self.variable(name);
        if let (Some(value), Some(target)) = (self.operand(value, line), Operand::new(target)) {
            self.emit(Op::UpdateBoth(op, target, value), line);
            return;
        }
        self.expr(value);
        let op = match target {
            Place::Global(slot) => Op::UpdateGlobal(op, slot as u32),
            Place::Local(slot) | Place::Constant(slot) => Op::UpdateLocal(op, slot as u32),
        };
        self.emit(op, line);
    }

    /// Compiles `x = x op value` like `x op= value` where that cannot be told
    /// apart. For a global it could: `value` might change it, or fail before
    /// anyone notices that there is no such variable.
    fn assign_in_place(&mut self, name: &Rc<str>, value: &Expr, line: u32) -> bool {
        let ExprKind::Binary(op, left, right) = &value.kind else {
            return false;
        };
        let same_name = matches!(&left.kind, ExprKind::Name(source) if source == name);
        // Errors in the parts must still be reported on their own lines.
        let same_line = left.line == line && value.line == line;
        let certain = self.local(name).is_some()
            || self.assigned.contains(name) && !self.may_run_functions(right);
        let independent =
            certain || matches!(right.kind, ExprKind::Literal(_)) && !self.is_function(name);
        if !(same_name && same_line && independent) {
            return false;
        }
        self.update(name, *op, right, line);
        true
    }
}
