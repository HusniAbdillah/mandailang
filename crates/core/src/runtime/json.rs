//! JSON text to values and back.

use std::collections::BTreeMap;
use std::fmt::Write;

use super::number::ParseError;
use super::sequence::MAX_DEPTH;
use super::value::Key;
use super::{Value, number};
use crate::MAX_SIZE;
use crate::diagnostics::{Error, Result};

pub(super) fn write(value: &Value) -> Result<Value> {
    let mut out = String::new();
    write_value(value, &mut out, 0)?;
    Ok(Value::text(out))
}

fn write_value(value: &Value, out: &mut String, depth: usize) -> Result<()> {
    if depth >= MAX_DEPTH {
        return Err(Error::limit(
            "nilai yang dijadikan JSON bertingkat terlalu dalam",
            "Periksa apakah ada list atau map yang berisi dirinya sendiri.",
        ));
    }
    if out.len() > MAX_SIZE {
        return Err(Error::text_too_long());
    }
    match value {
        Value::Int(_) | Value::Float(_) | Value::Big(_) => {
            write!(out, "{value}").expect("writing to a String cannot fail");
        }
        Value::Text(t) => write_text(t.as_str(), out),
        Value::Bool(b) => out.push_str(if b.get() { "true" } else { "false" }),
        Value::Null => out.push_str("null"),
        Value::List(d) => {
            out.push('[');
            for (i, item) in d.0.borrow().iter().enumerate() {
                separate(out, i);
                write_value(item, out, depth + 1)?;
            }
            out.push(']');
        }
        Value::Set(s) => {
            out.push('[');
            for (i, item) in s.0.borrow().iter().enumerate() {
                separate(out, i);
                write_value(&item.0, out, depth + 1)?;
            }
            out.push(']');
        }
        Value::Multiset(m) => {
            out.push('[');
            for (i, item) in m.0.borrow().iter().enumerate() {
                separate(out, i);
                write_value(&item.0, out, depth + 1)?;
            }
            out.push(']');
        }
        Value::Map(m) => {
            out.push('{');
            for (i, (key, value)) in m.0.borrow().iter().enumerate() {
                separate(out, i);
                write_entry(&key.0.to_string(), value, out, depth)?;
            }
            out.push('}');
        }
        Value::Record(r) => {
            out.push('{');
            let fields = r.fields.borrow();
            for (i, (name, value)) in r.shape.fields.iter().zip(fields.iter()).enumerate() {
                separate(out, i);
                write_entry(name, value, out, depth)?;
            }
            out.push('}');
        }
        Value::Heap(_) | Value::Function(_) | Value::Nothing => {
            return Err(Error::type_mismatch(
                format!("{} tidak bisa menjadi JSON", value.type_name()),
                "JSON hanya memuat angka, teks, benar/salah, kosong, list, dan map.",
            ));
        }
    }
    Ok(())
}

fn separate(out: &mut String, position: usize) {
    if position > 0 {
        out.push_str(", ");
    }
}

fn write_entry(key: &str, value: &Value, out: &mut String, depth: usize) -> Result<()> {
    write_text(key, out);
    out.push_str(": ");
    write_value(value, out, depth + 1)
}

fn write_text(text: &str, out: &mut String) {
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            c if c < ' ' => {
                write!(out, "\\u{:04x}", u32::from(c)).expect("writing to a String cannot fail");
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

pub(super) fn read(text: &str) -> Result<Value> {
    let mut reader = Reader { text, at: 0 };
    let value = reader.value(0)?;
    reader.skip_space();
    if reader.at < text.len() {
        return Err(reader.wrong());
    }
    Ok(value)
}

struct Reader<'a> {
    text: &'a str,
    /// Byte offset of the next character.
    at: usize,
}

impl Reader<'_> {
    fn rest(&self) -> &str {
        &self.text[self.at..]
    }

    fn wrong(&self) -> Error {
        let position = self.text[..self.at].chars().count() + 1;
        let found = match self.rest().chars().next() {
            Some(c) => format!("ada \"{c}\" yang tidak pada tempatnya di huruf ke-{position}"),
            None => "teksnya terpotong sebelum selesai".into(),
        };
        Error::not_json(found)
    }

    fn skip_space(&mut self) {
        let rest = self.rest();
        self.at += rest.len() - rest.trim_start_matches([' ', '\t', '\n', '\r']).len();
    }

    fn eat(&mut self, expected: &str) -> bool {
        let found = self.rest().starts_with(expected);
        if found {
            self.at += expected.len();
        }
        found
    }

    fn value(&mut self, depth: usize) -> Result<Value> {
        if depth >= MAX_DEPTH {
            return Err(Error::limit(
                "JSON-nya bertingkat terlalu dalam",
                format!("Paling dalam {MAX_DEPTH} tingkat."),
            ));
        }
        self.skip_space();
        for (word, value) in [
            ("null", Value::Null),
            ("true", Value::bool(true)),
            ("false", Value::bool(false)),
        ] {
            if self.eat(word) {
                return Ok(value);
            }
        }
        match self.rest().chars().next() {
            Some('"') => self.text().map(Value::text),
            Some('[') => {
                let mut items = Vec::new();
                self.items("]", |reader| {
                    items.push(reader.value(depth + 1)?);
                    Ok(())
                })?;
                Ok(Value::list(items))
            }
            Some('{') => {
                let mut entries = BTreeMap::new();
                self.items("}", |reader| {
                    reader.skip_space();
                    let key = Key(Value::text(reader.text()?));
                    reader.skip_space();
                    if !reader.eat(":") {
                        return Err(reader.wrong());
                    }
                    entries.insert(key, reader.value(depth + 1)?);
                    Ok(())
                })?;
                Ok(Value::map(entries))
            }
            _ => self.number(),
        }
    }

    /// Reads what stands between two brackets, separated by commas.
    fn items(&mut self, closer: &str, mut item: impl FnMut(&mut Self) -> Result<()>) -> Result<()> {
        self.at += 1;
        self.skip_space();
        if self.eat(closer) {
            return Ok(());
        }
        loop {
            item(self)?;
            self.skip_space();
            if self.eat(closer) {
                return Ok(());
            }
            if !self.eat(",") {
                return Err(self.wrong());
            }
        }
    }

    fn number(&mut self) -> Result<Value> {
        let rest = self.rest();
        let length = rest
            .find(|c: char| !matches!(c, '0'..='9' | '-' | '+' | '.' | 'e' | 'E'))
            .unwrap_or(rest.len());
        let written = &rest[..length];
        let digits = written.strip_prefix('-').unwrap_or(written);
        let value = if !digits.starts_with(|c: char| c.is_ascii_digit()) {
            None
        } else if written.contains(['e', 'E']) {
            written.parse().ok().map(number::from_float)
        } else {
            match number::parse(written) {
                Ok(value) => Some(Some(value)),
                Err(ParseError::TooLarge) => Some(None),
                Err(ParseError::Malformed) => None,
            }
        };
        let Some(value) = value else {
            return Err(self.wrong());
        };
        let value = value.ok_or_else(Error::number_too_large)?;
        self.at += length;
        Ok(value)
    }

    fn text(&mut self) -> Result<String> {
        if !self.eat("\"") {
            return Err(self.wrong());
        }
        let mut out = String::new();
        loop {
            let Some(c) = self.rest().chars().next() else {
                return Err(self.wrong());
            };
            match c {
                '"' => {
                    self.at += 1;
                    return Ok(out);
                }
                '\\' => out.push(self.escape()?),
                c if c < ' ' => return Err(self.wrong()),
                c => {
                    self.at += c.len_utf8();
                    out.push(c);
                }
            }
        }
    }

    fn escape(&mut self) -> Result<char> {
        let start = self.at;
        self.at += 1;
        let c = match self.rest().chars().next() {
            Some('u') => {
                self.at += 1;
                let first = self.hex()?;
                // Characters beyond U+FFFF are written as two halves.
                let code = if (0xd800..0xdc00).contains(&first) && self.eat("\\u") {
                    let second = self.hex()?;
                    0x10000 + ((first - 0xd800) << 10) + (second.wrapping_sub(0xdc00) & 0x3ff)
                } else {
                    first
                };
                return Ok(char::from_u32(code).unwrap_or(char::REPLACEMENT_CHARACTER));
            }
            Some('n') => '\n',
            Some('t') => '\t',
            Some('r') => '\r',
            Some('b') => '\u{8}',
            Some('f') => '\u{c}',
            Some(c @ ('"' | '\\' | '/')) => c,
            _ => {
                self.at = start;
                return Err(self.wrong());
            }
        };
        self.at += 1;
        Ok(c)
    }

    fn hex(&mut self) -> Result<u32> {
        let digits = self.rest().get(..4);
        let digits = digits.filter(|d| d.bytes().all(|b| b.is_ascii_hexdigit()));
        let code = digits.and_then(|d| u32::from_str_radix(d, 16).ok());
        let code = code.ok_or_else(|| self.wrong())?;
        self.at += 4;
        Ok(code)
    }
}
