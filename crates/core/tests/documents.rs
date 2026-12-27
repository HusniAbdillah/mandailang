//! Runs the examples in the readmes and the documents and checks the output
//! that is printed below them.

use std::fs;
use std::path::Path;

use mandailang_core::engine::{Status, Vm};
use mandailang_core::syntax::parse;

/// Looks like a terminal session: answers are echoed after their question.
fn transcript(source: &str, answer: Option<&str>) -> String {
    let mut vm = Vm::new(0);
    vm.load(&parse(source).expect("example parses"));
    let mut out = String::new();
    loop {
        let status = vm.run(u32::MAX);
        out += &vm.take_output();
        match status {
            Ok(Status::Done) => return out,
            Ok(Status::Paused) => {}
            Ok(Status::NeedsInput) => {
                let answer = answer.expect("example has an answer");
                vm.provide_input(answer);
                out = out + answer + "\n";
            }
            Err(e) => return format!("{out}{e}\n"),
        }
    }
}

/// Checks each `mandailang` block against the `hasil` block after it and
/// returns how many there were.
fn check_examples(file: &str) -> usize {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(file);
    let text = fs::read_to_string(path).unwrap();

    // Odd pieces are fenced blocks; their first line is the info string.
    let mut blocks = text.split("```").skip(1).step_by(2);
    let mut examples = 0;
    while let Some(block) = blocks.next() {
        let (info, source) = block.split_once('\n').unwrap();
        let Some(options) = info.strip_prefix("mandailang") else {
            continue;
        };
        let answer = options.trim().strip_prefix("jawaban=");
        let shown = blocks.next().unwrap().strip_prefix("hasil\n").unwrap();
        assert_eq!(transcript(source, answer), shown, "{file}");
        examples += 1;
    }
    examples
}

#[test]
fn every_lesson_shows_its_real_output() {
    assert_eq!(check_examples("docs/TUTORIAL.md"), 16);
}

#[test]
fn every_rule_shows_its_real_output() {
    assert_eq!(check_examples("docs/SPEC.md"), 6);
}

#[test]
fn every_readme_example_shows_its_real_output() {
    assert_eq!(check_examples("README.md"), 3);
    assert_eq!(check_examples("README.en.md"), 3);
}
