//! Runtime values.

use std::cell::RefCell;
use std::cmp::{Ordering, Reverse};
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, VecDeque};
use std::fmt;
use std::rc::Rc;

use super::multiset::Counts;
use super::{Big, Builtin, Text, ops};
use crate::diagnostics::Error;

/// Every variant holds nothing or exactly eight bytes, which lets the compiler
/// keep a value in two registers. That is why there are [`Real`] and [`Truth`].
#[derive(Clone)]
pub enum Value {
    /// A whole number. Programs see one number type; [`super::number`]
    /// decides which of the two forms a result takes.
    Int(i64),
    /// A fraction, or a number too large to be exact. Never infinite or NaN.
    Float(Real),
    /// A whole number of any length. It never changes.
    Big(Rc<Big>),
    Text(Rc<Text>),
    Bool(Truth),
    List(Rc<List>),
    Map(Rc<Map>),
    Set(Rc<Set>),
    Multiset(Rc<Multiset>),
    Heap(Rc<Heap>),
    Record(Rc<Record>),
    Function(Rc<Callable>),
    /// `kosong`
    Null,
    /// Result of a function that never ran `mulak`. It never reaches a
    /// variable; using it is error MDL003.
    Nothing,
}

/// The bits of an `f64`.
#[derive(Clone, Copy)]
pub struct Real(u64);

impl Real {
    #[inline(always)]
    pub fn get(self) -> f64 {
        f64::from_bits(self.0)
    }
}

/// A `bool` as large as the other values.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u64)]
pub enum Truth {
    No,
    Yes,
}

impl Truth {
    #[inline(always)]
    pub fn get(self) -> bool {
        self == Truth::Yes
    }
}

// Everything below has reference semantics: two variables may share one.

/// Open at both ends, so that it also serves as a stack and as a queue.
#[derive(Default)]
pub struct List(pub RefCell<VecDeque<Value>>);

/// Always in the order of its keys.
#[derive(Default)]
pub struct Map(pub RefCell<BTreeMap<Key, Value>>);

/// Always in order.
#[derive(Default)]
pub struct Set(pub RefCell<BTreeSet<Key>>);

/// Like a set, but it keeps equal items.
#[derive(Default)]
pub struct Multiset(pub RefCell<Counts>);

/// A priority queue that gives its smallest item first.
#[derive(Default)]
pub struct Heap(pub RefCell<BinaryHeap<Reverse<Key>>>);

/// A value made by a `bontuk`.
pub struct Record {
    pub shape: Rc<Shape>,
    pub fields: RefCell<Vec<Value>>,
}

#[derive(Debug)]
pub struct Shape {
    pub name: Rc<str>,
    pub fields: Vec<Rc<str>>,
}

impl Shape {
    pub fn position(&self, field: &Rc<str>) -> Option<usize> {
        // The compiler shares its names, so comparing addresses usually settles it.
        let same = |f: &&Rc<str>| Rc::ptr_eq(f, field);
        let shared = self.fields.iter().position(|f| same(&f));
        shared.or_else(|| self.fields.iter().position(|f| f == field))
    }
}

/// A function used as a value.
pub struct Callable {
    pub name: Rc<str>,
    pub target: Target,
    /// Variables an unnamed function took along from where it was written.
    pub captured: Vec<Value>,
}

#[derive(Clone)]
pub enum Target {
    /// Number of the function in the engine that made the value.
    Slot(u32),
    Builtin(Builtin),
    Constructor(Rc<Shape>),
}

/// A value inside a map, set, or heap. Nothing else can change it, so its
/// place in the order is safe; see [`super::collection::key`].
pub struct Key(pub(super) Value);

impl Ord for Key {
    fn cmp(&self, other: &Self) -> Ordering {
        ops::order(&self.0, &other.0, 0, &mut false)
    }
}

impl PartialOrd for Key {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for Key {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other).is_eq()
    }
}

impl Eq for Key {}

/// Drops values one after another, however deeply they are nested, so that
/// dropping a long chain of them cannot overflow the stack.
fn dismantle(mut rest: Vec<Value>) {
    while let Some(value) = rest.pop() {
        match value {
            Value::List(d) => {
                rest.extend(Rc::into_inner(d).map_or_else(VecDeque::new, |d| d.0.take()))
            }
            Value::Map(m) => {
                rest.extend(Rc::into_inner(m).map_or_else(Vec::new, |m| m.take_values()))
            }
            Value::Record(r) => {
                rest.extend(Rc::into_inner(r).map_or_else(Vec::new, |r| r.fields.take()))
            }
            Value::Function(f) => {
                rest.extend(
                    Rc::into_inner(f)
                        .map_or_else(Vec::new, |mut f| std::mem::take(&mut f.captured)),
                );
            }
            // Keys are never nested deeply.
            _ => {}
        }
    }
}

impl Drop for List {
    fn drop(&mut self) {
        let items = self.0.get_mut();
        if items.iter().any(Value::is_container) {
            dismantle(std::mem::take(items).into());
        }
    }
}

impl Map {
    fn take_values(&self) -> Vec<Value> {
        self.0.take().into_values().collect()
    }
}

impl Drop for Map {
    fn drop(&mut self) {
        if self.0.get_mut().values().any(Value::is_container) {
            dismantle(self.take_values());
        }
    }
}

impl Drop for Record {
    fn drop(&mut self) {
        if self.fields.get_mut().iter().any(Value::is_container) {
            dismantle(self.fields.take());
        }
    }
}

impl Drop for Callable {
    fn drop(&mut self) {
        if self.captured.iter().any(Value::is_container) {
            dismantle(std::mem::take(&mut self.captured));
        }
    }
}

const MAX_DISPLAY_DEPTH: usize = 100;

impl Value {
    #[inline(always)]
    pub fn float(n: f64) -> Self {
        Value::Float(Real(n.to_bits()))
    }

    #[inline(always)]
    pub fn bool(b: bool) -> Self {
        Value::Bool(if b { Truth::Yes } else { Truth::No })
    }

    pub fn big(n: Big) -> Self {
        Value::Big(Rc::new(n))
    }

    pub fn text(t: impl Into<Text>) -> Value {
        Value::Text(Rc::new(t.into()))
    }

    /// Text of one character. Programs that walk through text create many of
    /// these, so the common ones are shared.
    pub fn character(c: char) -> Value {
        thread_local! {
            static ASCII: [Rc<Text>; 128] =
                std::array::from_fn(|code| Rc::new(char::from(code as u8).into()));
        }
        match ASCII.with(|shared| shared.get(c as usize).cloned()) {
            Some(text) => Value::Text(text),
            None => Value::text(c),
        }
    }

    pub fn list(items: impl Into<VecDeque<Value>>) -> Value {
        Value::List(Rc::new(List(RefCell::new(items.into()))))
    }

    pub fn map(entries: BTreeMap<Key, Value>) -> Value {
        Value::Map(Rc::new(Map(RefCell::new(entries))))
    }

    /// A map whose keys are names, for values made by built-in functions.
    pub fn named(entries: impl IntoIterator<Item = (&'static str, Value)>) -> Value {
        let entries = entries.into_iter().map(|(k, v)| (Key(Value::text(k)), v));
        Value::map(entries.collect())
    }

    /// What `anggo sala e` puts in `e`.
    pub fn error(error: &Error) -> Value {
        let file = error.file.as_ref().map(|f| ("file", Value::text(&**f)));
        let entries = [
            ("kode", Value::text(error.code.to_string())),
            ("pesan", Value::text(&*error.message)),
            ("arti", Value::text(&*error.meaning)),
            ("saran", Value::text(&*error.hint)),
            ("baris", Value::Int(i64::from(error.line))),
        ];
        Value::named(entries.into_iter().chain(file))
    }

    pub fn set(items: BTreeSet<Key>) -> Value {
        Value::Set(Rc::new(Set(RefCell::new(items))))
    }

    pub fn multiset(items: Counts) -> Value {
        Value::Multiset(Rc::new(Multiset(RefCell::new(items))))
    }

    pub fn heap(items: BinaryHeap<Reverse<Key>>) -> Value {
        Value::Heap(Rc::new(Heap(RefCell::new(items))))
    }

    pub fn record(shape: Rc<Shape>, fields: Vec<Value>) -> Value {
        let fields = RefCell::new(fields);
        Value::Record(Rc::new(Record { shape, fields }))
    }

    pub fn function(name: Rc<str>, target: Target, captured: Vec<Value>) -> Value {
        Value::Function(Rc::new(Callable {
            name,
            target,
            captured,
        }))
    }

    /// Whether dropping it may drop other values in turn.
    fn is_container(&self) -> bool {
        matches!(
            self,
            Value::List(_) | Value::Map(_) | Value::Record(_) | Value::Function(_)
        )
    }

    /// Indonesian type name for error messages and `jenis`.
    pub fn type_name(&self) -> &'static str {
        match self {
            Value::Int(_) | Value::Float(_) => "angka",
            Value::Big(_) => "big",
            Value::Text(_) => "teks",
            Value::Bool(_) => "benar/salah",
            Value::List(_) => "list",
            Value::Map(_) => "map",
            Value::Set(_) => "lugut",
            Value::Multiset(_) => "multiset",
            Value::Heap(_) => "heap",
            Value::Record(_) => "bontuk",
            Value::Function(_) => "karejo",
            Value::Null => "kosong",
            Value::Nothing => "tanpa nilai",
        }
    }

    /// Tells containers apart while printing one that contains itself.
    fn address(&self) -> *const () {
        match self {
            Value::List(d) => Rc::as_ptr(d).cast(),
            Value::Map(m) => Rc::as_ptr(m).cast(),
            Value::Set(s) => Rc::as_ptr(s).cast(),
            Value::Multiset(m) => Rc::as_ptr(m).cast(),
            Value::Heap(h) => Rc::as_ptr(h).cast(),
            Value::Record(r) => Rc::as_ptr(r).cast(),
            _ => std::ptr::null(),
        }
    }

    fn write_to(&self, f: &mut fmt::Formatter<'_>, parents: &mut Vec<*const ()>) -> fmt::Result {
        let (open, close) = match self {
            Value::Int(n) => return write!(f, "{n}"),
            Value::Float(n) => return write!(f, "{}", n.get()),
            Value::Big(n) => return write!(f, "{n}"),
            Value::Text(t) if parents.is_empty() => return f.write_str(t.as_str()),
            Value::Text(t) => return write_quoted(t.as_str(), f),
            Value::Bool(Truth::Yes) => return f.write_str("botul"),
            Value::Bool(Truth::No) => return f.write_str("sala"),
            Value::Null => return f.write_str("kosong"),
            Value::Nothing => return Ok(()),
            Value::Function(function) if &*function.name == "karejo" => {
                return f.write_str("karejo");
            }
            Value::Function(function) => return write!(f, "karejo {}", function.name),
            Value::List(_) => ("[", "]"),
            Value::Map(_) => ("{", "}"),
            // `{}` is the empty map.
            Value::Set(s) if s.0.borrow().is_empty() => return f.write_str("lugut()"),
            Value::Set(_) => ("{", "}"),
            Value::Multiset(_) => ("multiset([", "])"),
            Value::Heap(_) => ("heap([", "])"),
            Value::Record(r) => {
                f.write_str(&r.shape.name)?;
                ("(", ")")
            }
        };
        f.write_str(open)?;
        let address = self.address();
        if parents.contains(&address) || parents.len() >= MAX_DISPLAY_DEPTH {
            f.write_str("...")?;
        } else {
            parents.push(address);
            self.write_items(f, parents)?;
            parents.pop();
        }
        f.write_str(close)
    }

    fn write_items(&self, f: &mut fmt::Formatter<'_>, parents: &mut Vec<*const ()>) -> fmt::Result {
        let mut first = true;
        let mut comma = |f: &mut fmt::Formatter<'_>| {
            f.write_str(if std::mem::take(&mut first) { "" } else { ", " })
        };
        match self {
            Value::List(d) => d.0.borrow().iter().try_for_each(|item| {
                comma(f)?;
                item.write_to(f, parents)
            }),
            Value::Map(m) => m.0.borrow().iter().try_for_each(|(key, value)| {
                comma(f)?;
                key.0.write_to(f, parents)?;
                f.write_str(": ")?;
                value.write_to(f, parents)
            }),
            Value::Set(s) => s.0.borrow().iter().try_for_each(|item| {
                comma(f)?;
                item.0.write_to(f, parents)
            }),
            Value::Multiset(m) => m.0.borrow().iter().try_for_each(|item| {
                comma(f)?;
                item.0.write_to(f, parents)
            }),
            Value::Heap(h) => {
                let items = h.0.borrow();
                let mut items: Vec<_> = items.iter().collect();
                items.sort_by(|a, b| b.cmp(a));
                items.iter().try_for_each(|item| {
                    comma(f)?;
                    item.0.0.write_to(f, parents)
                })
            }
            Value::Record(r) => {
                let fields = r.fields.borrow();
                r.shape
                    .fields
                    .iter()
                    .zip(fields.iter())
                    .try_for_each(|(name, value)| {
                        comma(f)?;
                        write!(f, "{name}: ")?;
                        value.write_to(f, parents)
                    })
            }
            _ => unreachable!("only containers have items"),
        }
    }
}

/// Writes text the way a program would.
fn write_quoted(text: &str, out: &mut impl fmt::Write) -> fmt::Result {
    out.write_str("\"")?;
    for c in text.chars() {
        match c {
            '"' => out.write_str("\\\"")?,
            '\\' => out.write_str("\\\\")?,
            '\n' => out.write_str("\\n")?,
            '\t' => out.write_str("\\t")?,
            c => out.write_char(c)?,
        }
    }
    out.write_str("\"")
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
