//! Stack-based virtual machine.
//!
//! Execution is resumable: [`Vm::run`] returns whenever it needs input or its
//! budget is used up, with all state kept on the VM's own stacks. That lets a
//! browser worker stay responsive without threads or shared memory.

use super::bytecode::{Image, Op, SliceEnd};
use super::compiler::compile;
use crate::MAX_CALL_DEPTH;
use crate::diagnostics::{Error, Result, suggest};
use crate::runtime::{BUILTINS, Builtin, Rng, Value, number, ops, sequence};
use crate::syntax::{BinaryOp, Program};

const BALANCED: &str = "the compiler keeps the stacks balanced";

/// Output is handed to the host once it grows past this many bytes.
const OUTPUT_CHUNK: usize = 16 * 1024;

#[derive(Debug, PartialEq, Eq)]
pub enum Status {
    Done,
    /// The budget ran out or there is output to deliver; call `run` again.
    Paused,
    /// `sapai` is waiting for [`Vm::provide_input`].
    NeedsInput,
}

struct Frame {
    return_to: usize,
    base: usize,
}

pub struct Vm {
    image: Image,
    globals: Vec<Option<Value>>,
    stack: Vec<Value>,
    frames: Vec<Frame>,
    ip: usize,
    base: usize,
    /// Line to blame if the host aborts while the program is paused.
    paused_line: u32,
    output: String,
    rng: Rng,
    /// See [`super::tree::Interpreter::max_depth`].
    pub max_depth: usize,
}

impl Vm {
    pub fn new(seed: u64) -> Self {
        Vm {
            image: Image::default(),
            globals: Vec::new(),
            stack: Vec::new(),
            frames: Vec::new(),
            ip: 0,
            base: 0,
            paused_line: 1,
            output: String::new(),
            rng: Rng::new(seed),
            max_depth: MAX_CALL_DEPTH,
        }
    }

    /// Prepares `program` to run next. Globals and functions from earlier
    /// programs stay available.
    pub fn load(&mut self, program: &Program) {
        self.reset();
        self.ip = compile(program, &mut self.image) as usize;
        self.globals.resize(self.image.globals.len(), None);
    }

    /// Takes the output produced so far. The host must do this after every
    /// `run`, whatever the result.
    pub fn take_output(&mut self) -> String {
        std::mem::take(&mut self.output)
    }

    /// Answers the `sapai` that paused the program.
    pub fn provide_input(&mut self, text: &str) {
        self.stack.push(Value::text(text));
    }

    /// Stops a paused program with an error raised by the host, such as a
    /// time limit.
    pub fn abort(&mut self, error: Error) -> Error {
        self.reset();
        error.at(self.paused_line)
    }

    /// Runs until the program ends, needs input, fails, or has used `budget`:
    /// loop iterations and calls.
    pub fn run(&mut self, budget: u32) -> Result<Status> {
        let result = self.execute(budget);
        let executed = self.line_of(self.ip.saturating_sub(1));
        match &result {
            Ok(Status::Paused) => self.paused_line = self.line_of(self.ip),
            Ok(_) => self.paused_line = executed,
            Err(_) => self.reset(),
        }
        result.map_err(|e| e.at(executed))
    }

    fn reset(&mut self) {
        self.stack.clear();
        self.frames.clear();
        self.base = 0;
    }

    fn line_of(&self, address: usize) -> u32 {
        self.image.lines.get(address).copied().unwrap_or(1)
    }

    /// A function of the program replaces a built-in one of the same name.
    fn is_builtin(&self, name: &str) -> bool {
        Builtin::from_name(name).is_some() && !self.image.has_function(name)
    }

    fn undefined_variable(&self, slot: u32) -> Error {
        let name = &*self.image.globals[slot as usize];
        if self.image.has_function(name) || BUILTINS.iter().any(|(n, ..)| *n == name) {
            return Error::undefined_name(
                name,
                format!("{name} adalah fungsi; panggil dengan {name}(...)."),
            );
        }
        self.undefined(name)
    }

    fn undefined(&self, name: &str) -> Error {
        let declared = self.image.declared.iter().map(|n| &**n);
        Error::undefined_name(name, suggest::for_name(name, declared))
    }

    fn execute(&mut self, budget: u32) -> Result<Status> {
        let (ip, result) = self.dispatch(budget);
        self.ip = ip;
        result
    }

    /// The main loop. It works on local copies of `ip` and `base` so they can
    /// live in registers, and returns the final `ip` alongside the result.
    fn dispatch(&mut self, mut budget: u32) -> (usize, Result<Status>) {
        let mut ip = self.ip;
        let mut base = self.base;

        /// Unwraps a result, or stops at the current instruction.
        macro_rules! check {
            ($result:expr) => {
                match $result {
                    Ok(value) => value,
                    Err(error) => return (ip, Err(error)),
                }
            };
        }
        macro_rules! pop {
            () => {
                self.stack.pop().expect(BALANCED)
            };
        }
        macro_rules! top {
            () => {
                self.stack.last_mut().expect(BALANCED)
            };
        }
        macro_rules! binary {
            ($op:expr, $left:expr, $right:expr) => {{
                let (left, right) = (&*$left, &*$right);
                match number_op($op, left, right) {
                    Some(value) => value,
                    None => {
                        let value = check!(ops::binary($op, left, right));
                        budget = budget.saturating_sub(cost(&value));
                        value
                    }
                }
            }};
        }
        macro_rules! update {
            ($op:expr, $target:expr, $right:expr) => {{
                let (target, right) = ($target, &*$right);
                match number_op($op, target, right) {
                    Some(value) => *target = value,
                    None => {
                        check!(ops::update(target, $op, right));
                        budget = budget.saturating_sub(cost(right));
                    }
                }
            }};
        }
        /// Hands control back to the host; `run` resumes from here.
        macro_rules! pause {
            ($status:expr) => {{
                self.base = base;
                return (ip, Ok($status));
            }};
        }

        loop {
            let op = self.image.code[ip];
            ip += 1;
            match op {
                Op::Const(c) => self.stack.push(copy(&self.image.constants[c as usize])),
                Op::LoadLocal(slot) => {
                    let value = copy(&self.stack[base + slot as usize]);
                    self.stack.push(value);
                }
                Op::StoreLocal(slot) => {
                    let (value, rest) = self.stack.split_last_mut().expect(BALANCED);
                    store(&mut rest[base + slot as usize], value);
                    self.stack.pop();
                }
                Op::LoadGlobal(slot) => match &self.globals[slot as usize] {
                    Some(value) => self.stack.push(copy(value)),
                    None => check!(Err(self.undefined_variable(slot))),
                },
                Op::StoreGlobal(slot) => match &mut self.globals[slot as usize] {
                    Some(target) => {
                        store(target, top!());
                        self.stack.pop();
                    }
                    None => check!(Err(self.undefined_variable(slot))),
                },
                Op::DefineGlobal(slot) => self.globals[slot as usize] = Some(pop!()),

                Op::MakeList(count) => {
                    let items = self.stack.split_off(self.stack.len() - count as usize);
                    self.stack.push(Value::list(items));
                }
                Op::GetIndex => {
                    let index = pop!();
                    let list = top!();
                    *list = check!(sequence::get(list, &index));
                }
                Op::SetIndex => {
                    let value = pop!();
                    let index = pop!();
                    let list = pop!();
                    check!(sequence::set(&list, &index, value));
                }
                Op::UpdateIndex(op) => {
                    let value = pop!();
                    let index = pop!();
                    let list = pop!();
                    check!(sequence::update(&list, &index, op, &value));
                }
                Op::Slice(end) => {
                    let last = match end {
                        SliceEnd::Open => None,
                        SliceEnd::Exclusive | SliceEnd::Inclusive => Some(pop!()),
                    };
                    let inclusive = matches!(end, SliceEnd::Inclusive);
                    let first = pop!();
                    let target = top!();
                    *target = check!(sequence::slice(target, &first, last.as_ref(), inclusive));
                    budget = budget.saturating_sub(cost(target));
                }
                Op::Unpack(count) => {
                    let items = check!(sequence::unpack(&pop!(), count as usize));
                    self.stack.extend(items);
                }

                Op::PrepareRange(inclusive) => {
                    let end = pop!();
                    let start = top!();
                    let (first, count) = check!(sequence::range(start, &end, inclusive));
                    *start = Value::Int(first);
                    self.stack.push(Value::Int(count));
                }
                Op::NextInRange(slot, exit) => {
                    let slot = base + slot as usize;
                    let [Value::Int(next), Value::Int(left)] = &mut self.stack[slot..slot + 2]
                    else {
                        unreachable!("{BALANCED}");
                    };
                    if *left == 0 {
                        ip = exit as usize;
                    } else {
                        let current = *next;
                        *left -= 1;
                        // Only wraps after the last number, which nobody sees.
                        *next = next.wrapping_add(1);
                        self.stack.push(Value::Int(current));
                    }
                }
                Op::NextItem(slot, exit) => {
                    let slot = base + slot as usize;
                    let [items, Value::Int(cursor)] = &mut self.stack[slot..slot + 2] else {
                        unreachable!("{BALANCED}");
                    };
                    match check!(sequence::next_item(items, cursor)) {
                        Some(item) => self.stack.push(item),
                        None => ip = exit as usize,
                    }
                }

                Op::Neg => {
                    let value = top!();
                    *value = check!(ops::negate(value));
                }
                Op::Not => {
                    let value = top!();
                    *value = check!(ops::not(value));
                }
                Op::Binary(op) => {
                    let (right, rest) = self.stack.split_last_mut().expect(BALANCED);
                    let left = rest.last_mut().expect(BALANCED);
                    *left = binary!(op, left, right);
                    self.stack.pop();
                }
                Op::BinaryConst(op, c) => {
                    let left = top!();
                    *left = binary!(op, left, &self.image.constants[c as usize]);
                }
                Op::BinaryLocal(op, slot) => {
                    let (left, rest) = self.stack.split_last_mut().expect(BALANCED);
                    *left = binary!(op, left, &rest[base + slot as usize]);
                }

                Op::UpdateLocal(op, slot) => {
                    let (right, rest) = self.stack.split_last_mut().expect(BALANCED);
                    update!(op, &mut rest[base + slot as usize], right);
                    self.stack.pop();
                }
                Op::UpdateLocalConst(op, slot, c) => {
                    let target = &mut self.stack[base + slot as usize];
                    update!(op, target, &self.image.constants[c as usize]);
                }
                Op::UpdateGlobal(op, slot) => match &mut self.globals[slot as usize] {
                    Some(target) => {
                        let right = pop!();
                        update!(op, target, &right);
                    }
                    None => check!(Err(self.undefined_variable(slot))),
                },
                Op::UpdateGlobalConst(op, slot, c) => match &mut self.globals[slot as usize] {
                    Some(target) => {
                        update!(op, target, &self.image.constants[c as usize]);
                    }
                    None => check!(Err(self.undefined_variable(slot))),
                },

                Op::Jump(target) => ip = target as usize,
                Op::Loop(target) => {
                    ip = target as usize;
                    budget = budget.saturating_sub(1);
                    if budget == 0 {
                        pause!(Status::Paused);
                    }
                }
                Op::JumpIfFalse(target) => {
                    let holds = match top!() {
                        Value::Bool(b) => *b,
                        other => check!(ops::truthy(other)),
                    };
                    self.stack.pop();
                    if !holds {
                        ip = target as usize;
                    }
                }
                Op::JumpUnless(op, target) => {
                    let first = self.stack.len() - 2;
                    let [left, right] = &self.stack[first..] else {
                        unreachable!("{BALANCED}");
                    };
                    let holds = matches!(binary!(op, left, right), Value::Bool(true));
                    self.stack.truncate(first);
                    if !holds {
                        ip = target as usize;
                    }
                }
                Op::JumpUnlessConst(op, c, target) => {
                    let right = &self.image.constants[c as usize];
                    let holds = matches!(binary!(op, top!(), right), Value::Bool(true));
                    self.stack.pop();
                    if !holds {
                        ip = target as usize;
                    }
                }
                Op::JumpUnlessLocal(op, slot, target) => {
                    let (left, rest) = self.stack.split_last_mut().expect(BALANCED);
                    let right = &rest[base + slot as usize];
                    let holds = matches!(binary!(op, left, right), Value::Bool(true));
                    self.stack.pop();
                    if !holds {
                        ip = target as usize;
                    }
                }
                Op::AndThen(target) => {
                    if check!(ops::truthy(top!())) {
                        self.stack.pop();
                    } else {
                        ip = target as usize;
                    }
                }
                Op::OrElse(target) => {
                    if check!(ops::truthy(top!())) {
                        ip = target as usize;
                    } else {
                        self.stack.pop();
                    }
                }
                Op::AssertBool => {
                    check!(ops::truthy(top!()));
                }

                Op::Call { function, args } => {
                    let params = args as usize;
                    let address = check!(self.entry(function as usize, params));
                    self.frames.push(Frame {
                        return_to: ip,
                        base,
                    });
                    base = self.stack.len() - params;
                    ip = address;
                    budget = budget.saturating_sub(1);
                    if budget == 0 {
                        pause!(Status::Paused);
                    }
                }
                Op::CallBuiltin(builtin, args) => {
                    let first = self.stack.len() - args as usize;
                    let args = &self.stack[first..];
                    let value = check!(builtin.call(args, &mut self.rng));
                    if builtin.is_heavy() {
                        let size = args.first().map_or(0, cost);
                        budget = budget.saturating_sub(size.saturating_add(cost(&value)));
                    }
                    self.stack.truncate(first);
                    self.stack.push(value);
                }
                Op::RequireValue(name) => {
                    if matches!(top!(), Value::Nothing) {
                        let name = self.image.constants[name as usize].to_string();
                        let builtin = self.is_builtin(&name);
                        check!(Err(ops::missing_value(&name, builtin)));
                    }
                }
                Op::Return | Op::ReturnNothing => {
                    let result = if matches!(op, Op::Return) {
                        pop!()
                    } else {
                        Value::Nothing
                    };
                    let frame = self.frames.pop().expect(BALANCED);
                    self.stack.truncate(base);
                    self.stack.push(result);
                    base = frame.base;
                    ip = frame.return_to;
                }

                Op::Ask(prompt) => {
                    let prompt = self.image.constants[prompt as usize].to_string();
                    self.output.push_str(&prompt);
                    pause!(Status::NeedsInput);
                }
                Op::Print | Op::Show => {
                    let value = pop!();
                    let skip = matches!((op, &value), (Op::Show, Value::Nothing));
                    if !skip && self.print(&value) {
                        pause!(Status::Paused);
                    }
                }
                Op::Pop(count) => {
                    let len = self.stack.len() - count as usize;
                    self.stack.truncate(len);
                }
                Op::Halt => {
                    // Stay on `Halt` so that running again is harmless.
                    ip -= 1;
                    pause!(Status::Done);
                }
            }
        }
    }

    /// Checks a call and returns the address of the function's first
    /// instruction.
    fn entry(&self, function: usize, args: usize) -> Result<usize> {
        let slot = &self.image.functions[function];
        let Some(entry) = slot.entry else {
            return Err(self.undefined(&slot.name));
        };
        if entry.params as usize != args {
            return Err(Error::arity(&slot.name, entry.params as usize, args));
        }
        if self.frames.len() >= self.max_depth {
            return Err(Error::call_depth(&slot.name));
        }
        Ok(entry.address as usize)
    }

    /// Returns true when the host should collect the output.
    fn print(&mut self, value: &Value) -> bool {
        use std::fmt::Write;
        writeln!(self.output, "{value}").expect("writing to a String cannot fail");
        self.output.len() >= OUTPUT_CHUNK
    }
}

// Numbers dominate loops. The helpers below handle them directly, without
// going through `Result`, whose error half is large enough to slow down every
// operation that returns it.

#[inline(always)]
fn copy(value: &Value) -> Value {
    match value {
        Value::Int(n) => Value::Int(*n),
        other => other.clone(),
    }
}

/// Moves `source` into `target`; what remains in `source` is unspecified.
#[inline(always)]
fn store(target: &mut Value, source: &mut Value) {
    match (&mut *target, &*source) {
        (Value::Int(t), Value::Int(s)) => *t = *s,
        _ => std::mem::swap(target, source),
    }
}

/// Budget for making a value of this size, so that a few huge ones cannot make
/// a slice run for long. Copying this much costs about one iteration.
fn cost(value: &Value) -> u32 {
    const BYTES_PER_UNIT: usize = 512;
    const ITEMS_PER_UNIT: usize = 32;
    match value {
        Value::Text(text) => (text.as_str().len() / BYTES_PER_UNIT) as u32,
        Value::List(list) => (list.0.borrow().len() / ITEMS_PER_UNIT) as u32,
        _ => 0,
    }
}

/// `None` means the operation needs the general path in [`ops::binary`].
#[inline(always)]
fn number_op(op: BinaryOp, left: &Value, right: &Value) -> Option<Value> {
    if let (Value::Int(x), Value::Int(y)) = (left, right) {
        number::integers(op, *x, *y)
    } else {
        number::apply(op, left, right)
    }
}
