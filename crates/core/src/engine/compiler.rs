//! Lowers the syntax tree to bytecode. This step cannot fail: unknown names
//! are reported at run time, after everything before them has run.

use std::rc::Rc;

use super::bytecode::{Entry, Image, Op, SliceEnd};
use crate::runtime::{Builtin, Value};
use crate::syntax::{
    BinaryOp, Expr, ExprKind, LogicalOp, Range, Sequence, Stmt, StmtKind, declared_names,
};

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

/// A loop whose body is being compiled.
struct Loop {
    /// Where the next round begins.
    start: u32,
    /// How many locals stay alive between rounds.
    locals: usize,
    /// Jumps that leave the loop, still without a target.
    exits: Vec<usize>,
}

struct Compiler<'a> {
    image: &'a mut Image,
    /// Names of the live locals; the index is the stack slot.
    locals: Vec<Rc<str>>,
    /// First local of the innermost block.
    block_start: usize,
    /// 0 at the top level, where `baen` creates globals.
    depth: usize,
    loops: Vec<Loop>,
}

impl<'a> Compiler<'a> {
    fn new(image: &'a mut Image, locals: Vec<Rc<str>>, depth: usize) -> Self {
        Compiler {
            image,
            locals,
            block_start: 0,
            depth,
            loops: Vec::new(),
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
            | Op::OrElse(t)
            | Op::NextInRange(_, t)
            | Op::NextItem(_, t) => *t = here,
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
        self.block_with(None, stmts, line);
    }

    /// `first` names a value that is on the stack when the block begins.
    fn block_with(&mut self, first: Option<&Rc<str>>, stmts: &[Stmt], line: u32) {
        let outer = std::mem::replace(&mut self.block_start, self.locals.len());
        self.locals.extend(first.cloned());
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
                self.expr(list);
                self.expr(index);
                self.expr(value);
                self.emit(op.map_or(Op::SetIndex, Op::UpdateIndex), line);
            }
            StmtKind::Print(value) => {
                self.expr(value);
                self.emit(Op::Print, line);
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
            StmtKind::While { cond, body } => {
                let start = self.begin_loop();
                let exit = self.condition(cond);
                self.block(body, line);
                self.emit(Op::Loop(start), line);
                self.patch(exit);
                self.end_loop();
            }
            StmtKind::For {
                name,
                sequence,
                body,
            } => self.for_loop(name, sequence, body, line),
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

    fn local_in_block(&self, name: &Rc<str>) -> Option<u32> {
        self.local(name)
            .filter(|slot| *slot as usize >= self.block_start)
    }

    fn let_many(&mut self, names: &[Rc<str>], value: &Expr, line: u32) {
        if self.depth == 0 {
            self.expr(value);
            self.emit(Op::Unpack(names.len() as u32), line);
            for name in names.iter().rev() {
                let slot = self.image.global(name);
                self.emit(Op::DefineGlobal(slot), line);
            }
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

    /// The loop keeps two unnamed locals: its state, as described at
    /// [`Op::NextInRange`] and [`Op::NextItem`].
    fn for_loop(&mut self, name: &Rc<str>, sequence: &Sequence, body: &[Stmt], line: u32) {
        let state = self.locals.len() as u32;
        let next = match sequence {
            Sequence::Range(Range {
                start,
                end,
                inclusive,
            }) => {
                self.expr(start);
                self.expr(end.as_ref().expect("the parser requires an end here"));
                self.emit(Op::PrepareRange(*inclusive), line);
                Op::NextInRange(state, 0)
            }
            Sequence::Items(items) => {
                self.expr(items);
                let c = self.constant(Value::Int(0));
                self.emit(Op::Const(c), line);
                Op::NextItem(state, 0)
            }
        };
        self.locals.extend(["".into(), "".into()]);
        let start = self.begin_loop();
        let exit = self.emit(next, line);
        self.block_with(Some(name), body, line);
        self.emit(Op::Loop(start), line);
        self.patch(exit);
        self.end_loop();
        self.emit(Op::Pop(2), line);
        self.locals.truncate(state as usize);
    }

    fn begin_loop(&mut self) -> u32 {
        let start = self.here();
        self.loops.push(Loop {
            start,
            locals: self.locals.len(),
            exits: Vec::new(),
        });
        start
    }

    fn end_loop(&mut self) {
        let ended = self.loops.pop().expect("begin_loop came first");
        for exit in ended.exits {
            self.patch(exit);
        }
    }

    fn current_loop(&mut self) -> &mut Loop {
        self.loops
            .last_mut()
            .expect("the parser rejects honti and torus outside loops")
    }

    /// Drops what this round created. The compiler still counts those locals,
    /// since the code after a jump is compiled as if there were none.
    fn drop_loop_locals(&mut self, line: u32) {
        let created = self.locals.len() - self.current_loop().locals;
        if created > 0 {
            self.emit(Op::Pop(created as u32), line);
        }
    }

    fn update(&mut self, name: &Rc<str>, op: BinaryOp, value: &Expr, line: u32) {
        if let ExprKind::Literal(constant) = &value.kind {
            let c = self.constant(constant.clone());
            let op = match self.local(name) {
                Some(slot) => Op::UpdateLocalConst(op, slot, c),
                None => Op::UpdateGlobalConst(op, self.image.global(name), c),
            };
            self.emit(op, line);
            return;
        }
        self.expr(value);
        let op = match self.local(name) {
            Some(slot) => Op::UpdateLocal(op, slot),
            None => Op::UpdateGlobal(op, self.image.global(name)),
        };
        self.emit(op, line);
    }

    /// Compiles `x = x op value` like `x op= value` where that cannot be told
    /// apart. For a global it could: `value` might change it or fail first.
    fn assign_in_place(&mut self, name: &Rc<str>, value: &Expr, line: u32) -> bool {
        let ExprKind::Binary(op, left, right) = &value.kind else {
            return false;
        };
        let same_name = matches!(&left.kind, ExprKind::Name(source) if source == name);
        // Errors in the parts must still be reported on their own lines.
        let same_line = left.line == line && value.line == line;
        let independent = matches!(right.kind, ExprKind::Literal(_)) || self.local(name).is_some();
        if !(same_name && same_line && independent) {
            return false;
        }
        self.update(name, *op, right, line);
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
