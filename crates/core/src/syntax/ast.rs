//! Abstract syntax tree.

use std::rc::Rc;

use crate::runtime::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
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
    Call(Rc<str>, Vec<Expr>),
    Ask(Rc<String>),
    Neg(Box<Expr>),
    Not(Box<Expr>),
    Binary(BinaryOp, Box<Expr>, Box<Expr>),
    Logical(LogicalOp, Box<Expr>, Box<Expr>),
}

#[derive(Debug, Clone)]
pub struct Stmt {
    pub line: u32,
    pub kind: StmtKind,
}

#[derive(Debug, Clone)]
pub enum StmtKind {
    Let(Rc<str>, Expr),
    Assign(Rc<str>, Expr),
    AssignIndex {
        list: Expr,
        index: Expr,
        value: Expr,
    },
    Print(Expr),
    If {
        cond: Expr,
        then: Vec<Stmt>,
        otherwise: Vec<Stmt>,
    },
    While {
        cond: Expr,
        body: Vec<Stmt>,
    },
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
            StmtKind::If {
                then, otherwise, ..
            } => {
                declared_names(then, out);
                declared_names(otherwise, out);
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
