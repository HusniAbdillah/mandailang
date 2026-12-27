//! Writes a program as one C++ file, for contests that do not know this
//! language.
//!
//! The file starts with the needed part of `runtime/`, which has the same
//! rules as [`crate::runtime`]. Functions, variables, and blocks of the program
//! then become functions, variables, and blocks in C++. Values keep their
//! types at run time, so errors stay the same too, down to the line.
//!
//! C++ may compute the arguments of a call in any order, but not what stands
//! in braces. That is why operands are always passed as `{a, b}`.

mod builtins;
mod declarations;
mod expressions;
mod names;
mod shake;
mod spelling;
mod statements;

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use crate::diagnostics::Result;
use crate::syntax::{Function, Program, Sources};

use declarations::Declarations;
use names::Names;
use shake::shake;
use spelling::{ident, quoted};

/// The parts of the runtime, in an order that C++ accepts.
const RUNTIME: [&str; 17] = [
    include_str!("runtime/start.cpp"),
    include_str!("runtime/errors.cpp"),
    include_str!("runtime/values.cpp"),
    include_str!("runtime/characters.cpp"),
    include_str!("runtime/show.cpp"),
    include_str!("runtime/numbers.cpp"),
    include_str!("runtime/order.cpp"),
    include_str!("runtime/keys.cpp"),
    include_str!("runtime/operators.cpp"),
    include_str!("runtime/items.cpp"),
    include_str!("runtime/calls.cpp"),
    include_str!("runtime/input_output.cpp"),
    include_str!("runtime/builtins.cpp"),
    include_str!("runtime/big.cpp"),
    include_str!("runtime/divisors.cpp"),
    include_str!("runtime/permutations.cpp"),
    include_str!("runtime/run.cpp"),
];
const MAIN: &str = include_str!("runtime/main.cpp");

/// The whole C++ file. Fails if the program uses something that only `mdl`
/// can do, such as reading files.
pub fn cpp(program: &Program, sources: &Sources) -> Result<String> {
    let mut writer = Writer::new(program);
    let written = writer.program(program, sources);
    let code = written.map_err(|e| sources.place(e))?;
    let runtime = shorten(&shake(&RUNTIME.concat(), &code));
    Ok(format!(
        "// Dibuat oleh mdl cpp dari program MandaiLang.\n{runtime}\n{code}{MAIN}"
    ))
}

/// Tabs make it a fifth smaller, and the reasons behind the runtime are of no
/// use to a contest. Only the headings stay.
fn shorten(runtime: &str) -> String {
    let is_reason = |line: &str| {
        let line = line.trim_start();
        line.starts_with("//") && !line.starts_with("// ----")
    };
    let lines = runtime.split_inclusive('\n');
    let lines: String = lines.filter(|line| !is_reason(line)).collect();
    lines.replace("    ", "\t")
}

struct Writer {
    names: Names,
    declarations: Declarations,
    body: Body,
    /// Globals that have a value at this point of the main program.
    assigned: HashSet<Rc<str>>,
    /// How many names there are that only the C++ code has.
    fresh: usize,
}

/// The C++ function being written.
#[derive(Default)]
struct Body {
    code: String,
    indent: usize,
    /// Local variables and their C++ names, innermost block last. The main
    /// program has none outside its blocks.
    scopes: Vec<HashMap<Rc<str>, String>>,
    /// How many variables of each name there have been.
    counts: HashMap<String, usize>,
    /// It is not the main program.
    is_function: bool,
}

impl Writer {
    fn new(program: &Program) -> Self {
        Writer {
            names: Names::new(program),
            declarations: Declarations::default(),
            body: Body::default(),
            assigned: HashSet::new(),
            fresh: 0,
        }
    }

    /// Everything that follows the runtime.
    fn program(&mut self, program: &Program, sources: &Sources) -> Result<String> {
        let mut functions = String::new();
        for f in self.names.functions() {
            functions += &self.function(&format!("f_{}", ident(&f.name)), &f, &[])?;
        }
        self.body.indent = 1;
        self.stmts(program)?;
        let main = std::mem::take(&mut self.body.code);

        let declarations = self.declarations.write(&self.names);
        let globals: Vec<_> = self
            .names
            .globals()
            .filter(|name| !self.declarations.shared.contains(*name))
            .map(|name| format!("    V g_{};\n", ident(name)))
            .collect();
        let files: Vec<_> = sources
            .starts()
            .map(|(line, name)| format!("{{{line}, {}}}", quoted(name)))
            .collect();
        Ok(format!(
            "// ---- Program ----\n\n{declarations}\n{functions}\
             void program() {{\n{}{main}}}\n\
             const std::vector<File> files = {{{}}};\n",
            globals.concat(),
            files.join(", ")
        ))
    }

    /// A whole C++ function. `taken` are the variables it finds in its second
    /// parameter.
    fn function(&mut self, name: &str, f: &Function, taken: &[Rc<str>]) -> Result<String> {
        let outer = std::mem::replace(
            &mut self.body,
            Body {
                indent: 1,
                scopes: vec![HashMap::new()],
                is_function: true,
                ..Body::default()
            },
        );
        self.line(&format!("Frame frame({}, at);", quoted(&f.name)));
        for (i, param) in f.params.iter().enumerate() {
            let param = self.declare(param);
            self.line(&format!("V& {param} = args[{i}];"));
        }
        for (i, name) in taken.iter().enumerate() {
            let name = self.declare(name);
            self.line(&format!("V {name} = taken[{i}];"));
        }
        self.stmts(&f.body)?;
        self.line("return NOTHING;");
        let code = std::mem::replace(&mut self.body, outer).code;

        let args = if f.params.is_empty() { "" } else { " args" };
        let captured = if taken.is_empty() { "" } else { " taken" };
        Ok(format!(
            "V {name}(V*{args}, const V*{captured}, int at) {{\n{code}}}\n"
        ))
    }

    fn line(&mut self, code: &str) {
        self.body.code += &"    ".repeat(self.body.indent);
        self.body.code += code;
        self.body.code.push('\n');
    }

    /// A name that no variable of the program has.
    fn fresh(&mut self, prefix: &str) -> String {
        self.fresh += 1;
        format!("{prefix}{}", self.fresh)
    }
}
