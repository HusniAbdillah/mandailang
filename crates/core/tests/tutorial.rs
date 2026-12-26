//! Runs every lesson in `docs/TUTORIAL.md` and checks the output it shows.

use std::fs;
use std::path::Path;

use mandailang_core::engine::{Status, Vm};
use mandailang_core::syntax::parse;

/// Looks like a terminal session: answers are echoed after their question.
fn transcript(source: &str, answer: Option<&str>) -> String {
    let mut vm = Vm::new(0);
    vm.load(&parse(source).expect("lesson parses"));
    let mut out = String::new();
    loop {
        let status = vm.run(u32::MAX);
        out += &vm.take_output();
        match status {
            Ok(Status::Done) => return out,
            Ok(Status::Paused) => {}
            Ok(Status::NeedsInput) => {
                let answer = answer.expect("lesson has an answer");
                vm.provide_input(answer);
                out = out + answer + "\n";
            }
            Err(e) => return format!("{out}{e}\n"),
        }
    }
}

#[test]
fn every_lesson_shows_its_real_output() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/TUTORIAL.md");
    let text = fs::read_to_string(path).unwrap();

    // Odd pieces are fenced blocks; their first line is the info string.
    let mut blocks = text.split("```").skip(1).step_by(2);
    let mut lessons = 0;
    while let Some(block) = blocks.next() {
        let (info, source) = block.split_once('\n').unwrap();
        let answer = info
            .strip_prefix("mandailang")
            .unwrap()
            .trim()
            .strip_prefix("jawaban=");
        let shown = blocks.next().unwrap().strip_prefix("hasil\n").unwrap();
        assert_eq!(transcript(source, answer), shown);
        lessons += 1;
    }
    assert_eq!(lessons, 9);
}
