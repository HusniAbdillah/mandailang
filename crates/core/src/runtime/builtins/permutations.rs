//! Going through the orders in which items can stand.

use super::arguments::{items, list};
use crate::MAX_SIZE;
use crate::diagnostics::{Error, Result};
use crate::runtime::{Value, ops};

/// Puts a list in its next order. After the last one it starts over with the
/// first and tells so with `sala`.
pub(super) fn next_permutation(value: &Value) -> Result<Value> {
    let name = "next_permutation";
    let mut items = list(name, value, &format!("{name}(d)"))?.0.borrow_mut();
    advance(name, items.make_contiguous()).map(Value::bool)
}

/// Every order, the smallest first. Equal items do not make an order twice.
pub(super) fn permutations(value: &Value) -> Result<Value> {
    let name = "permutations";
    let mut order = items(name, Some(value))?;
    let mut mixed = false;
    order.sort_by(|a, b| ops::order(a, b, 0, &mut mixed));
    if mixed {
        return Err(ops::not_comparable(name));
    }
    // Counted first, since making them would take long before it fails.
    let (mut count, mut alike) = (1_u64, 1);
    for at in 1..order.len() {
        let repeats = ops::order(&order[at - 1], &order[at], 0, &mut mixed).is_eq();
        alike = if repeats { alike + 1 } else { 1 };
        count = count * (at as u64 + 1) / alike;
        if count * (order.len() as u64 + 1) > MAX_SIZE as u64 {
            return Err(Error::list_too_long());
        }
    }
    let mut out = Vec::with_capacity(count as usize);
    loop {
        out.push(Value::list(order.clone()));
        if !advance(name, &mut order)? {
            return Ok(Value::list(out));
        }
    }
}

/// `false` if `items` was in its last order and is now in its first.
fn advance(name: &str, items: &mut [Value]) -> Result<bool> {
    let mut mixed = false;
    let mut rises = |a: &Value, b: &Value| ops::order(a, b, 0, &mut mixed).is_lt();
    // The items behind the last rise are in descending order.
    let last_rise = (1..items.len())
        .rev()
        .find(|&at| rises(&items[at - 1], &items[at]));
    let swap = last_rise.map(|start| {
        let pivot = &items[start - 1];
        let larger = (start..items.len()).rfind(|&at| rises(pivot, &items[at]));
        (start - 1, larger.unwrap_or(start))
    });
    if mixed {
        return Err(ops::not_comparable(name));
    }
    if let Some((pivot, larger)) = swap {
        items.swap(pivot, larger);
    }
    items[last_rise.unwrap_or(0)..].reverse();
    Ok(last_rise.is_some())
}
