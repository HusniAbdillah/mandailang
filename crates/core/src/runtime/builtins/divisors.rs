//! `gcd` and `lcm`.

use super::arguments::{list, whole_number};
use crate::diagnostics::{Error, Result};
use crate::runtime::Value;

/// The greatest common divisor of the arguments, or of the items if the only
/// argument is a list. It is never negative, and `gcd(0, 0)` is 0.
pub(super) fn gcd(args: &[Value]) -> Result<Value> {
    fold("gcd", args, |a, b| Some(common(a, b)))
}

/// The least common multiple, which is 0 if any number is 0.
pub(super) fn lcm(args: &[Value]) -> Result<Value> {
    fold("lcm", args, |a, b| match common(a, b) {
        0 => Some(0),
        divisor => (a / divisor).checked_mul(b),
    })
}

/// Joins the sizes of all numbers. `None` means that one does not fit.
fn fold(name: &str, args: &[Value], join: fn(u64, u64) -> Option<u64>) -> Result<Value> {
    let every = |numbers: &mut dyn Iterator<Item = &Value>| {
        let mut total = None;
        for number in numbers {
            let size = whole_number(name, number)?.unsigned_abs();
            total = Some(match total {
                None => size,
                Some(total) => join(total, size).ok_or_else(Error::number_too_large)?,
            });
        }
        total.ok_or_else(|| Error::empty_list(name))
    };
    let total = match args {
        [only @ Value::Int(_)] => every(&mut std::iter::once(only)),
        [only] => {
            let numbers = list(name, only, &format!("{name}(d) atau {name}(12, 18)"))?;
            every(&mut numbers.0.borrow().iter())
        }
        _ => every(&mut args.iter()),
    }?;
    let total = i64::try_from(total).map_err(|_| Error::number_too_large())?;
    Ok(Value::Int(total))
}

fn common(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}
