//! Built-in functions.

use super::Value;
use crate::MAX_SIZE;
use crate::diagnostics::{Error, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Builtin {
    Text,
    Number,
    Random,
    Length,
    Push,
}

/// Name, function, and number of arguments.
pub const BUILTINS: [(&str, Builtin, usize); 5] = [
    ("tulisan", Builtin::Text, 1),
    ("angko", Builtin::Number, 1),
    ("parbaeni", Builtin::Random, 2),
    ("bahat", Builtin::Length, 1),
    ("tamba", Builtin::Push, 2),
];

impl Builtin {
    pub fn from_name(name: &str) -> Option<Builtin> {
        BUILTINS
            .iter()
            .find(|(n, ..)| *n == name)
            .map(|(_, b, _)| *b)
    }

    pub fn name(self) -> &'static str {
        BUILTINS[self as usize].0
    }

    pub fn call(self, args: &[Value], rng: &mut Rng) -> Result<Value> {
        let (name, _, expected) = BUILTINS[self as usize];
        if args.len() != expected {
            return Err(Error::arity(name, expected, args.len()));
        }
        match self {
            Builtin::Text => Ok(match &args[0] {
                t @ Value::Text(_) => t.clone(),
                n => Value::text(n.to_string()),
            }),
            Builtin::Number => match &args[0] {
                Value::Text(t) => parse_number(t)
                    .map(Value::Number)
                    .ok_or_else(|| Error::not_a_number(t)),
                n @ Value::Number(_) => Ok(n.clone()),
                n => Err(Error::type_mismatch(
                    format!("angko(...) memerlukan teks, bukan {}", n.type_name()),
                    "Contoh: angko(\"12\").",
                )),
            },
            Builtin::Random => {
                let (Some(a), Some(b)) = (integer(&args[0]), integer(&args[1])) else {
                    return Err(Error::type_mismatch(
                        "parbaeni(...) memerlukan dua bilangan bulat",
                        "Contoh: parbaeni(1, 6).",
                    ));
                };
                if a > b {
                    return Err(Error::type_mismatch(
                        format!("batas bawah acak ({a}) lebih besar dari batas atasnya ({b})"),
                        format!("Tukar urutannya: parbaeni({b}, {a})."),
                    ));
                }
                Ok(Value::Number(rng.between(a, b) as f64))
            }
            Builtin::Length => match &args[0] {
                Value::Text(t) => Ok(Value::Number(t.chars().count() as f64)),
                Value::List(d) => Ok(Value::Number(d.0.borrow().len() as f64)),
                n => Err(Error::type_mismatch(
                    format!(
                        "bahat(...) memerlukan teks atau daftar, bukan {}",
                        n.type_name()
                    ),
                    "Contoh: bahat(\"horas\") atau bahat([1, 2, 3]).",
                )),
            },
            Builtin::Push => match &args[0] {
                Value::List(d) => {
                    let mut d = d.0.borrow_mut();
                    if d.len() >= MAX_SIZE {
                        return Err(Error::limit(
                            "isi daftarnya terlalu banyak",
                            "Periksa perulangan yang terus menambah isi daftar.",
                        ));
                    }
                    d.push(args[1].clone());
                    Ok(Value::Nothing)
                }
                n => Err(Error::type_mismatch(
                    format!("tamba(...) memerlukan daftar, bukan {}", n.type_name()),
                    "Contoh: tamba(d, 4), dengan d sebuah daftar.",
                )),
            },
        }
    }
}

/// Integers that f64 represents exactly.
fn integer(n: &Value) -> Option<i64> {
    const MAX_EXACT: f64 = 9_007_199_254_740_992.0;
    match n {
        Value::Number(n) if *n == n.trunc() && n.abs() <= MAX_EXACT => Some(*n as i64),
        _ => None,
    }
}

/// Accepts the number syntax of the language plus a leading minus.
/// `str::parse` alone is too lenient: it takes "inf" and "1e5".
fn parse_number(text: &str) -> Option<f64> {
    let t = text.trim();
    let body = t.strip_prefix('-').unwrap_or(t);
    let (integer, fraction) = body.split_once('.').unwrap_or((body, "0"));
    let digit = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    if digit(integer) && digit(fraction) {
        t.parse().ok()
    } else {
        None
    }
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

    fn between(&mut self, a: i64, b: i64) -> i64 {
        let span = (b - a) as u128 + 1;
        a + ((u128::from(self.next()) * span) >> 64) as i64
    }
}
