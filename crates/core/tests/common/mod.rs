//! Runs programs through both engines with scripted input.

// Each test file compiles this module separately and uses part of it.
#![allow(dead_code)]

pub mod generator;
pub mod programs;

use std::collections::VecDeque;

use mandailang_core::diagnostics::Error;
use mandailang_core::engine::tree::{Host, Interpreter};
use mandailang_core::engine::{Status, Vm};
use mandailang_core::syntax::{Program, parse};

pub const SEED: u64 = 7;
/// The tree walker would need gigabytes of stack for the real limit.
const DEPTH: usize = 1000;

#[derive(Debug, PartialEq)]
pub struct Outcome {
    pub output: String,
    pub error: Option<Error>,
}

struct Script<'a> {
    output: String,
    input: VecDeque<&'a str>,
}

impl Host for Script<'_> {
    fn write(&mut self, text: &str) {
        self.output.push_str(text);
    }

    fn read_line(&mut self) -> Option<String> {
        self.input.pop_front().map(str::to_string)
    }
}

pub fn run_tree(program: &Program, input: &str) -> Outcome {
    let mut host = Script {
        output: String::new(),
        input: input.lines().collect(),
    };
    let mut tree = Interpreter::new(&mut host, SEED);
    tree.max_depth = DEPTH;
    let error = tree.run(program).err();
    Outcome {
        output: host.output,
        error,
    }
}

/// `budget` controls how often the VM pauses, which must not affect results.
pub fn run_vm(program: &Program, input: &str, budget: u32) -> Outcome {
    let mut vm = Vm::new(SEED);
    vm.max_depth = DEPTH;
    drive(vm, program, input, budget, u32::MAX).expect("there is no limit")
}

/// Like `run_vm`, but gives up on programs that take too long.
pub fn run_vm_briefly(program: &Program, budget: u32, slices: u32) -> Option<Outcome> {
    let mut vm = Vm::new(SEED);
    vm.max_depth = DEPTH;
    drive(vm, program, "", budget, slices)
}

/// Runs the machine alone, as the products do.
pub fn run_product(source: &str, input: &str) -> Outcome {
    let program = parse(source).expect("the program parses");
    let vm = Vm::new(SEED);
    drive(vm, &program, input, 1_000_000, u32::MAX).expect("there is no limit")
}

/// Like `run_product`, but gives up on programs that take too long.
pub fn run_product_briefly(source: &str) -> Option<Outcome> {
    let program = parse(source).expect("the program parses");
    drive(Vm::new(SEED), &program, "", 1000, 20)
}

fn drive(mut vm: Vm, program: &Program, input: &str, budget: u32, slices: u32) -> Option<Outcome> {
    let mut slice = 0;
    let mut input = input.lines();
    vm.load(program);
    let mut output = String::new();
    let error = loop {
        let status = vm.run(budget);
        output += &vm.take_output();
        match status {
            Ok(Status::Done) => break None,
            Ok(Status::Paused) if slice == slices => return None,
            Ok(Status::Paused) => slice += 1,
            Ok(Status::NeedsInput) => match input.next() {
                Some(line) => vm.provide_input(line),
                None => vm.end_input(),
            },
            Err(e) => break Some(e),
        }
    };
    Some(Outcome { output, error })
}

/// Runs `source` on every engine, insists they agree, and returns the outcome.
pub fn run(source: &str, input: &str) -> Outcome {
    let program = match parse(source) {
        Ok(p) => p,
        Err(e) => {
            return Outcome {
                output: String::new(),
                error: Some(e),
            };
        }
    };
    let expected = run_tree(&program, input);
    for budget in [1, 3, u32::MAX] {
        assert_eq!(run_vm(&program, input, budget), expected, "{source}");
    }
    expected
}

/// The tree walker recurses natively and debug frames are large.
pub fn with_big_stack(test: impl FnOnce() + Send + 'static) {
    let thread = std::thread::Builder::new().stack_size(512 << 20);
    if let Err(panic) = thread.spawn(test).expect("thread starts").join() {
        std::panic::resume_unwind(panic);
    }
}
