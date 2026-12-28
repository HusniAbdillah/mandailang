//! Instruction set and the image the virtual machine runs.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use crate::runtime::{Builtin, Shape, Value};
use crate::syntax::{BinaryOp, Function};

/// A local, a global, or a constant that an instruction reads by itself, packed
/// so that two of them and a jump target fit into one instruction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Operand(u16);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    Local(usize),
    Global(usize),
    Constant(usize),
}

impl Operand {
    const INDEX_BITS: u32 = 14;

    /// Fails for the rare index that is too large; other instructions can
    /// handle those.
    pub fn new(place: Place) -> Option<Self> {
        let (kind, index) = match place {
            Place::Local(index) => (0, index),
            Place::Global(index) => (1, index),
            Place::Constant(index) => (2, index),
        };
        let fits = index < 1 << Self::INDEX_BITS;
        fits.then_some(Operand(kind << Self::INDEX_BITS | index as u16))
    }

    /// The slot of a local. The three questions are separate, and not one that
    /// returns a [`Place`], because that makes for faster machine code.
    #[inline(always)]
    pub fn local(self) -> Option<usize> {
        self.index_if(0)
    }

    #[inline(always)]
    pub fn global(self) -> Option<usize> {
        self.index_if(1)
    }

    /// The index of a constant, once it is known to be neither of the others.
    #[inline(always)]
    pub fn constant(self) -> usize {
        self.index()
    }

    #[inline(always)]
    fn index_if(self, kind: u16) -> Option<usize> {
        (self.0 >> Self::INDEX_BITS == kind).then_some(self.index())
    }

    #[inline(always)]
    fn index(self) -> usize {
        (self.0 & ((1 << Self::INDEX_BITS) - 1)) as usize
    }
}

/// Where the parts of `list[index]` are.
#[derive(Debug, Clone, Copy)]
pub enum Access {
    Both(Operand, Operand),
    /// The index is on the stack.
    Of(Operand),
    /// The list is on the stack.
    By(Operand),
    /// Both are on the stack, the index on top.
    Stack,
}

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
    GetIndex(Access),
    SetIndex,
    /// `operand[operand] = _`
    SetIndexBoth(Operand, Operand),
    /// `list[index] op= value`
    UpdateIndex(BinaryOp),
    /// `operand[operand] op= _`
    UpdateIndexBoth(BinaryOp, Operand, Operand),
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
    // Sides that are not operands are on the stack.
    /// `_ op operand`
    BinaryRight(BinaryOp, Operand),
    /// `operand op operand`
    BinaryBoth(BinaryOp, Operand, Operand),
    /// `x op= value`. The operand is the slot.
    UpdateLocal(BinaryOp, u32),
    UpdateGlobal(BinaryOp, u32),
    /// `x op= operand`, as in `i += 1`, where `x` is a local or a global.
    UpdateBoth(BinaryOp, Operand, Operand),
    /// A comparison followed by [`Op::JumpIfFalse`]. The target comes last.
    JumpUnless(BinaryOp, u32),
    JumpUnlessRight(BinaryOp, Operand, u32),
    JumpUnlessBoth(BinaryOp, Operand, Operand, u32),

    Jump(u32),
    /// Backward jump; the only one besides calls that consumes budget.
    Loop(u32),
    /// [`Op::Loop`] to a condition with two operands, which it checks itself.
    /// The target is what follows the condition.
    LoopWhile(BinaryOp, Operand, Operand, u32),
    /// [`Op::Loop`] to an [`Op::NextInRange`] with this slot, which it does
    /// itself. The target is what follows that.
    LoopRange(u32, u32),
    JumpIfFalse(u32),
    /// Jumps if the local with this slot has a value, which a parameter lacks
    /// if the call left it out.
    JumpIfGiven(u32, u32),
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
    ReturnOperand(Operand),
    ReturnNothing,

    /// From here to [`Op::EndTry`], an error jumps to the target and leaves
    /// its description on the stack.
    Try(u32),
    /// Ends the innermost ones. The operand tells how many.
    EndTry(u32),

    /// Takes the question from the stack.
    Ask,
    Print,
    /// [`Op::Print`] that does not end the line.
    Write,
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
    /// How many of the parameters a call may not leave out.
    pub required: u32,
}

impl Entry {
    pub fn new(address: u32, function: &Function) -> Self {
        Entry {
            address,
            params: function.params.len() as u32,
            required: function.required as u32,
        }
    }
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
    /// Where the whole numbers are among the constants.
    pub numbers: HashMap<i64, u32>,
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
