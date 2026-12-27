//! `gcd` and `lcm`.

use super::arguments::{list, whole_number};
use crate::diagnostics::{Error, Result};
use crate::runtime::{Big, Value, big};

/// What makes one number of two, for both kinds of whole numbers. `None`
/// means that the result is too large.
struct Join {
    small: fn(u64, u64) -> Option<u64>,
    big: fn(&Big, &Big) -> Result<Big>,
}

/// The greatest common divisor of the arguments, or of the items if the only
/// argument is a list. It is never negative, and `gcd(0, 0)` is 0.
pub(super) fn gcd(args: &[Value]) -> Result<Value> {
    let join = Join {
        small: |a, b| Some(common(a, b)),
        big: |a, b| Ok(big::common_divisor(a, b)),
    };
    fold("gcd", args, &join)
}

/// The least common multiple, which is 0 if any number is 0.
pub(super) fn lcm(args: &[Value]) -> Result<Value> {
    let join = Join {
        small: |a, b| match common(a, b) {
            0 => Some(0),
            divisor => (a / divisor).checked_mul(b),
        },
        big: big::common_multiple,
    };
    fold("lcm", args, &join)
}

fn fold(name: &str, args: &[Value], join: &Join) -> Result<Value> {
    let numbers: Vec<_> = match args {
        [only @ (Value::Int(_) | Value::Big(_))] => vec![only.clone()],
        [only] => {
            let numbers = list(name, only, &format!("{name}(d) atau {name}(12, 18)"))?;
            numbers.0.borrow().iter().cloned().collect()
        }
        _ => args.to_vec(),
    };
    if numbers.iter().any(|n| matches!(n, Value::Big(_))) {
        let sizes = numbers.iter().map(|n| match n {
            Value::Big(n) => Ok(n.absolute()),
            n => Ok(Big::from(whole_number(name, n)?).absolute()),
        });
        return reduce(name, sizes, |a, b| (join.big)(&a, &b)).map(Value::big);
    }
    let sizes = numbers
        .iter()
        .map(|n| whole_number(name, n).map(i64::unsigned_abs));
    let total = reduce(name, sizes, |a, b| {
        (join.small)(a, b).ok_or_else(Error::number_too_large)
    })?;
    let total = i64::try_from(total).map_err(|_| Error::number_too_large())?;
    Ok(Value::Int(total))
}

fn reduce<T>(
    name: &str,
    mut sizes: impl Iterator<Item = Result<T>>,
    join: impl Fn(T, T) -> Result<T>,
) -> Result<T> {
    let first = sizes.next().ok_or_else(|| Error::empty_list(name))??;
    sizes.try_fold(first, |total, size| join(total, size?))
}

fn common(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}
