//! Operator semantics, shared by both engines.

use std::cmp::Ordering;
use std::rc::Rc;

use super::sequence::{MAX_DEPTH, repeat};
use super::{Text, Value, number};
use crate::MAX_SIZE;
use crate::diagnostics::{Error, Result};
use crate::syntax::BinaryOp;

pub fn binary(op: BinaryOp, a: &Value, b: &Value) -> Result<Value> {
    if let Some(result) = number::apply(op, a, b) {
        return Ok(result);
    }
    Ok(match (op, a, b) {
        (BinaryOp::Eq, ..) => Value::Bool(equals(a, b, 0)?),
        (BinaryOp::Ne, ..) => Value::Bool(!equals(a, b, 0)?),
        (BinaryOp::Add, Value::Text(a), Value::Text(b)) => {
            let mut joined = Text::clone(a);
            append(&mut joined, b)?;
            Value::text(joined)
        }
        (BinaryOp::Mul, Value::List(_), Value::Int(times)) => repeat(a, *times)?,
        (_, Value::Text(a), Value::Text(b)) if op.is_comparison() => {
            Value::Bool(op.accepts(a.cmp(b)))
        }
        _ => return Err(failure(op, a, b)),
    })
}

/// `target op= right`. Text that nothing else refers to grows in place, which
/// keeps building a long text piece by piece fast.
pub fn update(target: &mut Value, op: BinaryOp, right: &Value) -> Result<()> {
    if op == BinaryOp::Add
        && let (Value::Text(text), Value::Text(right)) = (&mut *target, right)
        && let Some(text) = Rc::get_mut(text)
    {
        return append(text, right);
    }
    *target = binary(op, target, right)?;
    Ok(())
}

fn append(text: &mut Text, more: &Text) -> Result<()> {
    if text.as_str().len() + more.as_str().len() > MAX_SIZE {
        return Err(Error::text_too_long());
    }
    text.push(more);
    Ok(())
}

/// Explains why an operator has no result for these values.
fn failure(op: BinaryOp, a: &Value, b: &Value) -> Error {
    let is_number = |v: &Value| matches!(v, Value::Int(_) | Value::Float(_));
    if !is_number(a) || !is_number(b) {
        return type_mismatch(op, a, b);
    }
    let divides = matches!(op, BinaryOp::Div | BinaryOp::FloorDiv | BinaryOp::Rem);
    let is_zero = |v: &Value| matches!(v, Value::Int(0));
    let is_negative = |v: &Value| number::compare(v, &Value::Int(0)) == Some(Ordering::Less);
    if divides && is_zero(b) || op == BinaryOp::Pow && is_zero(a) && is_negative(b) {
        Error::division_by_zero()
    } else if op == BinaryOp::Pow && is_negative(a) && matches!(b, Value::Float(_)) {
        Error::type_mismatch(
            format!("angka negatif tidak bisa dipangkatkan dengan pecahan {b}"),
            "Pastikan angkanya 0 atau lebih sebelum mencari akarnya.",
        )
    } else {
        Error::number_too_large()
    }
}

fn type_mismatch(op: BinaryOp, a: &Value, b: &Value) -> Error {
    let has_text = matches!((a, b), (Value::Text(_), _) | (_, Value::Text(_)));
    let hint = match (op, a) {
        (BinaryOp::Add, _) if has_text => {
            "Ubah dulu ke teks dengan tulisan(...), misalnya \"umur \" + tulisan(12)."
        }
        (BinaryOp::Add, Value::List(_)) => "Untuk menambah isi list, pakai tamba(list, nilai).",
        (BinaryOp::Add, _) => "Tanda + hanya untuk angka dengan angka, atau teks dengan teks.",
        (BinaryOp::Mul, _) if !has_text => {
            "Kedua sisinya harus angka. Untuk mengulang isi list, tulis [0] * 5."
        }
        _ if op.is_comparison() => "Bandingkan dua angka atau dua teks.",
        _ => "Kedua sisinya harus angka.",
    };
    let hint = if has_text && op != BinaryOp::Add {
        format!("{hint} Ubah teks ke angka dengan angko(...).")
    } else {
        hint.to_string()
    };
    Error::type_mismatch(
        format!(
            "tanda {} tidak bisa dipakai untuk {} dan {}",
            op.symbol(),
            a.type_name(),
            b.type_name()
        ),
        hint,
    )
}

/// Orders any two values, so that sorting is well defined even when the types
/// are mixed. `mixed` is set if it had to order values that a program may not
/// compare; the caller then discards the result.
pub(super) fn order(a: &Value, b: &Value, depth: usize, mixed: &mut bool) -> Ordering {
    if let Some(order) = number::compare(a, b) {
        return order;
    }
    match (a, b) {
        (Value::Text(a), Value::Text(b)) => a.cmp(b),
        (Value::List(a), Value::List(b)) if depth < MAX_DEPTH => {
            if Rc::ptr_eq(a, b) {
                return Ordering::Equal;
            }
            let (a, b) = (a.0.borrow(), b.0.borrow());
            let first_difference = a
                .iter()
                .zip(b.iter())
                .map(|(a, b)| order(a, b, depth + 1, mixed))
                .find(|order| order.is_ne());
            first_difference.unwrap_or_else(|| a.len().cmp(&b.len()))
        }
        _ => {
            *mixed = true;
            a.type_name().cmp(b.type_name())
        }
    }
}

fn equals(a: &Value, b: &Value, depth: usize) -> Result<bool> {
    if let Some(order) = number::compare(a, b) {
        return Ok(order.is_eq());
    }
    Ok(match (a, b) {
        (Value::Text(a), Value::Text(b)) => a == b,
        (Value::Bool(a), Value::Bool(b)) => a == b,
        (Value::List(a), Value::List(b)) => {
            if Rc::ptr_eq(a, b) {
                return Ok(true);
            }
            if depth >= MAX_DEPTH {
                return Err(Error::limit(
                    "list yang dibandingkan bertingkat terlalu dalam",
                    "Bandingkan isinya satu per satu.",
                ));
            }
            let (a, b) = (a.0.borrow(), b.0.borrow());
            if a.len() != b.len() {
                return Ok(false);
            }
            for (a, b) in a.iter().zip(b.iter()) {
                if !equals(a, b, depth + 1)? {
                    return Ok(false);
                }
            }
            true
        }
        _ => false,
    })
}

pub fn negate(n: &Value) -> Result<Value> {
    match n {
        Value::Int(a) => a
            .checked_neg()
            .map(Value::Int)
            .ok_or_else(Error::number_too_large),
        Value::Float(a) => Ok(Value::Float(-a)),
        n => Err(Error::type_mismatch(
            format!("tanda - tidak bisa dipakai untuk {}", n.type_name()),
            "Pakai - di depan angka.",
        )),
    }
}

pub fn not(n: &Value) -> Result<Value> {
    match n {
        Value::Bool(b) => Ok(Value::Bool(!b)),
        n => Err(Error::type_mismatch(
            format!("tanda ! tidak bisa dipakai untuk {}", n.type_name()),
            "Pakai ! di depan botul, sala, atau perbandingan dalam kurung.",
        )),
    }
}

/// Conditions and both sides of `dohot`/`sanga` must be booleans.
pub fn truthy(n: &Value) -> Result<bool> {
    match n {
        Value::Bool(b) => Ok(*b),
        n => Err(Error::type_mismatch(
            format!("di sini perlu benar/salah, tetapi isinya {}", n.type_name()),
            "Tulis perbandingan, misalnya x > 0 atau x == \"ya\".",
        )),
    }
}

/// Raised when a function without `mulak` is used as a value.
pub fn missing_value(function: &str, builtin: bool) -> Error {
    let hint = if builtin {
        format!("Panggil {function}(...) di baris sendiri, lalu pakai listnya.")
    } else {
        format!("Tambahkan mulak di dalam {function}, atau panggil di baris sendiri.")
    };
    Error::type_mismatch(format!("{function}(...) tidak mengembalikan nilai"), hint)
}
