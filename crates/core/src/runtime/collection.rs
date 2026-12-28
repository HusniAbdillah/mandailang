//! Maps, sets, heaps, and records: keys, copies, fields, and neighbours.

use std::cmp::Reverse;
use std::rc::Rc;

use super::sequence::MAX_DEPTH;
use super::value::Key;
use super::{Shape, Value, ops};
use crate::MAX_SIZE;
use crate::diagnostics::{Error, Result};
use crate::syntax::BinaryOp;

/// Prepares a value to be stored in a map, set, or heap. A list that the
/// program can still reach is copied, since changing it would spoil the order.
pub fn key(value: &Value) -> Result<Key> {
    check_key(value, 0)?;
    if is_private(value) {
        Ok(Key(value.clone()))
    } else {
        copy(value).map(Key)
    }
}

/// A key as the program gets to see it.
pub(super) fn reveal(key: &Key) -> Value {
    match &key.0 {
        // The original must stay as it is; the program may change a copy.
        Value::List(_) | Value::Record(_) => copy(&key.0).expect("it was copied before"),
        simple => simple.clone(),
    }
}

fn check_key(value: &Value, depth: usize) -> Result<()> {
    let inner = |items: &mut dyn Iterator<Item = &Value>| {
        if depth >= MAX_DEPTH {
            return Err(too_deep());
        }
        for item in items {
            check_key(item, depth + 1)?;
        }
        Ok(())
    };
    match value {
        Value::List(d) => inner(&mut d.0.borrow().iter()),
        Value::Record(r) => inner(&mut r.fields.borrow().iter()),
        Value::Map(_)
        | Value::Set(_)
        | Value::Multiset(_)
        | Value::Heap(_)
        | Value::Function(_) => Err(Error::type_mismatch(
            format!(
                "{} tidak bisa menjadi kunci atau isi lugut dan heap",
                value.type_name()
            ),
            "Pakai angka, teks, atau list yang berisi angka dan teks.",
        )),
        _ => Ok(()),
    }
}

/// Whether the reference at hand is the only one, all the way down.
fn is_private(value: &Value) -> bool {
    match value {
        Value::List(d) => Rc::strong_count(d) == 1 && d.0.borrow().iter().all(is_private),
        Value::Record(r) => Rc::strong_count(r) == 1 && r.fields.borrow().iter().all(is_private),
        _ => true,
    }
}

/// Copies a value together with everything inside it.
pub fn copy(value: &Value) -> Result<Value> {
    copy_within(value, 0, &mut { MAX_SIZE })
}

/// `room` is how many more values the copy may hold.
pub(super) fn copy_within(value: &Value, depth: usize, room: &mut usize) -> Result<Value> {
    if *room == 0 {
        return Err(Error::list_too_long());
    }
    *room -= 1;
    let mut inner = |value: &Value| {
        if depth >= MAX_DEPTH {
            return Err(too_deep());
        }
        copy_within(value, depth + 1, room)
    };
    Ok(match value {
        Value::List(d) => {
            let items = d.0.borrow().iter().map(inner).collect::<Result<Vec<_>>>()?;
            Value::list(items)
        }
        Value::Record(r) => {
            let fields = r.fields.borrow().iter().map(inner).collect::<Result<_>>()?;
            Value::record(r.shape.clone(), fields)
        }
        Value::Map(m) => {
            let entries = m.0.borrow();
            let entries = entries
                .iter()
                .map(|(k, v)| Ok((Key(k.0.clone()), inner(v)?)));
            Value::map(entries.collect::<Result<_>>()?)
        }
        // Keys cannot change, so both copies may share them.
        Value::Set(s) => Value::set(s.0.borrow().iter().map(|k| Key(k.0.clone())).collect()),
        Value::Multiset(m) => Value::multiset(m.0.borrow().clone()),
        Value::Heap(h) => {
            let items = h.0.borrow();
            Value::heap(items.iter().map(|k| Reverse(Key(k.0.0.clone()))).collect())
        }
        simple => simple.clone(),
    })
}

fn too_deep() -> Error {
    Error::limit(
        "nilai yang disalin bertingkat terlalu dalam",
        "Buat isinya satu per satu di dalam satiop.",
    )
}

/// `Titik(3, 4)`
pub fn construct(shape: &Rc<Shape>, fields: Vec<Value>) -> Result<Value> {
    if fields.len() != shape.fields.len() {
        let wanted = shape.fields.len();
        return Err(Error::arity(&shape.name, wanted, wanted, fields.len()));
    }
    Ok(Value::record(shape.clone(), fields))
}

/// `target.name`. A map answers with the value under that text.
pub fn get_field(target: &Value, name: &Rc<str>) -> Result<Value> {
    match target {
        Value::Record(r) => match r.shape.position(name) {
            Some(at) => Ok(r.fields.borrow()[at].clone()),
            None => Err(no_field(r, name)),
        },
        Value::Map(m) => {
            let key = Key(Value::text(&**name));
            let found = m.0.borrow().get(&key).cloned();
            found.ok_or_else(|| Error::missing_key(&key.0))
        }
        _ => Err(not_a_record(target, name)),
    }
}

pub fn set_field(target: &Value, name: &Rc<str>, value: Value) -> Result<()> {
    let previous = match target {
        Value::Record(r) => match r.shape.position(name) {
            Some(at) => Some(std::mem::replace(&mut r.fields.borrow_mut()[at], value)),
            None => return Err(no_field(r, name)),
        },
        Value::Map(m) => m.0.borrow_mut().insert(Key(Value::text(&**name)), value),
        _ => return Err(not_a_record(target, name)),
    };
    // It may lead back to this very value, so it goes after the borrow ended.
    drop(previous);
    Ok(())
}

/// `target.name op= value`
pub fn update_field(target: &Value, name: &Rc<str>, op: BinaryOp, value: &Value) -> Result<()> {
    let current = get_field(target, name)?;
    set_field(target, name, ops::binary(op, &current, value)?)
}

fn no_field(record: &super::Record, name: &str) -> Error {
    let shape = &record.shape;
    Error::undefined_name(
        name,
        format!("Isi {} adalah {}.", shape.name, shape.fields.join(", ")),
    )
}

fn not_a_record(value: &Value, name: &str) -> Error {
    Error::type_mismatch(
        format!(
            "tanda titik di .{name} hanya untuk bontuk dan map, bukan {}",
            value.type_name()
        ),
        format!("Untuk memanggil fungsi, tambahkan kurung: .{name}()."),
    )
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Side {
    /// The largest item that is not above the value.
    Below,
    /// The smallest item that is not below the value.
    Above,
}

/// The item of a set, multiset, or map nearest to `value`, or `kosong`. For a sorted
/// list it is a position instead: -1 or the length if there is none.
pub(super) fn neighbour(name: &str, target: &Value, value: &Value, side: Side) -> Result<Value> {
    // Only used to compare, so it need not be copied.
    let wanted = Key(value.clone());
    let found = match target {
        Value::Set(s) => {
            let items = s.0.borrow();
            match side {
                Side::Below => items.range(..=wanted).next_back().map(reveal),
                Side::Above => items.range(wanted..).next().map(reveal),
            }
        }
        Value::Multiset(m) => {
            let items = m.0.borrow();
            match side {
                Side::Below => items.below(wanted).map(reveal),
                Side::Above => items.above(wanted).map(reveal),
            }
        }
        Value::Map(m) => {
            let entries = m.0.borrow();
            match side {
                Side::Below => entries.range(..=wanted).next_back(),
                Side::Above => entries.range(wanted..).next(),
            }
            .map(|(k, _)| reveal(k))
        }
        Value::List(d) => {
            let items = d.0.borrow();
            let mut mixed = false;
            let position = items.partition_point(|item| {
                let order = ops::order(item, value, 0, &mut mixed);
                order.is_lt() || side == Side::Below && order.is_eq()
            });
            if mixed {
                return Err(ops::not_comparable(name));
            }
            Some(Value::Int(position as i64 - i64::from(side == Side::Below)))
        }
        other => {
            return Err(Error::type_mismatch(
                format!(
                    "{name}(...) memerlukan lugut, map, atau list yang urut, bukan {}",
                    other.type_name()
                ),
                format!("Contoh: {name}(lugut([1, 5, 9]), 6)."),
            ));
        }
    };
    Ok(found.unwrap_or(Value::Null))
}

/// `|`, `&`, `^`, and `-` between two sets.
pub(super) fn combine_sets(op: BinaryOp, a: &super::Set, b: &super::Set) -> Option<Value> {
    let (a, b) = (a.0.borrow(), b.0.borrow());
    let shared = |k: &Key| Key(k.0.clone());
    Some(Value::set(match op {
        BinaryOp::BitOr => a.union(&b).map(shared).collect(),
        BinaryOp::BitAnd => a.intersection(&b).map(shared).collect(),
        BinaryOp::BitXor => a.symmetric_difference(&b).map(shared).collect(),
        BinaryOp::Sub => a.difference(&b).map(shared).collect(),
        _ => return None,
    }))
}
