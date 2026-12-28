//! The loop that carries out instructions.

use super::calls::Called;
use super::fast::{
    copy, cost, discard, item, next_in_range, operator_cost, set_item, set_whole, store, unlikely,
    whole,
};
use super::{BALANCED, Frame, Handler, OUTPUT_CHUNK, Status, Vm};
use crate::diagnostics::Result;
use crate::engine::bytecode::{Access, Definition, Op, SliceEnd};
use crate::runtime::{Target, Truth, Value, collection, number, ops, sequence};

impl Vm {
    pub(super) fn execute(&mut self) -> Result<Status> {
        let (ip, budget, result) = self.dispatch(self.budget);
        self.ip = ip;
        self.budget = budget;
        result
    }

    /// The main loop. It works on local copies of `ip` and `base` so they can
    /// live in registers, and returns the final `ip` and budget alongside the
    /// result.
    fn dispatch(&mut self, mut budget: u32) -> (usize, u32, Result<Status>) {
        let mut ip = self.ip;
        let mut base = self.base;

        /// Unwraps a result, or stops at the current instruction.
        macro_rules! check {
            ($result:expr) => {
                match $result {
                    Ok(value) => value,
                    Err(error) => return (ip, budget, Err(error)),
                }
            };
        }
        macro_rules! pop {
            () => {
                self.stack.pop().expect(BALANCED)
            };
        }
        macro_rules! top {
            () => {
                self.stack.last_mut().expect(BALANCED)
            };
        }
        /// The result of an operator, except for the whole numbers that the
        /// caller has dealt with.
        macro_rules! binary {
            ($op:expr, $left:expr, $right:expr) => {{
                let (left, right) = ($left, $right);
                match number::apply($op, left, right) {
                    Some(value) => value,
                    None => {
                        let value = check!(ops::binary($op, left, right));
                        budget = budget.saturating_sub(operator_cost($op, left, right, &value));
                        value
                    }
                }
            }};
        }
        macro_rules! update {
            ($op:expr, $target:expr, $right:expr) => {{
                let (target, right) = ($target, $right);
                match number::apply($op, target, right) {
                    Some(value) => *target = value,
                    None => {
                        // Growing in place takes as long as what is added.
                        let cost = operator_cost($op, target, right, right);
                        check!(ops::update(target, $op, right));
                        budget = budget.saturating_sub(cost);
                    }
                }
            }};
        }
        /// Whether a comparison holds.
        macro_rules! holds {
            ($op:expr, $left:expr, $right:expr) => {{
                let (left, right) = ($left, $right);
                if let (Value::Int(x), Value::Int(y)) = (left, right) {
                    $op.accepts(x.cmp(y))
                } else {
                    matches!(binary!($op, left, right), Value::Bool(Truth::Yes))
                }
            }};
        }
        macro_rules! peek {
            () => {
                self.stack.last().expect(BALANCED)
            };
        }
        /// What an operand refers to. An undefined global ends up in the given
        /// method, which tells what to report.
        macro_rules! operand_or {
            ($operand:expr, $undefined:ident) => {
                if let Some(slot) = $operand.local() {
                    &self.stack[base + slot]
                } else if let Some(slot) = $operand.global() {
                    match &self.globals[slot] {
                        Some(value) => value,
                        None => check!(Err(self.$undefined(slot as u32))),
                    }
                } else {
                    &self.image.constants[$operand.constant()]
                }
            };
        }
        macro_rules! operand {
            ($operand:expr) => {
                operand_or!($operand, undefined_global)
            };
        }
        macro_rules! index {
            ($list:expr, $index:expr) => {{
                let (list, index) = ($list, $index);
                match item(list, index) {
                    Some(value) => value,
                    None => check!(sequence::get(list, index)),
                }
            }};
        }
        // The index is cloned because a map may keep a list that nobody else
        // refers to, and a variable that is only borrowed does not count.
        macro_rules! set_index {
            ($list:expr, $index:expr, $value:expr) => {{
                let (list, index) = ($list, $index);
                if let Some(value) = set_item(list, index, $value) {
                    check!(sequence::set(list, &index.clone(), value));
                }
            }};
        }
        /// Hands control back to the host; `run` resumes from here.
        macro_rules! pause {
            ($status:expr) => {{
                self.base = base;
                return (ip, budget, Ok($status));
            }};
        }

        /// Jumps after a condition. Without the hint the compiler computes the
        /// next address instead of branching. The processor cannot predict
        /// that, so it would have to wait for the condition every time.
        macro_rules! jump {
            ($target:expr) => {{
                unlikely();
                ip = $target as usize;
            }};
        }

        /// Continues in a function whose arguments are on the stack.
        macro_rules! enter {
            ($address:expr, $locals:expr) => {{
                self.frames.push(Frame {
                    return_to: ip,
                    base,
                });
                base = self.stack.len() - $locals;
                ip = $address;
                budget = budget.saturating_sub(1);
                if budget == 0 {
                    pause!(Status::Paused);
                }
            }};
        }
        /// Goes back to the caller.
        macro_rules! leave {
            ($result:expr) => {{
                while self.stack.len() > base {
                    discard(pop!());
                }
                self.stack.push($result);
                let frame = self.frames.pop().expect(BALANCED);
                base = frame.base;
                ip = frame.return_to;
            }};
        }
        macro_rules! call {
            ($called:expr) => {
                match check!($called) {
                    Called::Enter { address, locals } => enter!(address, locals),
                    Called::Done(cost) => budget = budget.saturating_sub(cost),
                }
            };
        }

        loop {
            let op = self.image.code[ip];
            ip += 1;
            match op {
                Op::Const(c) => self.stack.push(copy(&self.image.constants[c as usize])),
                Op::LoadLocal(slot) => {
                    let value = copy(&self.stack[base + slot as usize]);
                    self.stack.push(value);
                }
                Op::StoreLocal(slot) => {
                    let (value, rest) = self.stack.split_last_mut().expect(BALANCED);
                    store(&mut rest[base + slot as usize], value);
                    discard(pop!());
                }
                Op::LoadGlobal(slot) => match &self.globals[slot as usize] {
                    Some(value) => self.stack.push(copy(value)),
                    None => {
                        let name = &self.image.globals[slot as usize];
                        let function = self.function_value(name);
                        self.stack
                            .push(check!(function.ok_or_else(|| self.undefined(name))));
                    }
                },
                Op::StoreGlobal(slot) => match &mut self.globals[slot as usize] {
                    Some(target) => {
                        store(target, top!());
                        discard(pop!());
                    }
                    None => check!(Err(self.undefined_variable(slot))),
                },
                Op::DefineGlobal(slot) => self.globals[slot as usize] = Some(pop!()),

                Op::MakeList(count) => {
                    let items = self.stack.split_off(self.stack.len() - count as usize);
                    self.stack.push(Value::list(items));
                }
                Op::MakeMap(count) => {
                    let first = self.stack.len() - 2 * count as usize;
                    let mut entries = std::collections::BTreeMap::new();
                    let mut rest = self.stack.drain(first..);
                    let mut result = Ok(());
                    while let (Some(key), Some(value)) = (rest.next(), rest.next()) {
                        match collection::key(&key) {
                            Ok(key) => entries.insert(key, value),
                            Err(error) => {
                                result = Err(error);
                                break;
                            }
                        };
                    }
                    drop(rest);
                    check!(result);
                    self.stack.push(Value::map(entries));
                }
                Op::MakeSet(count) => {
                    let first = self.stack.len() - count as usize;
                    let items = self.stack[first..].iter().map(collection::key);
                    let items = check!(items.collect::<Result<_>>());
                    self.stack.truncate(first);
                    self.stack.push(Value::set(items));
                }
                Op::Concat(count) => {
                    let first = self.stack.len() - count as usize;
                    let text = check!(ops::concat(&self.stack[first..]));
                    budget = budget.saturating_sub(cost(&text));
                    self.stack.truncate(first);
                    self.stack.push(text);
                }
                Op::GetField(name) => {
                    let name = &self.image.names[name as usize];
                    let target = top!();
                    *target = check!(collection::get_field(target, name));
                }
                Op::SetField(name) => {
                    let value = pop!();
                    let target = pop!();
                    let name = &self.image.names[name as usize];
                    check!(collection::set_field(&target, name, value));
                }
                Op::UpdateField(op, name) => {
                    let value = pop!();
                    let target = pop!();
                    let name = &self.image.names[name as usize];
                    check!(collection::update_field(&target, name, op, &value));
                }
                Op::GetIndex(access) => match access {
                    Access::Both(list, index) => {
                        let list = operand!(list);
                        let value = index!(list, operand!(index));
                        self.stack.push(value);
                    }
                    Access::Of(list) => {
                        let value = index!(operand!(list), peek!());
                        *top!() = value;
                    }
                    Access::By(index) => {
                        let value = index!(peek!(), operand!(index));
                        *top!() = value;
                    }
                    Access::Stack => {
                        let index = pop!();
                        let value = index!(peek!(), &index);
                        *top!() = value;
                    }
                },
                Op::SetIndex => {
                    let value = pop!();
                    let index = pop!();
                    let list = pop!();
                    set_index!(&list, &index, value);
                }
                Op::SetIndexBoth(list, index) => {
                    let value = pop!();
                    let list = operand!(list);
                    set_index!(list, operand!(index), value);
                }
                Op::UpdateIndex(op) => {
                    let value = pop!();
                    let index = pop!();
                    let list = pop!();
                    check!(sequence::update(&list, &index, op, &value));
                }
                Op::UpdateIndexBoth(op, list, index) => {
                    let value = pop!();
                    let list = operand!(list);
                    let index = copy(operand!(index));
                    check!(sequence::update(list, &index, op, &value));
                }
                Op::Slice(end) => {
                    let last = match end {
                        SliceEnd::Open => None,
                        SliceEnd::Exclusive | SliceEnd::Inclusive => Some(pop!()),
                    };
                    let inclusive = matches!(end, SliceEnd::Inclusive);
                    let first = pop!();
                    let target = top!();
                    *target = check!(sequence::slice(target, &first, last.as_ref(), inclusive));
                    budget = budget.saturating_sub(cost(target));
                }
                Op::Unpack(count) => {
                    let items = check!(sequence::unpack(&pop!(), count as usize));
                    self.stack.extend(items);
                }

                Op::PrepareRange(inclusive) => {
                    let end = pop!();
                    let start = top!();
                    let (first, count) = check!(sequence::range(start, &end, inclusive));
                    *start = Value::Int(first);
                    self.stack.push(Value::Int(count));
                }
                Op::NextInRange(slot, exit) => {
                    match next_in_range(&mut self.stack[base + slot as usize..]) {
                        Some(next) => self.stack.push(Value::Int(next)),
                        None => ip = exit as usize,
                    }
                }
                Op::NextItem(slot, exit) | Op::NextPair(slot, exit) => {
                    let slot = base + slot as usize;
                    let [items, Value::Int(cursor)] = &mut self.stack[slot..slot + 2] else {
                        unreachable!("{BALANCED}");
                    };
                    let pairs = matches!(op, Op::NextPair(..));
                    match check!(sequence::next_item(items, cursor, pairs)) {
                        Some(item) => self.stack.push(item),
                        None => ip = exit as usize,
                    }
                }

                Op::Neg => {
                    let value = top!();
                    *value = check!(ops::negate(value));
                }
                Op::Not => {
                    let value = top!();
                    *value = check!(ops::not(value));
                }
                Op::Invert => {
                    let value = top!();
                    *value = check!(ops::invert(value));
                }
                Op::Binary(op) => {
                    let (right, rest) = self.stack.split_last_mut().expect(BALANCED);
                    let left = rest.last_mut().expect(BALANCED);
                    if let Some(n) = whole(op, left, right) {
                        set_whole(left, n);
                        std::mem::forget(self.stack.pop());
                        continue;
                    }
                    let right = pop!();
                    let value = binary!(op, peek!(), &right);
                    *top!() = value;
                }
                Op::BinaryRight(op, right) => {
                    let right = operand!(right);
                    if let Some(n) = whole(op, peek!(), right) {
                        set_whole(top!(), n);
                    } else {
                        let value = binary!(op, peek!(), right);
                        *top!() = value;
                    }
                }
                Op::BinaryBoth(op, left, right) => {
                    let (left, right) = (operand!(left), operand!(right));
                    let value = match whole(op, left, right) {
                        Some(n) => Value::Int(n),
                        None => binary!(op, left, right),
                    };
                    self.stack.push(value);
                }

                Op::UpdateLocal(op, slot) => {
                    let (right, rest) = self.stack.split_last_mut().expect(BALANCED);
                    let target = &mut rest[base + slot as usize];
                    if let Some(n) = whole(op, target, right) {
                        set_whole(target, n);
                        std::mem::forget(self.stack.pop());
                        continue;
                    }
                    let right = pop!();
                    update!(op, &mut self.stack[base + slot as usize], &right);
                }
                Op::UpdateGlobal(op, slot) => match &mut self.globals[slot as usize] {
                    Some(target) => {
                        let right = pop!();
                        update!(op, target, &right);
                    }
                    None => check!(Err(self.undefined_variable(slot))),
                },
                Op::UpdateBoth(op, target, right) => {
                    let result = {
                        let right = operand!(right);
                        whole(op, operand_or!(target, undefined_variable), right)
                    };
                    let right = match result {
                        Some(_) => Value::Nothing,
                        None => operand!(right).clone(),
                    };
                    let target = if let Some(slot) = target.local() {
                        &mut self.stack[base + slot]
                    } else {
                        let slot = target.global().expect("constants never change");
                        self.globals[slot].as_mut().expect("just read")
                    };
                    if let Some(n) = result {
                        set_whole(target, n);
                        std::mem::forget(right);
                        continue;
                    }
                    update!(op, target, &right);
                }

                Op::Jump(target) => ip = target as usize,
                Op::Loop(target) => {
                    ip = target as usize;
                    budget = budget.saturating_sub(1);
                    if budget == 0 {
                        pause!(Status::Paused);
                    }
                }
                Op::JumpIfGiven(slot, target) => {
                    if !matches!(self.stack[base + slot as usize], Value::Nothing) {
                        jump!(target);
                    }
                }
                Op::JumpIfFalse(target) => {
                    let holds = match top!() {
                        Value::Bool(b) => b.get(),
                        other => check!(ops::truthy(other)),
                    };
                    self.stack.pop();
                    if !holds {
                        jump!(target);
                    }
                }
                Op::JumpUnless(op, target) => {
                    let first = self.stack.len() - 2;
                    let [left, right] = &self.stack[first..] else {
                        unreachable!("{BALANCED}");
                    };
                    let holds = holds!(op, left, right);
                    discard(pop!());
                    discard(pop!());
                    if !holds {
                        jump!(target);
                    }
                }
                Op::JumpUnlessRight(op, right, target) => {
                    let holds = holds!(op, peek!(), operand!(right));
                    discard(pop!());
                    if !holds {
                        jump!(target);
                    }
                }
                Op::JumpUnlessBoth(op, left, right, target) => {
                    let left = operand!(left);
                    if !holds!(op, left, operand!(right)) {
                        jump!(target);
                    }
                }
                Op::LoopWhile(op, left, right, target) => {
                    let left = operand!(left);
                    if holds!(op, left, operand!(right)) {
                        jump!(target);
                    }
                    budget = budget.saturating_sub(1);
                    if budget == 0 {
                        pause!(Status::Paused);
                    }
                }
                Op::LoopRange(slot, target) => {
                    if let Some(next) = next_in_range(&mut self.stack[base + slot as usize..]) {
                        self.stack.push(Value::Int(next));
                        jump!(target);
                    }
                    budget = budget.saturating_sub(1);
                    if budget == 0 {
                        pause!(Status::Paused);
                    }
                }
                Op::AndThen(target) => {
                    if check!(ops::truthy(top!())) {
                        self.stack.pop();
                    } else {
                        ip = target as usize;
                    }
                }
                Op::OrElse(target) => {
                    if check!(ops::truthy(top!())) {
                        ip = target as usize;
                    } else {
                        self.stack.pop();
                    }
                }
                Op::AssertBool => {
                    check!(ops::truthy(top!()));
                }

                Op::Call { function, args } => {
                    let args = args as usize;
                    match &self.image.functions[function as usize].definition {
                        Some(Definition::Code(entry))
                            if entry.params as usize == args
                                && self.frames.len() < self.max_depth =>
                        {
                            enter!(entry.address as usize, args);
                        }
                        _ => call!(self.call_slot(function, args)),
                    }
                }
                Op::CallBuiltin(builtin, args) => call!(self.call_builtin(builtin, args as usize)),
                Op::CallValue(args) => {
                    let args = args as usize;
                    let callee = self.stack.remove(self.stack.len() - args - 1);
                    call!(self.call_value(&callee, args));
                }
                Op::LoadCallee(slot) => {
                    let value = self.globals[slot as usize].as_ref();
                    self.stack.push(value.map_or(Value::Nothing, copy));
                }
                Op::CallNamed { function, args } => {
                    let args = args as usize;
                    let callee = self.stack.remove(self.stack.len() - args - 1);
                    call!(self.call_named(&callee, function, args));
                }
                Op::MakeFunction { function, captured } => {
                    let first = self.stack.len() - captured as usize;
                    let captured = self.stack.split_off(first);
                    let name = self.image.functions[function as usize].name.clone();
                    let target = Target::Slot(function);
                    self.stack.push(Value::function(name, target, captured));
                }
                Op::RequireValue(name) => {
                    if matches!(top!(), Value::Nothing) {
                        let name = self.image.constants[name as usize].to_string();
                        let builtin = self.is_builtin(&name);
                        check!(Err(ops::missing_value(&name, builtin)));
                    }
                }
                Op::Return => {
                    let result = pop!();
                    leave!(result);
                }
                Op::ReturnOperand(result) => {
                    let result = copy(operand!(result));
                    leave!(result);
                }
                Op::ReturnNothing => leave!(Value::Nothing),

                Op::Try(target) => self.handlers.push(Handler {
                    target: target as usize,
                    base,
                    frames: self.frames.len(),
                    stack: self.stack.len(),
                }),
                Op::EndTry(count) => {
                    let len = self.handlers.len() - count as usize;
                    self.handlers.truncate(len);
                }

                Op::Ask => {
                    let prompt = pop!().to_string();
                    self.output.push_str(&prompt);
                    pause!(Status::NeedsInput);
                }
                Op::Print | Op::Write | Op::Show => {
                    let value = pop!();
                    if matches!((op, &value), (Op::Show, Value::Nothing)) {
                        continue;
                    }
                    let end = if matches!(op, Op::Write) { "" } else { "\n" };
                    if self.print(&value, end) {
                        pause!(Status::Paused);
                    }
                }
                Op::Pop(count) => {
                    for _ in 0..count {
                        discard(pop!());
                    }
                }
                Op::Halt => {
                    // Stay on `Halt` so that running again is harmless.
                    ip -= 1;
                    pause!(Status::Done);
                }
            }
        }
    }

    /// Returns true when the host should collect the output.
    fn print(&mut self, value: &Value, end: &str) -> bool {
        use std::fmt::Write;
        write!(self.output, "{value}{end}").expect("writing to a String cannot fail");
        self.output.len() >= OUTPUT_CHUNK
    }
}
