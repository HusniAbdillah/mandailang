//! Random programs for comparing implementations of the language.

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
            return match self.pick(40) {
                0 => "9223372036854775807".into(),
                n => match n % 9 {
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
                        "multiset([2, 1, 2])",
                        "big(7)",
                    ][self.pick(9) as usize]
                        .into(),
                    _ => self.name().into(),
                },
            };
        }
        let d = depth - 1;
        match self.pick(43) {
            38 | 39 => format!(
                "(anggo {}: {} anggo inda: {})",
                self.condition(),
                self.expr(d),
                self.expr(d)
            ),
            40 => format!("h({})", self.expr(d)),
            41 => format!("h({}, {})", self.expr(d), self.expr(d)),
            42 => format!(
                "{}({})",
                ["tan", "asin", "acos"][self.pick(3) as usize],
                self.expr(d)
            ),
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
            31 => format!("tiru({})", self.expr(d)),
            32 => format!("buat({})", self.name()),
            33 => format!("bahat({}, {})", self.sequence(), self.expr(d)),
            34 => format!("apus({}, {})", self.name(), self.expr(0)),
            36 => format!("big({})", self.expr(d)),
            35 => {
                let call = ["gcd", "lcm"][self.pick(2) as usize];
                format!("{call}({}, {})", self.expr(d), self.expr(d))
            }
            _ => format!(
                "{}({}, {})",
                ["itoru", "iginjang"][self.pick(2) as usize],
                self.name(),
                self.expr(0)
            ),
        }
    }

    /// Something that is nearly always true or false.
    fn condition(&mut self) -> String {
        match self.pick(8) {
            0 => self.expr(0),
            _ => format!("{} == {}", self.name(), self.expr(0)),
        }
    }

    /// An unnamed function, or the name of one.
    fn function(&mut self, depth: u32) -> String {
        match self.pick(5) {
            0 => ["f", "tulisan", "bahat", "abs", "T", "h"][self.pick(6) as usize].into(),
            4 => format!(
                "karejo({}, n = {}): {}",
                self.name(),
                self.expr(0),
                self.expr(depth)
            ),
            1 => format!("karejo(): {}", self.expr(depth)),
            _ => format!("karejo({}): {}", self.name(), self.expr(depth)),
        }
    }

    fn sequence(&mut self) -> String {
        match self.pick(9) {
            4 => format!("{{2: {}, \"k\": 1}}", self.expr(0)),
            5 => "{4, 2, \"z\"}".into(),
            6 => "[[1, 2], [3, 4]]".into(),
            7 => format!("multiset([1, {}, 1])", self.expr(0)),
            8 => format!("permutations([2, {}])", self.expr(0)),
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
            let word = ["saima", "patorus"][self.pick(2) as usize];
            // Half the time under a condition, so that code after it runs.
            let line = match self.pick(2) {
                0 => word.into(),
                _ => format!("anggo {} < 2\n{word}\nsidung", self.pick(4)),
            };
            return self.line(&line);
        }
        match self.pick(if depth == 0 { 20 } else { 36 }) {
            17 => {
                let sign = ["++", "--"][self.pick(2) as usize];
                let target = ["", "[0]", ".x"][self.pick(3) as usize];
                self.line(&format!("{name}{target}{sign}"));
            }
            18 => self.line(&format!("tuliskon {e},")),
            19 => self.line(&format!("totop k{} = {e}", self.source.len())),
            32 | 33 => {
                self.line(&format!("ligi {e}"));
                for _ in 0..=self.pick(2) {
                    let pattern = match self.pick(3) {
                        0 => format!("{}..{}", self.pick(3), self.pick(5)),
                        1 => format!("{}, {}", self.expr(0), self.pick(5)),
                        _ => self.expr(1),
                    };
                    self.line(&format!("cocok {pattern}"));
                    self.block(depth - 1, in_function);
                }
                if self.pick(2) == 0 {
                    self.line("anggo inda");
                    self.block(depth - 1, in_function);
                }
                self.line("sidung");
            }
            34 | 35 => {
                self.counters += 1;
                let i = format!("i{}", self.counters);
                let start = self.pick(5);
                self.line(&format!("baen {i} = {start}\nulaki\n{i}++"));
                self.loop_body(depth, in_function);
                self.source.pop();
                self.line(&format!(" salolot {i} < 3"));
            }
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
            2 => {
                let line = match self.pick(2) {
                    0 => format!("{name} = {e}"),
                    _ => {
                        let op = ["+", "-", "*", "|", "<<", "=="][self.pick(6) as usize];
                        // The right side may use the name of a function.
                        let target = if self.pick(12) == 0 { "f" } else { name };
                        format!("{target} = {target} {op} {e}")
                    }
                };
                self.line(&line);
            }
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
            16 => self.line(&format!("tuliskon next_permutation({name}), {name}")),
            20..=22 => {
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
            23 | 24 => {
                let sequence = self.sequence();
                self.line(&format!("satiop k, {name} : {sequence}\ntuliskon k"));
                self.loop_body(depth, in_function);
            }
            25 | 26 => {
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
            27..=29 => {
                let sequence = match self.pick(3) {
                    0 => format!("{}..{}", self.pick(3), self.pick(5)),
                    1 => format!("{}..={}", self.pick(3), self.pick(5)),
                    _ => self.sequence(),
                };
                self.line(&format!("satiop {name} : {sequence}"));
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
}

/// A program that parses, nearly always. Most end with an error.
pub fn random_program(seed: u64) -> String {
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
    g.line("karejo h(b, c = a, d = c)");
    g.line("mulak [b, c, d]\nsidung");
    g.line("karejo g(b, c)");
    // Keep calls acyclic so programs terminate quickly.
    g.line("tuliskon b\nanggo c == 1\nmulak b\nsidung\nsidung");
    g.source.replace("mulak f(", "mulak tulisan(")
}
