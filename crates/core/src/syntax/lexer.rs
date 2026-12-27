//! Turns source text into tokens.

use crate::diagnostics::{Error, Result};
use crate::runtime::{Value, number};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Keyword {
    Let,
    Print,
    Ask,
    If,
    Inda,
    While,
    For,
    Break,
    Continue,
    Function,
    Return,
    True,
    False,
    And,
    Or,
    End,
}

/// Every keyword. The web editor and the VS Code grammar are tested against this list.
pub const KEYWORDS: [(&str, Keyword); 16] = [
    ("baen", Keyword::Let),
    ("tuliskon", Keyword::Print),
    ("sapai", Keyword::Ask),
    ("anggo", Keyword::If),
    ("inda", Keyword::Inda),
    ("salolot", Keyword::While),
    ("ganop", Keyword::For),
    ("honti", Keyword::Break),
    ("torus", Keyword::Continue),
    ("karejo", Keyword::Function),
    ("mulak", Keyword::Return),
    ("botul", Keyword::True),
    ("sala", Keyword::False),
    ("dohot", Keyword::And),
    ("sanga", Keyword::Or),
    ("sidung", Keyword::End),
];

impl Keyword {
    pub fn from_word(word: &str) -> Option<Keyword> {
        KEYWORDS.iter().find(|(k, _)| *k == word).map(|(_, v)| *v)
    }

    pub fn word(self) -> &'static str {
        KEYWORDS
            .iter()
            .find(|(_, v)| *v == self)
            .map_or("", |(k, _)| k)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    Int(i64),
    Float(f64),
    Text(String),
    Name(String),
    Keyword(Keyword),
    /// Operators and punctuation, such as `+`, `<=`, `(`.
    Symbol(&'static str),
    Newline,
    Eof,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub line: u32,
    /// Byte range in the source.
    pub start: usize,
    pub end: usize,
}

/// A symbol comes before any other symbol that it starts with.
const SYMBOLS: [&str; 31] = [
    "**=", "//=", "..=", "==", "!=", "<=", ">=", "+=", "-=", "*=", "/=", "%=", "**", "//", "..",
    "+", "-", "*", "/", "%", "=", "<", ">", "!", "(", ")", "[", "]", ",", ":", ";",
];

/// Newlines inside `( )` or `[ ]` are skipped, so long lists may span lines.
pub fn tokenize(source: &str) -> Result<Vec<Token>> {
    let mut out = Vec::new();
    let mut line = 1u32;
    let mut brackets = 0usize;
    let mut i = if source.starts_with('\u{feff}') { 3 } else { 0 };

    while let Some(c) = source[i..].chars().next() {
        let start = i;
        let kind = match c {
            '\n' => {
                i += 1;
                line += 1;
                if brackets == 0 {
                    out.push(Token {
                        kind: TokenKind::Newline,
                        line: line - 1,
                        start,
                        end: i,
                    });
                }
                continue;
            }
            '#' => {
                i += source[i..].find('\n').unwrap_or(source.len() - i);
                continue;
            }
            c if c.is_whitespace() => {
                i += c.len_utf8();
                continue;
            }
            '"' => {
                let (text, end) = read_string(source, i, line)?;
                i = end;
                TokenKind::Text(text)
            }
            c if c.is_ascii_digit() => {
                i = number_end(source, i);
                let rest = &source[i..];
                // Two dots after a number are the range in `1..9`.
                let bad_dot = rest.starts_with('.') && !rest.starts_with("..");
                if bad_dot || rest.starts_with(|c: char| c == '_' || c.is_alphanumeric()) {
                    return Err(Error::syntax(
                        format!(
                            "angka \"{}\" tidak ditulis dengan benar",
                            &source[start..word_end(source, i)]
                        ),
                        "Tulis angka seperti 12 atau 3.5; nama tidak boleh diawali angka.",
                    )
                    .at(line));
                }
                match number::parse(&source[start..i]) {
                    Ok(Value::Int(n)) => TokenKind::Int(n),
                    Ok(Value::Float(n)) => TokenKind::Float(n),
                    _ => {
                        return Err(Error::syntax(
                            "angka ini terlalu besar",
                            format!("Bilangan bulat paling besar adalah {}.", i64::MAX),
                        )
                        .at(line));
                    }
                }
            }
            c if c == '_' || c.is_alphabetic() => {
                i = name_end(source, i);
                let word = &source[start..i];
                Keyword::from_word(word)
                    .map_or_else(|| TokenKind::Name(word.to_string()), TokenKind::Keyword)
            }
            _ => {
                let rest = &source[i..];
                let symbol = SYMBOLS.iter().find(|s| rest.starts_with(**s));
                let Some(symbol) = symbol else {
                    return Err(unknown_char(c).at(line));
                };
                i += symbol.len();
                match *symbol {
                    "(" | "[" => brackets += 1,
                    ")" | "]" => brackets = brackets.saturating_sub(1),
                    ";" => {
                        return Err(Error::syntax(
                            "tanda \";\" tidak dipakai di MandaiLang",
                            "Hapus \";\" dan tulis satu perintah per baris.",
                        )
                        .at(line));
                    }
                    _ => {}
                }
                TokenKind::Symbol(symbol)
            }
        };
        out.push(Token {
            kind,
            line,
            start,
            end: i,
        });
    }
    out.push(Token {
        kind: TokenKind::Eof,
        line,
        start: i,
        end: i,
    });
    Ok(out)
}

fn unknown_char(c: char) -> Error {
    let hint = match c {
        '\u{201c}' | '\u{201d}' | '\'' | '\u{2018}' | '\u{2019}' => {
            "Untuk teks, pakai kutip ganda lurus: \"horas\"."
        }
        '&' => "Untuk \"dan\", tulis dohot.",
        '|' => "Untuk \"atau\", tulis sanga.",
        '{' | '}' => "Blok tidak memakai kurung kurawal; tutup dengan sidung.",
        _ => "Hapus tanda itu, atau taruh di dalam kutip ganda jika bagian dari teks.",
    };
    Error::syntax(format!("tanda \"{c}\" tidak dikenal"), hint)
}

fn name_end(source: &str, start: usize) -> usize {
    source[start..]
        .find(|c: char| c != '_' && !c.is_alphanumeric())
        .map_or(source.len(), |n| start + n)
}

fn word_end(source: &str, start: usize) -> usize {
    source[start..]
        .find(|c: char| c != '_' && c != '.' && !c.is_alphanumeric())
        .map_or(source.len(), |n| start + n)
}

fn number_end(source: &str, start: usize) -> usize {
    let b = source.as_bytes();
    let digit = |mut i: usize| {
        while b.get(i).is_some_and(u8::is_ascii_digit) {
            i += 1;
        }
        i
    };
    let i = digit(start);
    if b.get(i) == Some(&b'.') && b.get(i + 1).is_some_and(u8::is_ascii_digit) {
        digit(i + 1)
    } else {
        i
    }
}

fn read_string(source: &str, start: usize, line: u32) -> Result<(String, usize)> {
    let mut text = String::new();
    let mut chars = source[start + 1..].char_indices();
    while let Some((n, c)) = chars.next() {
        match c {
            '"' => return Ok((text, start + 1 + n + 1)),
            '\n' => break,
            '\\' => match chars.next().map(|(_, c)| c) {
                Some('n') => text.push('\n'),
                Some('t') => text.push('\t'),
                Some('"') => text.push('"'),
                Some('\\') => text.push('\\'),
                Some(c) if c != '\n' && c != '\r' => {
                    return Err(Error::syntax(
                        format!("\"\\{c}\" tidak dikenal di dalam teks"),
                        "Yang tersedia: \\n, \\t, \\\", dan \\\\.",
                    )
                    .at(line));
                }
                _ => break,
            },
            c => text.push(c),
        }
    }
    Err(Error::syntax(
        "teks belum ditutup dengan kutip ganda",
        "Tambahkan \" di akhir teks, di baris yang sama.",
    )
    .at(line))
}
