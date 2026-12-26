//! Interactive mode.

use std::io::{self, BufRead, IsTerminal, Write};

use mandailang_core::VERSION;
use mandailang_core::engine::Vm;
use mandailang_core::syntax::parse_repl;

use crate::CliResult;
use crate::runner::{Stop, drive, read_line, seed};

pub fn start() -> CliResult {
    let mut input = io::stdin().lock();
    let interactive = io::stdin().is_terminal();
    let mut vm = Vm::new(seed());
    if interactive {
        println!("Horas! Mandailang {VERSION}. Ketik keluar untuk berhenti.");
    }

    while let Some(entry) = read_entry(&mut input, interactive) {
        if entry.trim() == "keluar" {
            break;
        }
        let program = match parse_repl(&entry) {
            Ok(p) => p,
            Err(e) => {
                eprintln!("{e}");
                continue;
            }
        };
        vm.load(&program);
        match drive(&mut vm, &mut input) {
            Ok(()) => {}
            Err(Stop::Program(e)) => eprintln!("{e}"),
            Err(Stop::OutputClosed) => break,
        }
    }
    Ok(())
}

/// Reads lines until they form a complete program or one that is wrong for a
/// reason other than being unfinished. Two empty lines in a row give up
/// waiting; a single one may be part of pasted code.
fn read_entry(input: &mut impl BufRead, interactive: bool) -> Option<String> {
    let mut entry = String::new();
    loop {
        if interactive {
            print!("{}", if entry.is_empty() { "mdl> " } else { "...> " });
            io::stdout().flush().ok()?;
        }
        let Some(line) = read_line(input) else {
            return (!entry.is_empty()).then_some(entry);
        };
        entry.push_str(&line);
        entry.push('\n');
        let gave_up = entry.ends_with("\n\n\n");
        let unfinished = parse_repl(&entry).is_err_and(|e| e.incomplete);
        if !unfinished || gave_up {
            return Some(entry);
        }
    }
}
