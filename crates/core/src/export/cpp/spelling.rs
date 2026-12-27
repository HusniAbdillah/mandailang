//! Names and texts as C++ spells them.

use std::fmt::Write;

/// A name with only the letters that every C++ compiler accepts.
pub fn ident(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars() {
        if c == '_' || c.is_ascii_alphanumeric() {
            out.push(c);
        } else {
            let _ = write!(out, "u{:x}_", c as u32);
        }
    }
    out
}

/// A C++ string literal.
pub fn quoted(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' | '\\' => out.extend(['\\', c]),
            '\n' => out += "\\n",
            '\t' => out += "\\t",
            // Always three digits, so that a digit may follow.
            c if c.is_ascii_control() => drop(write!(out, "\\{:03o}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}
