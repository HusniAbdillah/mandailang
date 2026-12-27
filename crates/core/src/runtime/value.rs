//! Runtime values.

use std::cell::RefCell;
use std::fmt;
use std::rc::Rc;

#[derive(Clone)]
pub enum Value {
    Number(f64),
    Text(Rc<String>),
    Bool(bool),
    List(Rc<List>),
    /// Result of a function that never ran `mulak`. It never reaches a
    /// variable; using it is error MDL003.
    Nothing,
}

/// Lists have reference semantics: two variables may share one.
#[derive(Default)]
pub struct List(pub RefCell<Vec<Value>>);

/// Dismantles deeply nested lists iteratively so dropping cannot overflow the stack.
impl Drop for List {
    fn drop(&mut self) {
        let mut rest = std::mem::take(self.0.get_mut());
        while let Some(n) = rest.pop() {
            if let Value::List(d) = n
                && let Some(mut d) = Rc::into_inner(d)
            {
                rest.append(d.0.get_mut());
            }
        }
    }
}

const MAX_DISPLAY_DEPTH: usize = 100;

impl Value {
    pub fn text(t: impl Into<String>) -> Value {
        Value::Text(Rc::new(t.into()))
    }

    pub fn list(items: Vec<Value>) -> Value {
        Value::List(Rc::new(List(RefCell::new(items))))
    }

    /// Indonesian type name for error messages.
    pub fn type_name(&self) -> &'static str {
        match self {
            Value::Number(_) => "angka",
            Value::Text(_) => "teks",
            Value::Bool(_) => "benar/salah",
            Value::List(_) => "daftar",
            Value::Nothing => "kosong",
        }
    }

    fn write_to(&self, f: &mut fmt::Formatter<'_>, parents: &mut Vec<*const List>) -> fmt::Result {
        match self {
            Value::Number(n) => write_number(f, *n),
            Value::Text(t) if parents.is_empty() => f.write_str(t),
            Value::Text(t) => {
                f.write_str("\"")?;
                for c in t.chars() {
                    match c {
                        '"' => f.write_str("\\\"")?,
                        '\\' => f.write_str("\\\\")?,
                        '\n' => f.write_str("\\n")?,
                        '\t' => f.write_str("\\t")?,
                        c => write!(f, "{c}")?,
                    }
                }
                f.write_str("\"")
            }
            Value::Bool(true) => f.write_str("botul"),
            Value::Bool(false) => f.write_str("sala"),
            Value::List(d) => {
                let address = Rc::as_ptr(d);
                if parents.contains(&address) || parents.len() >= MAX_DISPLAY_DEPTH {
                    return f.write_str("[...]");
                }
                parents.push(address);
                f.write_str("[")?;
                for (i, n) in d.0.borrow().iter().enumerate() {
                    if i > 0 {
                        f.write_str(", ")?;
                    }
                    n.write_to(f, parents)?;
                }
                parents.pop();
                f.write_str("]")
            }
            Value::Nothing => Ok(()),
        }
    }
}

fn write_number(f: &mut fmt::Formatter<'_>, n: f64) -> fmt::Result {
    if n == n.trunc() && n.abs() < 1e15 {
        write!(f, "{}", n as i64)
    } else {
        write!(f, "{n}")
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_to(f, &mut Vec::new())
    }
}

impl fmt::Debug for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}({self})", self.type_name())
    }
}
