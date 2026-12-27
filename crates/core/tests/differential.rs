//! Generates random programs and requires both engines to agree on output,
//! error code, line, and message.

mod common;

use common::Outcome;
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
                4 => [
                    "[1, 2]",
                    "kosong",
                    "{1: 2, \"t\": [0]}",
                    "{3, 1}",
                    "T(1, 2)",
                    "f",
                    "heap([2, 1])",
                ][self.pick(7) as usize]
                    .into(),
                _ => self.name().into(),
            };
        }
        let d = depth - 1;
        match self.pick(34) {
            0..=6 => {
                let ops = [
                    "+", "-", "*", "/", "//", "%", "**", "==", "!=", "<", ">=", "dohot", "sanga",
                    "&", "|", "^", "<<", ">>",
                ];
                let op = ops[self.pick(18) as usize];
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
            16 => format!("padomu({}, \"-\")", self.sequence()),
            17 => format!(
                "{{{}: {}, 1: {}}}",
                self.expr(0),
                self.expr(d),
                self.expr(0)
            ),
            18 => format!("{{{}, {}}}", self.expr(d), self.expr(0)),
            19 => format!("T({}, {}).y", self.expr(d), self.expr(d)),
            20 => format!("{}.x", self.name()),
            21 => format!("isi({}, {}, {})", self.name(), self.expr(0), self.expr(d)),
            22 => format!("adong({}, {})", self.sequence(), self.expr(d)),
            23 => format!("\"<\\({})-\\({})>\"", self.name(), self.pick(9)),
            24 => format!("~({})", self.expr(d)),
            25 | 26 => {
                let function = self.function(d);
                let call = ["gonti", "pili"][self.pick(2) as usize];
                format!("{call}({}, {function})", self.sequence())
            }
            27 => format!("({})({})", self.function(d), self.expr(d)),
            28 => format!("{}({})", self.name(), self.expr(d)),
            29 => self.function(d),
            30 => format!("{}.g({})", self.name(), self.expr(0)),
            31 => format!("copy({})", self.expr(d)),
            32 => format!("buat({})", self.name()),
            _ => format!(
                "{}({}, {})",
                ["itoru", "iginjang"][self.pick(2) as usize],
                self.name(),
                self.expr(0)
            ),
        }
    }

    /// An unnamed function, or the name of one.
    fn function(&mut self, depth: u32) -> String {
        match self.pick(4) {
            0 => ["f", "tulisan", "bahat", "abs", "T"][self.pick(5) as usize].into(),
            1 => format!("karejo(): {}", self.expr(depth)),
            _ => format!("karejo({}): {}", self.name(), self.expr(depth)),
        }
    }

    fn sequence(&mut self) -> String {
        match self.pick(7) {
            4 => format!("{{2: {}, \"k\": 1}}", self.expr(0)),
            5 => "{4, 2, \"z\"}".into(),
            6 => "[[1, 2], [3, 4]]".into(),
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
        match self.pick(if depth == 0 { 16 } else { 28 }) {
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
            11 => {
                let function = self.function(1);
                self.line(&format!("susun({name}, {function})"));
            }
            12 => {
                let field = ["x", "y"][self.pick(2) as usize];
                let op = ["=", "+=", "|="][self.pick(3) as usize];
                self.line(&format!("{name}.{field} {op} {e}"));
            }
            13 => {
                let key = self.expr(0);
                self.line(&format!("{name}[{key}] = {e}"));
            }
            14 => {
                let other = self.name();
                self.line(&format!("{name}, {other} = {other}, {e}"));
            }
            15 => self.line(&format!("tolak({e})")),
            16..=18 => {
                self.line("cubo");
                self.block(depth - 1, in_function);
                let error = self.name();
                self.line(&format!("anggo sala {error}"));
                self.line(&format!(
                    "tuliskon {error}.kode, {error}.pesan, {error}.baris"
                ));
                self.block(depth - 1, in_function);
                self.line("sidung");
            }
            19 | 20 => {
                let sequence = self.sequence();
                self.line(&format!("ganop k, {name} : {sequence}\ntuliskon k"));
                self.loop_body(depth, in_function);
            }
            21 | 22 => {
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
            23..=25 => {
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
        g.line("bontuk T(x, y)");
        g.line("karejo f(a)");
        g.block(2, true);
        g.line("mulak a\nsidung");
        g.line("karejo g(b, c)");
        // Keep calls acyclic so programs terminate quickly.
        g.line("tuliskon b\nanggo c == 1\nmulak b\nsidung\nsidung");
        g.source.replace("mulak f(", "mulak tulisan(")
    }
}

/// Runs the program on both engines, unless it is invalid or takes long. The
/// tree walker cannot be stopped, so it only gets programs that end.
fn outcomes(source: &str, seed: u64) -> Option<(Outcome, Outcome)> {
    let program = parse(source).ok()?;
    let budget = 1 + (seed % 50) as u32;
    let vm = common::run_vm_briefly(&program, budget, 20_000 / budget)?;
    Some((vm, common::run_tree(&program, "")))
}

/// Leaves out lines for as long as the engines still disagree.
fn shrink(source: &str, seed: u64) -> String {
    let mut lines: Vec<&str> = source.lines().collect();
    let mut size = lines.len();
    while size > 0 {
        let mut at = 0;
        while at < lines.len() {
            let mut fewer = lines.clone();
            fewer.drain(at..lines.len().min(at + size));
            match outcomes(&fewer.join("\n"), seed) {
                Some((vm, tree)) if vm != tree => lines = fewer,
                _ => at += 1,
            }
        }
        size /= 2;
    }
    lines.join("\n")
}

#[test]
fn engines_agree_on_random_programs() {
    common::with_big_stack(|| {
        let mut finished = 0;
        for seed in 1..=4000 {
            let source = Generator::program(seed);
            if let Err(e) = parse(&source) {
                panic!("seed {seed}: {e}\n{source}");
            }
            let Some((vm, tree)) = outcomes(&source, seed) else {
                continue;
            };
            if vm != tree {
                let small = shrink(&source, seed);
                panic!(
                    "seed {seed}\n{small}\n{:#?}",
                    outcomes(&small, seed).unwrap()
                );
            }
            finished += usize::from(tree.error.is_none());
        }
        assert!(finished > 100, "only {finished} programs ran to the end");
    });
}
