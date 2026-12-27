//! Functions for text.

use std::fmt::Write;

use super::arguments::{items, text, wrong_type};
use crate::MAX_SIZE;
use crate::diagnostics::{Error, Result};
use crate::runtime::{Text, Value, sequence};

/// Without a separator the text is split at whitespace, however much of it.
pub(super) fn split(value: &Value, separator: Option<&Value>) -> Result<Value> {
    let example = "sarak(\"3 5\") atau sarak(\"3,5\", \",\")";
    let text = text("sarak", value, example)?;
    let separator = separator.map(|s| self::text("sarak", s, example));
    let parts: Vec<_> = match separator.transpose()?.map(Text::as_str) {
        None => text.as_str().split_whitespace().map(Value::text).collect(),
        Some("") => sequence::characters(text),
        Some(separator) => text.as_str().split(separator).map(Value::text).collect(),
    };
    Ok(Value::list(parts))
}

pub(super) fn join(value: &Value, separator: Option<&Value>) -> Result<Value> {
    let separator = separator.map(|s| text("padomu", s, "padomu(d, \" \")"));
    let separator = separator.transpose()?.map_or("", Text::as_str);
    let mut out = String::new();
    for (i, item) in items("padomu", Some(value))?.iter().enumerate() {
        if i > 0 {
            out.push_str(separator);
        }
        write!(out, "{item}").expect("writing to a String cannot fail");
        if out.len() > MAX_SIZE {
            return Err(Error::text_too_long());
        }
    }
    Ok(Value::text(out))
}

pub(super) fn replace(value: &Value, old: &Value, new: &Value) -> Result<Value> {
    let example = "gonti(\"a-b\", \"-\", \" \")";
    let (value, old, new) = (
        text("gonti", value, example)?.as_str(),
        text("gonti", old, example)?.as_str(),
        text("gonti", new, example)?.as_str(),
    );
    if old.is_empty() {
        return Err(Error::type_mismatch(
            "teks yang diganti tidak boleh kosong",
            format!("Contoh: {example}."),
        ));
    }
    // The result is measured first, since it can be far longer.
    let count = value.matches(old).count();
    if value.len() + count.saturating_mul(new.len()) > MAX_SIZE {
        return Err(Error::text_too_long());
    }
    Ok(Value::text(value.replace(old, new)))
}

pub(super) fn code_of(value: &Value) -> Result<Value> {
    let text = text("ord", value, "ord(\"a\")")?;
    match text.character(0) {
        Some(c) if text.length() == 1 => Ok(Value::Int(i64::from(u32::from(c)))),
        _ => Err(Error::type_mismatch(
            format!(
                "ord(...) memerlukan tepat satu huruf, bukan {}",
                text.length()
            ),
            "Contoh: ord(\"a\") atau ord(t[0]).",
        )),
    }
}

pub(super) fn char_of(value: &Value) -> Result<Value> {
    let code = match value {
        Value::Int(n) => u32::try_from(*n).ok().and_then(char::from_u32),
        other => return Err(wrong_type("chr", "angka", other, "chr(97)")),
    };
    code.map(Value::character).ok_or_else(|| {
        Error::type_mismatch(
            format!("tidak ada huruf dengan nomor {value}"),
            "Contoh: chr(97) adalah \"a\".",
        )
    })
}
