//! Shortcuts for the most common values. Numbers dominate loops, so they are
//! handled here without going through `Result`, whose error half is large
//! enough to slow down every operation that returns it.
//!
//! Everything else is left to [`crate::runtime`].

use super::BALANCED;
use crate::runtime::{Value, big, number};
use crate::syntax::BinaryOp;

#[inline(always)]
pub(super) fn copy(value: &Value) -> Value {
    match value {
        Value::Int(n) => Value::Int(*n),
        Value::Bool(b) => Value::Bool(*b),
        other => other.clone(),
    }
}

/// Drops a value. Most own nothing, and seeing that here saves a call.
#[inline(always)]
pub(super) fn discard(value: Value) {
    if matches!(value, Value::Int(_) | Value::Bool(_) | Value::Float(_)) {
        std::mem::forget(value);
    }
}

/// Reads a list at a whole number. `None` means anything else.
#[inline(always)]
pub(super) fn item(list: &Value, index: &Value) -> Option<Value> {
    let (Value::List(list), Value::Int(index)) = (list, index) else {
        return None;
    };
    let index = usize::try_from(*index).ok()?;
    list.0.borrow().get(index).map(copy)
}

/// Writes to a list at a whole number, or gives the value back.
#[inline(always)]
pub(super) fn set_item(list: &Value, index: &Value, value: Value) -> Option<Value> {
    if let (Value::List(list), Value::Int(index)) = (list, index)
        && let Ok(index) = usize::try_from(*index)
    {
        let mut items = list.0.borrow_mut();
        if let Some(item) = items.get_mut(index) {
            let previous = std::mem::replace(item, value);
            // It may point back to this list, so end the borrow first.
            drop(items);
            discard(previous);
            return None;
        }
    }
    Some(value)
}

/// Advances the state described at [`Op::PrepareRange`].
#[inline(always)]
pub(super) fn next_in_range(state: &mut [Value]) -> Option<i64> {
    let [Value::Int(next), Value::Int(left), ..] = state else {
        unreachable!("{BALANCED}");
    };
    if *left == 0 {
        return None;
    }
    let current = *next;
    *left -= 1;
    // Only wraps after the last number, which nobody sees.
    *next = next.wrapping_add(1);
    Some(current)
}

/// Moves `source` into `target`; what remains in `source` is unspecified.
#[inline(always)]
pub(super) fn store(target: &mut Value, source: &mut Value) {
    match (&mut *target, &*source) {
        (Value::Int(t), Value::Int(s)) => *t = *s,
        _ => std::mem::swap(target, source),
    }
}

/// Budget for making a value of this size, so that a few huge ones cannot make
/// a slice run for long. Copying this much costs about one iteration.
pub(super) fn cost(value: &Value) -> u32 {
    const BYTES_PER_UNIT: usize = 512;
    const ITEMS_PER_UNIT: usize = 32;
    match value {
        Value::Text(text) => (text.as_str().len() / BYTES_PER_UNIT) as u32,
        Value::List(list) => (list.0.borrow().len() / ITEMS_PER_UNIT) as u32,
        Value::Map(map) => (map.0.borrow().len() / ITEMS_PER_UNIT) as u32,
        Value::Set(set) => (set.0.borrow().len() / ITEMS_PER_UNIT) as u32,
        Value::Multiset(items) => (items.0.borrow().len() / ITEMS_PER_UNIT) as u32,
        Value::Heap(heap) => (heap.0.borrow().len() / ITEMS_PER_UNIT) as u32,
        // Dividing or writing one is the most that a function does with it.
        Value::Big(n) => n.length() as u32,
        _ => 0,
    }
}

/// The same for an operator that made `result`.
pub(super) fn operator_cost(op: BinaryOp, left: &Value, right: &Value, result: &Value) -> u32 {
    const DIGITS_PER_UNIT: usize = 16;
    match big::work(op, left, right) {
        0 => cost(result),
        digits => (digits / DIGITS_PER_UNIT) as u32,
    }
}

/// Tells the compiler that the path which calls this is rare.
#[cold]
#[inline]
pub(super) fn unlikely() {}

/// `None` means the operation needs the general path in [`ops::binary`].
#[inline(always)]
pub(super) fn whole(op: BinaryOp, left: &Value, right: &Value) -> Option<i64> {
    match (left, right) {
        (Value::Int(x), Value::Int(y)) => number::whole(op, *x, *y),
        _ => None,
    }
}

/// Writes a number over another one. Replacing the whole value instead would
/// be slow to read back, as the parts of it are written one by one.
#[inline(always)]
pub(super) fn set_whole(target: &mut Value, n: i64) {
    match target {
        Value::Int(target) => *target = n,
        _ => *target = Value::Int(n),
    }
}
