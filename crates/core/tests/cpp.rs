//! Exported programs must behave like the originals. Needs a C++ compiler,
//! `g++` unless the variable CXX names another, and passes without one.

mod common;

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;

use common::generator::random_program;
use common::programs::{input, programs, root};
use mandailang_core::diagnostics::ErrorCode;
use mandailang_core::export::cpp;
use mandailang_core::syntax::{Sources, parse};

/// How many random programs to compare.
const RANDOM: usize = 30;
/// Codeforces accepts 64 KB.
const MAX_SIZE: usize = 64_000;

/// Where the part of an export that starts the program begins.
const MAIN: &str = "// Deep recursion";

struct Case {
    name: String,
    source: String,
    input: String,
    expected: String,
}

fn compiler() -> String {
    std::env::var("CXX").unwrap_or_else(|_| "g++".into())
}

fn golden() -> impl Iterator<Item = Case> {
    programs().into_iter().map(|path| {
        let name = path.file_stem().unwrap().to_str().unwrap().to_string();
        let expected = root().join(format!("tests/expected/{name}.out"));
        Case {
            source: fs::read_to_string(path).unwrap(),
            input: input(&name),
            expected: fs::read_to_string(expected).unwrap(),
            name,
        }
    })
}

fn random() -> impl Iterator<Item = Case> {
    (1..).filter_map(|seed| {
        let source = random_program(seed);
        let outcome = common::run_product_briefly(&source)?;
        let error = outcome.error.map(|e| format!("--- error ---\n{e}\n"));
        Some(Case {
            name: format!("random-{seed}"),
            source,
            input: String::new(),
            expected: outcome.output + &error.unwrap_or_default(),
        })
    })
}

/// The export, or `None` if the program has no C++ version.
fn export(case: &Case) -> Option<String> {
    let program = parse(&case.source).unwrap();
    match cpp(&program, &Sources::default()) {
        Ok(code) => {
            let is_golden = !case.name.starts_with("random");
            assert!(!is_golden || code.len() < MAX_SIZE, "{}", case.name);
            Some(code)
        }
        Err(e) if e.code == ErrorCode::File => None,
        Err(e) => panic!("{}: {e}", case.name),
    }
}

/// Puts several exports in one file, each in its own namespace, since reading
/// the standard library takes most of the time. The first argument then
/// chooses the program.
fn combine(exports: &[String]) -> String {
    let mut out = String::new();
    let mut choices = String::new();
    let mut start = "";
    for (i, code) in exports.iter().enumerate() {
        let (program, main) = code.split_once(MAIN).unwrap();
        out += &program
            .replace("namespace mdl {", &format!("namespace mdl{i} {{"))
            .replace("mdl::", &format!("mdl{i}::"));
        choices += &format!("if (chosen == {i}) mdl{i}::run();\n");
        start = main;
    }
    out += "int chosen;\nnamespace mdl {\n[[noreturn]] void run() {\n";
    out += &choices;
    out += "std::abort();\n}\n}\n";
    out += MAIN;
    out += &start.replace(
        "int main() {",
        "int main(int, char** args) {\nchosen = atoi(args[1]);",
    );
    out
}

fn compile(code: &str, source: &Path) -> PathBuf {
    let binary = source.with_extension("exe");
    fs::write(source, code).unwrap();
    let compiled = Command::new(compiler())
        .args(["-std=c++17", "-O0", "-o"])
        .args([&binary, source])
        .output()
        .unwrap();
    let messages = String::from_utf8_lossy(&compiled.stderr);
    assert!(compiled.status.success(), "{messages}");
    binary
}

fn run(binary: &Path, chosen: usize, input: &str) -> String {
    let mut child = Command::new(binary)
        .arg(chosen.to_string())
        .env("MANDAILANG_SEED", common::SEED.to_string())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // A program that failed early leaves the rest unread.
    let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
    let output = child.wait_with_output().unwrap();
    let text = |bytes| String::from_utf8(bytes).unwrap().replace("\r\n", "\n");
    let mut actual = text(output.stdout);
    if !output.status.success() {
        actual += &format!("--- error ---\n{}", text(output.stderr));
    }
    actual
}

#[test]
fn exports_behave_like_the_originals() {
    if Command::new(compiler()).arg("--version").output().is_err() {
        eprintln!("skipped, because {} was not found", compiler());
        return;
    }
    let mut refused = Vec::new();
    let (mut cases, mut exports) = (Vec::new(), Vec::new());
    for case in golden().chain(random().take(RANDOM)) {
        match export(&case) {
            Some(code) => {
                cases.push(case);
                exports.push(code);
            }
            None => refused.push(case.name),
        }
    }
    assert_eq!(refused, ["text-tools"]);

    let folder = std::env::temp_dir().join(format!("mandailang-cpp-{}", std::process::id()));
    fs::create_dir_all(&folder).unwrap();
    let workers = thread::available_parallelism().map_or(2, usize::from);
    let size = cases.len().div_ceil(workers);
    thread::scope(|scope| {
        for (i, (cases, exports)) in cases.chunks(size).zip(exports.chunks(size)).enumerate() {
            let source = folder.join(format!("{i}.cpp"));
            scope.spawn(move || {
                let binary = compile(&combine(exports), &source);
                for (chosen, case) in cases.iter().enumerate() {
                    let actual = run(&binary, chosen, &case.input);
                    assert_eq!(actual, case.expected, "{}\n{}", case.name, case.source);
                }
            });
        }
    });
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn what_only_mdl_can_do_is_refused() {
    let program = parse("baen a = 1\ntuliskon args()").unwrap();
    let e = cpp(&program, &Sources::default()).unwrap_err();
    assert_eq!((e.code, e.line), (ErrorCode::File, 2));
    assert!(e.meaning.contains("args(...)"), "{e}");

    // A variable may still have that name.
    let program = parse("baen args = 1\nkarejo f()\nmulak args\nsidung\ntuliskon f()").unwrap();
    assert!(cpp(&program, &Sources::default()).is_ok());
}
