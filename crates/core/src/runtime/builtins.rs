//! Built-in functions.

use std::cmp::Ordering;
use std::fmt::Write;

use super::number::ParseError;
use super::{Text, Value, number, ops, sequence};
use crate::MAX_SIZE;
use crate::diagnostics::{Error, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Builtin {
    Text,
    Number,
    Random,
    Length,
    Push,
    Sort,
    Smallest,
    Largest,
    Split,
    Join,
}

/// Name, function, and the fewest and most arguments it takes.
pub const BUILTINS: [(&str, Builtin, usize, usize); 10] = [
    ("tulisan", Builtin::Text, 1, 1),
    ("angko", Builtin::Number, 1, 1),
    ("parbaeni", Builtin::Random, 2, 2),
    ("bahat", Builtin::Length, 1, 1),
    ("tamba", Builtin::Push, 2, 2),
    ("susun", Builtin::Sort, 1, 1),
    ("menek", Builtin::Smallest, 1, usize::MAX),
    ("godang", Builtin::Largest, 1, usize::MAX),
    ("sarak", Builtin::Split, 1, 2),
    ("padomu", Builtin::Join, 1, 2),
];

impl Builtin {
    pub fn from_name(name: &str) -> Option<Builtin> {
        BUILTINS
            .iter()
            .find(|(n, ..)| *n == name)
            .map(|(_, b, ..)| *b)
    }

    pub fn name(self) -> &'static str {
        BUILTINS[self as usize].0
    }

    /// Whether the time it takes grows with the size of its first argument.
    pub fn is_heavy(self) -> bool {
        !matches!(self, Builtin::Random | Builtin::Length | Builtin::Push)
    }

    pub fn call(self, args: &[Value], rng: &mut Rng) -> Result<Value> {
        let (name, _, fewest, most) = BUILTINS[self as usize];
        if args.len() < fewest || args.len() > most {
            return Err(match most {
                usize::MAX => Error::arity(name, format!("paling sedikit {fewest}"), args.len()),
                _ if fewest < most => {
                    Error::arity(name, format!("{fewest} atau {most}"), args.len())
                }
                _ => Error::arity(name, fewest, args.len()),
            });
        }
        match self {
            Builtin::Text => Ok(match &args[0] {
                t @ Value::Text(_) => t.clone(),
                other => Value::text(other.to_string()),
            }),
            Builtin::Number => to_number(&args[0]),
            Builtin::Random => random(&args[0], &args[1], rng),
            Builtin::Length => match &args[0] {
                Value::Text(t) => Ok(Value::Int(t.length() as i64)),
                Value::List(d) => Ok(Value::Int(d.0.borrow().len() as i64)),
                other => Err(Error::type_mismatch(
                    format!(
                        "bahat(...) memerlukan teks atau list, bukan {}",
                        other.type_name()
                    ),
                    "Contoh: bahat(\"horas\") atau bahat([1, 2, 3]).",
                )),
            },
            Builtin::Push => {
                let mut items = list(name, &args[0], "tamba(d, 4)")?.0.borrow_mut();
                if items.len() >= MAX_SIZE {
                    return Err(Error::list_too_long());
                }
                items.push(args[1].clone());
                Ok(Value::Nothing)
            }
            Builtin::Sort => sort(&args[0]),
            Builtin::Smallest => extreme(name, args, Ordering::Less),
            Builtin::Largest => extreme(name, args, Ordering::Greater),
            Builtin::Split => split(&args[0], args.get(1)),
            Builtin::Join => join(&args[0], args.get(1)),
        }
    }
}

fn list<'a>(name: &str, value: &'a Value, example: &str) -> Result<&'a super::List> {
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
        other => Err(Error::type_mismatch(
            format!("{name}(...) memerlukan teks, bukan {}", other.type_name()),
            format!("Contoh: {example}."),
        )),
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

fn random(low: &Value, high: &Value, rng: &mut Rng) -> Result<Value> {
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
    Ok(Value::Int(rng.between(*low, *high)))
}

fn sort(value: &Value) -> Result<Value> {
    let d = list("susun", value, "susun(d)")?;
    // Sorting a copy leaves the list alone if its items cannot be ordered.
    let mut items = d.0.borrow().clone();
    let mut mixed = false;
    items.sort_by(|a, b| ops::order(a, b, 0, &mut mixed));
    if mixed {
        return Err(not_comparable("susun"));
    }
    *d.0.borrow_mut() = items;
    Ok(Value::Nothing)
}

/// The smallest or largest of the arguments, or of the only argument if that
/// is a list. The first one wins a tie.
fn extreme(name: &str, args: &[Value], wanted: Ordering) -> Result<Value> {
    let items;
    let candidates = match args {
        [only] => {
            items = list(name, only, &format!("{name}(d) atau {name}(3, 5)"))?
                .0
                .borrow();
            items.as_slice()
        }
        _ => args,
    };
    let Some((mut best, rest)) = candidates.split_first() else {
        return Err(Error::empty_list(name));
    };
    let mut mixed = false;
    for candidate in rest {
        if ops::order(candidate, best, 0, &mut mixed) == wanted {
            best = candidate;
        }
    }
    if mixed {
        return Err(not_comparable(name));
    }
    Ok(best.clone())
}

fn not_comparable(name: &str) -> Error {
    Error::type_mismatch(
        format!("{name}(...) menemukan nilai yang tidak bisa dibandingkan"),
        "Isinya harus angka semua, teks semua, atau list yang isinya sejenis.",
    )
}

/// Without a separator the text is split at whitespace, however much of it.
fn split(value: &Value, separator: Option<&Value>) -> Result<Value> {
    let example = "sarak(\"3 5\") atau sarak(\"3,5\", \",\")";
    let text = text("sarak", value, example)?;
    let separator = separator.map(|s| self::text("sarak", s, example));
    let parts = match separator.transpose()?.map(Text::as_str) {
        None => text.as_str().split_whitespace().map(Value::text).collect(),
        Some("") => sequence::characters(text),
        Some(separator) => text.as_str().split(separator).map(Value::text).collect(),
    };
    Ok(Value::list(parts))
}

fn join(value: &Value, separator: Option<&Value>) -> Result<Value> {
    let items = list("padomu", value, "padomu(d, \" \")")?.0.borrow();
    let separator = separator.map(|s| text("padomu", s, "padomu(d, \" \")"));
    let separator = separator.transpose()?.map_or("", Text::as_str);
    let mut out = String::new();
    for (i, item) in items.iter().enumerate() {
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

/// SplitMix64. The host supplies the seed, which makes runs repeatable in
/// tests. Not suitable for security purposes.
#[derive(Debug, Clone)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed)
    }

    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn between(&mut self, low: i64, high: i64) -> i64 {
        let span = i128::from(high) - i128::from(low) + 1;
        let step = (u128::from(self.next()) * span as u128) >> 64;
        (i128::from(low) + step as i128) as i64
    }
}
