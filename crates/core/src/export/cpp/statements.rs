//! Statements, one C++ statement or block for each.

use std::collections::HashMap;
use std::rc::Rc;

use super::Writer;
use super::names::Place;
use super::spelling::ident;
use crate::diagnostics::Result;
use crate::syntax::{Expr, ExprKind, Range, Sequence, Stmt, StmtKind};

impl Writer {
    pub fn stmts(&mut self, stmts: &[Stmt]) -> Result<()> {
        stmts.iter().try_for_each(|s| self.stmt(s))
    }

    /// The statements of a block, between braces that the caller writes.
    /// `names` are variables that hold the given C++ expressions.
    fn block(&mut self, names: &[(&Rc<str>, String)], stmts: &[Stmt]) -> Result<()> {
        self.body.scopes.push(HashMap::new());
        self.body.indent += 1;
        for (name, value) in names {
            let name = self.declare(name);
            self.line(&format!("V {name} = {value};"));
        }
        let result = self.stmts(stmts);
        self.body.indent -= 1;
        self.body.scopes.pop();
        result
    }

    /// `baen name = value`
    fn define(&mut self, name: &Rc<str>, value: &str) {
        let Some(scope) = self.body.scopes.last() else {
            self.line(&format!("g_{} = {value};", ident(name)));
            self.assigned.insert(name.clone());
            return;
        };
        if let Some(known) = scope.get(name).cloned() {
            self.line(&format!("{known} = {value};"));
        } else {
            let name = self.declare(name);
            self.line(&format!("V {name} = {value};"));
        }
    }

    fn stmt(&mut self, stmt: &Stmt) -> Result<()> {
        let line = stmt.line;
        match &stmt.kind {
            StmtKind::Let(name, value) => {
                let value = self.expr(value)?.text;
                self.define(name, &value);
            }
            StmtKind::LetMany(names, value) => {
                let value = self.expr(value)?.text;
                let items = self.fresh("u");
                self.line(&format!(
                    "std::vector<V> {items} = unpack({value}, {}, {line});",
                    names.len()
                ));
                for (i, name) in names.iter().enumerate() {
                    self.define(name, &format!("{items}[{i}]"));
                }
            }
            StmtKind::Assign(name, value) => {
                if self.assign_in_place(name, value, line)? {
                    return Ok(());
                }
                let value = self.expr(value)?.text;
                self.assign(name, &value, line, |target, value| {
                    format!("{target} = {value};")
                });
            }
            StmtKind::Update(name, op, value) => {
                let value = self.expr(value)?.text;
                self.assign(name, &value, line, |target, value| {
                    format!("update<{op:?}>({target}, {value}, {line});")
                });
            }
            StmtKind::AssignIndex {
                list,
                index,
                op,
                value,
            } => {
                let mut parts = self.operands(&[list, index, value])?;
                if matches!(index.kind, ExprKind::Name(_)) {
                    // Whether a key needs copying depends on who refers to it.
                    parts[1] = format!("V({})", parts[1]);
                }
                let function = op.map_or("set_item".into(), |op| format!("update_item<{op:?}>"));
                self.line(&format!("{function}({{{}}}, {line});", parts.join(", ")));
            }
            StmtKind::AssignField {
                target,
                name,
                op,
                value,
            } => {
                let parts = self.operands(&[target, value])?;
                let name = self.declarations.text(name);
                let function = op.map_or("set_field".into(), |op| format!("update_field<{op:?}>"));
                self.line(&format!(
                    "{function}({{{}, {name}, {}}}, {line});",
                    parts[0], parts[1]
                ));
            }
            StmtKind::Block(stmts) => {
                self.line("{");
                self.block(&[], stmts)?;
                self.line("}");
            }
            StmtKind::Print(value) => {
                let value = self.expr(value)?.text;
                self.line(&format!("print({value});"));
            }
            StmtKind::Write(value) => {
                let value = self.expr(value)?.text;
                self.line(&format!("write({value});"));
            }
            StmtKind::If {
                branches,
                otherwise,
            } => {
                for (i, (cond, body)) in branches.iter().enumerate() {
                    let start = if i == 0 { "if" } else { "} else if" };
                    let cond = self.condition(cond, cond.line)?;
                    self.line(&format!("{start} ({cond}) {{"));
                    self.block(&[], body)?;
                }
                if !otherwise.is_empty() {
                    self.line("} else {");
                    self.block(&[], otherwise)?;
                }
                self.line("}");
            }
            StmtKind::While {
                cond,
                body,
                runs_first,
            } => {
                let cond = self.condition(cond, cond.line)?;
                let (start, end) = if *runs_first {
                    ("do {".into(), format!("}} while ({cond});"))
                } else {
                    (format!("while ({cond}) {{"), "}".into())
                };
                self.line(&start);
                self.block(&[], body)?;
                self.line(&end);
            }
            StmtKind::For {
                names,
                sequence,
                body,
            } => self.for_loop(names, sequence, body, line)?,
            StmtKind::Break => self.line("break;"),
            StmtKind::Continue => self.line("continue;"),
            StmtKind::Try {
                body,
                error,
                rescue,
            } => {
                self.line("try {");
                self.block(&[], body)?;
                let e = self.fresh("e");
                self.line(&format!("}} catch (Error& {e}) {{"));
                self.block(&[(error, format!("caught({e})"))], rescue)?;
                self.line("}");
            }
            StmtKind::Function(_) | StmtKind::Shape(_) => {}
            StmtKind::Use(_) | StmtKind::Constant(_) => {
                unreachable!("the linker replaces these")
            }
            StmtKind::Default(name, value) => {
                let value = self.expr(value)?.text;
                let (param, _) = self.target(name, line);
                self.line(&format!("if ({param}.kind == UNSET) {param} = {value};"));
            }
            StmtKind::Return(value) => {
                let value = self.expr(value)?.text;
                self.line(&format!("return {value};"));
            }
            StmtKind::Yield(value) => {
                let value = if value.callee().is_some() {
                    self.call(value)?
                } else {
                    self.expr(value)?.text
                };
                self.line(&format!("return {value};"));
            }
            StmtKind::Call(call) => {
                let call = self.call(call)?;
                self.line(&format!("{call};"));
            }
            StmtKind::Show(_) => unreachable!("only the REPL has these"),
        }
        Ok(())
    }

    /// Writes `x = x op value` like `x op= value`, which lets text and lists
    /// grow in place, where that cannot be told apart. For a global it could:
    /// a call in `value` might change it.
    fn assign_in_place(&mut self, name: &Rc<str>, value: &Expr, line: u32) -> Result<bool> {
        let ExprKind::Binary(op, left, right) = &value.kind else {
            return Ok(false);
        };
        let same_name = matches!(&left.kind, ExprKind::Name(source) if source == name);
        if !same_name || op.is_comparison() || value.line != line {
            return Ok(false);
        }
        let target = match self.place(name) {
            Place::Local(target) => target,
            Place::Global(target, true) if !self.may_run_functions(right) => target,
            _ => return Ok(false),
        };
        let right = self.expr(right)?.text;
        self.line(&format!("update<{op:?}>({target}, {right}, {line});"));
        Ok(true)
    }

    /// Writes an assignment that computes the value before it looks for the
    /// variable.
    fn assign(
        &mut self,
        name: &Rc<str>,
        value: &str,
        line: u32,
        write: impl Fn(&str, &str) -> String,
    ) {
        let (target, may_fail) = self.target(name, line);
        if may_fail {
            let waiting = self.fresh("u");
            self.line(&format!("V {waiting} = {value};"));
            self.line(&write(&target, &waiting));
        } else {
            self.line(&write(&target, value));
        }
    }

    fn for_loop(
        &mut self,
        names: &[Rc<str>],
        sequence: &Sequence,
        body: &[Stmt],
        line: u32,
    ) -> Result<()> {
        let item = match sequence {
            Sequence::Items(items) => {
                let items = self.expr(items)?.text;
                let walk = self.fresh("w");
                let pairs = names.len() > 1;
                self.line(&format!(
                    "for (Walk {walk}({items}, {pairs}, {line}); {walk}.next();) {{"
                ));
                format!("{walk}.item")
            }
            Sequence::Range(Range {
                start,
                end,
                inclusive,
            }) => {
                let end = end.as_ref().expect("the parser requires an end here");
                let sides = self.operands(&[start, end])?.join(", ");
                let range = self.fresh("r");
                self.line(&format!(
                    "for (Range {range}({{{sides}}}, {inclusive}, {line}); {range}.left > 0; {range}.step()) {{"
                ));
                format!("{range}.at")
            }
        };
        if let [name] = names {
            self.block(&[(name, item)], body)?;
        } else {
            let items = self.fresh("u");
            self.body.indent += 1;
            self.line(&format!(
                "std::vector<V> {items} = unpack({item}, {}, {line});",
                names.len()
            ));
            self.body.indent -= 1;
            let names = names.iter().enumerate();
            let names: Vec<_> = names.map(|(i, n)| (n, format!("{items}[{i}]"))).collect();
            self.block(&names, body)?;
        }
        self.line("}");
        Ok(())
    }
}
