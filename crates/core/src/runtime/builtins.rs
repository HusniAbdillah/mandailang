//! Built-in functions.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap};
use std::fmt::Write;

use super::collection::{Side, copy, key, neighbour, reveal};
use super::number::ParseError;
use super::value::Key;
use super::{List, Text, Value, World, date, json, number, ops, sequence};
use crate::MAX_SIZE;
use crate::diagnostics::{Error, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Builtin {
    Text,
    Number,
    Random,
    Length,
    Push,
    Take,
    Remove,
    Has,
    GetOr,
    Find,
    Sort,
    Smallest,
    Largest,
    Below,
    Above,
    Sum,
    Split,
    Join,
    Replace,
    Filter,
    Kind,
    Refuse,
    ReadFile,
    WriteFile,
    Now,
    Date,
    List,
    Map,
    Set,
    Heap,
    Copy,
    Reverse,
    Upper,
    Lower,
    Trim,
    CodeOf,
    CharOf,
    Absolute,
    Root,
    Round,
    Floor,
    Ceiling,
    Sine,
    Cosine,
    ArcTangent,
    Logarithm,
    Exponential,
    ToJson,
    FromJson,
    Args,
    // Internal, see [`INTERNAL`].
    SortBy,
    ItemsOf,
}

const ANY: usize = usize::MAX;

/// Name, function, and the fewest and most arguments it takes. In the order
/// of the variants.
pub const BUILTINS: [(&str, Builtin, usize, usize); 50] = [
    ("tulisan", Builtin::Text, 1, 2),
    ("angko", Builtin::Number, 1, 1),
    ("parbaeni", Builtin::Random, 2, 2),
    ("bahat", Builtin::Length, 1, 1),
    ("tamba", Builtin::Push, 2, 3),
    ("buat", Builtin::Take, 1, 2),
    ("apus", Builtin::Remove, 2, 2),
    ("adong", Builtin::Has, 2, 2),
    ("isi", Builtin::GetOr, 3, 3),
    ("jalaki", Builtin::Find, 2, 2),
    ("susun", Builtin::Sort, 1, 2),
    ("menek", Builtin::Smallest, 1, ANY),
    ("godang", Builtin::Largest, 1, ANY),
    ("itoru", Builtin::Below, 2, 2),
    ("iginjang", Builtin::Above, 2, 2),
    ("etong", Builtin::Sum, 1, 1),
    ("sarak", Builtin::Split, 1, 2),
    ("padomu", Builtin::Join, 1, 2),
    ("gonti", Builtin::Replace, 2, 3),
    ("pili", Builtin::Filter, 2, 2),
    ("jenis", Builtin::Kind, 1, 1),
    ("tolak", Builtin::Refuse, 1, 1),
    ("baca", Builtin::ReadFile, 1, 1),
    ("simpan", Builtin::WriteFile, 2, 2),
    ("sannari", Builtin::Now, 0, 0),
    ("date", Builtin::Date, 1, 1),
    ("list", Builtin::List, 0, 1),
    ("map", Builtin::Map, 0, 1),
    ("set", Builtin::Set, 0, 1),
    ("heap", Builtin::Heap, 0, 1),
    ("copy", Builtin::Copy, 1, 1),
    ("reverse", Builtin::Reverse, 1, 1),
    ("upper", Builtin::Upper, 1, 1),
    ("lower", Builtin::Lower, 1, 1),
    ("trim", Builtin::Trim, 1, 1),
    ("ord", Builtin::CodeOf, 1, 1),
    ("chr", Builtin::CharOf, 1, 1),
    ("abs", Builtin::Absolute, 1, 1),
    ("sqrt", Builtin::Root, 1, 1),
    ("round", Builtin::Round, 1, 1),
    ("floor", Builtin::Floor, 1, 1),
    ("ceil", Builtin::Ceiling, 1, 1),
    ("sin", Builtin::Sine, 1, 1),
    ("cos", Builtin::Cosine, 1, 1),
    ("atan2", Builtin::ArcTangent, 2, 2),
    ("log", Builtin::Logarithm, 1, 1),
    ("exp", Builtin::Exponential, 1, 1),
    ("json", Builtin::ToJson, 1, 1),
    ("parse_json", Builtin::FromJson, 1, 1),
    ("args", Builtin::Args, 0, 0),
];

/// Functions that only the prelude calls; see `engine/prelude.mdlg`.
const INTERNAL: [(&str, Builtin); 2] = [("__susun", Builtin::SortBy), ("__isi", Builtin::ItemsOf)];

impl Builtin {
    pub fn from_name(name: &str) -> Option<Builtin> {
        let found = BUILTINS.iter().find(|(n, ..)| *n == name);
        found.map(|(_, b, ..)| *b)
    }

    pub fn internal(name: &str) -> Option<Builtin> {
        let found = INTERNAL.iter().find(|(n, _)| *n == name);
        found.map(|(_, b)| *b)
    }

    pub fn name(self) -> &'static str {
        self.signature().0
    }

    fn signature(self) -> (&'static str, usize, usize) {
        match BUILTINS.get(self as usize) {
            Some((name, _, fewest, most)) => (name, *fewest, *most),
            None => ("susun", 0, ANY),
        }
    }

    /// Whether the time it takes grows with the size of its first argument.
    pub fn is_heavy(self) -> bool {
        !matches!(
            self,
            Builtin::Random
                | Builtin::Length
                | Builtin::Push
                | Builtin::Take
                | Builtin::Remove
                | Builtin::GetOr
                | Builtin::Below
                | Builtin::Above
        )
    }

    pub fn call(self, args: &[Value], world: &mut World) -> Result<Value> {
        let (name, fewest, most) = self.signature();
        if args.len() < fewest || args.len() > most {
            return Err(match most {
                ANY => Error::arity(name, format!("paling sedikit {fewest}"), args.len()),
                _ if fewest < most => {
                    Error::arity(name, format!("{fewest} atau {most}"), args.len())
                }
                _ => Error::arity(name, fewest, args.len()),
            });
        }
        match self {
            Builtin::Text => match (args, &args[0]) {
                ([_, digits], number) => fixed(number, digits),
                (_, text @ Value::Text(_)) => Ok(text.clone()),
                (_, other) => Ok(Value::text(other.to_string())),
            },
            Builtin::Number => to_number(&args[0]),
            Builtin::Random => random(&args[0], &args[1], world),
            Builtin::Length => length(&args[0]),
            Builtin::Push => push(args),
            Builtin::Take => take(&args[0], args.get(1)),
            Builtin::Remove => remove(&args[0], &args[1]),
            Builtin::Has => has(&args[0], &args[1]),
            Builtin::GetOr => sequence::get_or(&args[0], &args[1], &args[2]),
            Builtin::Find => find(&args[0], &args[1]),
            Builtin::Sort => sort(&args[0]),
            Builtin::SortBy => sort_by(&args[0], &args[1], &args[2]),
            Builtin::ItemsOf => {
                let name = args[0].to_string();
                if name == "susun" {
                    list("susun", &args[1], "susun(d, urutan)")?;
                }
                items(&name, Some(&args[1])).map(Value::list)
            }
            Builtin::Smallest => extreme(name, args, Ordering::Less),
            Builtin::Largest => extreme(name, args, Ordering::Greater),
            Builtin::Below => neighbour(name, &args[0], &args[1], Side::Below),
            Builtin::Above => neighbour(name, &args[0], &args[1], Side::Above),
            Builtin::Sum => sum(&args[0]),
            Builtin::Split => split(&args[0], args.get(1)),
            Builtin::Join => join(&args[0], args.get(1)),
            Builtin::Replace if args.len() == 3 => replace(&args[0], &args[1], &args[2]),
            Builtin::Replace | Builtin::Filter => {
                unreachable!("the engines call the prelude for these")
            }
            Builtin::Kind => Ok(Value::text(args[0].type_name())),
            Builtin::Refuse => Err(Error::refused(&args[0].to_string())),
            Builtin::ReadFile => {
                let path = text(name, &args[0], "baca(\"data.txt\")")?;
                world.read_file(path.as_str()).map(Value::text)
            }
            Builtin::WriteFile => {
                let path = text(name, &args[0], "simpan(\"data.txt\", isi)")?;
                world.write_file(path.as_str(), &args[1].to_string())?;
                Ok(Value::Nothing)
            }
            Builtin::Now => math(world.now()),
            Builtin::Date => date::date(&args[0]),
            Builtin::List => Ok(Value::list(items(name, args.first())?)),
            Builtin::Map => map(args.first()),
            Builtin::Set => {
                let keys = items(name, args.first())?;
                let keys: Result<BTreeSet<_>> = keys.iter().map(key).collect();
                keys.map(Value::set)
            }
            Builtin::Heap => {
                let keys = items(name, args.first())?;
                let keys: Result<BinaryHeap<_>> =
                    keys.iter().map(|k| key(k).map(std::cmp::Reverse)).collect();
                keys.map(Value::heap)
            }
            Builtin::Copy => copy(&args[0]),
            Builtin::Reverse => match &args[0] {
                Value::Text(t) => Ok(Value::text(t.as_str().chars().rev().collect::<String>())),
                other => {
                    let mut items = items(name, Some(other))?;
                    items.reverse();
                    Ok(Value::list(items))
                }
            },
            Builtin::Upper => {
                text(name, &args[0], "upper(t)").map(|t| Value::text(t.as_str().to_uppercase()))
            }
            Builtin::Lower => {
                text(name, &args[0], "lower(t)").map(|t| Value::text(t.as_str().to_lowercase()))
            }
            Builtin::Trim => {
                text(name, &args[0], "trim(t)").map(|t| Value::text(t.as_str().trim()))
            }
            Builtin::CodeOf => code_of(&args[0]),
            Builtin::CharOf => char_of(&args[0]),
            Builtin::Absolute => match &args[0] {
                Value::Int(n) => n
                    .checked_abs()
                    .map(Value::Int)
                    .ok_or_else(Error::number_too_large),
                other => math(decimal(name, other)?.abs()),
            },
            Builtin::Root => {
                let n = decimal(name, &args[0])?;
                if n < 0.0 {
                    return Err(outside(name, &args[0], "0 atau lebih"));
                }
                math(n.sqrt())
            }
            Builtin::Round => rounded(name, &args[0], f64::round),
            Builtin::Floor => rounded(name, &args[0], f64::floor),
            Builtin::Ceiling => rounded(name, &args[0], f64::ceil),
            Builtin::Sine => math(decimal(name, &args[0])?.sin()),
            Builtin::Cosine => math(decimal(name, &args[0])?.cos()),
            Builtin::ArcTangent => math(decimal(name, &args[0])?.atan2(decimal(name, &args[1])?)),
            Builtin::Logarithm => {
                let n = decimal(name, &args[0])?;
                if n <= 0.0 {
                    return Err(outside(name, &args[0], "lebih dari 0"));
                }
                math(n.ln())
            }
            Builtin::Exponential => math(decimal(name, &args[0])?.exp()),
            Builtin::ToJson => json::write(&args[0]),
            Builtin::FromJson => {
                json::read(text(name, &args[0], "parse_json(\"[1, 2]\")")?.as_str())
            }
            Builtin::Args => Ok(Value::list(
                world.args.iter().map(Value::text).collect::<Vec<_>>(),
            )),
        }
    }
}

fn wrong_type(name: &str, wanted: &str, found: &Value, example: &str) -> Error {
    Error::type_mismatch(
        format!(
            "{name}(...) memerlukan {wanted}, bukan {}",
            found.type_name()
        ),
        format!("Contoh: {example}."),
    )
}

fn list<'a>(name: &str, value: &'a Value, example: &str) -> Result<&'a List> {
    match value {
        Value::List(d) => Ok(d),
        other => Err(Error::type_mismatch(
            format!("{name}(...) memerlukan list, bukan {}", other.type_name()),
            format!("Contoh: {example}, dengan d sebuah list."),
        )),
    }
}

fn text<'a>(name: &str, value: &'a Value, example: &str) -> Result<&'a Text> {
    match value {
        Value::Text(t) => Ok(t),
        other => Err(wrong_type(name, "teks", other, example)),
    }
}

fn decimal(name: &str, value: &Value) -> Result<f64> {
    match value {
        Value::Int(n) => Ok(*n as f64),
        Value::Float(n) => Ok(n.get()),
        other => Err(wrong_type(name, "angka", other, &format!("{name}(2.5)"))),
    }
}

fn math(result: f64) -> Result<Value> {
    number::from_float(result).ok_or_else(Error::number_too_large)
}

fn rounded(name: &str, value: &Value, round: fn(f64) -> f64) -> Result<Value> {
    match value {
        Value::Int(_) => Ok(value.clone()),
        other => math(round(decimal(name, other)?)),
    }
}

fn outside(name: &str, value: &Value, wanted: &str) -> Error {
    Error::type_mismatch(
        format!("{name}(...) tidak ada untuk angka {value}"),
        format!("Angkanya harus {wanted}."),
    )
}

/// `tulisan(3.14159, 2)`
fn fixed(value: &Value, digits: &Value) -> Result<Value> {
    let example = "tulisan(3.14159, 2)";
    let Value::Int(digits @ 0..=20) = digits else {
        return Err(Error::type_mismatch(
            "banyaknya angka di belakang koma harus 0 sampai 20",
            format!("Contoh: {example}."),
        ));
    };
    let digits = *digits as usize;
    match value {
        Value::Int(n) if digits == 0 => Ok(Value::text(n.to_string())),
        Value::Int(n) => Ok(Value::text(format!("{n}.{}", "0".repeat(digits)))),
        Value::Float(n) => {
            let n = n.get();
            let text = format!("{n:.digits$}");
            // -0.4 rounds to 0, not to -0.
            let is_zero = text.bytes().all(|b| matches!(b, b'-' | b'0' | b'.'));
            Ok(Value::text(
                text.trim_start_matches(|c| is_zero && c == '-'),
            ))
        }
        other => Err(wrong_type("tulisan", "angka", other, example)),
    }
}

/// A list converts item by item, as in `angko(sarak("3 5"))`.
fn to_number(value: &Value) -> Result<Value> {
    match value {
        Value::List(d) => {
            let items = d.0.borrow();
            let numbers: Result<Vec<_>> = items.iter().map(one_number).collect();
            numbers.map(Value::list)
        }
        other => one_number(other),
    }
}

fn one_number(value: &Value) -> Result<Value> {
    match value {
        Value::Int(_) | Value::Float(_) => Ok(value.clone()),
        _ => {
            let text = text("angko", value, "angko(\"12\")")?.as_str();
            number::parse(text.trim()).map_err(|e| match e {
                ParseError::Malformed => Error::not_a_number(text),
                ParseError::TooLarge => Error::number_too_large(),
            })
        }
    }
}

fn random(low: &Value, high: &Value, world: &mut World) -> Result<Value> {
    let (Value::Int(low), Value::Int(high)) = (low, high) else {
        return Err(Error::type_mismatch(
            "parbaeni(...) memerlukan dua bilangan bulat",
            "Contoh: parbaeni(1, 6).",
        ));
    };
    if low > high {
        return Err(Error::type_mismatch(
            format!("batas bawah acak ({low}) lebih besar dari batas atasnya ({high})"),
            format!("Tukar urutannya: parbaeni({high}, {low})."),
        ));
    }
    Ok(Value::Int(world.rng.between(*low, *high)))
}

fn length(value: &Value) -> Result<Value> {
    let length = match value {
        Value::Text(t) => t.length(),
        Value::List(d) => d.0.borrow().len(),
        Value::Map(m) => m.0.borrow().len(),
        Value::Set(s) => s.0.borrow().len(),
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

/// Every item of a collection, or nothing without one.
fn items(name: &str, collection: Option<&Value>) -> Result<Vec<Value>> {
    Ok(match collection {
        None => Vec::new(),
        Some(Value::List(d)) => d.0.borrow().iter().cloned().collect(),
        Some(Value::Text(t)) => sequence::characters(t),
        Some(other) => sequence::snapshot(other, false).ok_or_else(|| {
            wrong_type(
                name,
                "list, teks, map, atau set",
                other,
                &format!("{name}([3, 1, 2])"),
            )
        })?,
    })
}

fn map(pairs: Option<&Value>) -> Result<Value> {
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
fn push(args: &[Value]) -> Result<Value> {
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
fn take(target: &Value, at: Option<&Value>) -> Result<Value> {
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

/// Removes a key or an item; tells whether it was there.
fn remove(target: &Value, item: &Value) -> Result<Value> {
    let item = Key(item.clone());
    let found = match target {
        Value::Map(m) => m.0.borrow_mut().remove(&item).is_some(),
        Value::Set(s) => s.0.borrow_mut().remove(&item),
        Value::List(_) => {
            return Err(Error::type_mismatch(
                "apus(...) hanya untuk map dan set",
                "Untuk menghapus isi list di indeks i, pakai buat(d, i).",
            ));
        }
        other => {
            return Err(wrong_type(
                "apus",
                "map atau set",
                other,
                "apus(m, \"kunci\")",
            ));
        }
    };
    Ok(Value::bool(found))
}

fn has(target: &Value, item: &Value) -> Result<Value> {
    let found = match target {
        Value::Map(m) => m.0.borrow().contains_key(&Key(item.clone())),
        Value::Set(s) => s.0.borrow().contains(&Key(item.clone())),
        _ => !matches!(find_in("adong", target, item)?, Value::Int(-1)),
    };
    Ok(Value::bool(found))
}

fn find(target: &Value, item: &Value) -> Result<Value> {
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

fn sort(value: &Value) -> Result<Value> {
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
fn sort_by(value: &Value, items: &Value, keys: &Value) -> Result<Value> {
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
fn extreme(name: &str, args: &[Value], wanted: Ordering) -> Result<Value> {
    let end = |first: Option<&Key>, last: Option<&Key>| {
        let found = if wanted.is_lt() { first } else { last };
        found.map(reveal).ok_or_else(|| Error::empty_list(name))
    };
    match args {
        [Value::Set(s)] => {
            let items = s.0.borrow();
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

fn sum(value: &Value) -> Result<Value> {
    use crate::syntax::BinaryOp::Add;
    let mut total = Value::Int(0);
    for item in items("etong", Some(value))? {
        if !matches!(item, Value::Int(_) | Value::Float(_)) {
            return Err(wrong_type(
                "etong",
                "list berisi angka",
                &item,
                "etong([1, 2, 3])",
            ));
        }
        ops::update(&mut total, Add, &item)?;
    }
    Ok(total)
}

/// Without a separator the text is split at whitespace, however much of it.
fn split(value: &Value, separator: Option<&Value>) -> Result<Value> {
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

fn join(value: &Value, separator: Option<&Value>) -> Result<Value> {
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

fn replace(value: &Value, old: &Value, new: &Value) -> Result<Value> {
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

fn code_of(value: &Value) -> Result<Value> {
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

fn char_of(value: &Value) -> Result<Value> {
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
