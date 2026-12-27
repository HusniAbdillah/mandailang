//! Lists and texts as sequences: indexing, slicing, repeating, unpacking, and
//! going through the items one by one.

use super::{Text, Value, number, ops};
use crate::MAX_SIZE;
use crate::diagnostics::{Error, Result};
use crate::syntax::BinaryOp;

/// Deeper lists are not copied or compared, which also stops at lists that
/// contain themselves.
pub(super) const MAX_DEPTH: usize = 200;

pub fn get(target: &Value, index: &Value) -> Result<Value> {
    match target {
        Value::List(d) => {
            let items = d.0.borrow();
            Ok(items[position(index, "list", items.len())?].clone())
        }
        Value::Text(t) => {
            let position = position(index, "teks", t.length())?;
            let c = t.character(position).expect("position is within the text");
            Ok(Value::character(c))
        }
        _ => Err(not_a_sequence(target)),
    }
}

pub fn set(target: &Value, index: &Value, value: Value) -> Result<()> {
    let Value::List(d) = target else {
        return Err(not_changeable(target));
    };
    let mut items = d.0.borrow_mut();
    let i = position(index, "list", items.len())?;
    let previous = std::mem::replace(&mut items[i], value);
    // The old value may point back to this list, so end the borrow first.
    drop(items);
    drop(previous);
    Ok(())
}

/// `target[index] op= value`
pub fn update(target: &Value, index: &Value, op: BinaryOp, value: &Value) -> Result<()> {
    let Value::List(d) = target else {
        return Err(not_changeable(target));
    };
    let mut items = d.0.borrow_mut();
    let i = position(index, "list", items.len())?;
    if let Some(result) = number::apply(op, &items[i], value) {
        items[i] = result;
        return Ok(());
    }
    // The operator may read this very list, so end the borrow first.
    let current = items[i].clone();
    drop(items);
    set(target, index, ops::binary(op, &current, value)?)
}

/// `target[start..end]`; without an end it runs to the last item.
pub fn slice(target: &Value, start: &Value, end: Option<&Value>, inclusive: bool) -> Result<Value> {
    let (kind, len) = match target {
        Value::List(d) => ("list", d.0.borrow().len()),
        Value::Text(t) => ("teks", t.length()),
        _ => return Err(not_a_sequence(target)),
    };
    let first = bound(start)?;
    let past = match end {
        Some(end) => bound(end)?.saturating_add(i64::from(inclusive)),
        None => len as i64,
    };
    if first < 0 || first > past || past > len as i64 {
        let range = match end {
            Some(end) if inclusive => format!("{start}..={end}"),
            Some(end) => format!("{start}..{end}"),
            None => format!("{start}.."),
        };
        let backwards = end.is_some() && first > past;
        return Err(Error::slice_out_of_range(kind, &range, backwards, len));
    }
    let range = first as usize..past as usize;
    Ok(match target {
        Value::List(d) => Value::list(d.0.borrow()[range].to_vec()),
        Value::Text(t) => Value::text(t.slice(range)),
        _ => unreachable!("checked above"),
    })
}

/// Returns the item at `cursor` and moves the cursor past it, or `None` at
/// the end. Start with 0. Items added during the loop are visited too.
pub fn next_item(target: &Value, cursor: &mut i64) -> Result<Option<Value>> {
    let at = *cursor as usize;
    Ok(match target {
        Value::List(d) => {
            *cursor += 1;
            d.0.borrow().get(at).cloned()
        }
        // The cursor is a byte offset, so that every step takes the same time.
        Value::Text(t) => t.as_str()[at..].chars().next().map(|c| {
            *cursor += c.len_utf8() as i64;
            Value::character(c)
        }),
        _ => {
            return Err(Error::type_mismatch(
                format!(
                    "ganop memerlukan list, teks, atau rentang, bukan {}",
                    target.type_name()
                ),
                "Untuk menghitung dari 0 sampai sebelum n, tulis ganop i : 0..n.",
            ));
        }
    })
}

/// First number of a range and how many numbers it has.
pub fn range(start: &Value, end: &Value, inclusive: bool) -> Result<(i64, i64)> {
    let (start, end) = (bound(start)?, bound(end)?);
    let count = i128::from(end) - i128::from(start) + i128::from(inclusive);
    // Counting that far would take centuries anyway.
    let count = count.clamp(0, i128::from(i64::MAX));
    Ok((start, count as i64))
}

/// The items of a list for `baen a, b = list`.
pub fn unpack(value: &Value, names: usize) -> Result<Vec<Value>> {
    let Value::List(d) = value else {
        return Err(Error::type_mismatch(
            format!("{names} nama memerlukan list, bukan {}", value.type_name()),
            "Contoh: baen a, b = angko(sarak(sapai)).",
        ));
    };
    let items = d.0.borrow();
    if items.len() != names {
        return Err(Error::unpack(names, items.len()));
    }
    Ok(items.clone())
}

/// `list * times`. Inner lists are copied, so that changing one row of a
/// table made this way leaves the other rows alone.
pub(super) fn repeat(list: &Value, times: i64) -> Result<Value> {
    let Value::List(d) = list else {
        unreachable!("only called for lists");
    };
    let Ok(times) = usize::try_from(times) else {
        return Err(Error::type_mismatch(
            format!("isi list tidak bisa diulang {times} kali"),
            "Pengulangnya harus 0 atau lebih.",
        ));
    };
    let mut room = MAX_SIZE;
    let items = d.0.borrow();
    let mut out = Vec::new();
    if !items.is_empty() {
        for _ in 0..times {
            for item in items.iter() {
                out.push(copy(item, 0, &mut room)?);
            }
        }
    }
    Ok(Value::list(out))
}

fn copy(value: &Value, depth: usize, room: &mut usize) -> Result<Value> {
    if *room == 0 {
        return Err(Error::list_too_long());
    }
    *room -= 1;
    let Value::List(d) = value else {
        return Ok(value.clone());
    };
    if depth >= MAX_DEPTH {
        return Err(Error::limit(
            "list yang diulang bertingkat terlalu dalam",
            "Buat isinya satu per satu di dalam ganop.",
        ));
    }
    let items = d.0.borrow();
    let items: Result<Vec<_>> = items.iter().map(|i| copy(i, depth + 1, room)).collect();
    items.map(Value::list)
}

fn position(index: &Value, kind: &str, len: usize) -> Result<usize> {
    let hint = "Tulis misalnya d[0] untuk isi pertama.";
    match index {
        Value::Int(n) => usize::try_from(*n)
            .ok()
            .filter(|n| *n < len)
            .ok_or_else(|| Error::index_out_of_range(kind, *n, len)),
        Value::Float(n) => Err(Error::type_mismatch(
            format!("indeks {kind} harus bilangan bulat, bukan {n}"),
            hint,
        )),
        _ => Err(Error::type_mismatch(
            format!("indeks {kind} harus angka, bukan {}", index.type_name()),
            hint,
        )),
    }
}

fn bound(value: &Value) -> Result<i64> {
    let found = match value {
        Value::Int(n) => return Ok(*n),
        Value::Float(n) => n.to_string(),
        _ => value.type_name().to_string(),
    };
    Err(Error::type_mismatch(
        format!("batas rentang harus bilangan bulat, bukan {found}"),
        "Contoh rentang: 0..9 atau 1..=9.",
    ))
}

fn not_a_sequence(value: &Value) -> Error {
    Error::type_mismatch(
        format!(
            "tanda [ ] hanya untuk list dan teks, bukan {}",
            value.type_name()
        ),
        "Buat list dengan kurung siku, misalnya baen d = [1, 2, 3].",
    )
}

fn not_changeable(value: &Value) -> Error {
    match value {
        Value::Text(_) => Error::type_mismatch(
            "huruf di dalam teks tidak bisa diubah",
            "Pecah dulu menjadi list dengan sarak(t, \"\"), lalu gabungkan dengan padomu(d).",
        ),
        _ => not_a_sequence(value),
    }
}

/// Used by `sarak` and by `ganop`; kept here because both walk a text.
pub(super) fn characters(text: &Text) -> Vec<Value> {
    text.as_str().chars().map(Value::character).collect()
}
