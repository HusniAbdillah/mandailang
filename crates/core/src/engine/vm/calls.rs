//! Calling functions.

use super::Vm;
use super::fast::cost;
use crate::diagnostics::{Error, Result};
use crate::engine::bytecode::Definition;
use crate::engine::compiler::internal;
use crate::runtime::{Builtin, Target, Value, collection, ops};

impl Vm {
    /// Calls a function by its number, with the arguments on the stack.
    pub(super) fn call_slot(&mut self, function: u32, args: usize) -> Result<Called> {
        let slot = &self.image.functions[function as usize];
        match &slot.definition {
            Some(Definition::Code(entry)) => {
                let (fewest, most) = (entry.required as usize, entry.params as usize);
                if args < fewest || args > most {
                    return Err(Error::arity(&slot.name, fewest, most, args));
                }
                if self.frames.len() >= self.max_depth {
                    return Err(Error::call_depth(&slot.name));
                }
                // The function gives these their values itself.
                let missing = std::iter::repeat_n(Value::Nothing, most - args);
                self.stack.extend(missing);
                Ok(Called::Enter {
                    address: entry.address as usize,
                    locals: most,
                })
            }
            Some(Definition::Shape(shape)) => {
                let shape = shape.clone();
                let fields = self.stack.split_off(self.stack.len() - args);
                self.stack.push(collection::construct(&shape, fields)?);
                Ok(Called::Done(0))
            }
            None => unreachable!("only defined functions are called by number"),
        }
    }

    /// Calls a name whose variable, if there is one, has the value `callee`.
    pub(super) fn call_named(
        &mut self,
        callee: &Value,
        function: u32,
        args: usize,
    ) -> Result<Called> {
        if matches!(callee, Value::Function(_)) {
            return self.call_value(callee, args);
        }
        let slot = &self.image.functions[function as usize];
        if slot.definition.is_some() {
            return self.call_slot(function, args);
        }
        match (Builtin::from_name(&slot.name), callee) {
            (Some(builtin), _) => match internal(builtin, args) {
                Some(function) => self.call_slot(function, args),
                None => self.call_builtin(builtin, args),
            },
            (None, Value::Nothing) => Err(self.undefined(&slot.name)),
            (None, value) => Err(ops::not_callable(value)),
        }
    }

    /// Calls a function that is a value, with the arguments on the stack.
    pub(super) fn call_value(&mut self, callee: &Value, args: usize) -> Result<Called> {
        let Value::Function(callee) = callee else {
            return Err(ops::not_callable(callee));
        };
        match &callee.target {
            Target::Slot(function) => {
                let mut called = self.call_slot(*function, args)?;
                if let Called::Enter { locals, .. } = &mut called {
                    self.stack.extend_from_slice(&callee.captured);
                    *locals += callee.captured.len();
                }
                Ok(called)
            }
            Target::Builtin(builtin) => match internal(*builtin, args) {
                Some(function) => self.call_slot(function, args),
                None => self.call_builtin(*builtin, args),
            },
            Target::Constructor(shape) => {
                let fields = self.stack.split_off(self.stack.len() - args);
                self.stack.push(collection::construct(shape, fields)?);
                Ok(Called::Done(0))
            }
        }
    }

    pub(super) fn call_builtin(&mut self, builtin: Builtin, args: usize) -> Result<Called> {
        let first = self.stack.len() - args;
        let args = &self.stack[first..];
        let value = builtin.call(args, &mut self.world)?;
        let mut spent = 0;
        if builtin.is_heavy(args.len()) {
            let size = args.first().map_or(0, cost);
            spent = size.saturating_add(cost(&value));
        }
        self.stack.truncate(first);
        self.stack.push(value);
        Ok(Called::Done(spent))
    }
}

/// What a call leads to.
pub(super) enum Called {
    /// Continue at this address with so many locals on top of the stack.
    Enter { address: usize, locals: usize },
    /// The result is on the stack. Making it took this much budget.
    Done(u32),
}
