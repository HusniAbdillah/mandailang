//! Generates random programs and requires both engines to agree on output,
//! error code, line, and message.

mod common;

use mandailang_core::syntax::parse;

struct Generator {
    state: u64,
    source: String,
    counters: usize,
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
        match self.pick(12) {
            0..=6 => {
                let ops = [
                    "+", "-", "*", "/", "%", "==", "!=", "<", ">=", "dohot", "sanga",
                ];
                let op = ops[self.pick(11) as usize];
                format!("({} {op} {})", self.expr(d), self.expr(d))
            }
            7 => format!("f({})", self.expr(d)),
            8 => format!("g({}, {})", self.expr(d), self.expr(d)),
            9 => format!("tulisan({})", self.expr(d)),
            10 => format!("[{}, {}][{}]", self.expr(d), self.expr(d), self.pick(3)),
            _ => format!("!({})", self.expr(d)),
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
        match self.pick(if depth == 0 { 7 } else { 11 }) {
            0 | 1 => self.line(&format!("baen {name} = {e}")),
            2 => self.line(&format!("{name} = {e}")),
            3 | 4 => self.line(&format!("tuliskon {e}")),
            5 if in_function => self.line(&format!("mulak {e}")),
            5 => self.line(&format!("g({e}, 1)")),
            6 => self.line(&format!("tamba([{e}], {e})")),
            7 | 8 => {
                let n = self.pick(6);
                self.line(&format!("anggo {n} < 3"));
                self.block(depth - 1, in_function);
                if self.pick(2) == 0 {
                    self.line("anggo inda");
                    self.block(depth - 1, in_function);
                }
                self.line("sidung");
            }
            _ => {
                self.counters += 1;
                let i = format!("i{}", self.counters);
                self.line(&format!("baen {i} = 0"));
                self.line(&format!("salolot {i} < 3"));
                self.line(&format!("{i} = {i} + 1"));
                self.block(depth - 1, in_function);
                self.line("sidung");
            }
        }
    }

    fn program(seed: u64) -> String {
        let mut g = Generator {
            state: seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1,
            source: String::new(),
            counters: 0,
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
