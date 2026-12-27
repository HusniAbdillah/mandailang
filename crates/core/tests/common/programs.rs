//! The programs in the repository that have an expected output.

use std::fs;
use std::path::{Path, PathBuf};

pub fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The golden programs.
pub fn programs() -> Vec<PathBuf> {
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

/// What a golden program reads.
pub fn input(name: &str) -> String {
    fs::read_to_string(root().join(format!("tests/input/{name}.in"))).unwrap_or_default()
}
