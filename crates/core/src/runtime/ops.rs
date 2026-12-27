//! Operator semantics, shared by both engines.

use std::rc::Rc;

use super::Value;
use crate::MAX_SIZE;
use crate::diagnostics::{Error, Result};
use crate::syntax::BinaryOp;

pub fn binary(op: BinaryOp, a: &Value, b: &Value) -> Result<Value> {
    use Value::{Bool, Number, Text};
    Ok(match (op, a, b) {
        (BinaryOp::Eq, a, b) => Bool(equals(a, b, 0)?),
        (BinaryOp::Ne, a, b) => Bool(!equals(a, b, 0)?),

        (BinaryOp::Add, Number(a), Number(b)) => Number(a + b),
        (BinaryOp::Sub, Number(a), Number(b)) => Number(a - b),
        (BinaryOp::Mul, Number(a), Number(b)) => Number(a * b),
        (BinaryOp::Div | BinaryOp::Rem, Number(_), Number(0.0)) => {
            return Err(Error::division_by_zero());
        }
        (BinaryOp::Div, Number(a), Number(b)) => Number(a / b),
        (BinaryOp::Rem, Number(a), Number(b)) => Number(a % b),
        (BinaryOp::Lt, Number(a), Number(b)) => Bool(a < b),
        (BinaryOp::Le, Number(a), Number(b)) => Bool(a <= b),
        (BinaryOp::Gt, Number(a), Number(b)) => Bool(a > b),
        (BinaryOp::Ge, Number(a), Number(b)) => Bool(a >= b),

        (BinaryOp::Add, Text(a), Text(b)) => {
            if a.len() + b.len() > MAX_SIZE {
                return Err(Error::limit(
                    "teksnya terlalu panjang",
                    "Periksa perulangan yang terus menyambung teks.",
                ));
            }
            let mut t = String::with_capacity(a.len() + b.len());
            t.push_str(a);
            t.push_str(b);
            Text(Rc::new(t))
        }
        (BinaryOp::Lt, Text(a), Text(b)) => Bool(a < b),
        (BinaryOp::Le, Text(a), Text(b)) => Bool(a <= b),
        (BinaryOp::Gt, Text(a), Text(b)) => Bool(a > b),
        (BinaryOp::Ge, Text(a), Text(b)) => Bool(a >= b),

        _ => return Err(type_mismatch(op, a, b)),
    })
}

fn type_mismatch(op: BinaryOp, a: &Value, b: &Value) -> Error {
    let (ta, tb) = (a.type_name(), b.type_name());
    let (sign, hint) = match op {
        BinaryOp::Add => (
            "+",
            match (a, b) {
                (Value::Text(_), _) | (_, Value::Text(_)) => {
                    "Ubah dulu ke teks dengan tulisan(...), misalnya \"umur \" + tulisan(12)."
                }
                (Value::List(_), _) => "Untuk menambah isi daftar, pakai tamba(daftar, nilai).",
                _ => "Tanda + hanya untuk angka dengan angka, atau teks dengan teks.",
            },
        ),
        BinaryOp::Sub => ("-", "Kedua sisinya harus angka."),
        BinaryOp::Mul => ("*", "Kedua sisinya harus angka."),
        BinaryOp::Div => ("/", "Kedua sisinya harus angka."),
        BinaryOp::Rem => ("%", "Kedua sisinya harus angka."),
        BinaryOp::Lt => ("<", "Bandingkan dua angka atau dua teks."),
        BinaryOp::Le => ("<=", "Bandingkan dua angka atau dua teks."),
        BinaryOp::Gt => (">", "Bandingkan dua angka atau dua teks."),
        BinaryOp::Ge => (">=", "Bandingkan dua angka atau dua teks."),
        BinaryOp::Eq | BinaryOp::Ne => ("==", ""),
    };
    let hint = if op != BinaryOp::Add && matches!((a, b), (Value::Text(_), _) | (_, Value::Text(_)))
    {
        format!("{hint} Ubah teks ke angka dengan angko(...).")
    } else {
        hint.to_string()
    };
    Error::type_mismatch(
        format!("tanda {sign} tidak bisa dipakai untuk {ta} dan {tb}"),
        hint,
    )
}

fn equals(a: &Value, b: &Value, depth: usize) -> Result<bool> {
    Ok(match (a, b) {
        (Value::Number(a), Value::Number(b)) => a == b,
        (Value::Text(a), Value::Text(b)) => a == b,
        (Value::Bool(a), Value::Bool(b)) => a == b,
        (Value::List(a), Value::List(b)) => {
            if Rc::ptr_eq(a, b) {
                return Ok(true);
            }
            if depth >= 200 {
                return Err(Error::limit(
                    "daftar yang dibandingkan bersarang terlalu dalam",
                    "Bandingkan isinya satu per satu.",
                ));
            }
            let (a, b) = (a.0.borrow(), b.0.borrow());
            if a.len() != b.len() {
                return Ok(false);
            }
            for (a, b) in a.iter().zip(b.iter()) {
                if !equals(a, b, depth + 1)? {
                    return Ok(false);
                }
            }
            true
        }
        _ => false,
    })
}

pub fn negate(n: &Value) -> Result<Value> {
    match n {
        Value::Number(a) => Ok(Value::Number(-a)),
        n => Err(Error::type_mismatch(
            format!("tanda - tidak bisa dipakai untuk {}", n.type_name()),
            "Pakai - di depan angka.",
        )),
    }
}

pub fn not(n: &Value) -> Result<Value> {
    match n {
        Value::Bool(b) => Ok(Value::Bool(!b)),
        n => Err(Error::type_mismatch(
            format!("tanda ! tidak bisa dipakai untuk {}", n.type_name()),
            "Pakai ! di depan botul, sala, atau perbandingan dalam kurung.",
        )),
    }
}

/// Conditions and both sides of `dohot`/`sanga` must be booleans.
pub fn truthy(n: &Value) -> Result<bool> {
    match n {
        Value::Bool(b) => Ok(*b),
        n => Err(Error::type_mismatch(
            format!("di sini perlu benar/salah, tetapi isinya {}", n.type_name()),
            "Tulis perbandingan, misalnya x > 0 atau x == \"ya\".",
        )),
    }
}

/// Raised when a function without `mulak` is used as a value.
pub fn missing_value(function: &str) -> Error {
    Error::type_mismatch(
        format!("{function}(...) tidak mengembalikan nilai"),
        format!("Tambahkan mulak di dalam {function}, atau panggil di baris sendiri."),
    )
}

fn position(index: &Value, len: usize) -> Result<usize> {
    let Value::Number(n) = index else {
        return Err(Error::type_mismatch(
            format!("indeks daftar harus angka, bukan {}", index.type_name()),
            "Tulis misalnya d[0] untuk isi pertama.",
        ));
    };
    if *n != n.trunc() {
        return Err(Error::type_mismatch(
            format!("indeks daftar harus bilangan bulat, bukan {index}"),
            "Tulis misalnya d[0] untuk isi pertama.",
        ));
    }
    if *n < 0.0 || *n >= len as f64 {
        return Err(Error::index_out_of_range(&index.to_string(), len));
    }
    Ok(*n as usize)
}

fn not_a_list(n: &Value) -> Error {
    Error::type_mismatch(
        format!("tanda [ ] hanya untuk daftar, bukan {}", n.type_name()),
        "Buat daftar dengan kurung siku, misalnya baen d = [1, 2, 3].",
    )
}

pub fn get_index(list: &Value, index: &Value) -> Result<Value> {
    let Value::List(d) = list else {
        return Err(not_a_list(list));
    };
    let items = d.0.borrow();
    let i = position(index, items.len())?;
    Ok(items[i].clone())
}

pub fn set_index(list: &Value, index: &Value, value: Value) -> Result<()> {
    let Value::List(d) = list else {
        return Err(not_a_list(list));
    };
    let mut items = d.0.borrow_mut();
    let i = position(index, items.len())?;
    let previous = std::mem::replace(&mut items[i], value);
    // The old value may point back to this list, so end the borrow first.
    drop(items);
    drop(previous);
    Ok(())
}
