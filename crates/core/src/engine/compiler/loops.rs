//! `satiop` and what every loop needs.

use std::rc::Rc;

use super::Compiler;
use crate::engine::bytecode::Op;
use crate::runtime::Value;
use crate::syntax::{Range, Sequence, Stmt};

impl<'a> Compiler<'a> {
    /// The loop keeps two unnamed locals: its state, as described at
    /// [`Op::NextInRange`] and [`Op::NextItem`].
    pub(super) fn for_loop(
        &mut self,
        names: &[Rc<str>],
        sequence: &Sequence,
        body: &[Stmt],
        line: u32,
    ) {
        let state = self.locals.len() as u32;
        let next = match sequence {
            Sequence::Range(Range {
                start,
                end,
                inclusive,
            }) => {
                self.expr(start);
                self.expr(end.as_ref().expect("the parser requires an end here"));
                self.emit(Op::PrepareRange(*inclusive), line);
                Op::NextInRange(state, 0)
            }
            Sequence::Items(items) => {
                self.expr(items);
                let c = self.constant(Value::Int(0));
                self.emit(Op::Const(c), line);
                if names.len() > 1 {
                    Op::NextPair(state, 0)
                } else {
                    Op::NextItem(state, 0)
                }
            }
        };
        self.locals.extend(["".into(), "".into()]);
        let start = self.begin_loop();
        let exit = self.emit(next, line);
        if names.len() > 1 {
            self.emit(Op::Unpack(names.len() as u32), line);
        }
        let inside = self.here();
        self.block_with(names, body, line);
        self.emit(
            match next {
                Op::NextInRange(state, _) if names.len() == 1 => Op::LoopRange(state, inside),
                _ => Op::Loop(start),
            },
            line,
        );
        self.patch(exit);
        self.end_loop();
        self.emit(Op::Pop(2), line);
        self.locals.truncate(state as usize);
    }

    pub(super) fn begin_loop(&mut self) -> u32 {
        let start = self.here();
        self.loops.push(Loop {
            start,
            locals: self.locals.len(),
            tries: self.tries,
            exits: Vec::new(),
        });
        start
    }

    pub(super) fn end_loop(&mut self) {
        let ended = self.loops.pop().expect("begin_loop came first");
        for exit in ended.exits {
            self.patch(exit);
        }
    }

    pub(super) fn current_loop(&mut self) -> &mut Loop {
        self.loops
            .last_mut()
            .expect("the parser rejects saima and patorus outside loops")
    }

    /// Drops what this round created. The compiler still counts those locals,
    /// since the code after a jump is compiled as if there were none.
    pub(super) fn drop_loop_locals(&mut self, line: u32) {
        let tries = self.tries - self.current_loop().tries;
        self.end_tries(tries, line);
        let created = self.locals.len() - self.current_loop().locals;
        if created > 0 {
            self.emit(Op::Pop(created as u32), line);
        }
    }
}

/// A loop whose body is being compiled.
pub(super) struct Loop {
    /// Where the next round begins.
    pub start: u32,
    /// How many locals stay alive between rounds.
    pub locals: usize,
    /// How many `cubo` are around it.
    pub tries: u32,
    /// Jumps that leave the loop, still without a target.
    pub exits: Vec<usize>,
}
