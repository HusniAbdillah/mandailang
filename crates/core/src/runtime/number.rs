//! Arithmetic on numbers, shared by both engines.
//!
//! Programs see a single number type. Inside, a whole number is an `i64` and
//! only a fraction is an `f64`. Every result passes through [`from_float`] or
//! integer arithmetic, so a whole number up to 2^53 always has the same form,
//! and infinity and NaN never exist. A whole number is therefore exact, or
//! the operation fails; it is never rounded silently.

use std::cmp::Ordering;

use super::Value;
use crate::syntax::BinaryOp;

/// Up to here every whole `f64` is exact.
const MAX_EXACT: u64 = 1 << 53;
/// 2^63, the first whole number past the range of `i64`.
const INT_END: f64 = 9_223_372_036_854_775_808.0;

/// `None` means the result is too large for any number.
#[inline]
pub fn from_float(n: f64) -> Option<Value> {
    let whole = n as i64;
    if whole as f64 == n && whole.unsigned_abs() <= MAX_EXACT {
        Some(Value::Int(whole))
    } else if n.is_finite() {
        Some(Value::Float(n))
    } else {
        None
    }
}

/// Applies an operator to two numbers. `None` means that one of them is not a
/// number or that there is no result; [`super::ops::binary`] tells why.
pub fn apply(op: BinaryOp, a: &Value, b: &Value) -> Option<Value> {
    let (x, y) = match (a, b) {
        (Value::Int(x), Value::Int(y)) => return integers(op, *x, *y),
        (Value::Int(x), Value::Float(y)) => (*x as f64, *y),
        (Value::Float(x), Value::Int(y)) => (*x, *y as f64),
        (Value::Float(x), Value::Float(y)) => (*x, *y),
        _ => return None,
    };
    let result = match op {
        BinaryOp::Add => x + y,
        BinaryOp::Sub => x - y,
        BinaryOp::Mul => x * y,
        BinaryOp::Div => x / y,
        BinaryOp::FloorDiv => ((x - x % y) / y).round(),
        BinaryOp::Rem => x % y,
        BinaryOp::Pow => power(x, y),
        _ if op.is_bitwise() => return None,
        _ => return compare(a, b).map(|order| Value::Bool(op.accepts(order))),
    };
    from_float(result)
}

/// The path nearly every loop takes, so it is inlined into the machine.
#[inline(always)]
pub fn integers(op: BinaryOp, x: i64, y: i64) -> Option<Value> {
    Some(match op {
        BinaryOp::Add => Value::Int(x.checked_add(y)?),
        BinaryOp::Sub => Value::Int(x.checked_sub(y)?),
        BinaryOp::Mul => Value::Int(x.checked_mul(y)?),
        BinaryOp::Rem => Value::Int(remainder(x, y)?),
        BinaryOp::FloorDiv => Value::Int(quotient(x, y)?),
        BinaryOp::Div | BinaryOp::Pow => return uncommon(op, x, y),
        BinaryOp::BitAnd => Value::Int(x & y),
        BinaryOp::BitOr => Value::Int(x | y),
        BinaryOp::BitXor => Value::Int(x ^ y),
        BinaryOp::ShiftLeft => Value::Int(shift_left(x, y)?),
        BinaryOp::ShiftRight => Value::Int(x >> shift(y)?),
        BinaryOp::Eq => Value::Bool(x == y),
        BinaryOp::Ne => Value::Bool(x != y),
        BinaryOp::Lt => Value::Bool(x < y),
        BinaryOp::Le => Value::Bool(x <= y),
        BinaryOp::Gt => Value::Bool(x > y),
        BinaryOp::Ge => Value::Bool(x >= y),
    })
}

/// How far to shift, if a 64-bit number can be shifted that far.
#[inline(always)]
fn shift(by: i64) -> Option<u32> {
    u32::try_from(by).ok().filter(|by| *by < 64)
}

/// Fails if bits would be lost, as `x * 2 ** by` does.
#[inline(always)]
fn shift_left(x: i64, by: i64) -> Option<i64> {
    let by = shift(by)?;
    let shifted = x << by;
    (shifted >> by == x).then_some(shifted)
}

fn uncommon(op: BinaryOp, x: i64, y: i64) -> Option<Value> {
    if op == BinaryOp::Pow {
        return if y < 0 {
            from_float((x as f64).powf(y as f64))
        } else {
            integer_power(x, y as u64).map(Value::Int)
        };
    }
    // A division without a remainder stays exact, however large the number.
    if remainder(x, y)? == 0 {
        x.checked_div(y).map(Value::Int)
    } else {
        from_float(x as f64 / y as f64)
    }
}

/// Processors divide 32-bit numbers several times faster than 64-bit ones.
#[inline(always)]
fn both_small(x: i64, y: i64) -> Option<(u32, u32)> {
    Some((u32::try_from(x).ok()?, u32::try_from(y).ok()?))
}

/// The sign follows `x`, as in C++ and Rust.
#[inline(always)]
fn remainder(x: i64, y: i64) -> Option<i64> {
    match both_small(x, y) {
        Some((x, y)) => x.checked_rem(y).map(i64::from),
        None if y == 0 => None,
        // The smallest number modulo -1 is 0, though the division overflows.
        None => Some(x.wrapping_rem(y)),
    }
}

/// Rounds towards zero, so that `x // y * y + x % y == x`.
#[inline(always)]
fn quotient(x: i64, y: i64) -> Option<i64> {
    match both_small(x, y) {
        Some((x, y)) => x.checked_div(y).map(i64::from),
        None => x.checked_div(y),
    }
}

fn integer_power(base: i64, exponent: u64) -> Option<i64> {
    match (base, u32::try_from(exponent)) {
        (_, Ok(exponent)) => base.checked_pow(exponent),
        (0 | 1, _) => Some(base),
        (-1, _) => Some(if exponent.is_multiple_of(2) { 1 } else { -1 }),
        _ => None,
    }
}

/// Square roots get their own case because `powf` may differ in the last
/// digit between platforms, while `sqrt` may not.
fn power(base: f64, exponent: f64) -> f64 {
    if exponent == 0.5 {
        base.sqrt()
    } else {
        base.powf(exponent)
    }
}

/// `None` if either value is not a number.
pub fn compare(a: &Value, b: &Value) -> Option<Ordering> {
    match (a, b) {
        (Value::Int(a), Value::Int(b)) => Some(a.cmp(b)),
        (Value::Float(a), Value::Float(b)) => a.partial_cmp(b),
        (Value::Int(a), Value::Float(b)) => Some(compare_mixed(*a, *b)),
        (Value::Float(a), Value::Int(b)) => Some(compare_mixed(*b, *a).reverse()),
        _ => None,
    }
}

/// Exact even where converting `a` to `f64` would round it.
fn compare_mixed(a: i64, b: f64) -> Ordering {
    if b >= INT_END {
        Ordering::Less
    } else if b < -INT_END {
        Ordering::Greater
    } else {
        let whole = b.trunc();
        a.cmp(&(whole as i64)).then_with(|| whole.total_cmp(&b))
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum ParseError {
    /// The text is not written as a number.
    Malformed,
    TooLarge,
}

/// Accepts the number syntax of the language plus a leading minus.
/// `str::parse` alone is too lenient: it takes "inf" and "1e5".
pub fn parse(text: &str) -> Result<Value, ParseError> {
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let body = text.strip_prefix('-').unwrap_or(text);
    let value = match body.split_once('.') {
        None if digits(body) => text.parse().ok().map(Value::Int),
        Some((whole, fraction)) if digits(whole) && digits(fraction) => {
            // `12.0` is the whole number 12, even where `f64` would round it.
            if fraction.bytes().all(|b| b == b'0') {
                text[..text.len() - fraction.len() - 1]
                    .parse()
                    .ok()
                    .map(Value::Int)
            } else {
                text.parse().ok().and_then(from_float)
            }
        }
        _ => return Err(ParseError::Malformed),
    };
    value.ok_or(ParseError::TooLarge)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(value: Option<Value>) -> String {
        value.map_or("none".into(), |v| v.to_string())
    }

    #[test]
    fn whole_results_become_integers() {
        assert!(matches!(from_float(3.0), Some(Value::Int(3))));
        assert!(matches!(from_float(-0.0), Some(Value::Int(0))));
        assert!(matches!(from_float(2.5), Some(Value::Float(_))));
        // Past 2^53 a float may already be rounded, so it is not promoted.
        assert!(matches!(from_float(1e17), Some(Value::Float(_))));
        assert!(from_float(f64::INFINITY).is_none());
        assert!(from_float(f64::NAN).is_none());
    }

    #[test]
    fn integers_fail_instead_of_wrapping() {
        let (min, max) = (i64::MIN, i64::MAX);
        for (op, x, y) in [
            (BinaryOp::Add, max, 1),
            (BinaryOp::Sub, min, 1),
            (BinaryOp::Mul, max, 2),
            (BinaryOp::FloorDiv, min, -1),
            (BinaryOp::Div, min, -1),
            (BinaryOp::Pow, 2, 63),
            (BinaryOp::Pow, 3, i64::MAX),
            (BinaryOp::Rem, 1, 0),
        ] {
            assert!(integers(op, x, y).is_none(), "{op:?} {x} {y}");
        }
        assert_eq!(text(integers(BinaryOp::Rem, min, -1)), "0");
        assert_eq!(text(integers(BinaryOp::Pow, -1, i64::MAX)), "-1");
        assert_eq!(text(integers(BinaryOp::Pow, -2, 63)), min.to_string());
    }

    #[test]
    fn mixed_comparison_is_exact() {
        let near = i64::MAX - 1;
        assert_eq!(compare_mixed(near, INT_END), Ordering::Less);
        assert_eq!(compare_mixed(i64::MIN, -INT_END), Ordering::Equal);
        assert_eq!(compare_mixed(3, 3.5), Ordering::Less);
        assert_eq!(compare_mixed(-3, -3.5), Ordering::Greater);
        assert_eq!(compare_mixed(4, 3.5), Ordering::Greater);
    }

    #[test]
    fn division_and_remainder_agree() {
        for (x, y) in [(7, 2), (-7, 2), (7, -2), (-7, -2), (i64::MAX, 1 << 40)] {
            let (Some(Value::Int(q)), Some(Value::Int(r))) = (
                integers(BinaryOp::FloorDiv, x, y),
                integers(BinaryOp::Rem, x, y),
            ) else {
                panic!("{x} {y}");
            };
            assert_eq!(q * y + r, x);
        }
        let tenth = Value::Float(0.1);
        assert_eq!(text(apply(BinaryOp::FloorDiv, &Value::Int(1), &tenth)), "9");
    }

    #[test]
    fn parses_only_the_number_syntax() {
        assert!(matches!(parse("12.0"), Ok(Value::Int(12))));
        assert!(matches!(
            parse("9007199254740993.0"),
            Ok(Value::Int(9_007_199_254_740_993))
        ));
        assert!(matches!(
            parse("-9223372036854775808"),
            Ok(Value::Int(i64::MIN))
        ));
        assert_eq!(
            parse("9223372036854775808").unwrap_err(),
            ParseError::TooLarge
        );
        for bad in ["", "-", "1.", ".5", "1e5", "inf", "--1", "+1", "1,5"] {
            assert_eq!(parse(bad).unwrap_err(), ParseError::Malformed, "{bad}");
        }
    }
}
