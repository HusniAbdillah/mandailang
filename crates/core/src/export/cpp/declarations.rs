//! What stands before the functions of a program: constants, shapes, and
//! variables that several functions use.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write;
use std::rc::Rc;

use super::builtins::runner;
use super::names::Names;
use super::spelling::{ident, quoted};
use crate::runtime::{BUILTINS, Builtin};

/// Collected while the code is written.
#[derive(Default)]
pub struct Declarations {
    /// Texts and field names with their numbers.
    texts: HashMap<Rc<str>, usize>,
    pub builtins: BTreeMap<&'static str, Builtin>,
    /// Functions, shapes, and built-in functions that are used as values.
    pub values: BTreeSet<Rc<str>>,
    /// Globals that functions use. The others are local to the main program.
    pub shared: BTreeSet<Rc<str>>,
    /// Finished unnamed functions.
    pub lambdas: String,
}

impl Declarations {
    /// The constant for a text.
    pub fn text(&mut self, text: &str) -> String {
        let next = self.texts.len();
        let number = self.texts.entry(text.into()).or_insert(next);
        format!("t{number}")
    }

    /// Everything, with what others need first.
    pub fn write(&mut self, names: &Names) -> String {
        let shapes = self.shapes(names);
        let mut out = String::new();
        let mut texts: Vec<_> = self.texts.iter().collect();
        texts.sort_by_key(|(_, number)| **number);
        for (text, number) in texts {
            let _ = writeln!(out, "const V t{number} = text({});", quoted(text));
        }
        out += &shapes;
        for (name, builtin) in &self.builtins {
            let run = runner(*builtin).expect("checked when it was used");
            let (_, _, fewest, most) = BUILTINS[*builtin as usize];
            let most = most.min(i32::MAX as usize);
            let _ = writeln!(
                out,
                "const Builtin b_{name} = {{\"{name}\", {run}, {fewest}, {most}}};"
            );
        }
        for f in names.functions() {
            let _ = writeln!(out, "V f_{}(V* args, const V*, int at);", ident(&f.name));
        }
        for name in &self.values {
            let c = ident(name);
            let value = match names.function(name) {
                Some(f) => {
                    let (required, params) = (f.required, f.params.len());
                    format!("function(\"{name}\", f_{c}, {required}, {params})")
                }
                None if names.is_shape(name) => format!("function(s_{c})"),
                None => format!("function(b_{c})"),
            };
            let _ = writeln!(out, "const V fn_{c} = {value};");
        }
        for name in &self.shared {
            let _ = writeln!(out, "V g_{};", ident(name));
        }
        out.push('\n');
        out + &self.lambdas
    }

    fn shapes(&mut self, names: &Names) -> String {
        let mut out = String::new();
        for shape in names.shapes() {
            let fields: Vec<_> = shape.fields.iter().map(|f| self.text(f)).collect();
            let _ = writeln!(
                out,
                "const Shape s_{} = {{\"{}\", {{{}}}}};",
                ident(&shape.name),
                shape.name,
                fields.join(", ")
            );
        }
        out
    }
}
