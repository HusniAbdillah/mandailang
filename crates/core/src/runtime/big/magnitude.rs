//! Arithmetic on whole numbers without a sign.
//!
//! A number is a list of digits in base 10^9, the lowest first and without
//! zeros at the end, so 0 has none. That base makes reading and writing a
//! number as fast as going through its text.

use std::cmp::Ordering;

pub const BASE: u64 = 1_000_000_000;
/// Decimal digits in one digit of ours.
pub const WIDTH: usize = 9;

pub fn compare(a: &[u32], b: &[u32]) -> Ordering {
    let by_digits = || a.iter().rev().cmp(b.iter().rev());
    a.len().cmp(&b.len()).then_with(by_digits)
}

fn trim(mut digits: Vec<u32>) -> Vec<u32> {
    while digits.last() == Some(&0) {
        digits.pop();
    }
    digits
}

pub fn from_int(mut n: u64) -> Vec<u32> {
    let mut digits = Vec::new();
    while n > 0 {
        digits.push((n % BASE) as u32);
        n /= BASE;
    }
    digits
}

pub fn add(a: &[u32], b: &[u32]) -> Vec<u32> {
    let (long, short) = if a.len() < b.len() { (b, a) } else { (a, b) };
    let mut out = Vec::with_capacity(long.len() + 1);
    let mut carry = 0;
    for (at, digit) in long.iter().enumerate() {
        let sum = u64::from(*digit) + u64::from(short.get(at).copied().unwrap_or(0)) + carry;
        out.push((sum % BASE) as u32);
        carry = sum / BASE;
    }
    out.push(carry as u32);
    trim(out)
}

/// `a - b`, where `a` is not the smaller one.
pub fn subtract(a: &[u32], b: &[u32]) -> Vec<u32> {
    let mut out = Vec::with_capacity(a.len());
    let mut borrow = 0;
    for (at, digit) in a.iter().enumerate() {
        let taken = u64::from(b.get(at).copied().unwrap_or(0)) + borrow;
        let digit = u64::from(*digit);
        borrow = u64::from(digit < taken);
        out.push((digit + borrow * BASE - taken) as u32);
    }
    trim(out)
}

pub fn multiply(a: &[u32], b: &[u32]) -> Vec<u32> {
    // Dividing takes most of the time, so a whole column is summed up first.
    // Eight products at a time move over to `carry` before the sum overflows.
    const FULL: u64 = 8 * BASE * BASE;
    if a.is_empty() || b.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::with_capacity(a.len() + b.len());
    let mut sum = 0;
    for column in 0..a.len() + b.len() - 1 {
        let mut carry = 0;
        let first = (column + 1).saturating_sub(b.len());
        let last = column.min(a.len() - 1);
        let others = b[column - last..=column - first].iter().rev();
        for (x, y) in a[first..=last].iter().zip(others) {
            sum += u64::from(*x) * u64::from(*y);
            if sum >= FULL {
                sum -= FULL;
                carry += FULL / BASE;
            }
        }
        out.push((sum % BASE) as u32);
        sum = sum / BASE + carry;
    }
    while sum > 0 {
        out.push((sum % BASE) as u32);
        sum /= BASE;
    }
    trim(out)
}

/// `a * by + plus`
pub fn scale(a: &[u32], by: u32, plus: u32) -> Vec<u32> {
    let mut carry = u64::from(plus);
    let mut out = Vec::with_capacity(a.len() + 1);
    for digit in a {
        let product = u64::from(*digit) * u64::from(by) + carry;
        out.push((product % BASE) as u32);
        carry = product / BASE;
    }
    out.push((carry % BASE) as u32);
    out.push((carry / BASE) as u32);
    trim(out)
}

fn divide_by_digit(a: &[u32], by: u32) -> (Vec<u32>, u32) {
    let mut rest = 0;
    let mut quotient = vec![0; a.len()];
    for (at, digit) in a.iter().enumerate().rev() {
        let part = rest * BASE + u64::from(*digit);
        quotient[at] = (part / u64::from(by)) as u32;
        rest = part % u64::from(by);
    }
    (trim(quotient), rest as u32)
}

/// Quotient and remainder. `b` is not 0. This is long division as on paper;
/// see Knuth, The Art of Computer Programming, 4.3.1, algorithm D.
pub fn divide(a: &[u32], b: &[u32]) -> (Vec<u32>, Vec<u32>) {
    if compare(a, b).is_lt() {
        return (Vec::new(), a.to_vec());
    }
    let [.., top] = b else {
        unreachable!("dividing by zero is an error before this")
    };
    if b.len() == 1 {
        let (quotient, rest) = divide_by_digit(a, *top);
        return (quotient, from_int(u64::from(rest)));
    }
    // With a large first digit, a guess is at most two too high.
    let factor = (BASE / (u64::from(*top) + 1)) as u32;
    let b = scale(b, factor, 0);
    let mut rest = scale(a, factor, 0);
    rest.resize(a.len() + 1, 0);
    let size = b.len();
    let (first, second) = (u64::from(b[size - 1]), u64::from(b[size - 2]));

    let mut quotient = vec![0; rest.len() - size];
    for at in (0..quotient.len()).rev() {
        let part = u64::from(rest[at + size]) * BASE + u64::from(rest[at + size - 1]);
        let (mut guess, mut left) = (part / first, part % first);
        while guess >= BASE || guess * second > left * BASE + u64::from(rest[at + size - 2]) {
            guess -= 1;
            left += first;
            if left >= BASE {
                break;
            }
        }
        if take_away(&mut rest[at..=at + size], &b, guess) {
            guess -= 1;
            give_back(&mut rest[at..=at + size], &b);
        }
        quotient[at] = guess as u32;
    }
    let (rest, _) = divide_by_digit(&trim(rest), factor);
    (trim(quotient), rest)
}

/// `rest -= b * times`; tells whether that was too much.
fn take_away(rest: &mut [u32], b: &[u32], times: u64) -> bool {
    let mut carry = 0;
    for (at, digit) in rest.iter_mut().enumerate() {
        carry += b.get(at).map_or(0, |b| u64::from(*b) * times);
        let taken = carry % BASE;
        carry /= BASE;
        let current = u64::from(*digit);
        if current < taken {
            *digit = (current + BASE - taken) as u32;
            carry += 1;
        } else {
            *digit = (current - taken) as u32;
        }
    }
    carry > 0
}

/// Undoes one time of [`take_away`]. What it borrowed cancels the last carry.
fn give_back(rest: &mut [u32], b: &[u32]) {
    let mut carry = 0;
    for (at, digit) in rest.iter_mut().enumerate() {
        let sum = u64::from(*digit) + b.get(at).map_or(0, |b| u64::from(*b)) + carry;
        *digit = (sum % BASE) as u32;
        carry = sum / BASE;
    }
}
