//! Keeps the version number the same everywhere it is written.

use std::fs;
use std::path::Path;

use mandailang_core::VERSION;

#[test]
fn every_package_has_the_same_version() {
    let places = [
        ("web/package.json", format!("\"version\": \"{VERSION}\"")),
        (
            "editors/vscode/package.json",
            format!("\"version\": \"{VERSION}\""),
        ),
        ("CITATION.cff", format!("\nversion: {VERSION}\n")),
        // The release workflow takes the notes from this section.
        ("CHANGELOG.md", format!("\n## {VERSION} (")),
    ];
    for (file, expected) in places {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(file);
        let text = fs::read_to_string(path).unwrap();
        assert!(text.contains(&expected), "{file} is not at {VERSION}");
    }
}
