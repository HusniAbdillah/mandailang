//! Drives the virtual machine from the terminal.

use std::collections::hash_map::RandomState;
use std::env;
use std::hash::{BuildHasher, Hasher};
use std::io::{self, BufRead, Write};

use mandailang_core::diagnostics::Error;
use mandailang_core::engine::{Status, Vm};
use mandailang_core::syntax::parse;

use crate::{CliResult, Failure};

const BUDGET: u32 = 1_000_000;

/// Why a run ended early.
pub enum Stop {
    Program(Error),
    /// The reader of our output went away.
    OutputClosed,
}

pub fn run_source(source: &str) -> CliResult {
    let program = parse(source).map_err(|e| Failure::Program(e.to_string()))?;
    let mut vm = Vm::new(seed());
    vm.load(&program);
    match drive(&mut vm, &mut io::stdin().lock()) {
        Ok(()) | Err(Stop::OutputClosed) => Ok(()),
        Err(Stop::Program(e)) => Err(Failure::Program(e.to_string())),
    }
}

/// Runs the loaded program to its end, serving output and `sapai`.
pub fn drive(vm: &mut Vm, input: &mut impl BufRead) -> Result<(), Stop> {
    let mut stdout = io::stdout().lock();
    loop {
        let status = vm.run(BUDGET);
        stdout
            .write_all(vm.take_output().as_bytes())
            .and_then(|()| stdout.flush())
            .map_err(|_| Stop::OutputClosed)?;
        match status.map_err(Stop::Program)? {
            Status::Done => return Ok(()),
            Status::Paused => {}
            Status::NeedsInput => match read_line(input) {
                Some(line) => vm.provide_input(&line),
                None => return Err(Stop::Program(vm.abort(Error::input_exhausted()))),
            },
        }
    }
}

/// Reads one line without its terminator; `None` at the end of input.
pub fn read_line(input: &mut impl BufRead) -> Option<String> {
    let mut bytes = Vec::new();
    if input.read_until(b'\n', &mut bytes).ok()? == 0 {
        return None;
    }
    let text = String::from_utf8_lossy(&bytes);
    let text = text.trim_start_matches('\u{feff}');
    Some(text.trim_end_matches(['\r', '\n']).to_string())
}

/// `MANDAILANG_SEED` makes `parbaeni` repeatable for tests and teaching.
pub fn seed() -> u64 {
    env::var("MANDAILANG_SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        // The standard library seeds its hasher from the operating system.
        .unwrap_or_else(|| RandomState::new().build_hasher().finish())
}
