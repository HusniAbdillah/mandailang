//! Golden tests over `examples/`, `tests/programs/`, and `tests/problems/`.
//!
//! The CLI and WebAssembly tests check the same expected files, which is how
//! we know every platform behaves alike. After an intended change, run with
//! `UPDATE_EXPECTED=1` and review the diff.

mod common;

use std::fs;

use common::programs::{input, programs, root};
use mandailang_core::tooling::format;

#[test]
fn programs_match_their_expected_output() {
    common::with_big_stack(|| {
        let mut checked = 0;
        for path in programs() {
            let name = path.file_stem().unwrap().to_str().unwrap();
            let source = fs::read_to_string(&path).unwrap();
            let outcome = common::run(&source, &input(name));
            let mut actual = outcome.output;
            if let Some(e) = outcome.error {
                actual += &format!("--- error ---\n{e}\n");
            }

            let expected_path = root().join(format!("tests/expected/{name}.out"));
            if std::env::var_os("UPDATE_EXPECTED").is_some() {
                fs::write(&expected_path, &actual).unwrap();
            }
            let expected = fs::read_to_string(&expected_path)
                .unwrap_or_else(|_| panic!("missing {}", expected_path.display()));
            assert_eq!(actual, expected, "{name}");
            checked += 1;
        }
        assert!(checked >= 58, "only {checked} programs found");
    });
}

#[test]
fn programs_are_formatted() {
    for path in programs() {
        let source = fs::read_to_string(&path).unwrap();
        assert_eq!(format(&source).unwrap(), source, "{}", path.display());
    }
}
