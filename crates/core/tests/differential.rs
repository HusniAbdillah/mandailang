//! Generates random programs and requires both engines to agree on output,
//! error code, line, and message.

mod common;

use mandailang_core::syntax::parse;

struct Generator {
    state: u64,
    source: String,
    counters: usize,
    loops: usize,
}

const NAMES: [&str; 5] = ["a", "b", "c", "d", "e"];

impl Generator {
    fn pick(&mut self, n: u64) -> u64 {
        self.state ^= self.state << 13;
        self.state ^= self.state >> 7;
        self.state ^= self.state << 17;
        self.state % n
    }

    fn name(&mut self) -> &'static str {
        NAMES[self.pick(5) as usize]
    }

    fn expr(&mut self, depth: u32) -> String {
        if depth == 0 {
            return match self.pick(9) {
                0 | 1 => self.pick(5).to_string(),
                2 => "\"t\"".into(),
                3 => ["botul", "sala"][self.pick(2) as usize].into(),
                4 => "[1, 2]".into(),
                _ => self.name().into(),
            };
        }
        let d = depth - 1;
        match self.pick(17) {
            0..=6 => {
                let ops = [
                    "+", "-", "*", "/", "//", "%", "**", "==", "!=", "<", ">=", "dohot", "sanga",
                ];
                let op = ops[self.pick(13) as usize];
                format!("({} {op} {})", self.expr(d), self.expr(d))
            }
            7 => format!("f({})", self.expr(d)),
            8 => format!("g({}, {})", self.expr(d), self.expr(d)),
            9 => format!("tulisan({})", self.expr(d)),
            10 => format!("[{}, {}][{}]", self.expr(d), self.expr(d), self.pick(3)),
            11 => format!("!({})", self.expr(d)),
            12 => format!("{}[{}..{}]", self.sequence(), self.pick(3), self.pick(5)),
            13 => format!("{}[{}..]", self.sequence(), self.expr(d)),
            14 => format!("menek({}, {})", self.expr(d), self.expr(d)),
            15 => format!("godang([{}, {}])", self.expr(d), self.expr(d)),
            _ => format!("padomu({}, \"-\")", self.sequence()),
        }
    }

    fn sequence(&mut self) -> String {
        match self.pick(4) {
            0 => "\"aek \u{e9} godang\"".into(),
            1 => "sarak(\"3 1 2\")".into(),
            2 => format!("[{}, 2.5, {}]", self.expr(0), self.expr(0)),
            _ => self.name().into(),
        }
    }

    fn block(&mut self, depth: u32, in_function: bool) {
        for _ in 0..=self.pick(4) {
            self.stmt(depth, in_function);
        }
    }

    fn line(&mut self, text: &str) {
        self.source.push_str(text);
        self.source.push('\n');
    }

    fn stmt(&mut self, depth: u32, in_function: bool) {
        let e = self.expr(2);
        let name = self.name();
        if self.loops > 0 && self.pick(6) == 0 {
            let word = ["honti", "torus"][self.pick(2) as usize];
            // Half the time under a condition, so that code after it runs.
            let line = match self.pick(2) {
                0 => word.into(),
                _ => format!("anggo {} < 2\n{word}\nsidung", self.pick(4)),
            };
            return self.line(&line);
        }
        match self.pick(if depth == 0 { 11 } else { 18 }) {
            7 => {
                let op = ["+=", "-=", "*=", "/=", "//=", "%=", "**="][self.pick(7) as usize];
                self.line(&format!("{name} {op} {e}"));
            }
            8 => {
                let index = self.pick(3);
                self.line(&format!("{name}[{index}] += {e}"));
            }
            9 => {
                let other = self.name();
                if other != name {
                    self.line(&format!("baen {name}, {other} = [{e}, {name}]"));
                }
            }
            10 => self.line(&format!("susun({name})")),
            0 | 1 => self.line(&format!("baen {name} = {e}")),
            2 => self.line(&format!("{name} = {e}")),
            3 | 4 => self.line(&format!("tuliskon {e}")),
            5 if in_function => self.line(&format!("mulak {e}")),
            5 => self.line(&format!("g({e}, 1)")),
            6 => self.line(&format!("tamba([{e}], {e})")),
            11 | 12 => {
                let n = self.pick(6);
                self.line(&format!("anggo {n} < 3"));
                self.block(depth - 1, in_function);
                if self.pick(3) == 0 {
                    self.line(&format!("anggo inda anggo {name} == {n}"));
                    self.block(depth - 1, in_function);
                }
                if self.pick(2) == 0 {
                    self.line("anggo inda");
                    self.block(depth - 1, in_function);
                }
                self.line("sidung");
            }
            13..=15 => {
                let sequence = match self.pick(3) {
                    0 => format!("{}..{}", self.pick(3), self.pick(5)),
                    1 => format!("{}..={}", self.pick(3), self.pick(5)),
                    _ => self.sequence(),
                };
                self.line(&format!("ganop {name} : {sequence}"));
                self.loop_body(depth, in_function);
            }
            _ => {
                self.counters += 1;
                let i = format!("i{}", self.counters);
                self.line(&format!("baen {i} = 0"));
                self.line(&format!("salolot {i} < 3"));
                self.line(&format!("{i} += 1"));
                self.loop_body(depth, in_function);
            }
        }
    }

    fn loop_body(&mut self, depth: u32, in_function: bool) {
        self.loops += 1;
        self.block(depth - 1, in_function);
        self.loops -= 1;
        self.line("sidung");
    }

    fn program(seed: u64) -> String {
        let mut g = Generator {
            state: seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1,
            source: String::new(),
            counters: 0,
            loops: 0,
        };
        // Defining every name first lets most programs get past line one.
        for name in NAMES {
            let value = g.pick(9);
            g.line(&format!("baen {name} = {value}"));
        }
        g.block(3, false);
        g.line("karejo f(a)");
        g.block(2, true);
        g.line("mulak a\nsidung");
        g.line("karejo g(b, c)");
        // Keep calls acyclic so programs terminate quickly.
        g.line("tuliskon b\nanggo c == 1\nmulak b\nsidung\nsidung");
        g.source.replace("mulak f(", "mulak tulisan(")
    }
}

#[test]
fn engines_agree_on_random_programs() {
    common::with_big_stack(|| {
        let mut finished = 0;
        for seed in 1..=4000 {
            let source = Generator::program(seed);
            let program = parse(&source).unwrap_or_else(|e| panic!("{e}\n{source}"));
            let expected = common::run_tree(&program, "");
            let actual = common::run_vm(&program, "", 1 + (seed % 50) as u32);
            assert_eq!(actual, expected, "seed {seed}\n{source}");
            finished += usize::from(expected.error.is_none());
        }
        assert!(finished > 100, "only {finished} programs ran to the end");
    });
}
