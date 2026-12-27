//! WebAssembly interface to the language core.
//!
//! The interface is a handful of plain functions, so no binding generator is
//! needed. To pass text in, the host calls [`mdl_input`], copies UTF-8 bytes to
//! the returned address, and calls the function that consumes them. Every
//! function that produces something leaves JSON at [`mdl_result`], which stays
//! valid until the next call. `web/src/engine/wasm.ts` is the other half.

mod json;

use std::cell::RefCell;

use mandailang_core::content::{GLOSSARY, Kind, PODA_NA_LIMA, PODA_NA_LIMA_SOURCE};
use mandailang_core::diagnostics::{Error, Result};
use mandailang_core::engine::{Status, Vm};
use mandailang_core::syntax::parse;
use mandailang_core::{VERSION, tooling};

#[derive(Default)]
struct State {
    input: Vec<u8>,
    result: String,
    vm: Option<Vm>,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::default();
}

fn with_state<T>(f: impl FnOnce(&mut State) -> T) -> T {
    STATE.with_borrow_mut(f)
}

/// Runs `f` on the text the host passed in and stores the JSON it returns.
fn respond(f: impl FnOnce(&mut Option<Vm>, &str) -> String) {
    with_state(|state| {
        let input = std::mem::take(&mut state.input);
        state.result = f(&mut state.vm, &String::from_utf8_lossy(&input));
    });
}

/// Reserves room for `len` bytes of input and returns its address.
#[unsafe(no_mangle)]
pub extern "C" fn mdl_input(len: usize) -> *mut u8 {
    with_state(|state| {
        state.input = vec![0; len];
        state.input.as_mut_ptr()
    })
}

/// Address of the latest result.
#[unsafe(no_mangle)]
pub extern "C" fn mdl_result() -> *const u8 {
    with_state(|state| state.result.as_ptr())
}

/// Length of the latest result in bytes.
#[unsafe(no_mangle)]
pub extern "C" fn mdl_result_len() -> usize {
    with_state(|state| state.result.len())
}

/// Input: a program. Prepares it for [`mdl_run`].
#[unsafe(no_mangle)]
pub extern "C" fn mdl_load(seed: u64) {
    respond(|vm, source| match parse(source) {
        Ok(program) => {
            let mut fresh = Vm::new(seed);
            fresh.load(&program);
            *vm = Some(fresh);
            progress("paused", "", None)
        }
        Err(e) => {
            *vm = None;
            progress("failed", "", Some(&e))
        }
    });
}

/// Runs for up to `budget` loop iterations and calls. The result's `status`
/// is `done`, `paused`, `needs-input`, or `failed`. `now` is the time in
/// seconds since 1970, because there is no clock in here.
#[unsafe(no_mangle)]
pub extern "C" fn mdl_run(budget: u32, now: f64) {
    respond(|vm, _| {
        let Some(vm) = vm else {
            return progress("done", "", None);
        };
        vm.world.clock = Some(now);
        let status = vm.run(budget);
        let output = vm.take_output();
        match status {
            Ok(Status::Done) => progress("done", &output, None),
            Ok(Status::Paused) => progress("paused", &output, None),
            Ok(Status::NeedsInput) => progress("needs-input", &output, None),
            Err(e) => progress("failed", &output, Some(&e)),
        }
    });
}

/// Input: the answer to the `sapai` that paused the program.
#[unsafe(no_mangle)]
pub extern "C" fn mdl_answer() {
    respond(|vm, answer| {
        if let Some(vm) = vm {
            vm.provide_input(answer);
        }
        progress("paused", "", None)
    });
}

/// Ends the program because it ran for longer than `seconds`.
#[unsafe(no_mangle)]
pub extern "C" fn mdl_time_out(seconds: u32) {
    respond(|vm, _| {
        let error = Error::time_limit(seconds);
        let error = match vm {
            Some(vm) => vm.abort(error),
            None => error.at(1),
        };
        progress("failed", "", Some(&error))
    });
}

/// Tells the `sapai` that paused the program that no answer will come.
#[unsafe(no_mangle)]
pub extern "C" fn mdl_end_input() {
    respond(|vm, _| {
        if let Some(vm) = vm {
            vm.end_input();
        }
        progress("paused", "", None)
    });
}

/// Input: a program. Result: `text` with tidy indentation, or `error`.
#[unsafe(no_mangle)]
pub extern "C" fn mdl_format() {
    respond(|_, source| text_or_error(tooling::format(source)));
}

/// Input: Latin text. Result: `text` in the Batak script.
#[unsafe(no_mangle)]
pub extern "C" fn mdl_batak_script() {
    respond(|_, text| text_or_error(Ok(tooling::to_batak_script(text))));
}

/// Result: the version, glossary, and Poda Na Lima.
#[unsafe(no_mangle)]
pub extern "C" fn mdl_about() {
    respond(|_, _| {
        let glossary = json::array(GLOSSARY.iter().map(|e| {
            json::object(&[
                ("word", e.word),
                (
                    "kind",
                    match e.kind {
                        Kind::Keyword => "keyword",
                        Kind::Builtin => "builtin",
                    },
                ),
                ("indonesian", e.indonesian),
                ("literal", e.literal),
                ("usage", e.usage),
                ("example", e.example),
                ("source", e.source.unwrap_or_default()),
            ])
        }));
        let poda =
            json::array(PODA_NA_LIMA.iter().map(|c| {
                json::object(&[("mandailing", c.mandailing), ("indonesian", c.indonesian)])
            }));
        let mut out = format!("{{\"version\":\"{VERSION}\",\"glossary\":{glossary},");
        out += &format!("\"poda\":{poda},\"podaSource\":");
        json::push_string(&mut out, PODA_NA_LIMA_SOURCE);
        out.push('}');
        out
    });
}

fn progress(status: &str, output: &str, error: Option<&Error>) -> String {
    let mut out = format!("{{\"status\":\"{status}\",\"output\":");
    json::push_string(&mut out, output);
    if let Some(e) = error {
        out += ",\"error\":";
        out += &error_object(e);
    }
    out.push('}');
    out
}

fn text_or_error(result: Result<String>) -> String {
    match result {
        Ok(text) => json::object(&[("text", &text)]),
        Err(e) => format!("{{\"error\":{}}}", error_object(&e)),
    }
}

fn error_object(e: &Error) -> String {
    let mut out = json::object(&[
        ("code", &e.code.to_string()),
        ("message", &e.message),
        ("meaning", &e.meaning),
        ("hint", &e.hint),
        // The exact text the command line prints.
        ("text", &e.to_string()),
    ]);
    out.pop();
    out += &format!(",\"line\":{}}}", e.line);
    out
}
