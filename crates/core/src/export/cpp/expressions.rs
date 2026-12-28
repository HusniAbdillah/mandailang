//! Expressions, each a single C++ expression.

use std::rc::Rc;

use super::Writer;
use super::names::{Place, known};
use super::spelling::{ident, quoted};
use crate::diagnostics::Result;
use crate::runtime::Value;
use crate::syntax::{Expr, ExprKind, Function, LogicalOp};

/// A C++ expression.
pub struct Code {
    pub text: String,
    /// Its type is `bool` rather than `V`.
    is_bool: bool,
}

fn value(text: String) -> Code {
    Code {
        text,
        is_bool: false,
    }
}

fn truth(text: String) -> Code {
    Code {
        text,
        is_bool: true,
    }
}

impl Writer {
    pub fn condition(&mut self, cond: &Expr, line: u32) -> Result<String> {
        let code = self.expr(cond)?;
        Ok(if code.is_bool {
            code.text
        } else {
            format!("truth({}, {line})", code.text)
        })
    }

    /// Expressions that go into braces. A global is copied if a call in a later
    /// one could change it.
    pub fn operands(&mut self, exprs: &[&Expr]) -> Result<Vec<String>> {
        let mut codes = Vec::new();
        for (i, expr) in exprs.iter().enumerate() {
            let code = self.expr(expr)?.text;
            let is_global = matches!(expr.kind, ExprKind::Name(_)) && code.contains("g_");
            let may_change = is_global && exprs[i + 1..].iter().any(|e| self.may_run_functions(e));
            codes.push(if may_change {
                format!("V({code})")
            } else {
                code
            });
        }
        Ok(codes)
    }

    /// Whether computing it may run functions of the program, which could change
    /// globals.
    pub fn may_run_functions(&self, expr: &Expr) -> bool {
        expr.has_call(&|name, args| {
            let is_variable = self.names.is_global(name) || self.is_local(name);
            let builtin = self.names.builtin(name).filter(|_| !is_variable);
            builtin.is_none_or(|builtin| builtin.takes_function(args))
        })
    }

    /// Expressions as an array, followed by its length.
    fn args(&mut self, exprs: &[Expr]) -> Result<String> {
        let codes = self.operands(&exprs.iter().collect::<Vec<_>>())?;
        Ok(array(&codes))
    }

    pub fn expr(&mut self, expr: &Expr) -> Result<Code> {
        let line = expr.line;
        Ok(match &expr.kind {
            ExprKind::Literal(literal) => match literal {
                Value::Int(i64::MIN) => value("V(Int(INT64_MIN))".into()),
                Value::Int(n) if i32::try_from(*n).is_ok() => value(n.to_string()),
                Value::Int(n) => value(format!("{n}LL")),
                Value::Float(n) => value(format!("{:?}", n.get())),
                Value::Bool(b) => truth(b.get().to_string()),
                Value::Text(t) => value(self.declarations.text(t.as_str())),
                _ => value("EMPTY".into()),
            },
            ExprKind::Name(name) => value(self.name(name, line)?),
            ExprKind::List(items) => value(format!("list_of({})", self.args(items)?)),
            ExprKind::Map(entries) => {
                let parts: Vec<_> = entries.iter().flat_map(|(k, v)| [k, v]).collect();
                let parts = array(&self.operands(&parts)?);
                value(format!("map_with({parts}, {line})"))
            }
            ExprKind::Set(items) => value(format!("set_with({}, {line})", self.args(items)?)),
            ExprKind::Template(parts) => value(format!("concat({}, {line})", self.args(parts)?)),
            ExprKind::Index(list, index) => {
                let sides = self.operands(&[list, index])?.join(", ");
                value(format!("item({{{sides}}}, {line})"))
            }
            ExprKind::Slice(target, range) => {
                let mut parts = vec![&**target, &range.start];
                parts.extend(&range.end);
                let mut codes = self.operands(&parts)?;
                if range.end.is_none() {
                    codes.push("V()".into());
                }
                let dots = if range.inclusive { "..=" } else { ".." };
                value(format!(
                    "slice({{{}}}, \"{dots}\", {line})",
                    codes.join(", ")
                ))
            }
            ExprKind::Field(target, name) => {
                let target = self.expr(target)?.text;
                let name = self.declarations.text(name);
                value(format!("field({target}, {name}, {line})"))
            }
            ExprKind::Lambda(f) => value(self.lambda(f)?),
            ExprKind::Call(..) | ExprKind::CallValue(..) => {
                let call = self.call(expr)?;
                let name = expr.callee().expect("this is a call");
                let builtin = self.names.builtin(name);
                value(format!(
                    "need({call}, {}, {}, {line})",
                    quoted(name),
                    builtin.is_some()
                ))
            }
            ExprKind::Choice(choice) => {
                let cond = self.condition(&choice.cond, choice.cond.line)?;
                let picked = self.expr(&choice.value)?.text;
                let otherwise = self.expr(&choice.otherwise)?.text;
                value(format!("({cond} ? V({picked}) : V({otherwise}))"))
            }
            ExprKind::Ask(prompt) => value(format!("ask({}, {line})", self.expr(prompt)?.text)),
            ExprKind::Neg(e) => value(format!("negate({}, {line})", self.expr(e)?.text)),
            ExprKind::Invert(e) => value(format!("invert({}, {line})", self.expr(e)?.text)),
            ExprKind::Not(e) => {
                let code = self.expr(e)?;
                truth(if code.is_bool {
                    format!("!({})", code.text)
                } else {
                    format!("invert_truth({}, {line})", code.text)
                })
            }
            ExprKind::Binary(op, a, b) => {
                let sides = self.operands(&[a, b])?.join(", ");
                if op.is_comparison() {
                    truth(format!("test<{op:?}>({{{sides}}}, {line})"))
                } else {
                    value(format!("calc<{op:?}>({{{sides}}}, {line})"))
                }
            }
            ExprKind::Logical(op, a, b) => {
                let sign = match op {
                    LogicalOp::And => "&&",
                    LogicalOp::Or => "||",
                };
                let (a, b) = (self.condition(a, line)?, self.condition(b, line)?);
                truth(format!("({a} {sign} {b})"))
            }
        })
    }

    fn name(&mut self, name: &Rc<str>, line: u32) -> Result<String> {
        let hint = self.names.undefined_hint(name);
        Ok(match self.place(name) {
            Place::Local(v) | Place::Global(v, true) => v,
            Place::Global(v, false) => match self.other_function(name) {
                Some(function) => format!("V({v}.kind == UNSET ? {function} : {v})"),
                None => known(&v, name, &hint, line),
            },
            Place::Nowhere => match self.function_value(name, line)? {
                Some(function) => function,
                None => known("missing", name, &hint, line),
            },
        })
    }

    fn lambda(&mut self, f: &Rc<Function>) -> Result<String> {
        let mut taken = Vec::new();
        let mut codes = Vec::new();
        for name in &f.outer {
            if let Place::Local(v) = self.place(name) {
                taken.push(name.clone());
                codes.push(v);
            }
        }
        let name = self.fresh("lambda");
        let code = self.function(&name, f, &taken)?;
        self.declarations.lambdas += &code;
        Ok(format!(
            "function({}, {name}, {}, {}, {{{}}})",
            quoted(&f.name),
            f.required,
            f.params.len(),
            codes.join(", ")
        ))
    }

    /// A call, which may return `NOTHING`.
    pub fn call(&mut self, call: &Expr) -> Result<String> {
        let line = call.line;
        let (name, args) = match &call.kind {
            ExprKind::Call(name, args) => (name, args),
            ExprKind::CallValue(callee, args) => {
                let mut parts = vec![&**callee];
                parts.extend(args);
                let mut codes = self.operands(&parts)?;
                let callee = codes.remove(0);
                return Ok(named(&callee, &codes, "V()", "", "", line));
            }
            _ => unreachable!("the parser only builds call statements from calls"),
        };
        let mut codes = self.operands(&args.iter().collect::<Vec<_>>())?;
        let hint = self.names.undefined_hint(name);
        if let Place::Local(v) | Place::Global(v, _) = self.place(name) {
            // A variable that holds a function goes before a function of that
            // name, which can only be told when the program runs.
            let other = self.other_function(name).unwrap_or("V()".into());
            return Ok(named(&v, &codes, &other, name, &hint, line));
        }
        let (c, given) = (ident(name), array(&codes));
        if let Some(builtin) = self.names.builtin(name) {
            self.use_builtin(builtin, line)?;
            return Ok(format!("call(b_{c}, {given}, {line})"));
        }
        if self.names.is_shape(name) {
            return Ok(format!("construct(s_{c}, {given}, {line})"));
        }
        Ok(match self.names.function(name) {
            Some(f) if (f.required..=f.params.len()).contains(&codes.len()) => {
                // The function gives the missing ones their values itself.
                codes.resize(f.params.len(), "V()".into());
                let padded = array(&codes);
                let args = padded.rsplit_once(", ").map_or("", |(args, _)| args);
                format!("f_{c}({args}, nullptr, {line})")
            }
            Some(_) => {
                // The wrong number of arguments, which the runtime reports.
                self.declarations.values.insert(name.clone());
                format!("call(fn_{c}, {given}, {line})")
            }
            None => named("V()", &codes, "V()", name, &hint, line),
        })
    }
}

fn named(
    variable: &str,
    args: &[String],
    other: &str,
    name: &str,
    hint: &str,
    line: u32,
) -> String {
    let (count, args) = (args.len(), args.join(", "));
    let (name, hint) = (quoted(name), quoted(hint));
    format!("Named<{count}>{{{variable}, {{{{{args}}}}}}}.call({other}, {name}, {hint}, {line})")
}

fn array(codes: &[String]) -> String {
    let count = codes.len();
    if count == 0 {
        return "nullptr, 0".into();
    }
    format!("Args<{count}>{{{{{}}}}}, {count}", codes.join(", "))
}
