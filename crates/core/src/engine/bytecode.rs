//! Instruction set and the image the virtual machine runs.

use std::collections::HashSet;
use std::rc::Rc;

use crate::runtime::{Builtin, Shape, Value};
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
    /// Takes keys and values in turn. The operand counts the pairs.
    MakeMap(u32),
    MakeSet(u32),
    /// Joins this many values into one text.
    Concat(u32),
    GetIndex,
    SetIndex,
    /// `list[index] op= value`
    UpdateIndex(BinaryOp),
    /// The operand of these is an index into [`Image::names`].
    GetField(u32),
    SetField(u32),
    UpdateField(BinaryOp, u32),
    Slice(SliceEnd),
    /// Replaces a list by its items, which must be this many.
    Unpack(u32),

    /// Checks the two bounds on the stack and turns them into the next number
    /// and how many are left. The operand tells whether the end is included.
    PrepareRange(bool),
    /// Operands: slot of the state left by [`Op::PrepareRange`], exit. Pushes
    /// the next number, or jumps to the exit if there is none.
    NextInRange(u32, u32),
    /// Like [`Op::NextInRange`], for a collection followed by a cursor.
    NextItem(u32, u32),
    /// [`Op::NextItem`] that also gives the values of a map.
    NextPair(u32, u32),

    Neg,
    Not,
    Invert,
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
    /// Pushes a global for [`Op::CallNamed`], or nothing if it is undefined.
    LoadCallee(u32),
    /// Calls a name that a variable may have too. The value of the variable is
    /// below the arguments, and is called if it is a function. Otherwise the
    /// name stands for the function.
    CallNamed {
        function: u32,
        args: u8,
    },
    /// Calls the value below this many arguments.
    CallValue(u8),
    /// Makes a value of an unnamed function, which takes along the topmost
    /// `captured` values. It finds them after its arguments.
    MakeFunction {
        function: u32,
        captured: u32,
    },
    /// Fails if the call just made returned nothing. The operand is the
    /// constant holding the function name.
    RequireValue(u32),
    Return,
    ReturnNothing,

    /// From here to [`Op::EndTry`], an error jumps to the target and leaves
    /// its description on the stack.
    Try(u32),
    /// Ends the innermost ones. The operand tells how many.
    EndTry(u32),

    /// Takes the question from the stack.
    Ask,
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
pub enum Definition {
    Code(Entry),
    Shape(Rc<Shape>),
}

#[derive(Debug)]
pub struct FunctionSlot {
    pub name: Rc<str>,
    /// `None` while the function is called but not defined.
    pub definition: Option<Definition>,
}

/// Compiled code plus its symbol tables. A REPL keeps appending to one image.
#[derive(Debug, Default)]
pub struct Image {
    pub code: Vec<Op>,
    /// Source line of each instruction. 0 inside the prelude.
    pub lines: Vec<u32>,
    pub constants: Vec<Value>,
    /// Names of fields.
    pub names: Vec<Rc<str>>,
    pub globals: Vec<Rc<str>>,
    pub functions: Vec<FunctionSlot>,
    /// How many of the functions belong to the prelude. They come first, and
    /// programs cannot find them by name.
    pub internal: usize,
    /// Names that the top level gives to variables.
    pub variables: HashSet<Rc<str>>,
    /// Names declared anywhere, for typo suggestions.
    pub declared: Vec<Rc<str>>,
}

fn intern(names: &mut Vec<Rc<str>>, name: &Rc<str>) -> u32 {
    let slot = names.iter().position(|n| n == name);
    slot.unwrap_or_else(|| {
        names.push(name.clone());
        names.len() - 1
    }) as u32
}

impl Image {
    pub fn global(&mut self, name: &Rc<str>) -> u32 {
        intern(&mut self.globals, name)
    }

    pub fn name(&mut self, name: &Rc<str>) -> u32 {
        intern(&mut self.names, name)
    }

    fn find(&self, name: &str) -> Option<usize> {
        let public = &self.functions[self.internal..];
        let slot = public.iter().position(|f| &*f.name == name);
        slot.map(|slot| slot + self.internal)
    }

    pub fn function(&mut self, name: &Rc<str>) -> u32 {
        let slot = self.find(name);
        slot.unwrap_or_else(|| {
            self.functions.push(FunctionSlot {
                name: name.clone(),
                definition: None,
            });
            self.functions.len() - 1
        }) as u32
    }

    /// The function or shape of the program with this name, if there is one.
    pub fn defined(&self, name: &str) -> Option<(u32, &Definition)> {
        let slot = self.find(name)?;
        let definition = self.functions[slot].definition.as_ref()?;
        Some((slot as u32, definition))
    }
}
