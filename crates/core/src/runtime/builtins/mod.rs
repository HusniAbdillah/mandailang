//! Built-in functions.

mod arguments;
mod collections;
mod divisors;
mod numbers;
mod permutations;
mod texts;

use std::cmp::Ordering;
use std::collections::{BTreeSet, BinaryHeap};

use super::collection::{Side, copy, key, neighbour};
use super::{Value, World, date, json, sequence};
use crate::diagnostics::{Error, Result};
use arguments::{decimal, items, list, text};
use collections::{count, extreme, find, has, length, map, push, remove, sort, sort_by, take};
use divisors::{gcd, lcm};
use numbers::{arc, fixed, math, outside, random, rounded, sum, to_big, to_number};
use permutations::{next_permutation, permutations};
use texts::{char_of, code_of, join, replace, split};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Builtin {
    Text,
    Number,
    Big,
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
    Multiset,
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
    Tangent,
    ArcSine,
    ArcCosine,
    ArcTangent,
    Logarithm,
    Exponential,
    CommonDivisor,
    CommonMultiple,
    NextPermutation,
    Permutations,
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
pub const BUILTINS: [(&str, Builtin, usize, usize); 59] = [
    ("tulisan", Builtin::Text, 1, 2),
    ("angko", Builtin::Number, 1, 1),
    ("big", Builtin::Big, 1, 1),
    ("parbaeni", Builtin::Random, 2, 2),
    ("bahat", Builtin::Length, 1, 2),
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
    ("ari", Builtin::Date, 1, 1),
    ("list", Builtin::List, 0, 1),
    ("map", Builtin::Map, 0, 1),
    ("lugut", Builtin::Set, 0, 1),
    ("multiset", Builtin::Multiset, 0, 1),
    ("heap", Builtin::Heap, 0, 1),
    ("tiru", Builtin::Copy, 1, 1),
    ("balik", Builtin::Reverse, 1, 1),
    ("upper", Builtin::Upper, 1, 1),
    ("lower", Builtin::Lower, 1, 1),
    ("trim", Builtin::Trim, 1, 1),
    ("ord", Builtin::CodeOf, 1, 1),
    ("chr", Builtin::CharOf, 1, 1),
    ("abs", Builtin::Absolute, 1, 1),
    ("sqrt", Builtin::Root, 1, 1),
    ("hibul", Builtin::Round, 1, 1),
    ("floor", Builtin::Floor, 1, 1),
    ("ceil", Builtin::Ceiling, 1, 1),
    ("sin", Builtin::Sine, 1, 1),
    ("cos", Builtin::Cosine, 1, 1),
    ("tan", Builtin::Tangent, 1, 1),
    ("asin", Builtin::ArcSine, 1, 1),
    ("acos", Builtin::ArcCosine, 1, 1),
    ("atan2", Builtin::ArcTangent, 2, 2),
    ("log", Builtin::Logarithm, 1, 1),
    ("exp", Builtin::Exponential, 1, 1),
    ("gcd", Builtin::CommonDivisor, 1, ANY),
    ("lcm", Builtin::CommonMultiple, 1, ANY),
    ("next_permutation", Builtin::NextPermutation, 1, 1),
    ("permutations", Builtin::Permutations, 1, 1),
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

    /// Whether one of so many arguments is a function that it calls.
    pub fn takes_function(self, args: usize) -> bool {
        args == 2 && matches!(self, Builtin::Sort | Builtin::Replace | Builtin::Filter)
    }

    /// Whether the time it takes grows with the size of its first argument.
    pub fn is_heavy(self, args: usize) -> bool {
        !matches!(
            self,
            Builtin::Random
                | Builtin::Push
                | Builtin::Take
                | Builtin::Remove
                | Builtin::GetOr
                | Builtin::Below
                | Builtin::Above
        ) && (self, args) != (Builtin::Length, 1)
    }

    pub fn call(self, args: &[Value], world: &mut World) -> Result<Value> {
        let (name, fewest, most) = self.signature();
        if args.len() < fewest || args.len() > most {
            return Err(Error::arity(name, fewest, most, args.len()));
        }
        match self {
            Builtin::Text => match (args, &args[0]) {
                ([_, digits], number) => fixed(number, digits),
                (_, text @ Value::Text(_)) => Ok(text.clone()),
                (_, other) => Ok(Value::text(other.to_string())),
            },
            Builtin::Number => to_number(&args[0]),
            Builtin::Big => to_big(&args[0]),
            Builtin::Random => random(&args[0], &args[1], world),
            Builtin::Length => match args {
                [target, item] => count(target, item),
                _ => length(&args[0]),
            },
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
            Builtin::Multiset => {
                let keys = items(name, args.first())?;
                let keys: Result<_> = keys.iter().map(key).collect();
                keys.map(Value::multiset)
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
                Value::Big(n) => Ok(Value::big(n.absolute())),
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
            Builtin::Tangent => math(decimal(name, &args[0])?.tan()),
            Builtin::ArcSine => arc(name, &args[0], f64::asin),
            Builtin::ArcCosine => arc(name, &args[0], f64::acos),
            Builtin::ArcTangent => math(decimal(name, &args[0])?.atan2(decimal(name, &args[1])?)),
            Builtin::Logarithm => {
                let n = decimal(name, &args[0])?;
                if n <= 0.0 {
                    return Err(outside(name, &args[0], "lebih dari 0"));
                }
                math(n.ln())
            }
            Builtin::Exponential => math(decimal(name, &args[0])?.exp()),
            Builtin::CommonDivisor => gcd(args),
            Builtin::CommonMultiple => lcm(args),
            Builtin::NextPermutation => next_permutation(&args[0]),
            Builtin::Permutations => permutations(&args[0]),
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
