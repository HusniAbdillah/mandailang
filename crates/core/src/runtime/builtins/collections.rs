//! Functions for lists, maps, sets, multisets, and heaps.

use std::cmp::Ordering;
use std::collections::BTreeMap;

use super::arguments::{list, text, wrong_type};
use crate::MAX_SIZE;
use crate::diagnostics::{Error, Result};
use crate::runtime::collection::{key, reveal};
use crate::runtime::value::Key;
use crate::runtime::{Value, ops, sequence};

pub(super) fn length(value: &Value) -> Result<Value> {
    let length = match value {
        Value::Text(t) => t.length(),
        Value::List(d) => d.0.borrow().len(),
        Value::Map(m) => m.0.borrow().len(),
        Value::Set(s) => s.0.borrow().len(),
        Value::Multiset(m) => m.0.borrow().len(),
        Value::Heap(h) => h.0.borrow().len(),
        other => {
            return Err(Error::type_mismatch(
                format!(
                    "bahat(...) memerlukan teks atau list, bukan {}",
                    other.type_name()
                ),
                "Contoh: bahat(\"horas\") atau bahat([1, 2, 3]).",
            ));
        }
    };
    Ok(Value::Int(length as i64))
}

/// `bahat(collection, item)`: how often an item is in it.
pub(super) fn count(target: &Value, item: &Value) -> Result<Value> {
    let example = "bahat([4, 7, 4], 4)";
    let count = match target {
        Value::Multiset(m) => m.0.borrow().count(&Key(item.clone())),
        Value::List(d) => {
            let mut count = 0;
            for candidate in d.0.borrow().iter() {
                count += usize::from(ops::equals(candidate, item, 0)?);
            }
            count
        }
        Value::Text(t) => {
            let part = text("bahat", item, "bahat(\"horas\", \"a\")")?.as_str();
            if part.is_empty() {
                return Err(Error::type_mismatch(
                    "teks yang dihitung tidak boleh kosong",
                    "Untuk banyaknya huruf, tulis bahat(t).",
                ));
            }
            t.as_str().matches(part).count()
        }
        other => {
            let wanted = "list, teks, atau multiset";
            return Err(wrong_type("bahat", wanted, other, example));
        }
    };
    Ok(Value::Int(count as i64))
}

pub(super) fn map(pairs: Option<&Value>) -> Result<Value> {
    let example = "map([[\"a\", 1], [\"b\", 2]])";
    let entries = match pairs {
        None => BTreeMap::new(),
        Some(Value::Map(m)) => {
            let entries = m.0.borrow();
            entries
                .iter()
                .map(|(k, v)| (Key(k.0.clone()), v.clone()))
                .collect()
        }
        Some(pairs) => {
            let pair = |pair: &Value| match pair {
                Value::List(d) if d.0.borrow().len() == 2 => {
                    let pair = d.0.borrow();
                    Ok((key(&pair[0])?, pair[1].clone()))
                }
                other => Err(wrong_type("map", "list berisi pasangan", other, example)),
            };
            let pairs = list("map", pairs, example)?.0.borrow();
            pairs.iter().map(pair).collect::<Result<_>>()?
        }
    };
    Ok(Value::map(entries))
}

/// `tamba(collection, item)` or `tamba(list, position, item)`
pub(super) fn push(args: &[Value]) -> Result<Value> {
    if length(&args[0]).is_ok_and(|n| matches!(n, Value::Int(n) if n as usize >= MAX_SIZE)) {
        return Err(Error::list_too_long());
    }
    match args {
        [target, position, item] => {
            let example = "tamba(d, 0, 4)";
            let mut items = list("tamba", target, example)?.0.borrow_mut();
            let len = items.len();
            let Value::Int(at) = position else {
                return Err(wrong_type(
                    "tamba",
                    "posisi berupa angka",
                    position,
                    example,
                ));
            };
            let at = usize::try_from(*at).ok().filter(|at| *at <= len);
            let at = at.ok_or_else(|| {
                let position = position.to_string();
                Error::slice_out_of_range("list", &position, false, len)
            })?;
            items.insert(at, item.clone());
        }
        [Value::Set(s), item] => {
            s.0.borrow_mut().insert(key(item)?);
        }
        [Value::Multiset(m), item] => m.0.borrow_mut().insert(key(item)?),
        [Value::Heap(h), item] => h.0.borrow_mut().push(std::cmp::Reverse(key(item)?)),
        [Value::Map(_), _] => {
            return Err(Error::type_mismatch(
                "map diisi lewat kuncinya, bukan dengan tamba(...)",
                "Contoh: m[\"kunci\"] = nilai.",
            ));
        }
        _ => {
            let items = list("tamba", &args[0], "tamba(d, 4)")?;
            items.0.borrow_mut().push_back(args[1].clone());
        }
    }
    Ok(Value::Nothing)
}

/// Removes and returns the last item, the one at `at`, or the smallest of a
/// heap.
pub(super) fn take(target: &Value, at: Option<&Value>) -> Result<Value> {
    if let (Value::Map(m), Some(at)) = (target, at) {
        let found = m.0.borrow_mut().remove(&Key(at.clone()));
        return found.ok_or_else(|| Error::missing_key(at));
    }
    if let (Value::Heap(h), None) = (target, at) {
        let smallest = h.0.borrow_mut().pop();
        return match smallest {
            Some(item) => Ok(item.0.0),
            None => Err(Error::empty_list("buat")),
        };
    }
    let example = "buat(d) untuk isi terakhir, buat(d, 0) untuk isi pertama";
    let mut items = list("buat", target, example)?.0.borrow_mut();
    let Some(at) = at else {
        return items.pop_back().ok_or_else(|| Error::empty_list("buat"));
    };
    if items.is_empty() {
        return Err(Error::empty_list("buat"));
    }
    let at = sequence::position(at, "list", items.len())?;
    Ok(items.remove(at).expect("the position was checked"))
}

/// Removes a key or an item, from a multiset only one of them; tells whether it was there.
pub(super) fn remove(target: &Value, item: &Value) -> Result<Value> {
    let item = Key(item.clone());
    let found = match target {
        Value::Map(m) => m.0.borrow_mut().remove(&item).is_some(),
        Value::Set(s) => s.0.borrow_mut().remove(&item),
        Value::Multiset(m) => m.0.borrow_mut().remove(&item),
        Value::List(_) => {
            return Err(Error::type_mismatch(
                "apus(...) hanya untuk map, lugut, dan multiset",
                "Untuk menghapus isi list di indeks i, pakai buat(d, i).",
            ));
        }
        other => {
            return Err(wrong_type(
                "apus",
                "map, lugut, atau multiset",
                other,
                "apus(m, \"kunci\")",
            ));
        }
    };
    Ok(Value::bool(found))
}

pub(super) fn has(target: &Value, item: &Value) -> Result<Value> {
    let found = match target {
        Value::Map(m) => m.0.borrow().contains_key(&Key(item.clone())),
        Value::Set(s) => s.0.borrow().contains(&Key(item.clone())),
        Value::Multiset(m) => m.0.borrow().count(&Key(item.clone())) > 0,
        _ => !matches!(find_in("adong", target, item)?, Value::Int(-1)),
    };
    Ok(Value::bool(found))
}

pub(super) fn find(target: &Value, item: &Value) -> Result<Value> {
    find_in("jalaki", target, item)
}

/// Position of an item in a list or of a part in a text; -1 without one.
fn find_in(name: &str, target: &Value, item: &Value) -> Result<Value> {
    let position = match target {
        Value::Text(t) => {
            let part = text(name, item, &format!("{name}(\"horas\", \"ra\")"))?;
            let offset = t.as_str().find(part.as_str());
            offset.map(|offset| t.as_str()[..offset].chars().count())
        }
        Value::List(d) => {
            let mut found = None;
            for (at, candidate) in d.0.borrow().iter().enumerate() {
                if ops::equals(candidate, item, 0)? {
                    found = Some(at);
                    break;
                }
            }
            found
        }
        other => {
            let wanted = "list atau teks";
            return Err(wrong_type(
                name,
                wanted,
                other,
                &format!("{name}([4, 7], 7)"),
            ));
        }
    };
    Ok(Value::Int(position.map_or(-1, |at| at as i64)))
}

pub(super) fn sort(value: &Value) -> Result<Value> {
    let d = list("susun", value, "susun(d)")?;
    // Sorting a copy leaves the list alone if its items cannot be ordered.
    let mut items: Vec<_> = d.0.borrow().iter().cloned().collect();
    let mut mixed = false;
    items.sort_by(|a, b| ops::order(a, b, 0, &mut mixed));
    if mixed {
        return Err(ops::not_comparable("susun"));
    }
    *d.0.borrow_mut() = items.into();
    Ok(Value::Nothing)
}

/// Fills a list with `items`, sorted by the keys in a list of the same length.
pub(super) fn sort_by(value: &Value, items: &Value, keys: &Value) -> Result<Value> {
    let d = list("susun", value, "susun(d, urutan)")?;
    let keys = list("susun", keys, "susun(d, urutan)")?.0.borrow();
    let items = list("susun", items, "susun(d, urutan)")?.0.take();
    let mut items: Vec<_> = keys.iter().zip(items).collect();
    let mut mixed = false;
    items.sort_by(|(a, _), (b, _)| ops::order(a, b, 0, &mut mixed));
    if mixed {
        return Err(ops::not_comparable("susun"));
    }
    let items: Vec<_> = items.into_iter().map(|(_, item)| item).collect();
    *d.0.borrow_mut() = items.into();
    Ok(Value::Nothing)
}

/// The smallest or largest of the arguments, or of the only argument if that
/// is a collection. The first one wins a tie.
pub(super) fn extreme(name: &str, args: &[Value], wanted: Ordering) -> Result<Value> {
    let end = |first: Option<&Key>, last: Option<&Key>| {
        let found = if wanted.is_lt() { first } else { last };
        found.map(reveal).ok_or_else(|| Error::empty_list(name))
    };
    match args {
        [Value::Set(s)] => {
            let items = s.0.borrow();
            return end(items.first(), items.last());
        }
        [Value::Multiset(m)] => {
            let items = m.0.borrow();
            return end(items.first(), items.last());
        }
        [Value::Map(m)] => {
            let entries = m.0.borrow();
            return end(
                entries.first_key_value().map(|(k, _)| k),
                entries.last_key_value().map(|(k, _)| k),
            );
        }
        // Finding the largest item of a heap means looking at all of them.
        [Value::Heap(h)] => {
            let items = h.0.borrow();
            let first = items.peek().map(|item| &item.0);
            let last = wanted.is_gt().then(|| items.iter().map(|i| &i.0).max());
            return end(first, last.flatten());
        }
        [only] => {
            let items = list(name, only, &format!("{name}(d) atau {name}(3, 5)"))?;
            return best(name, items.0.borrow().iter(), wanted);
        }
        _ => {}
    }
    best(name, args.iter(), wanted)
}

fn best<'a>(
    name: &str,
    mut candidates: impl Iterator<Item = &'a Value>,
    wanted: Ordering,
) -> Result<Value> {
    let Some(mut best) = candidates.next() else {
        return Err(Error::empty_list(name));
    };
    let mut mixed = false;
    for candidate in candidates {
        if ops::order(candidate, best, 0, &mut mixed) == wanted {
            best = candidate;
        }
    }
    if mixed {
        return Err(ops::not_comparable(name));
    }
    Ok(best.clone())
}
