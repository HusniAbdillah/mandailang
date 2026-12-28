//! Abstract syntax tree.

use std::cmp::Ordering;
use std::rc::Rc;

use crate::runtime::{Shape, Value};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    FloorDiv,
    Rem,
    Pow,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    BitAnd,
    BitOr,
    BitXor,
    ShiftLeft,
    ShiftRight,
}

impl BinaryOp {
    /// Comparisons always produce a boolean.
    pub fn is_comparison(self) -> bool {
        use BinaryOp::{Eq, Ge, Gt, Le, Lt, Ne};
        matches!(self, Eq | Ne | Lt | Le | Gt | Ge)
    }

    pub fn is_bitwise(self) -> bool {
        use BinaryOp::{BitAnd, BitOr, BitXor, ShiftLeft, ShiftRight};
        matches!(self, BitAnd | BitOr | BitXor | ShiftLeft | ShiftRight)
    }

    /// Whether a comparison holds for two values in this order. Always false
    /// for the arithmetic operators.
    pub fn accepts(self, order: Ordering) -> bool {
        match self {
            BinaryOp::Eq => order.is_eq(),
            BinaryOp::Ne => order.is_ne(),
            BinaryOp::Lt => order.is_lt(),
            BinaryOp::Le => order.is_le(),
            BinaryOp::Gt => order.is_gt(),
            BinaryOp::Ge => order.is_ge(),
            _ => false,
        }
    }

    pub fn symbol(self) -> &'static str {
        match self {
            BinaryOp::Add => "+",
            BinaryOp::Sub => "-",
            BinaryOp::Mul => "*",
            BinaryOp::Div => "/",
            BinaryOp::FloorDiv => "//",
            BinaryOp::Rem => "%",
            BinaryOp::Pow => "**",
            BinaryOp::Eq => "==",
            BinaryOp::Ne => "!=",
            BinaryOp::Lt => "<",
            BinaryOp::Le => "<=",
            BinaryOp::Gt => ">",
            BinaryOp::Ge => ">=",
            BinaryOp::BitAnd => "&",
            BinaryOp::BitOr => "|",
            BinaryOp::BitXor => "^",
            BinaryOp::ShiftLeft => "<<",
            BinaryOp::ShiftRight => ">>",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogicalOp {
    And,
    Or,
}

#[derive(Debug, Clone)]
pub struct Expr {
    /// Line reported when evaluating this expression fails.
    pub line: u32,
    pub kind: ExprKind,
}

#[derive(Debug, Clone)]
pub enum ExprKind {
    Literal(Value),
    Name(Rc<str>),
    List(Vec<Expr>),
    /// `{key: value}`
    Map(Vec<(Expr, Expr)>),
    /// `{a, b}`
    Set(Vec<Expr>),
    /// `"umur \(n) tahun"`: the parts, joined as text.
    Template(Vec<Expr>),
    Index(Box<Expr>, Box<Expr>),
    Slice(Box<Expr>, Box<Range>),
    /// `target.name`
    Field(Box<Expr>, Rc<str>),
    /// A call by name; `x.f(y)` is another way to write `f(x, y)`.
    Call(Rc<str>, Vec<Expr>),
    /// A call of a value, such as `d[0](x)`.
    CallValue(Box<Expr>, Vec<Expr>),
    /// `karejo(x): x * 2`
    Lambda(Rc<Function>),
    /// `anggo cond: value anggo inda: other`
    Choice(Box<Choice>),
    /// The prompt is a text or a template.
    Ask(Box<Expr>),
    Neg(Box<Expr>),
    Not(Box<Expr>),
    /// `~n`
    Invert(Box<Expr>),
    Binary(BinaryOp, Box<Expr>, Box<Expr>),
    Logical(LogicalOp, Box<Expr>, Box<Expr>),
}

/// Only the value that the condition picks is computed.
#[derive(Debug, Clone)]
pub struct Choice {
    pub cond: Expr,
    pub value: Expr,
    pub otherwise: Expr,
}

impl Expr {
    /// The name that errors about a call use, or `None` if this is not a call.
    pub fn callee(&self) -> Option<&str> {
        match &self.kind {
            ExprKind::Call(name, _) => Some(name),
            ExprKind::CallValue(callee, _) => Some(match &callee.kind {
                ExprKind::Name(name) | ExprKind::Field(_, name) => name,
                _ => "karejo",
            }),
            _ => None,
        }
    }

    /// Whether computing it calls a value, or a name for which `matters` holds.
    /// That gets the name and the number of arguments.
    pub fn has_call(&self, matters: &dyn Fn(&str, usize) -> bool) -> bool {
        let has = |e: &Expr| e.has_call(matters);
        match &self.kind {
            ExprKind::CallValue(..) => true,
            ExprKind::Call(name, args) => matters(name, args.len()) || args.iter().any(has),
            ExprKind::Literal(_) | ExprKind::Name(_) | ExprKind::Lambda(_) => false,
            ExprKind::List(items) | ExprKind::Set(items) | ExprKind::Template(items) => {
                items.iter().any(has)
            }
            ExprKind::Map(entries) => entries.iter().any(|(k, v)| has(k) || has(v)),
            ExprKind::Index(a, b) | ExprKind::Binary(_, a, b) | ExprKind::Logical(_, a, b) => {
                has(a) || has(b)
            }
            ExprKind::Slice(target, range) => {
                has(target) || has(&range.start) || range.end.as_ref().is_some_and(has)
            }
            ExprKind::Choice(choice) => {
                has(&choice.cond) || has(&choice.value) || has(&choice.otherwise)
            }
            ExprKind::Field(e, _)
            | ExprKind::Ask(e)
            | ExprKind::Neg(e)
            | ExprKind::Not(e)
            | ExprKind::Invert(e) => has(e),
        }
    }
}

/// `start..end`, or `start..=end` if `inclusive`.
#[derive(Debug, Clone)]
pub struct Range {
    pub start: Expr,
    /// `None` runs to the end of the text or list. Loops always have an end.
    pub end: Option<Expr>,
    pub inclusive: bool,
}

/// What `satiop` goes through.
#[derive(Debug, Clone)]
pub enum Sequence {
    /// The items of a list or the characters of a text.
    Items(Expr),
    Range(Range),
}

#[derive(Debug, Clone)]
pub struct Stmt {
    pub line: u32,
    pub kind: StmtKind,
}

#[derive(Debug, Clone)]
pub enum StmtKind {
    Let(Rc<str>, Expr),
    /// `baen a, b = list`
    LetMany(Vec<Rc<str>>, Expr),
    /// `totop`, around a [`StmtKind::Let`] or [`StmtKind::LetMany`]. Only the
    /// check of constants sees these.
    Constant(Box<StmtKind>),
    Assign(Rc<str>, Expr),
    /// `name += value`. The value is computed before the name is read.
    Update(Rc<str>, BinaryOp, Expr),
    /// `list[index] = value`, or `list[index] += value` with an operator.
    AssignIndex {
        list: Expr,
        index: Expr,
        op: Option<BinaryOp>,
        value: Expr,
    },
    /// `record.name = value`, or with an operator.
    AssignField {
        target: Expr,
        name: Rc<str>,
        op: Option<BinaryOp>,
        value: Expr,
    },
    /// Statements with a scope of their own, without a word for it. Written
    /// as `a, b = b, a` or `ligi x`. Names in it that begin with a space are
    /// out of reach for programs.
    Block(Vec<Stmt>),
    Print(Expr),
    /// `tuliskon x,`: the line goes on.
    Write(Expr),
    If {
        /// Tried in order; the first one that holds runs.
        branches: Vec<(Expr, Vec<Stmt>)>,
        otherwise: Vec<Stmt>,
    },
    While {
        cond: Expr,
        body: Vec<Stmt>,
        /// `ulaki`: the first round runs whatever the condition is.
        runs_first: bool,
    },
    For {
        /// Several names take each item apart, like [`StmtKind::LetMany`].
        names: Vec<Rc<str>>,
        sequence: Sequence,
        body: Vec<Stmt>,
    },
    Break,
    Continue,
    /// `cubo`: `rescue` runs if `body` fails, with the error in `error`.
    Try {
        body: Vec<Stmt>,
        error: Rc<str>,
        rescue: Vec<Stmt>,
    },
    /// Gives a parameter its value if the call left it out. These come first
    /// in the body of a function.
    Default(Rc<str>, Expr),
    Function(Rc<Function>),
    /// `bontuk Name(field, field)`
    Shape(Rc<Shape>),
    /// `pake "file"`. Only the linker sees these.
    Use(Rc<str>),
    Return(Expr),
    /// The body of an unnamed function, which need not have a value.
    Yield(Expr),
    Call(Expr),
    /// REPL only: evaluate, then print the value if there is one.
    Show(Expr),
}

#[derive(Debug)]
pub struct Function {
    pub name: Rc<str>,
    pub params: Vec<Rc<str>>,
    /// How many of the parameters have no value of their own.
    pub required: usize,
    pub body: Vec<Stmt>,
    pub line: u32,
    /// Outer variables that an unnamed function may use. Always empty for
    /// functions with a name.
    pub outer: Vec<Rc<str>>,
}

pub type Program = Vec<Stmt>;

/// Collects every name the program declares, for typo suggestions.
pub fn declared_names(program: &[Stmt], out: &mut Vec<Rc<str>>) {
    for p in program {
        match &p.kind {
            StmtKind::Let(name, _) if name.starts_with(' ') => {}
            StmtKind::Let(name, _) => out.push(name.clone()),
            StmtKind::LetMany(names, _) => {
                let visible = names.iter().filter(|n| !n.starts_with(' '));
                out.extend(visible.cloned());
            }
            StmtKind::If {
                branches,
                otherwise,
            } => {
                for (_, body) in branches {
                    declared_names(body, out);
                }
                declared_names(otherwise, out);
            }
            StmtKind::For { names, body, .. } => {
                out.extend(names.iter().cloned());
                declared_names(body, out);
            }
            StmtKind::Try {
                body,
                error,
                rescue,
            } => {
                declared_names(body, out);
                out.push(error.clone());
                declared_names(rescue, out);
            }
            StmtKind::Shape(shape) => {
                out.push(shape.name.clone());
                out.extend(shape.fields.iter().cloned());
            }
            StmtKind::While { body, .. } | StmtKind::Block(body) => declared_names(body, out),
            StmtKind::Function(f) => {
                out.push(f.name.clone());
                out.extend(f.params.iter().cloned());
                declared_names(&f.body, out);
            }
            _ => {}
        }
    }
}
