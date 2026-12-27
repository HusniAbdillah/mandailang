//! What operators do when one side is a `big`.

use std::borrow::Cow;
use std::cmp::Ordering;

use super::{Big, MAX_LENGTH, magnitude};
use crate::diagnostics::{Error, Result};
use crate::runtime::Value;
use crate::syntax::BinaryOp;

/// `None` unless one side is a `big` and the other one is a number.
#[cold]
pub fn apply(op: BinaryOp, a: &Value, b: &Value) -> Option<Result<Value>> {
    if op.is_comparison() {
        return compare(a, b).map(|order| Ok(Value::bool(op.accepts(order))));
    }
    let result = match (a, b) {
        (Value::Big(_), Value::Big(_) | Value::Int(_)) | (Value::Int(_), Value::Big(_)) => {
            calculate(op, &*whole(a)?, &*whole(b)?)
        }
        (Value::Big(_), Value::Float(_)) | (Value::Float(_), Value::Big(_)) => {
            Err(Error::type_mismatch(
                format!("tanda {} untuk big memerlukan bilangan bulat", op.symbol()),
                "Bulatkan dulu dengan round(...), atau pakai // 1.",
            ))
        }
        _ => return None,
    };
    Some(result.map(Value::big))
}

fn calculate(op: BinaryOp, a: &Big, b: &Big) -> Result<Big> {
    let divides = matches!(op, BinaryOp::Div | BinaryOp::FloorDiv | BinaryOp::Rem);
    if divides && b.is_zero() {
        return Err(Error::division_by_zero());
    }
    match op {
        BinaryOp::Add => add(a, b),
        BinaryOp::Sub => add(a, &b.negate()),
        BinaryOp::Mul => multiply(a, b),
        BinaryOp::Pow => power(a, b),
        BinaryOp::FloorDiv => Ok(divide(a, b).0),
        BinaryOp::Rem => Ok(divide(a, b).1),
        BinaryOp::Div => match divide(a, b) {
            (quotient, rest) if rest.is_zero() => Ok(quotient),
            _ => Err(Error::type_mismatch(
                "hasil bagi big ini bukan bilangan bulat",
                "Pakai // untuk hasil baginya dan % untuk sisanya.",
            )),
        },
        _ => Err(no_bits(op.symbol())),
    }
}

pub fn no_bits(symbol: &str) -> Error {
    Error::type_mismatch(
        format!("tanda {symbol} tidak tersedia untuk big"),
        "Bit hanya ada di angka biasa. Ubah dulu dengan angko(...).",
    )
}

/// A `big` or an ordinary whole number.
fn whole(n: &Value) -> Option<Cow<'_, Big>> {
    match n {
        Value::Big(n) => Some(Cow::Borrowed(n)),
        Value::Int(n) => Some(Cow::Owned(Big::from(*n))),
        _ => None,
    }
}

/// `None` unless one side is a `big` and the other one is a number.
#[cold]
pub fn compare(a: &Value, b: &Value) -> Option<Ordering> {
    match (a, b) {
        (Value::Big(a), Value::Float(b)) => Some(compare_with_float(a, b.get())),
        (Value::Float(a), Value::Big(b)) => Some(compare_with_float(b, a.get()).reverse()),
        (Value::Big(_), _) | (_, Value::Big(_)) => Some(whole(a)?.cmp(&whole(b)?)),
        _ => None,
    }
}

fn compare_with_float(a: &Big, b: f64) -> Ordering {
    let below_point = b.trunc().total_cmp(&b);
    a.cmp(&Big::from_float(b)).then(below_point)
}

fn add(a: &Big, b: &Big) -> Result<Big> {
    if a.negative == b.negative {
        return checked(a.negative, magnitude::add(&a.digits, &b.digits));
    }
    Ok(match magnitude::compare(&a.digits, &b.digits) {
        Ordering::Less => Big::new(b.negative, magnitude::subtract(&b.digits, &a.digits)),
        _ => Big::new(a.negative, magnitude::subtract(&a.digits, &b.digits)),
    })
}

fn multiply(a: &Big, b: &Big) -> Result<Big> {
    // The product has this many digits or one more.
    if a.length() + b.length() > MAX_LENGTH + 1 {
        return Err(Error::big_too_long());
    }
    checked(
        a.negative != b.negative,
        magnitude::multiply(&a.digits, &b.digits),
    )
}

/// Rounds towards zero, and the remainder has the sign of `a`, as for
/// ordinary numbers.
fn divide(a: &Big, b: &Big) -> (Big, Big) {
    let (quotient, rest) = magnitude::divide(&a.digits, &b.digits);
    (
        Big::new(a.negative != b.negative, quotient),
        Big::new(a.negative, rest),
    )
}

fn power(base: &Big, exponent: &Big) -> Result<Big> {
    if exponent.negative {
        return Err(Error::type_mismatch(
            "big tidak bisa dipangkatkan dengan angka negatif",
            "Pangkatnya harus 0 atau lebih.",
        ));
    }
    let mut left = exponent.to_int().ok_or_else(Error::big_too_long)?;
    let mut square = base.clone();
    let mut result = Big::from(1);
    loop {
        if left % 2 == 1 {
            result = multiply(&result, &square)?;
        }
        left /= 2;
        if left == 0 {
            return Ok(result);
        }
        square = multiply(&square, &square)?;
    }
}

/// Of two numbers that are not negative.
pub fn common_divisor(a: &Big, b: &Big) -> Big {
    let (mut a, mut b) = (a.clone(), b.clone());
    while !b.is_zero() {
        let rest = divide(&a, &b).1;
        (a, b) = (b, rest);
    }
    a
}

/// Of two numbers that are not negative.
pub fn common_multiple(a: &Big, b: &Big) -> Result<Big> {
    let divisor = common_divisor(a, b);
    if divisor.is_zero() {
        return Ok(divisor);
    }
    multiply(&divide(a, &divisor).0, b)
}

fn checked(negative: bool, digits: Vec<u32>) -> Result<Big> {
    if digits.len() > MAX_LENGTH {
        return Err(Error::big_too_long());
    }
    Ok(Big::new(negative, digits))
}

/// About how many digits an operator goes through; 0 without a `big`.
pub fn work(op: BinaryOp, a: &Value, b: &Value) -> usize {
    let length = |n: &Value| match n {
        Value::Big(n) => n.length(),
        _ => 1,
    };
    if !matches!((a, b), (Value::Big(_), _) | (_, Value::Big(_))) {
        return 0;
    }
    let (x, y) = (length(a), length(b));
    match op {
        BinaryOp::Mul | BinaryOp::Div | BinaryOp::FloorDiv | BinaryOp::Rem => x * y,
        BinaryOp::Pow => {
            let times = match b {
                Value::Int(n) => usize::try_from(*n).unwrap_or(0),
                _ => MAX_LENGTH,
            };
            let length = x.saturating_mul(times).min(MAX_LENGTH);
            length * length
        }
        _ => x + y,
    }
}
