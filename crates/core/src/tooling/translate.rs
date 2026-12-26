//! Shows a program with its keywords and built-ins in Indonesian. The result
//! is for reading only; it is not a runnable program.

use crate::content::GLOSSARY;
use crate::diagnostics::Result;
use crate::syntax::{Keyword, TokenKind, tokenize};

pub fn translate(source: &str) -> Result<String> {
    let tokens = tokenize(source)?;
    let mut out = String::with_capacity(source.len());
    let mut copied = 0;
    let mut i = 0;
    while i < tokens.len() {
        let t = &tokens[i];
        let next = tokens.get(i + 1);
        let mut end = t.end;
        let word = match &t.kind {
            TokenKind::Keyword(Keyword::If)
                if next.is_some_and(|n| n.kind == TokenKind::Keyword(Keyword::Inda)) =>
            {
                i += 1;
                end = tokens[i].end;
                Some("anggo inda")
            }
            TokenKind::Keyword(k) => Some(k.word()),
            TokenKind::Name(n) if next.is_some_and(|n| n.kind == TokenKind::Symbol("(")) => {
                Some(n.as_str())
            }
            _ => None,
        };
        let entry = word.and_then(|w| GLOSSARY.iter().find(|e| e.word == w));
        if let Some(entry) = entry {
            out.push_str(&source[copied..t.start]);
            out.push_str(entry.indonesian);
            copied = end;
        }
        i += 1;
    }
    out.push_str(&source[copied..]);
    Ok(out)
}
