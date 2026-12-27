//! Golden tests over `examples/`, `tests/programs/`, and `tests/problems/`.
//!
//! The CLI and WebAssembly tests check the same expected files, which is how
//! we know every platform behaves alike. After an intended change, run with
//! `UPDATE_EXPECTED=1` and review the diff.

mod common;

use std::fs;
use std::path::{Path, PathBuf};

use mandailang_core::tooling::format;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn programs() -> Vec<PathBuf> {
    let mut files = Vec::new();
    for dir in ["examples", "tests/programs", "tests/problems"] {
        for entry in fs::read_dir(root().join(dir)).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_some_and(|e| e == "mdlg") {
                files.push(path);
            }
        }
    }
    files.sort();
    files
}

#[test]
fn programs_match_their_expected_output() {
    common::with_big_stack(|| {
        let mut checked = 0;
        for path in programs() {
            let name = path.file_stem().unwrap().to_str().unwrap();
            let source = fs::read_to_string(&path).unwrap();
            let input = fs::read_to_string(root().join(format!("tests/input/{name}.in")));
            let outcome = common::run(&source, &input.unwrap_or_default());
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
