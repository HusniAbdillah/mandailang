//! Re-indents a program. Only leading and trailing whitespace changes.

use crate::diagnostics::Result;
use crate::syntax::{Keyword, TokenKind, check, tokenize};

const INDENT: &str = "    ";

pub fn format(source: &str) -> Result<String> {
    // Indentation follows block structure, so the structure must be valid.
    check(source)?;
    let tokens = tokenize(source)?;
    let mut tokens = tokens.iter().peekable();

    let mut out = String::with_capacity(source.len());
    let mut blocks = 0usize;
    // The lines on which the brackets that are still open began.
    let mut brackets: Vec<u32> = Vec::new();
    let mut blank_lines = 0;

    for (number, line) in source.trim_start_matches('\u{feff}').lines().enumerate() {
        let number = number as u32 + 1;
        let mut opens = false;
        let mut dedent = false;
        // Brackets that began on one line indent what is in them once.
        let mut inside = brackets.chunk_by(|a, b| a == b).count();
        let mut first = true;

        while let Some(t) = tokens.next_if(|t| t.line == number) {
            // Inside brackets, words like `anggo` belong to a value.
            let first = std::mem::take(&mut first);
            let starts = first && brackets.is_empty();
            match &t.kind {
                TokenKind::Keyword(Keyword::If) if starts => {
                    let mut ahead = tokens.clone().map(|t| &t.kind);
                    let continues = match ahead.next() {
                        Some(TokenKind::Keyword(Keyword::Inda)) => true,
                        // The second half of a `cubo`.
                        Some(TokenKind::Keyword(Keyword::False)) => {
                            matches!(ahead.next(), Some(TokenKind::Name(_)))
                        }
                        _ => false,
                    };
                    dedent = continues;
                    opens = !continues;
                }
                TokenKind::Keyword(Keyword::Case) if starts => dedent = true,
                TokenKind::Keyword(
                    Keyword::Match
                    | Keyword::While
                    | Keyword::Repeat
                    | Keyword::For
                    | Keyword::Function
                    | Keyword::Try,
                ) if starts => opens = true,
                TokenKind::Keyword(Keyword::End) if starts => blocks -= 1,
                TokenKind::Symbol("(" | "[" | "{") => brackets.push(number),
                TokenKind::Symbol(")" | "]" | "}") => {
                    let began = brackets.pop();
                    if first {
                        let around = brackets.iter().filter(|line| Some(**line) < began);
                        inside = around
                            .copied()
                            .collect::<Vec<_>>()
                            .chunk_by(u32::eq)
                            .count();
                    }
                }
                _ => {}
            }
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

        let level = blocks - usize::from(dedent) + inside;
        out.push_str(&INDENT.repeat(level));
        out.push_str(text);
        out.push('\n');
        blocks += usize::from(opens);
    }
    Ok(out)
}
