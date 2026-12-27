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
    /// `list[index] op= value`
    UpdateIndex(BinaryOp),
    Slice(SliceEnd),
    /// Replaces a list by its items, which must be this many.
    Unpack(u32),

    /// Checks the two bounds on the stack and turns them into the next number
    /// and how many are left. The operand tells whether the end is included.
    PrepareRange(bool),
    /// Operands: slot of the state left by [`Op::PrepareRange`], exit. Pushes
    /// the next number, or jumps to the exit if there is none.
    NextInRange(u32, u32),
    /// Like [`Op::NextInRange`], for a list or text followed by a cursor.
    NextItem(u32, u32),

    Neg,
    Not,
    Binary(BinaryOp),

    // Fused instructions. They add no behaviour of their own; each replaces a
    // sequence that appears in nearly every loop.
    /// [`Op::Binary`] whose right side is a constant or a local.
    BinaryConst(BinaryOp, u32),
    BinaryLocal(BinaryOp, u32),
    /// `x op= value`. The operand is the slot.
    UpdateLocal(BinaryOp, u32),
    UpdateGlobal(BinaryOp, u32),
    /// `x op= constant`, as in `i += 1`. Operands: slot, constant.
    UpdateLocalConst(BinaryOp, u32, u32),
    UpdateGlobalConst(BinaryOp, u32, u32),
    /// A comparison followed by [`Op::JumpIfFalse`]. The target comes last,
    /// after the constant or local on the right side, if any.
    JumpUnless(BinaryOp, u32),
    JumpUnlessConst(BinaryOp, u32, u32),
    JumpUnlessLocal(BinaryOp, u32, u32),

    Jump(u32),
    /// Backward jump; the only one besides calls that consumes budget.
    Loop(u32),
    JumpIfFalse(u32),
    /// If the top is `sala`, keep it and jump; otherwise drop it.
    AndThen(u32),
    /// If the top is `botul`, keep it and jump; otherwise drop it.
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
pub enum SliceEnd {
    /// `[a..]`; there is no end on the stack.
    Open,
    /// `[a..b]`
    Exclusive,
    /// `[a..=b]`
    Inclusive,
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
