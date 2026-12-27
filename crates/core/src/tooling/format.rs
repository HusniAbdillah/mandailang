//! Re-indents a program. Only leading and trailing whitespace changes.

use crate::diagnostics::Result;
use crate::syntax::{Keyword, TokenKind, parse, tokenize};

const INDENT: &str = "    ";

pub fn format(source: &str) -> Result<String> {
    // Indentation follows block structure, so the structure must be valid.
    parse(source)?;
    let tokens = tokenize(source)?;
    let mut tokens = tokens.iter().peekable();

    let mut out = String::with_capacity(source.len());
    let mut blocks = 0usize;
    let mut brackets = 0usize;
    let mut blank_lines = 0;

    for (number, line) in source.trim_start_matches('\u{feff}').lines().enumerate() {
        let number = number as u32 + 1;
        let mut opens = false;
        let mut dedent = false;
        let brackets_before = brackets;
        let mut closes_bracket = false;
        let mut first = true;

        while let Some(t) = tokens.next_if(|t| t.line == number) {
            match &t.kind {
                TokenKind::Keyword(Keyword::If) if first => {
                    let is_else = tokens
                        .peek()
                        .is_some_and(|t| t.kind == TokenKind::Keyword(Keyword::Inda));
                    dedent = is_else;
                    opens = !is_else;
                }
                TokenKind::Keyword(Keyword::While | Keyword::For | Keyword::Function) if first => {
                    opens = true
                }
                TokenKind::Keyword(Keyword::End) if first => blocks -= 1,
                TokenKind::Symbol("(" | "[") => brackets += 1,
                TokenKind::Symbol(")" | "]") => {
                    brackets -= 1;
                    closes_bracket |= first;
                }
                _ => {}
            }
            first = false;
        }

        let text = line.trim();
        if text.is_empty() {
            blank_lines += 1;
            continue;
        }
        if blank_lines > 0 && !out.is_empty() {
            out.push('\n');
        }
        blank_lines = 0;

        let level =
            blocks - usize::from(dedent) + usize::from(brackets_before > 0 && !closes_bracket);
        out.push_str(&INDENT.repeat(level));
        out.push_str(text);
        out.push('\n');
        blocks += usize::from(opens);
    }
    Ok(out)
}
