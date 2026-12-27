//! Operator semantics, shared by both engines.

use std::cmp::Ordering;
use std::collections::VecDeque;
use std::rc::Rc;

use super::sequence::{MAX_DEPTH, repeat};
use super::{Target, Text, Value, big, collection, number};
use crate::MAX_SIZE;
use crate::diagnostics::{Error, Result};
use crate::syntax::BinaryOp;

pub fn binary(op: BinaryOp, a: &Value, b: &Value) -> Result<Value> {
    if let Some(result) = number::apply(op, a, b) {
        return Ok(result);
    }
    if let Some(result) = big::apply(op, a, b) {
        return result;
    }
    Ok(match (op, a, b) {
        (BinaryOp::Eq, ..) => Value::bool(equals(a, b, 0)?),
        (BinaryOp::Ne, ..) => Value::bool(!equals(a, b, 0)?),
        (BinaryOp::Add, Value::Text(a), Value::Text(b)) => {
            let mut joined = Text::clone(a);
            append(&mut joined, b)?;
            Value::text(joined)
        }
        (BinaryOp::Add, Value::List(a), Value::List(b)) => {
            let mut joined = a.0.borrow().clone();
            extend(&mut joined, &b.0.borrow())?;
            Value::list(joined)
        }
        (BinaryOp::Mul, Value::List(_), Value::Int(times)) => repeat(a, *times)?,
        (_, Value::Text(a), Value::Text(b)) if op.is_comparison() => {
            Value::bool(op.accepts(a.cmp(b)))
        }
        (_, Value::List(_), Value::List(_)) | (_, Value::Record(_), Value::Record(_))
            if op.is_comparison() =>
        {
            let mut mixed = false;
            let order = order(a, b, 0, &mut mixed);
            if mixed {
                return Err(type_mismatch(op, a, b));
            }
            Value::bool(op.accepts(order))
        }
        (_, Value::Set(x), Value::Set(y)) => {
            collection::combine_sets(op, x, y).ok_or_else(|| type_mismatch(op, a, b))?
        }
        _ => return Err(failure(op, a, b)),
    })
}

/// `target op= right`. Text or a list that nothing else refers to grows in
/// place, which keeps building a long one piece by piece fast.
pub fn update(target: &mut Value, op: BinaryOp, right: &Value) -> Result<()> {
    if op == BinaryOp::Add
        && let (Value::Text(text), Value::Text(right)) = (&mut *target, right)
        && let Some(text) = Rc::get_mut(text)
    {
        return append(text, right);
    }
    if op == BinaryOp::Add
        && let (Value::List(list), Value::List(right)) = (&mut *target, right)
        && let Some(list) = Rc::get_mut(list)
    {
        return extend(list.0.get_mut(), &right.0.borrow());
    }
    *target = binary(op, target, right)?;
    Ok(())
}

fn extend(list: &mut VecDeque<Value>, more: &VecDeque<Value>) -> Result<()> {
    if list.len() + more.len() > MAX_SIZE {
        return Err(Error::list_too_long());
    }
    list.extend(more.iter().cloned());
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
    if op.is_bitwise() {
        return bits_failed(op, a, b);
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

/// Bits only exist in whole numbers, and a shift may be impossible.
fn bits_failed(op: BinaryOp, a: &Value, b: &Value) -> Error {
    if let (Value::Int(_), Value::Int(by)) = (a, b) {
        return if (0..64).contains(by) {
            Error::number_too_large()
        } else {
            Error::type_mismatch(
                format!("bit tidak bisa digeser sejauh {by}"),
                "Geser sejauh 0 sampai 63.",
            )
        };
    }
    Error::type_mismatch(
        format!("tanda {} hanya untuk bilangan bulat", op.symbol()),
        "Bulatkan dulu dengan hibul(...), atau pakai // 1.",
    )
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
        _ if op.is_comparison() => "Bandingkan dua nilai yang jenisnya sama.",
        _ if op.is_bitwise() => "Untuk syarat \"dan\" dan \"atau\", pakai dohot dan sanga.",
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
    let items = |a: &mut dyn Iterator<Item = &Value>,
                 b: &mut dyn Iterator<Item = &Value>,
                 mixed: &mut bool| {
        a.zip(b)
            .map(|(a, b)| order(a, b, depth + 1, mixed))
            .find(|order| order.is_ne())
    };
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
            let first_difference = items(&mut a.iter(), &mut b.iter(), mixed);
            first_difference.unwrap_or_else(|| a.len().cmp(&b.len()))
        }
        (Value::Record(a), Value::Record(b))
            if depth < MAX_DEPTH && Rc::ptr_eq(&a.shape, &b.shape) =>
        {
            if Rc::ptr_eq(a, b) {
                return Ordering::Equal;
            }
            let (a, b) = (a.fields.borrow(), b.fields.borrow());
            items(&mut a.iter(), &mut b.iter(), mixed).unwrap_or(Ordering::Equal)
        }
        (Value::Bool(a), Value::Bool(b)) => a.cmp(b),
        (Value::Null, Value::Null) => Ordering::Equal,
        _ => {
            *mixed = true;
            a.type_name().cmp(b.type_name())
        }
    }
}

pub(super) fn equals(a: &Value, b: &Value, depth: usize) -> Result<bool> {
    if let Some(order) = number::compare(a, b) {
        return Ok(order.is_eq());
    }
    let items = |a: &mut dyn ExactSizeIterator<Item = &Value>,
                 b: &mut dyn ExactSizeIterator<Item = &Value>| {
        if depth >= MAX_DEPTH {
            return Err(Error::limit(
                "nilai yang dibandingkan bertingkat terlalu dalam",
                "Bandingkan isinya satu per satu.",
            ));
        }
        if a.len() != b.len() {
            return Ok(false);
        }
        for (a, b) in a.zip(b) {
            if !equals(a, b, depth + 1)? {
                return Ok(false);
            }
        }
        Ok(true)
    };
    match (a, b) {
        (Value::Text(a), Value::Text(b)) => Ok(a == b),
        (Value::Bool(a), Value::Bool(b)) => Ok(a == b),
        (Value::Null, Value::Null) => Ok(true),
        (Value::List(a), Value::List(b)) => {
            Ok(Rc::ptr_eq(a, b) || items(&mut a.0.borrow().iter(), &mut b.0.borrow().iter())?)
        }
        (Value::Record(a), Value::Record(b)) => Ok(Rc::ptr_eq(a, b)
            || Rc::ptr_eq(&a.shape, &b.shape)
                && items(&mut a.fields.borrow().iter(), &mut b.fields.borrow().iter())?),
        (Value::Map(a), Value::Map(b)) => {
            if Rc::ptr_eq(a, b) {
                return Ok(true);
            }
            let (a, b) = (a.0.borrow(), b.0.borrow());
            Ok(a.len() == b.len()
                && a.keys().eq(b.keys())
                && items(&mut a.values(), &mut b.values())?)
        }
        (Value::Set(a), Value::Set(b)) => Ok(Rc::ptr_eq(a, b) || *a.0.borrow() == *b.0.borrow()),
        (Value::Multiset(a), Value::Multiset(b)) => {
            Ok(Rc::ptr_eq(a, b) || *a.0.borrow() == *b.0.borrow())
        }
        (Value::Heap(a), Value::Heap(b)) => Ok(Rc::ptr_eq(a, b)),
        (Value::Function(a), Value::Function(b)) => Ok(Rc::ptr_eq(a, b)
            || a.captured.is_empty()
                && b.captured.is_empty()
                && match (&a.target, &b.target) {
                    (Target::Slot(a), Target::Slot(b)) => a == b,
                    (Target::Builtin(a), Target::Builtin(b)) => a == b,
                    (Target::Constructor(a), Target::Constructor(b)) => Rc::ptr_eq(a, b),
                    _ => false,
                }),
        _ => Ok(false),
    }
}

/// For functions that sort or compare on their own.
pub(super) fn not_comparable(name: &str) -> Error {
    Error::type_mismatch(
        format!("{name}(...) menemukan nilai yang tidak bisa dibandingkan"),
        "Isinya harus angka semua, teks semua, atau list yang isinya sejenis.",
    )
}

/// `~n`
pub fn invert(n: &Value) -> Result<Value> {
    match n {
        Value::Int(n) => Ok(Value::Int(!n)),
        Value::Big(_) => Err(big::no_bits("~")),
        n => Err(Error::type_mismatch(
            format!(
                "tanda ~ hanya untuk bilangan bulat, bukan {}",
                n.type_name()
            ),
            "Untuk membalik benar/salah, pakai !.",
        )),
    }
}

/// Text made of several values, as in `"umur \(n)"`.
pub fn concat(parts: &[Value]) -> Result<Value> {
    use std::fmt::Write;
    let mut out = String::new();
    for part in parts {
        write!(out, "{part}").expect("writing to a String cannot fail");
        if out.len() > MAX_SIZE {
            return Err(Error::text_too_long());
        }
    }
    Ok(Value::text(out))
}

pub fn negate(n: &Value) -> Result<Value> {
    match n {
        Value::Int(a) => a
            .checked_neg()
            .map(Value::Int)
            .ok_or_else(Error::number_too_large),
        Value::Float(a) => Ok(Value::float(-a.get())),
        Value::Big(a) => Ok(Value::big(a.negate())),
        n => Err(Error::type_mismatch(
            format!("tanda - tidak bisa dipakai untuk {}", n.type_name()),
            "Pakai - di depan angka.",
        )),
    }
}

pub fn not(n: &Value) -> Result<Value> {
    match n {
        Value::Bool(b) => Ok(Value::bool(!b.get())),
        n => Err(Error::type_mismatch(
            format!("tanda ! tidak bisa dipakai untuk {}", n.type_name()),
            "Pakai ! di depan botul, sala, atau perbandingan dalam kurung.",
        )),
    }
}

/// Conditions and both sides of `dohot`/`sanga` must be booleans.
pub fn truthy(n: &Value) -> Result<bool> {
    match n {
        Value::Bool(b) => Ok(b.get()),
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

/// Assigning to a name that only stands for a function.
pub fn not_a_variable(name: &str) -> Error {
    Error::undefined_name(
        name,
        format!("{name} adalah fungsi. Untuk membuat variabel, tulis baen {name} = ..."),
    )
}

pub fn not_callable(value: &Value) -> Error {
    let hint = match value {
        Value::Int(_) | Value::Float(_) => "Untuk mengalikan, pakai *.",
        _ => "Yang bisa dipanggil adalah karejo, bontuk, dan fungsi bawaan.",
    };
    Error::type_mismatch(
        format!("{} tidak bisa dipanggil seperti fungsi", value.type_name()),
        hint,
    )
}
