//! Generates random programs and requires both engines to agree on output,
//! error code, line, and message.

mod common;

use common::Outcome;
use common::generator::random_program;
use mandailang_core::syntax::parse;

/// Runs the program on both engines, unless it is invalid or takes long. The
/// tree walker cannot be stopped, so it only gets programs that end.
fn outcomes(source: &str, seed: u64) -> Option<(Outcome, Outcome)> {
    let program = parse(source).ok()?;
    let budget = 1 + (seed % 50) as u32;
    let vm = common::run_vm_briefly(&program, budget, 20_000 / budget)?;
    Some((vm, common::run_tree(&program, "")))
}

/// Leaves out lines for as long as the engines still disagree.
fn shrink(source: &str, seed: u64) -> String {
    let mut lines: Vec<&str> = source.lines().collect();
    let mut size = lines.len();
    while size > 0 {
        let mut at = 0;
        while at < lines.len() {
            let mut fewer = lines.clone();
            fewer.drain(at..lines.len().min(at + size));
            match outcomes(&fewer.join("\n"), seed) {
                Some((vm, tree)) if vm != tree => lines = fewer,
                _ => at += 1,
            }
        }
        size /= 2;
    }
    lines.join("\n")
}

#[test]
fn engines_agree_on_random_programs() {
    common::with_big_stack(|| {
        let mut finished = 0;
        for seed in 1..=4000 {
            let source = random_program(seed);
            if let Err(e) = parse(&source) {
                panic!("seed {seed}: {e}\n{source}");
            }
            let Some((vm, tree)) = outcomes(&source, seed) else {
                continue;
            };
            if vm != tree {
                let small = shrink(&source, seed);
                panic!(
                    "seed {seed}\n{small}\n{:#?}",
                    outcomes(&small, seed).unwrap()
                );
            }
            finished += usize::from(tree.error.is_none());
        }
        assert!(finished > 100, "only {finished} programs ran to the end");
    });
}
