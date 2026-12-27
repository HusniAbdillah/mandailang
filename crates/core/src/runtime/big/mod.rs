//! Whole numbers of any length, made with `big(...)`.
//!
//! They are a type of their own, so that ordinary numbers stay fast and still
//! tell when a result no longer fits.

mod magnitude;
mod operators;

use std::cmp::Ordering;
use std::fmt;

pub use operators::{apply, common_divisor, common_multiple, compare, no_bits, work};

/// Numbers of more digits in base 10^9 are refused, since calculating with
/// them would seem to hang. That is about 100,000 decimal digits.
const MAX_LENGTH: usize = 11_112;

#[derive(Clone, PartialEq, Eq)]
pub struct Big {
    /// Never set for 0.
    negative: bool,
    digits: Vec<u32>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ParseError {
    /// The text is not written as a whole number.
    Malformed,
    TooLarge,
}

impl Big {
    fn new(negative: bool, digits: Vec<u32>) -> Self {
        Big {
            negative: negative && !digits.is_empty(),
            digits,
        }
    }

    /// Digits in an optional minus sign and nothing else.
    pub fn parse(text: &str) -> Result<Big, ParseError> {
        let body = text.strip_prefix('-').unwrap_or(text);
        if body.is_empty() || !body.bytes().all(|b| b.is_ascii_digit()) {
            return Err(ParseError::Malformed);
        }
        let body = body.trim_start_matches('0');
        if body.len() > MAX_LENGTH * magnitude::WIDTH {
            return Err(ParseError::TooLarge);
        }
        let number = |digits: &[u8]| {
            let add = |n, digit: &u8| n * 10 + u32::from(digit - b'0');
            digits.iter().fold(0, add)
        };
        let digits = body.as_bytes().rchunks(magnitude::WIDTH).map(number);
        Ok(Big::new(text.starts_with('-'), digits.collect()))
    }

    /// The whole part of a finite number, exactly.
    fn from_float(n: f64) -> Big {
        const MANTISSA_BITS: u32 = 52;
        let bits = n.trunc().abs().to_bits();
        let exponent = (bits >> MANTISSA_BITS) as i32 - 1075;
        let mantissa = (bits & ((1 << MANTISSA_BITS) - 1)) | 1 << MANTISSA_BITS;
        if exponent < 0 {
            // Everything below the point is 0 already.
            return Big::from(n as i64);
        }
        let mut digits = magnitude::from_int(mantissa);
        for _ in 0..exponent {
            digits = magnitude::scale(&digits, 2, 0);
        }
        Big::new(n < 0.0, digits)
    }

    pub fn to_int(&self) -> Option<i64> {
        let mut digits = self.digits.iter().rev();
        let size = digits.try_fold(0_i128, |n, digit| {
            n.checked_mul(i128::from(magnitude::BASE))?
                .checked_add(i128::from(*digit))
        })?;
        i64::try_from(if self.negative { -size } else { size }).ok()
    }

    pub fn negate(&self) -> Big {
        Big::new(!self.negative, self.digits.clone())
    }

    pub fn absolute(&self) -> Big {
        Big::new(false, self.digits.clone())
    }

    pub fn is_zero(&self) -> bool {
        self.digits.is_empty()
    }

    /// How many digits it has in base 10^9.
    pub fn length(&self) -> usize {
        self.digits.len()
    }
}

impl From<i64> for Big {
    fn from(n: i64) -> Self {
        Big::new(n < 0, magnitude::from_int(n.unsigned_abs()))
    }
}

impl Ord for Big {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self.negative, other.negative) {
            (false, true) => Ordering::Greater,
            (true, false) => Ordering::Less,
            (false, false) => magnitude::compare(&self.digits, &other.digits),
            (true, true) => magnitude::compare(&other.digits, &self.digits),
        }
    }
}

impl PartialOrd for Big {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for Big {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut digits = self.digits.iter().rev();
        let Some(first) = digits.next() else {
            return f.write_str("0");
        };
        write!(f, "{}{first}", if self.negative { "-" } else { "" })?;
        digits.try_for_each(|digit| write!(f, "{digit:09}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn big(text: &str) -> Big {
        Big::parse(text).unwrap()
    }

    #[test]
    fn text_and_back() {
        for text in [
            "0",
            "-1",
            "999999999",
            "1000000000",
            "-123456789000000000000000001",
        ] {
            assert_eq!(big(text).to_string(), text);
        }
        assert_eq!(big("-000").to_string(), "0");
        assert_eq!(big("0000000000000012").to_string(), "12");
        for bad in ["", "-", "+1", "1.0", "1e5", "--1", " 1"] {
            assert!(Big::parse(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn small_numbers_convert_exactly() {
        for n in [0, 1, -1, i64::MAX, i64::MIN, 1_000_000_000] {
            assert_eq!(Big::from(n).to_string(), n.to_string());
            assert_eq!(Big::from(n).to_int(), Some(n));
        }
        assert_eq!(big("9223372036854775808").to_int(), None);
        assert_eq!(big("-9223372036854775809").to_int(), None);
        assert_eq!(big(&"9".repeat(60)).to_int(), None);
    }

    #[test]
    fn floats_convert_exactly() {
        for n in [
            0.0,
            0.5,
            -2.75,
            1e15,
            1e22,
            -3e40,
            f64::MAX,
            9_007_199_254_740_993.0,
        ] {
            assert_eq!(Big::from_float(n).to_string(), format!("{:.0}", n.trunc()));
        }
    }
}
