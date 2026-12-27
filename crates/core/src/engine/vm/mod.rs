//! Stack-based virtual machine.
//!
//! Execution is resumable: [`Vm::run`] returns whenever it needs input or its
//! budget is used up, with all state kept on the VM's own stacks. That lets a
//! browser worker stay responsive without threads or shared memory.

mod calls;
mod dispatch;
mod fast;

use std::rc::Rc;

use super::bytecode::{Definition, Image};
use super::compiler::compile;
use crate::MAX_CALL_DEPTH;
use crate::diagnostics::{Error, Result, suggest};
use crate::runtime::{Builtin, Target, Value, World, ops};
use crate::syntax::{Program, Sources, parse_internal};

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
        compile(&parse_internal(include_str!("../prelude.mdlg")), &mut image);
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

    fn undefined_global(&self, slot: u32) -> Error {
        self.undefined(&self.image.globals[slot as usize])
    }

    fn undefined(&self, name: &str) -> Error {
        let declared = self.image.declared.iter().map(|n| &**n);
        Error::undefined_name(name, suggest::for_name(name, declared))
    }
}
