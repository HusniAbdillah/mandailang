//! Lowers the syntax tree to bytecode. This step cannot fail: unknown names
//! are reported at run time, after everything before them has run.

use std::rc::Rc;

use super::bytecode::{
    Access, Definition, Entry, FunctionSlot, Image, Op, Operand, Place, SliceEnd,
};
use crate::runtime::{Builtin, Value};
use crate::syntax::{
    BinaryOp, Expr, ExprKind, Function, LogicalOp, Range, Sequence, Stmt, StmtKind, declared_names,
};

/// Appends `program` to `image` and returns the address where it starts.
pub fn compile(program: &[Stmt], image: &mut Image) -> u32 {
    // Register every function first so calls may precede definitions.
    let mut functions = Vec::new();
    for stmt in program {
        match &stmt.kind {
            StmtKind::Function(f) => {
                let slot = image.function(&f.name) as usize;
                image.functions[slot].definition = Some(Definition::Code(Entry {
                    address: 0,
                    params: f.params.len() as u32,
                }));
                functions.push((slot, f));
            }
            StmtKind::Shape(shape) => {
                let slot = image.function(&shape.name) as usize;
                image.functions[slot].definition = Some(Definition::Shape(shape.clone()));
            }
            StmtKind::Let(name, _) => {
                image.variables.insert(name.clone());
            }
            StmtKind::LetMany(names, _) => image.variables.extend(names.iter().cloned()),
            _ => {}
        }
    }
    declared_names(program, &mut image.declared);

    for (slot, f) in functions {
        let address = image.code.len() as u32;
        if let Some(Definition::Code(entry)) = &mut image.functions[slot].definition {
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
    /// How many `cubo` are around it.
    tries: u32,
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
    /// How many `cubo` are around the current statement.
    tries: u32,
}

impl<'a> Compiler<'a> {
    fn new(image: &'a mut Image, locals: Vec<Rc<str>>, depth: usize) -> Self {
        Compiler {
            image,
            locals,
            block_start: 0,
            depth,
            loops: Vec::new(),
            tries: 0,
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
            | Op::JumpUnlessRight(_, _, t)
            | Op::JumpUnlessBoth(_, _, _, t)
            | Op::AndThen(t)
            | Op::OrElse(t)
            | Op::NextInRange(_, t)
            | Op::NextItem(_, t)
            | Op::NextPair(_, t)
            | Op::Try(t) => *t = here,
            op => unreachable!("cannot patch {op:?}"),
        }
    }

    fn constant(&mut self, value: Value) -> u32 {
        let next = self.image.constants.len() as u32;
        if let Value::Int(n) = value {
            let known = *self.image.numbers.entry(n).or_insert(next);
            if known != next {
                return known;
            }
        }
        self.image.constants.push(value);
        next
    }

    /// What an instruction on this line can read by itself. If the name turns
    /// out to be undefined, that must be reported on the same line.
    fn operand(&mut self, expr: &Expr, line: u32) -> Option<Operand> {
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

    fn is_function(&self, name: &str) -> bool {
        self.image.defined(name).is_some() || Builtin::from_name(name).is_some()
    }

    fn variable(&mut self, name: &Rc<str>) -> Place {
        match self.local(name) {
            Some(slot) => Place::Local(slot as usize),
            None => Place::Global(self.image.global(name) as usize),
        }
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

    /// Emits what `list[index] = value` needs on the stack.
    fn assignment(
        &mut self,
        list: &Expr,
        index: &Expr,
        value: &Expr,
        line: u32,
    ) -> Option<(Operand, Operand)> {
        if let (Some(a), Some(b)) = (self.operand(list, line), self.operand(index, line)) {
            let literal = matches!(value.kind, ExprKind::Literal(_));
            if literal || a.global().is_none() && b.global().is_none() {
                self.expr(value);
                return Some((a, b));
            }
        }
        self.expr(list);
        self.expr(index);
        self.expr(value);
        None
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
        self.block_with(&[], stmts, line);
    }

    /// `first` names the values that are on the stack when the block begins.
    fn block_with(&mut self, first: &[Rc<str>], stmts: &[Stmt], line: u32) {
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
            StmtKind::Use(_) => unreachable!("the linker replaces these"),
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

    fn end_tries(&mut self, count: u32, line: u32) {
        if count > 0 {
            self.emit(Op::EndTry(count), line);
        }
    }

    /// Emits a condition and the jump taken when it fails; returns the jump.
    fn condition(&mut self, cond: &Expr) -> usize {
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

    /// The loop keeps two unnamed locals: its state, as described at
    /// [`Op::NextInRange`] and [`Op::NextItem`].
    fn for_loop(&mut self, names: &[Rc<str>], sequence: &Sequence, body: &[Stmt], line: u32) {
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
                if names.len() > 1 {
                    Op::NextPair(state, 0)
                } else {
                    Op::NextItem(state, 0)
                }
            }
        };
        self.locals.extend(["".into(), "".into()]);
        let start = self.begin_loop();
        let exit = self.emit(next, line);
        if names.len() > 1 {
            self.emit(Op::Unpack(names.len() as u32), line);
        }
        let inside = self.here();
        self.block_with(names, body, line);
        self.emit(
            match next {
                Op::NextInRange(state, _) if names.len() == 1 => Op::LoopRange(state, inside),
                _ => Op::Loop(start),
            },
            line,
        );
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
            tries: self.tries,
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
        let tries = self.tries - self.current_loop().tries;
        self.end_tries(tries, line);
        let created = self.locals.len() - self.current_loop().locals;
        if created > 0 {
            self.emit(Op::Pop(created as u32), line);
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

    /// Emits the sides of an operator, except for those that the instruction
    /// can read by itself. A left side is only left out together with the
    /// right one, since it has to be read first.
    fn sides(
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
    fn call(&mut self, call: &Expr) {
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
            definition: Some(Definition::Code(Entry {
                address,
                params: f.params.len() as u32,
            })),
        });
        for name in &captured {
            let slot = self.local(name).expect("only locals are captured");
            self.emit(Op::LoadLocal(slot), line);
        }
        let captured = captured.len() as u32;
        self.emit(Op::MakeFunction { function, captured }, line);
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
    match (builtin, args) {
        (Builtin::Sort, 2) => Some(0),
        (Builtin::Replace, 2) => Some(1),
        (Builtin::Filter, 2) => Some(2),
        _ => None,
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
