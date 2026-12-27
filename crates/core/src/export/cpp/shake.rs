//! Leaves out the parts of the C++ runtime that a program does not use, since
//! contests limit the size of a submission.

use std::collections::HashMap;

/// The parts of `runtime` that `program` needs, in their original order. A
/// part is what starts in the first column, up to the next such line.
pub fn shake(runtime: &str, program: &str) -> String {
    let (head, body) = runtime
        .split_once("namespace {\n")
        .expect("the runtime opens a namespace");
    let parts = parts(body);
    // Functions can share a name.
    let mut definitions: HashMap<&str, Vec<usize>> = HashMap::new();
    let mut needed = vec![false; parts.len()];
    let mut texts = vec![program];
    for (i, part) in parts.iter().enumerate() {
        match defined(part) {
            Some(name) => definitions.entry(name).or_default().push(i),
            // Constants and the like are small enough to always stay.
            None => {
                needed[i] = true;
                texts.push(part);
            }
        }
    }
    while let Some(text) = texts.pop() {
        for i in words(text).filter_map(|w| definitions.get(w)).flatten() {
            if !std::mem::replace(&mut needed[*i], true) {
                texts.push(parts[*i]);
            }
        }
    }

    let mut out = format!("{head}namespace {{\n");
    let used = parts.iter().zip(needed).filter(|(_, needed)| *needed);
    out.extend(used.map(|(part, _)| *part));
    out
}

/// Splits code at lines that start something new. Comments belong to what
/// follows them.
fn parts(code: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let (mut start, mut at, mut has_code) = (0, 0, false);
    for line in code.split_inclusive('\n') {
        let is_blank = line.trim().is_empty();
        if has_code && !is_blank && !line.starts_with([' ', '}', ')']) {
            parts.push(&code[start..at]);
            (start, has_code) = (at, false);
        }
        has_code |= !is_blank && !line.starts_with("//");
        at += line.len();
    }
    parts.push(&code[start..]);
    parts
}

fn words(code: &str) -> impl Iterator<Item = &str> {
    code.split(|c: char| c != '_' && !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
}

/// The name that a part introduces, or `None` if it introduces several.
fn defined(part: &str) -> Option<&str> {
    let is_code = |line: &&str| !line.starts_with("//") && !line.trim().is_empty();
    let line = part.lines().find(is_code)?;
    let line = line
        .strip_prefix("[[")
        .and_then(|rest| Some(rest.split_once("]] ")?.1))
        .unwrap_or(line);
    let before = line.split('(').next()?;
    let is_constant = line.starts_with("const ") && before.contains('=');
    let many = ["enum ", "typedef ", "extern "];
    if is_constant || many.iter().any(|start| line.starts_with(start)) {
        return None;
    }
    match line.split_once("struct ") {
        Some((_, rest)) => words(rest).next(),
        None => words(line.split(['(', '{', '=', ';']).next()?).last(),
    }
}
