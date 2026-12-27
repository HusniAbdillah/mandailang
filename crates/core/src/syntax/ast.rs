//! Abstract syntax tree.

use std::cmp::Ordering;
use std::rc::Rc;

use crate::runtime::{Text, Value};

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
}

impl BinaryOp {
    /// Comparisons always produce a boolean.
    pub fn is_comparison(self) -> bool {
        use BinaryOp::{Eq, Ge, Gt, Le, Lt, Ne};
        matches!(self, Eq | Ne | Lt | Le | Gt | Ge)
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
    Index(Box<Expr>, Box<Expr>),
    Slice(Box<Expr>, Box<Range>),
    Call(Rc<str>, Vec<Expr>),
    Ask(Rc<Text>),
    Neg(Box<Expr>),
    Not(Box<Expr>),
    Binary(BinaryOp, Box<Expr>, Box<Expr>),
    Logical(LogicalOp, Box<Expr>, Box<Expr>),
}

/// `start..end`, or `start..=end` if `inclusive`.
#[derive(Debug, Clone)]
pub struct Range {
    pub start: Expr,
    /// `None` runs to the end of the text or list. Loops always have an end.
    pub end: Option<Expr>,
    pub inclusive: bool,
}

/// What `ganop` goes through.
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
    Print(Expr),
    If {
        /// Tried in order; the first one that holds runs.
        branches: Vec<(Expr, Vec<Stmt>)>,
        otherwise: Vec<Stmt>,
    },
    While {
        cond: Expr,
        body: Vec<Stmt>,
    },
    For {
        name: Rc<str>,
        sequence: Sequence,
        body: Vec<Stmt>,
    },
    Break,
    Continue,
    Function(Rc<Function>),
    Return(Expr),
    Call(Expr),
    /// REPL only: evaluate, then print the value if there is one.
    Show(Expr),
}

#[derive(Debug)]
pub struct Function {
    pub name: Rc<str>,
    pub params: Vec<Rc<str>>,
    pub body: Vec<Stmt>,
    pub line: u32,
}

pub type Program = Vec<Stmt>;

/// Collects every name the program declares, for typo suggestions.
pub fn declared_names(program: &[Stmt], out: &mut Vec<Rc<str>>) {
    for p in program {
        match &p.kind {
            StmtKind::Let(name, _) => out.push(name.clone()),
            StmtKind::LetMany(names, _) => out.extend(names.iter().cloned()),
            StmtKind::If {
                branches,
                otherwise,
            } => {
                for (_, body) in branches {
                    declared_names(body, out);
                }
                declared_names(otherwise, out);
            }
            StmtKind::For { name, body, .. } => {
                out.push(name.clone());
                declared_names(body, out);
            }
            StmtKind::While { body, .. } => declared_names(body, out),
            StmtKind::Function(f) => {
                out.push(f.name.clone());
                out.extend(f.params.iter().cloned());
                declared_names(&f.body, out);
            }
            _ => {}
        }
    }
}
