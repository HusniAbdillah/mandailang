//! Checks what a function was given.

use crate::diagnostics::{Error, Result};
use crate::runtime::{List, Text, Value, sequence};

pub(super) fn wrong_type(name: &str, wanted: &str, found: &Value, example: &str) -> Error {
    Error::type_mismatch(
        format!(
            "{name}(...) memerlukan {wanted}, bukan {}",
            found.type_name()
        ),
        format!("Contoh: {example}."),
    )
}

pub(super) fn list<'a>(name: &str, value: &'a Value, example: &str) -> Result<&'a List> {
    match value {
        Value::List(d) => Ok(d),
        other => Err(Error::type_mismatch(
            format!("{name}(...) memerlukan list, bukan {}", other.type_name()),
            format!("Contoh: {example}, dengan d sebuah list."),
        )),
    }
}

pub(super) fn text<'a>(name: &str, value: &'a Value, example: &str) -> Result<&'a Text> {
    match value {
        Value::Text(t) => Ok(t),
        other => Err(wrong_type(name, "teks", other, example)),
    }
}

pub(super) fn decimal(name: &str, value: &Value) -> Result<f64> {
    match value {
        Value::Int(n) => Ok(*n as f64),
        Value::Float(n) => Ok(n.get()),
        other => Err(wrong_type(name, "angka", other, &format!("{name}(2.5)"))),
    }
}

pub(super) fn whole_number(name: &str, value: &Value) -> Result<i64> {
    let found = match value {
        Value::Int(n) => return Ok(*n),
        Value::Float(n) => n.get().to_string(),
        other => other.type_name().to_string(),
    };
    Err(Error::type_mismatch(
        format!("{name}(...) memerlukan bilangan bulat, bukan {found}"),
        format!("Contoh: {name}(12, 18)."),
    ))
}

/// Every item of a collection, or nothing without one.
pub(super) fn items(name: &str, collection: Option<&Value>) -> Result<Vec<Value>> {
    Ok(match collection {
        None => Vec::new(),
        Some(Value::List(d)) => d.0.borrow().iter().cloned().collect(),
        Some(Value::Text(t)) => sequence::characters(t),
        Some(other) => sequence::snapshot(other, false).ok_or_else(|| {
            wrong_type(
                name,
                "list, teks, map, atau lugut",
                other,
                &format!("{name}([3, 1, 2])"),
            )
        })?,
    })
}
