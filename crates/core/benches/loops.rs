//! Compares the virtual machine with the tree-walking baseline.
//! Run with `cargo bench`. The project requires at least a 5x speedup on loops.

use std::time::{Duration, Instant};

use mandailang_core::engine::tree::{Host, Interpreter};
use mandailang_core::engine::{Status, Vm};
use mandailang_core::syntax::{Program, parse};

const ROUNDS: usize = 7;

const PROGRAMS: [(&str, &str); 4] = [
    (
        "global loop",
        "baen i = 0\nbaen total = 0\nsalolot i < 1000000\ntotal = total + i % 7\ni = i + 1\nsidung\ntuliskon total",
    ),
    (
        "nested loop in a function",
        "karejo f(n)\nbaen total = 0\nbaen i = 0\nsalolot i < n\nbaen j = 0\nsalolot j < n\ntotal = total + i * j\nj = j + 1\nsidung\ni = i + 1\nsidung\nmulak total\nsidung\ntuliskon f(1000)",
    ),
    (
        "loop with branches",
        "karejo f(n)\nbaen i = 0\nbaen c = 0\nsalolot i < n\nanggo i % 3 == 0 sanga i % 5 == 0\nc = c + 1\nanggo inda\nc = c - 1\nsidung\ni = i + 1\nsidung\nmulak c\nsidung\ntuliskon f(1000000)",
    ),
    (
        "recursive calls",
        "karejo fib(n)\nanggo n < 2\nmulak n\nsidung\nmulak fib(n - 1) + fib(n - 2)\nsidung\ntuliskon fib(24)",
    ),
];

struct Capture(String);

impl Host for Capture {
    fn write(&mut self, text: &str) {
        self.0.push_str(text);
    }

    fn read_line(&mut self) -> Option<String> {
        None
    }
}

fn tree(program: &Program) -> String {
    let mut host = Capture(String::new());
    Interpreter::new(&mut host, 1).run(program).unwrap();
    host.0
}

fn vm(program: &Program) -> String {
    let mut vm = Vm::new(1);
    vm.load(program);
    while vm.run(u32::MAX).unwrap() != Status::Done {}
    vm.take_output()
}

/// The fastest of several rounds is the least disturbed by other processes.
fn fastest(run: impl Fn() -> String) -> (Duration, String) {
    let mut best = Duration::MAX;
    let mut output = String::new();
    for _ in 0..ROUNDS {
        let start = Instant::now();
        output = run();
        best = best.min(start.elapsed());
    }
    (best, output)
}

fn main() {
    println!("{:<28}{:>12}{:>12}{:>10}", "", "tree", "vm", "speedup");
    for (name, source) in PROGRAMS {
        let program = parse(source).unwrap();
        let (slow, expected) = fastest(|| tree(&program));
        let (fast, actual) = fastest(|| vm(&program));
        assert_eq!(actual, expected);
        println!(
            "{name:<28}{:>9.1} ms{:>9.1} ms{:>9.1}x",
            slow.as_secs_f64() * 1e3,
            fast.as_secs_f64() * 1e3,
            slow.as_secs_f64() / fast.as_secs_f64()
        );
    }
}
