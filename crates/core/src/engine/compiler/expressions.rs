//! Expressions and calls.

use super::Compiler;
use crate::engine::bytecode::{
    Access, Definition, Entry, FunctionSlot, Op, Operand, Place, SliceEnd,
};
use crate::runtime::{Builtin, Value};
use crate::syntax::{Expr, ExprKind, Function, LogicalOp};

impl<'a> Compiler<'a> {
    /// What an instruction on this line can read by itself. If the name turns
    /// out to be undefined, that must be reported on the same line.
    pub(super) fn operand(&mut self, expr: &Expr, line: u32) -> Option<Operand> {
        Operand::new(match &expr.kind {
            ExprKind::Literal(value) => Place::Constant(self.constant(value.clone()) as usize),
            ExprKind::Name(name) if expr.line == line => match self.variable(name) {
                // This may be the function itself.
                Place::Global(_) if self.is_function(name) => return None,
                place => place,
            },
            _ => return None,
        })
    }

    /// Emits what `list[index]` needs on the stack. Everything is computed from
    /// left to right, so a global is only left to the instruction if nothing
    /// can change it before that.
    fn access(&mut self, list: &Expr, index: &Expr, line: u32) -> Access {
        let by = self.operand(index, line);
        match (self.operand(list, line), by) {
            (Some(list), Some(index)) => Access::Both(list, index),
            (Some(list), None) if list.local().is_some() => {
                self.expr(index);
                Access::Of(list)
            }
            (_, Some(index)) => {
                self.expr(list);
                Access::By(index)
            }
            (_, None) => {
                self.expr(list);
                self.expr(index);
                Access::Stack
            }
        }
    }

    /// Emits the sides of an operator, except for those that the instruction
    /// can read by itself. A left side is only left out together with the
    /// right one, since it has to be read first.
    pub(super) fn sides(
        &mut self,
        left: &Expr,
        right: &Expr,
        line: u32,
    ) -> (Option<Operand>, Option<Operand>) {
        let b = self.operand(right, line);
        if let (Some(a), Some(b)) = (self.operand(left, line), b) {
            return (Some(a), Some(b));
        }
        self.expr(left);
        if b.is_none() {
            self.expr(right);
        }
        (None, b)
    }

    /// Emits a call without requiring that it returns a value.
    pub(super) fn call(&mut self, call: &Expr) {
        let line = call.line;
        let (name, args) = match &call.kind {
            ExprKind::Call(name, args) => (name, args),
            ExprKind::CallValue(callee, args) => {
                self.expr(callee);
                self.exprs(args);
                self.emit(Op::CallValue(args.len() as u8), line);
                return;
            }
            _ => unreachable!("the parser only builds call statements from calls"),
        };
        let count = args.len() as u8;
        // Only the prelude has no lines.
        if line == 0
            && let Some(builtin) = Builtin::internal(name)
        {
            self.exprs(args);
            self.emit(Op::CallBuiltin(builtin, count), line);
            return;
        }
        let defined = self.image.defined(name).map(|(slot, _)| slot);
        let builtin = Builtin::from_name(name);
        let is_variable = self.local(name).is_some() || self.image.variables.contains(name);
        if is_variable || defined.is_none() && builtin.is_none() {
            let load = match self.local(name) {
                Some(slot) => Op::LoadLocal(slot),
                None => Op::LoadCallee(self.image.global(name)),
            };
            self.emit(load, line);
            self.exprs(args);
            let function = self.image.function(name);
            self.emit(
                Op::CallNamed {
                    function,
                    args: count,
                },
                line,
            );
            return;
        }
        self.exprs(args);
        let function = defined.or_else(|| internal(builtin?, args.len()));
        let op = match (function, builtin) {
            (Some(function), _) => Op::Call {
                function,
                args: count,
            },
            (None, builtin) => Op::CallBuiltin(builtin.expect("one of them exists"), count),
        };
        self.emit(op, line);
    }

    fn exprs(&mut self, exprs: &[Expr]) {
        for e in exprs {
            self.expr(e);
        }
    }

    /// Emits the code of an unnamed function, a jump over it, and what makes
    /// a value of it.
    fn lambda(&mut self, f: &Function, line: u32) {
        let skip = self.emit(Op::Jump(0), line);
        let address = self.here();
        let captured: Vec<_> = f
            .outer
            .iter()
            .filter(|name| self.local(name).is_some())
            .cloned()
            .collect();
        let locals = [f.params.as_slice(), &captured].concat();
        Compiler::new(self.image, locals, 1).stmts(&f.body);
        self.patch(skip);

        let function = self.image.functions.len() as u32;
        self.image.functions.push(FunctionSlot {
            name: f.name.clone(),
            definition: Some(Definition::Code(Entry::new(address, f))),
        });
        for name in &captured {
            let slot = self.local(name).expect("only locals are captured");
            self.emit(Op::LoadLocal(slot), line);
        }
        let captured = captured.len() as u32;
        self.emit(Op::MakeFunction { function, captured }, line);
    }

    pub(super) fn expr(&mut self, expr: &Expr) {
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
                self.exprs(items);
                self.emit(Op::MakeList(items.len() as u32), line);
            }
            ExprKind::Map(entries) => {
                for (key, value) in entries {
                    self.expr(key);
                    self.expr(value);
                }
                self.emit(Op::MakeMap(entries.len() as u32), line);
            }
            ExprKind::Set(items) => {
                self.exprs(items);
                self.emit(Op::MakeSet(items.len() as u32), line);
            }
            ExprKind::Template(parts) => {
                self.exprs(parts);
                self.emit(Op::Concat(parts.len() as u32), line);
            }
            ExprKind::Field(target, name) => {
                self.expr(target);
                let name = self.image.name(name);
                self.emit(Op::GetField(name), line);
            }
            ExprKind::Lambda(function) => self.lambda(function, line),
            ExprKind::Index(list, index) => {
                let access = self.access(list, index, line);
                self.emit(Op::GetIndex(access), line);
            }
            ExprKind::Slice(target, range) => {
                self.expr(target);
                self.expr(&range.start);
                let end = match &range.end {
                    None => SliceEnd::Open,
                    Some(end) => {
                        self.expr(end);
                        if range.inclusive {
                            SliceEnd::Inclusive
                        } else {
                            SliceEnd::Exclusive
                        }
                    }
                };
                self.emit(Op::Slice(end), line);
            }
            ExprKind::Call(..) | ExprKind::CallValue(..) => {
                self.call(expr);
                let name = expr.callee().expect("this is a call");
                let c = self.constant(Value::text(name));
                self.emit(Op::RequireValue(c), line);
            }
            ExprKind::Choice(choice) => {
                let skip = self.condition(&choice.cond);
                self.expr(&choice.value);
                let done = self.emit(Op::Jump(0), line);
                self.patch(skip);
                self.expr(&choice.otherwise);
                self.patch(done);
            }
            ExprKind::Ask(prompt) => {
                self.expr(prompt);
                self.emit(Op::Ask, line);
            }
            ExprKind::Invert(e) => {
                self.expr(e);
                self.emit(Op::Invert, line);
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
                let op = match self.sides(a, b, line) {
                    (Some(a), Some(b)) => Op::BinaryBoth(*op, a, b),
                    (None, Some(b)) => Op::BinaryRight(*op, b),
                    _ => Op::Binary(*op),
                };
                self.emit(op, line);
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

/// The prelude function that does the work of a built-in one, if any. The
/// numbers follow the order in `prelude.mdlg`.
pub fn internal(builtin: Builtin, args: usize) -> Option<u32> {
    if !builtin.takes_function(args) {
        return None;
    }
    match builtin {
        Builtin::Sort => Some(0),
        Builtin::Replace => Some(1),
        Builtin::Filter => Some(2),
        _ => unreachable!("the prelude has a function for each of them"),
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
