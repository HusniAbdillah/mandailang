//! Functions for numbers.

use super::arguments::{decimal, items, text, wrong_type};
use crate::diagnostics::{Error, Result};
use crate::runtime::number::ParseError;
use crate::runtime::{Big, Value, World, big, number, ops};

pub(super) fn math(result: f64) -> Result<Value> {
    number::from_float(result).ok_or_else(Error::number_too_large)
}

pub(super) fn rounded(name: &str, value: &Value, round: fn(f64) -> f64) -> Result<Value> {
    match value {
        Value::Int(_) | Value::Big(_) => Ok(value.clone()),
        other => math(round(decimal(name, other)?)),
    }
}

/// The angle whose sine or cosine is this number.
pub(super) fn arc(name: &str, value: &Value, angle: fn(f64) -> f64) -> Result<Value> {
    let n = decimal(name, value)?;
    if n.abs() > 1.0 {
        return Err(outside(name, value, "-1 sampai 1"));
    }
    math(angle(n))
}

pub(super) fn outside(name: &str, value: &Value, wanted: &str) -> Error {
    Error::type_mismatch(
        format!("{name}(...) tidak ada untuk angka {value}"),
        format!("Angkanya harus {wanted}."),
    )
}

/// `tulisan(3.14159, 2)`
pub(super) fn fixed(value: &Value, digits: &Value) -> Result<Value> {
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
pub(super) fn to_number(value: &Value) -> Result<Value> {
    each(value, one_number)
}

/// `big("123")`, or item by item as `angko`.
pub(super) fn to_big(value: &Value) -> Result<Value> {
    each(value, one_big)
}

fn each(value: &Value, convert: fn(&Value) -> Result<Value>) -> Result<Value> {
    match value {
        Value::List(d) => {
            let items = d.0.borrow();
            let numbers: Result<Vec<_>> = items.iter().map(convert).collect();
            numbers.map(Value::list)
        }
        other => convert(other),
    }
}

fn one_big(value: &Value) -> Result<Value> {
    match value {
        Value::Big(_) => Ok(value.clone()),
        Value::Int(n) => Ok(Value::big(Big::from(*n))),
        Value::Text(t) => match Big::parse(t.as_str().trim()) {
            Ok(n) => Ok(Value::big(n)),
            Err(big::ParseError::Malformed) => Err(Error::not_a_whole_number(t.as_str())),
            Err(big::ParseError::TooLarge) => Err(Error::big_too_long()),
        },
        Value::Float(n) => Err(Error::type_mismatch(
            format!("big(...) memerlukan bilangan bulat, bukan {}", n.get()),
            "Bulatkan dulu dengan hibul(...), atau pakai // 1.",
        )),
        other => Err(wrong_type(
            "big",
            "teks atau bilangan bulat",
            other,
            "big(\"123456789012345678901234567890\")",
        )),
    }
}

fn one_number(value: &Value) -> Result<Value> {
    match value {
        Value::Int(_) | Value::Float(_) => Ok(value.clone()),
        Value::Big(n) => n
            .to_int()
            .map(Value::Int)
            .ok_or_else(Error::number_too_large),
        _ => {
            let text = text("angko", value, "angko(\"12\")")?.as_str();
            number::parse(text.trim()).map_err(|e| match e {
                ParseError::Malformed => Error::not_a_number(text),
                ParseError::TooLarge => Error::number_too_large(),
            })
        }
    }
}

pub(super) fn random(low: &Value, high: &Value, world: &mut World) -> Result<Value> {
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

pub(super) fn sum(value: &Value) -> Result<Value> {
    use crate::syntax::BinaryOp::Add;
    let mut total = Value::Int(0);
    for item in items("etong", Some(value))? {
        if !matches!(item, Value::Int(_) | Value::Float(_) | Value::Big(_)) {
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
