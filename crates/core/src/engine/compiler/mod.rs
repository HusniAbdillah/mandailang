//! Lowers the syntax tree to bytecode. This step cannot fail: unknown names
//! are reported at run time, after everything before them has run.

mod expressions;
mod loops;
mod statements;

pub use expressions::internal;

use std::collections::HashSet;
use std::rc::Rc;

use super::bytecode::{Definition, Entry, Image, Op, Operand, Place};
use crate::runtime::{Builtin, Value};
use crate::syntax::{Expr, ExprKind, Stmt, StmtKind, declared_names};
use loops::Loop;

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

struct Compiler<'a> {
    image: &'a mut Image,
    /// Names of the live locals; the index is the stack slot.
    locals: Vec<Rc<str>>,
    /// First local of the innermost block.
    block_start: usize,
    /// 0 at the top level, where `baen` creates globals.
    depth: usize,
    /// Globals that have a value at this point of the main program.
    assigned: HashSet<Rc<str>>,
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
            assigned: HashSet::new(),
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

    fn is_function(&self, name: &str) -> bool {
        self.image.defined(name).is_some() || Builtin::from_name(name).is_some()
    }

    /// Whether computing it may run functions of the program, which could change
    /// globals.
    fn may_run_functions(&self, expr: &Expr) -> bool {
        expr.has_call(&|name, args| {
            let is_own = self.image.defined(name).is_some()
                || self.image.variables.contains(name)
                || self.locals.iter().any(|local| &**local == name);
            let builtin = Builtin::from_name(name).filter(|_| !is_own);
            builtin.is_none_or(|builtin| builtin.takes_function(args))
        })
    }

    fn variable(&mut self, name: &Rc<str>) -> Place {
        match self.local(name) {
            Some(slot) => Place::Local(slot as usize),
            None => Place::Global(self.image.global(name) as usize),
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

    fn local_in_block(&self, name: &Rc<str>) -> Option<u32> {
        self.local(name)
            .filter(|slot| *slot as usize >= self.block_start)
    }
}
