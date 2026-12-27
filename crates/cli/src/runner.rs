//! Drives the virtual machine from the terminal.

use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use std::{env, fs};

use mandailang_core::diagnostics::Error;
use mandailang_core::engine::{Status, Vm};
use mandailang_core::syntax::parse_with;

use crate::{CliResult, Failure, read_source};

const BUDGET: u32 = 1_000_000;

/// Why a run ended early.
pub enum Stop {
    Program(Error),
    /// The reader of our output went away.
    OutputClosed,
}

/// Runs a program with the terminal as its input and output.
pub fn run_file(file: &str, args: &[&str]) -> CliResult {
    let mut vm = load(file)?;
    vm.world.args = args.iter().map(ToString::to_string).collect();
    let (mut input, mut output) = (io::stdin().lock(), io::stdout().lock());
    match drive(&mut vm, &mut input, &mut output, None) {
        Ok(()) | Err(Stop::OutputClosed) => Ok(()),
        Err(Stop::Program(e)) => Err(Failure::Program(e.to_string())),
    }
}

/// A machine that is ready to run the program in `file`.
pub fn load(file: &str) -> Result<Vm, Failure> {
    let source = read_source(file)?;
    let mut vm = new_vm();
    vm.sources.main = fs::canonicalize(file).ok();
    let program = parse_with(&source, Some(&directory(file)), &mut vm.sources);
    vm.load(&program.map_err(|e| Failure::Program(e.to_string()))?);
    Ok(vm)
}

pub fn new_vm() -> Vm {
    let mut vm = Vm::new(seed());
    vm.world.files = true;
    vm
}

/// Where a program looks for the files it uses.
pub fn directory(file: &str) -> PathBuf {
    match Path::new(file).parent() {
        Some(parent) if parent != Path::new("") => parent.into(),
        _ => ".".into(),
    }
}

/// Runs the loaded program to its end, serving output and `sapai`.
pub fn drive(
    vm: &mut Vm,
    input: &mut impl BufRead,
    output: &mut impl Write,
    limit: Option<Duration>,
) -> Result<(), Stop> {
    let start = Instant::now();
    loop {
        let status = vm.run(BUDGET);
        output
            .write_all(vm.take_output().as_bytes())
            .and_then(|()| output.flush())
            .map_err(|_| Stop::OutputClosed)?;
        match status.map_err(Stop::Program)? {
            Status::Done => return Ok(()),
            Status::Paused => {}
            Status::NeedsInput => match read_line(input) {
                Some(line) => vm.provide_input(&line),
                None => vm.end_input(),
            },
        }
        if let Some(limit) = limit
            && start.elapsed() > limit
        {
            let error = Error::time_limit(limit.as_secs() as u32);
            return Err(Stop::Program(vm.abort(error)));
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
fn seed() -> u64 {
    env::var("MANDAILANG_SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        // The standard library seeds its hasher from the operating system.
        .unwrap_or_else(|| RandomState::new().build_hasher().finish())
}
