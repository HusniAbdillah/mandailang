//! Keeps the VS Code extension in step with the language.

use std::fs;
use std::path::PathBuf;

use mandailang_core::runtime::BUILTINS;
use mandailang_core::syntax::{KEYWORDS, parse};

fn read(file: &str) -> String {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../editors/vscode");
    fs::read_to_string(root.join(file)).unwrap()
}

#[test]
fn grammar_knows_every_word() {
    let grammar = read("syntaxes/mandailang.tmLanguage.json");
    let words = grammar.split(|c: char| c != '_' && !c.is_alphanumeric());
    let words: Vec<&str> = words.collect();
    for word in KEYWORDS
        .iter()
        .map(|(w, _)| *w)
        .chain(BUILTINS.iter().map(|(w, ..)| *w))
    {
        assert!(words.contains(&word), "{word}");
    }
}

/// Fills in the placeholders the way the editor does and parses the result.
#[test]
fn snippets_are_valid_programs() {
    let snippets = read("snippets/mandailang.json");
    let mut checked = 0;
    for body in snippets
        .split("\"body\": [")
        .skip(1)
        .map(|rest| rest.split("],\n").next().unwrap())
    {
        let quoted = body.strip_prefix('"').and_then(|b| b.strip_suffix('"'));
        let lines: Vec<String> = quoted
            .unwrap()
            .split("\", \"")
            .map(|line| fill(&line.replace("\\\"", "\"")))
            .collect();
        let program = lines.join("\n");
        parse(&program).unwrap_or_else(|e| panic!("{program}\n{e}"));
        checked += 1;
    }
    assert_eq!(checked, 14);
}

fn fill(line: &str) -> String {
    let mut out = String::new();
    let mut rest = line;
    while let Some(at) = rest.find('$') {
        out.push_str(&rest[..at]);
        rest = &rest[at + 1..];
        if let Some(placeholder) = rest.strip_prefix('{') {
            let end = placeholder.find('}').unwrap();
            out.push_str(placeholder[..end].split_once(':').unwrap().1);
            rest = &placeholder[end + 1..];
        } else {
            // `$1` repeats a loop counter; `$0` marks where the cursor goes.
            if rest.starts_with('1') {
                out.push('i');
            }
            rest = &rest[1..];
        }
    }
    out + rest
}
