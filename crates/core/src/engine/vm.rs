//! Stack-based virtual machine.
//!
//! Execution is resumable: [`Vm::run`] returns whenever it needs input or its
//! budget is used up, with all state kept on the VM's own stacks. That lets a
//! browser worker stay responsive without threads or shared memory.

use std::rc::Rc;

use super::bytecode::{Definition, Image, Op, SliceEnd};
use super::compiler::{compile, internal};
use crate::MAX_CALL_DEPTH;
use crate::diagnostics::{Error, Result, suggest};
use crate::runtime::{Builtin, Target, Value, World, collection, number, ops, sequence};
use crate::syntax::{BinaryOp, Program, Sources, parse_internal};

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

/// Where to continue if something inside a `cubo` fails.
struct Handler {
    target: usize,
    base: usize,
    /// How much of the stacks to keep.
    frames: usize,
    stack: usize,
}

/// What a call leads to.
enum Called {
    /// Continue at this address with so many locals on top of the stack.
    Enter { address: usize, locals: usize },
    /// The result is on the stack. Making it took this much budget.
    Done(u32),
}

pub struct Vm {
    image: Image,
    globals: Vec<Option<Value>>,
    stack: Vec<Value>,
    frames: Vec<Frame>,
    handlers: Vec<Handler>,
    ip: usize,
    base: usize,
    /// What is left of the current slice when the main loop returns.
    budget: u32,
    /// An error that the host raised while the program was paused.
    pending: Option<Error>,
    /// Line to blame if the host aborts while the program is paused.
    paused_line: u32,
    output: String,
    pub world: World,
    /// Names the file and line of an error in a used file.
    pub sources: Sources,
    /// See [`super::tree::Interpreter::max_depth`].
    pub max_depth: usize,
}

impl Vm {
    pub fn new(seed: u64) -> Self {
        let mut image = Image::default();
        compile(&parse_internal(include_str!("prelude.mdlg")), &mut image);
        image.internal = image.functions.len();
        image.declared.clear();
        Vm {
            image,
            globals: Vec::new(),
            stack: Vec::new(),
            frames: Vec::new(),
            handlers: Vec::new(),
            ip: 0,
            base: 0,
            budget: 0,
            pending: None,
            paused_line: 1,
            output: String::new(),
            world: World::new(seed),
            sources: Sources::default(),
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

    /// Tells the `sapai` that paused the program that no answer will come. The
    /// next `run` fails there, unless the program handles that.
    pub fn end_input(&mut self) {
        self.pending = Some(Error::input_exhausted());
    }

    /// Stops a paused program with an error raised by the host, such as a
    /// time limit.
    pub fn abort(&mut self, error: Error) -> Error {
        self.reset();
        self.sources.place(error.at(self.paused_line))
    }

    /// Runs until the program ends, needs input, fails, or has used `budget`:
    /// loop iterations and calls.
    pub fn run(&mut self, budget: u32) -> Result<Status> {
        self.budget = budget;
        let mut result = match self.pending.take() {
            Some(error) => Err(error),
            None => self.execute(),
        };
        loop {
            let executed = self.line_of(self.ip.saturating_sub(1));
            let error = match result {
                Ok(status) => {
                    self.paused_line = match status {
                        Status::Paused => self.line_of(self.ip),
                        _ => executed,
                    };
                    return Ok(status);
                }
                Err(error) => self.sources.place(error.at(executed)),
            };
            if !self.handle(&error) {
                self.reset();
                return Err(error);
            }
            self.budget = self.budget.saturating_sub(1);
            result = match self.budget {
                0 => Ok(Status::Paused),
                _ => self.execute(),
            };
        }
    }

    /// Continues at the innermost `cubo`, if there is one.
    fn handle(&mut self, error: &Error) -> bool {
        let Some(handler) = self.handlers.pop() else {
            return false;
        };
        self.frames.truncate(handler.frames);
        self.stack.truncate(handler.stack);
        self.stack.push(Value::error(error));
        self.base = handler.base;
        self.ip = handler.target;
        true
    }

    fn reset(&mut self) {
        self.stack.clear();
        self.frames.clear();
        self.handlers.clear();
        self.pending = None;
        self.base = 0;
    }

    /// The prelude has no lines; what it does belongs to the line that called
    /// it.
    fn line_of(&self, address: usize) -> u32 {
        let line = |address: usize| self.image.lines.get(address).copied().unwrap_or(1);
        let callers = self.frames.iter().rev().map(|f| line(f.return_to - 1));
        let mut lines = std::iter::once(line(address)).chain(callers);
        lines.find(|line| *line != 0).unwrap_or(1)
    }

    /// A function of the program replaces a built-in one of the same name.
    fn is_builtin(&self, name: &str) -> bool {
        Builtin::from_name(name).is_some() && self.image.defined(name).is_none()
    }

    /// The function called `name` as a value.
    fn function_value(&self, name: &Rc<str>) -> Option<Value> {
        let target = match self.image.defined(name) {
            Some((slot, Definition::Code(_))) => Target::Slot(slot),
            Some((_, Definition::Shape(shape))) => Target::Constructor(shape.clone()),
            None => Target::Builtin(Builtin::from_name(name)?),
        };
        Some(Value::function(name.clone(), target, Vec::new()))
    }

    fn undefined_variable(&self, slot: u32) -> Error {
        let name = &self.image.globals[slot as usize];
        if self.function_value(name).is_some() {
            return ops::not_a_variable(name);
        }
        self.undefined(name)
    }

    fn undefined(&self, name: &str) -> Error {
        let declared = self.image.declared.iter().map(|n| &**n);
        Error::undefined_name(name, suggest::for_name(name, declared))
    }

    fn execute(&mut self) -> Result<Status> {
        let (ip, budget, result) = self.dispatch(self.budget);
        self.ip = ip;
        self.budget = budget;
        result
    }

    /// The main loop. It works on local copies of `ip` and `base` so they can
    /// live in registers, and returns the final `ip` and budget alongside the
    /// result.
    fn dispatch(&mut self, mut budget: u32) -> (usize, u32, Result<Status>) {
        let mut ip = self.ip;
        let mut base = self.base;

        /// Unwraps a result, or stops at the current instruction.
        macro_rules! check {
            ($result:expr) => {
                match $result {
                    Ok(value) => value,
                    Err(error) => return (ip, budget, Err(error)),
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
                return (ip, budget, Ok($status));
            }};
        }

        /// Continues in a function whose arguments are on the stack.
        macro_rules! enter {
            ($address:expr, $locals:expr) => {{
                self.frames.push(Frame {
                    return_to: ip,
                    base,
                });
                base = self.stack.len() - $locals;
                ip = $address;
                budget = budget.saturating_sub(1);
                if budget == 0 {
                    pause!(Status::Paused);
                }
            }};
        }
        macro_rules! call {
            ($called:expr) => {
                match check!($called) {
                    Called::Enter { address, locals } => enter!(address, locals),
                    Called::Done(cost) => budget = budget.saturating_sub(cost),
                }
            };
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
                    None => {
                        let name = &self.image.globals[slot as usize];
                        let function = self.function_value(name);
                        self.stack
                            .push(check!(function.ok_or_else(|| self.undefined(name))));
                    }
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
                Op::MakeMap(count) => {
                    let first = self.stack.len() - 2 * count as usize;
                    let mut entries = std::collections::BTreeMap::new();
                    let mut rest = self.stack.drain(first..);
                    let mut result = Ok(());
                    while let (Some(key), Some(value)) = (rest.next(), rest.next()) {
                        match collection::key(&key) {
                            Ok(key) => entries.insert(key, value),
                            Err(error) => {
                                result = Err(error);
                                break;
                            }
                        };
                    }
                    drop(rest);
                    check!(result);
                    self.stack.push(Value::map(entries));
                }
                Op::MakeSet(count) => {
                    let first = self.stack.len() - count as usize;
                    let items = self.stack[first..].iter().map(collection::key);
                    let items = check!(items.collect::<Result<_>>());
                    self.stack.truncate(first);
                    self.stack.push(Value::set(items));
                }
                Op::Concat(count) => {
                    let first = self.stack.len() - count as usize;
                    let text = check!(ops::concat(&self.stack[first..]));
                    budget = budget.saturating_sub(cost(&text));
                    self.stack.truncate(first);
                    self.stack.push(text);
                }
                Op::GetField(name) => {
                    let name = &self.image.names[name as usize];
                    let target = top!();
                    *target = check!(collection::get_field(target, name));
                }
                Op::SetField(name) => {
                    let value = pop!();
                    let target = pop!();
                    let name = &self.image.names[name as usize];
                    check!(collection::set_field(&target, name, value));
                }
                Op::UpdateField(op, name) => {
                    let value = pop!();
                    let target = pop!();
                    let name = &self.image.names[name as usize];
                    check!(collection::update_field(&target, name, op, &value));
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
                Op::NextItem(slot, exit) | Op::NextPair(slot, exit) => {
                    let slot = base + slot as usize;
                    let [items, Value::Int(cursor)] = &mut self.stack[slot..slot + 2] else {
                        unreachable!("{BALANCED}");
                    };
                    let pairs = matches!(op, Op::NextPair(..));
                    match check!(sequence::next_item(items, cursor, pairs)) {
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
                Op::Invert => {
                    let value = top!();
                    *value = check!(ops::invert(value));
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
                    let args = args as usize;
                    match &self.image.functions[function as usize].definition {
                        Some(Definition::Code(entry))
                            if entry.params as usize == args
                                && self.frames.len() < self.max_depth =>
                        {
                            enter!(entry.address as usize, args);
                        }
                        _ => call!(self.call_slot(function, args)),
                    }
                }
                Op::CallBuiltin(builtin, args) => call!(self.call_builtin(builtin, args as usize)),
                Op::CallValue(args) => {
                    let args = args as usize;
                    let callee = self.stack.remove(self.stack.len() - args - 1);
                    call!(self.call_value(&callee, args));
                }
                Op::LoadCallee(slot) => {
                    let value = self.globals[slot as usize].as_ref();
                    self.stack.push(value.map_or(Value::Nothing, copy));
                }
                Op::CallNamed { function, args } => {
                    let args = args as usize;
                    let callee = self.stack.remove(self.stack.len() - args - 1);
                    call!(self.call_named(&callee, function, args));
                }
                Op::MakeFunction { function, captured } => {
                    let first = self.stack.len() - captured as usize;
                    let captured = self.stack.split_off(first);
                    let name = self.image.functions[function as usize].name.clone();
                    let target = Target::Slot(function);
                    self.stack.push(Value::function(name, target, captured));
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

                Op::Try(target) => self.handlers.push(Handler {
                    target: target as usize,
                    base,
                    frames: self.frames.len(),
                    stack: self.stack.len(),
                }),
                Op::EndTry(count) => {
                    let len = self.handlers.len() - count as usize;
                    self.handlers.truncate(len);
                }

                Op::Ask => {
                    let prompt = pop!().to_string();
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

    /// Calls a function by its number, with the arguments on the stack.
    fn call_slot(&mut self, function: u32, args: usize) -> Result<Called> {
        let slot = &self.image.functions[function as usize];
        match &slot.definition {
            Some(Definition::Code(entry)) => {
                if entry.params as usize != args {
                    return Err(Error::arity(&slot.name, entry.params as usize, args));
                }
                if self.frames.len() >= self.max_depth {
                    return Err(Error::call_depth(&slot.name));
                }
                Ok(Called::Enter {
                    address: entry.address as usize,
                    locals: args,
                })
            }
            Some(Definition::Shape(shape)) => {
                let shape = shape.clone();
                let fields = self.stack.split_off(self.stack.len() - args);
                self.stack.push(collection::construct(&shape, fields)?);
                Ok(Called::Done(0))
            }
            None => unreachable!("only defined functions are called by number"),
        }
    }

    /// Calls a name whose variable, if there is one, has the value `callee`.
    fn call_named(&mut self, callee: &Value, function: u32, args: usize) -> Result<Called> {
        if matches!(callee, Value::Function(_)) {
            return self.call_value(callee, args);
        }
        let slot = &self.image.functions[function as usize];
        if slot.definition.is_some() {
            return self.call_slot(function, args);
        }
        match (Builtin::from_name(&slot.name), callee) {
            (Some(builtin), _) => match internal(builtin, args) {
                Some(function) => self.call_slot(function, args),
                None => self.call_builtin(builtin, args),
            },
            (None, Value::Nothing) => Err(self.undefined(&slot.name)),
            (None, value) => Err(ops::not_callable(value)),
        }
    }

    /// Calls a function that is a value, with the arguments on the stack.
    fn call_value(&mut self, callee: &Value, args: usize) -> Result<Called> {
        let Value::Function(callee) = callee else {
            return Err(ops::not_callable(callee));
        };
        match &callee.target {
            Target::Slot(function) => {
                let mut called = self.call_slot(*function, args)?;
                if let Called::Enter { locals, .. } = &mut called {
                    self.stack.extend_from_slice(&callee.captured);
                    *locals += callee.captured.len();
                }
                Ok(called)
            }
            Target::Builtin(builtin) => match internal(*builtin, args) {
                Some(function) => self.call_slot(function, args),
                None => self.call_builtin(*builtin, args),
            },
            Target::Constructor(shape) => {
                let fields = self.stack.split_off(self.stack.len() - args);
                self.stack.push(collection::construct(shape, fields)?);
                Ok(Called::Done(0))
            }
        }
    }

    fn call_builtin(&mut self, builtin: Builtin, args: usize) -> Result<Called> {
        let first = self.stack.len() - args;
        let args = &self.stack[first..];
        let value = builtin.call(args, &mut self.world)?;
        let mut spent = 0;
        if builtin.is_heavy() {
            let size = args.first().map_or(0, cost);
            spent = size.saturating_add(cost(&value));
        }
        self.stack.truncate(first);
        self.stack.push(value);
        Ok(Called::Done(spent))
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
        Value::Map(map) => (map.0.borrow().len() / ITEMS_PER_UNIT) as u32,
        Value::Set(set) => (set.0.borrow().len() / ITEMS_PER_UNIT) as u32,
        Value::Heap(heap) => (heap.0.borrow().len() / ITEMS_PER_UNIT) as u32,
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
