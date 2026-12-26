//! Instruction set and the image the virtual machine runs.

use std::rc::Rc;

use crate::runtime::{Builtin, Value};
use crate::syntax::BinaryOp;

/// Operands that name a jump target are absolute addresses.
#[derive(Debug, Clone, Copy)]
pub enum Op {
    Const(u32),
    LoadLocal(u32),
    StoreLocal(u32),
    LoadGlobal(u32),
    StoreGlobal(u32),
    DefineGlobal(u32),

    MakeList(u32),
    GetIndex,
    SetIndex,

    Neg,
    Not,
    Binary(BinaryOp),

    // Fused instructions. They add no behaviour of their own; each replaces a
    // sequence that appears in nearly every loop.
    /// [`Op::Binary`] whose right side is a constant or a local.
    BinaryConst(BinaryOp, u32),
    BinaryLocal(BinaryOp, u32),
    /// `x = x op constant`, as in `i = i + 1`. Operands: slot, constant.
    UpdateLocal(BinaryOp, u32, u32),
    UpdateGlobal(BinaryOp, u32, u32),
    /// A comparison followed by [`Op::JumpIfFalse`]. The target comes last,
    /// after the constant or local on the right side, if any.
    JumpUnless(BinaryOp, u32),
    JumpUnlessConst(BinaryOp, u32, u32),
    JumpUnlessLocal(BinaryOp, u32, u32),

    Jump(u32),
    /// Backward jump; the only one besides calls that consumes budget.
    Loop(u32),
    JumpIfFalse(u32),
    /// If the top is `gabus`, keep it and jump; otherwise drop it.
    AndThen(u32),
    /// If the top is `tutu`, keep it and jump; otherwise drop it.
    OrElse(u32),
    AssertBool,

    Call {
        function: u32,
        args: u8,
    },
    CallBuiltin(Builtin, u8),
    /// Fails if the call just made returned nothing. The operand is the
    /// constant holding the function name.
    RequireValue(u32),
    Return,
    ReturnNothing,

    Ask(u32),
    Print,
    /// REPL only: print the top value unless it is nothing.
    Show,
    Pop(u32),
    Halt,
}

#[derive(Debug, Clone, Copy)]
pub struct Entry {
    pub address: u32,
    pub params: u32,
}

#[derive(Debug)]
pub struct FunctionSlot {
    pub name: Rc<str>,
    /// `None` while the function is called but not defined.
    pub entry: Option<Entry>,
}

/// Compiled code plus its symbol tables. A REPL keeps appending to one image.
#[derive(Debug, Default)]
pub struct Image {
    pub code: Vec<Op>,
    /// Source line of each instruction.
    pub lines: Vec<u32>,
    pub constants: Vec<Value>,
    pub globals: Vec<Rc<str>>,
    pub functions: Vec<FunctionSlot>,
    /// Names declared anywhere, for typo suggestions.
    pub declared: Vec<Rc<str>>,
}

impl Image {
    pub fn global(&mut self, name: &Rc<str>) -> u32 {
        let slot = self.globals.iter().position(|n| n == name);
        slot.unwrap_or_else(|| {
            self.globals.push(name.clone());
            self.globals.len() - 1
        }) as u32
    }

    pub fn function(&mut self, name: &Rc<str>) -> u32 {
        let slot = self.functions.iter().position(|f| f.name == *name);
        slot.unwrap_or_else(|| {
            self.functions.push(FunctionSlot {
                name: name.clone(),
                entry: None,
            });
            self.functions.len() - 1
        }) as u32
    }

    pub fn has_function(&self, name: &str) -> bool {
        self.functions
            .iter()
            .any(|f| &*f.name == name && f.entry.is_some())
    }
}
