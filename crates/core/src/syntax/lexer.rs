//! Turns source text into tokens.

use crate::diagnostics::{Error, Result};
use crate::runtime::{Value, number};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Keyword {
    Let,
    Constant,
    Print,
    Ask,
    If,
    Inda,
    Match,
    Case,
    While,
    Repeat,
    For,
    Break,
    Continue,
    Function,
    Return,
    True,
    False,
    Null,
    And,
    Or,
    Try,
    Shape,
    Use,
    End,
}

/// Every keyword. The web editor and the VS Code grammar are tested against this list.
pub const KEYWORDS: [(&str, Keyword); 24] = [
    ("baen", Keyword::Let),
    ("totop", Keyword::Constant),
    ("tuliskon", Keyword::Print),
    ("sapai", Keyword::Ask),
    ("anggo", Keyword::If),
    ("inda", Keyword::Inda),
    ("ligi", Keyword::Match),
    ("cocok", Keyword::Case),
    ("salolot", Keyword::While),
    ("ulaki", Keyword::Repeat),
    ("satiop", Keyword::For),
    ("saima", Keyword::Break),
    ("patorus", Keyword::Continue),
    ("karejo", Keyword::Function),
    ("mulak", Keyword::Return),
    ("botul", Keyword::True),
    ("sala", Keyword::False),
    ("kosong", Keyword::Null),
    ("dohot", Keyword::And),
    ("sanga", Keyword::Or),
    ("cubo", Keyword::Try),
    ("bontuk", Keyword::Shape),
    ("pake", Keyword::Use),
    ("sidung", Keyword::End),
];

/// Words of version 1.0.0. They still work, so that older programs keep
/// running, but nothing teaches or suggests them.
const OLDER_WORDS: [(&str, Keyword); 2] = [("honti", Keyword::Break), ("torus", Keyword::Continue)];

impl Keyword {
    pub fn from_word(word: &str) -> Option<Keyword> {
        KEYWORDS
            .iter()
            .chain(&OLDER_WORDS)
            .find(|(k, _)| *k == word)
            .map(|(_, v)| *v)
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
    /// Operators and punctuation, such as `+`, `<=`, `(`. In a text, `\(` and
    /// `\)` stand around a value; the text before and after them comes as
    /// separate [`TokenKind::Text`] tokens.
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

/// A symbol comes before any other symbol that it starts with. `++` and `--`
/// are not here because they only count at the end of a line.
const SYMBOLS: [&str; 44] = [
    "**=", "//=", "<<=", ">>=", "..=", "==", "!=", "<=", ">=", "+=", "-=", "*=", "/=", "%=", "&=",
    "|=", "^=", "**", "//", "<<", ">>", "..", "+", "-", "*", "/", "%", "&", "|", "^", "~", "=",
    "<", ">", "!", "(", ")", "[", "]", "{", "}", ",", ":", ".",
];

/// Newlines inside brackets are skipped, so long lists may span lines.
pub fn tokenize(source: &str) -> Result<Vec<Token>> {
    let mut out = Vec::new();
    let mut line = 1u32;
    let mut brackets = 0usize;
    let mut i = if source.starts_with('\u{feff}') { 3 } else { 0 };
    // Where the text being read begins, quote included.
    let mut text_start = None;
    // How many brackets are open inside `\( )`, counting its own.
    let mut template = None;

    loop {
        if let Some(start) = text_start.take() {
            let (text, end, value_follows) = read_text(source, i, line)?;
            let mut push = |kind, start, end| {
                out.push(Token {
                    kind,
                    line,
                    start,
                    end,
                });
            };
            if value_follows {
                push(TokenKind::Text(text), start, end - 2);
                push(TokenKind::Symbol("\\("), end - 2, end);
                brackets += 1;
                template = Some(brackets);
            } else {
                push(TokenKind::Text(text), start, end);
            }
            i = end;
            continue;
        }
        let Some(c) = source[i..].chars().next() else {
            break;
        };
        let start = i;
        let kind = match c {
            '\n' if template.is_some() => return Err(unclosed_text().at(line)),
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
            '"' if template.is_some() => {
                return Err(Error::syntax(
                    "kutip ganda tidak bisa dipakai di dalam \\( )",
                    "Simpan dulu nilainya dengan baen, lalu tulis \\(nama).",
                )
                .at(line));
            }
            '"' => {
                i += 1;
                text_start = Some(start);
                continue;
            }
            c if c.is_ascii_digit() => {
                i = number_end(source, i);
                number_token(source, start, i).map_err(|e| e.at(line))?
            }
            c if c == '_' || c.is_alphabetic() => {
                i = name_end(source, i);
                let word = &source[start..i];
                Keyword::from_word(word)
                    .map_or_else(|| TokenKind::Name(word.to_string()), TokenKind::Keyword)
            }
            ')' if template == Some(brackets) => {
                i += 1;
                brackets -= 1;
                template = None;
                text_start = Some(i);
                TokenKind::Symbol("\\)")
            }
            _ => {
                let symbol = symbol(&source[i..], c).map_err(|e| e.at(line))?;
                i += symbol.len();
                match symbol {
                    "(" | "[" | "{" => brackets += 1,
                    ")" | "]" | "}" => brackets = brackets.saturating_sub(1),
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

fn number_token(source: &str, start: usize, end: usize) -> Result<TokenKind> {
    let rest = &source[end..];
    // Two dots after a number are the range in `1..9`.
    let bad_dot = rest.starts_with('.') && !rest.starts_with("..");
    if bad_dot || rest.starts_with(|c: char| c == '_' || c.is_alphanumeric()) {
        return Err(Error::syntax(
            format!(
                "angka \"{}\" tidak ditulis dengan benar",
                &source[start..word_end(source, end)]
            ),
            "Tulis angka seperti 12 atau 3.5. Nama tidak boleh diawali angka.",
        ));
    }
    match number::parse(&source[start..end]) {
        Ok(Value::Int(n)) => Ok(TokenKind::Int(n)),
        Ok(Value::Float(n)) => Ok(TokenKind::Float(n.get())),
        _ => Err(Error::syntax(
            "angka ini terlalu besar",
            format!(
                "Bilangan bulat paling besar adalah {}. Untuk yang lebih besar, tulis big(\"...\").",
                i64::MAX
            ),
        )),
    }
}

/// The symbol that `rest`, which begins with `first`, starts with.
fn symbol(rest: &str, first: char) -> Result<&'static str> {
    let foreign = [
        ("&&", "Untuk \"dan\", tulis dohot."),
        ("||", "Untuk \"atau\", tulis sanga."),
        (";", "Hapus \";\" dan tulis satu perintah per baris."),
    ];
    for (symbol, hint) in foreign {
        if rest.starts_with(symbol) {
            return Err(Error::syntax(
                format!("tanda \"{symbol}\" tidak dipakai di MandaiLang"),
                hint,
            ));
        }
    }
    // `a --b` is a valid, if odd, way to write `a + b`.
    let ends_line = |symbol: &&str| {
        let after = rest
            .strip_prefix(*symbol)
            .map(|r| r.trim_start_matches([' ', '\t', '\r']));
        after.is_some_and(|after| after.is_empty() || after.starts_with(['\n', '#']))
    };
    if let Some(counting) = ["++", "--"].into_iter().find(ends_line) {
        return Ok(counting);
    }
    let known = SYMBOLS.iter().find(|s| rest.starts_with(**s)).copied();
    known.ok_or_else(|| unknown_char(first))
}

fn unknown_char(c: char) -> Error {
    let hint = match c {
        '\u{201c}' | '\u{201d}' | '\'' | '\u{2018}' | '\u{2019}' => {
            "Untuk teks, pakai kutip ganda lurus: \"horas\"."
        }
        '?' => {
            "Untuk memilih satu dari dua nilai, tulis anggo syarat: nilai anggo inda: nilai_lain."
        }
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

/// Reads text from `start` up to its closing quote or up to `\(`, which the
/// last part of the result tells apart. Also returns where the reading ended.
fn read_text(source: &str, start: usize, line: u32) -> Result<(String, usize, bool)> {
    let mut text = String::new();
    let mut chars = source[start..].char_indices();
    while let Some((n, c)) = chars.next() {
        match c {
            '"' => return Ok((text, start + n + 1, false)),
            '\n' => break,
            '\\' => match chars.next().map(|(_, c)| c) {
                Some('n') => text.push('\n'),
                Some('t') => text.push('\t'),
                Some('"') => text.push('"'),
                Some('\\') => text.push('\\'),
                Some('(') => return Ok((text, start + n + 2, true)),
                Some(c) if c != '\n' && c != '\r' => {
                    return Err(Error::syntax(
                        format!("\"\\{c}\" tidak dikenal di dalam teks"),
                        "Yang tersedia: \\n, \\t, \\\", \\\\, dan \\(nilai).",
                    )
                    .at(line));
                }
                _ => break,
            },
            c => text.push(c),
        }
    }
    Err(unclosed_text().at(line))
}

fn unclosed_text() -> Error {
    Error::syntax(
        "teks belum ditutup dengan kutip ganda",
        "Tambahkan \" di akhir teks, di baris yang sama.",
    )
}
