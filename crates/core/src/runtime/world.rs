//! What programs can reach outside themselves: chance, the clock, files, and
//! the arguments they were started with.

use std::fs;

use crate::diagnostics::{Error, Result};

pub struct World {
    pub rng: Rng,
    /// What `args()` gives.
    pub args: Vec<String>,
    /// Seconds since 1970, or `None` to ask the operating system. Set this
    /// where there is none to ask.
    pub clock: Option<f64>,
    /// Whether programs may read and write files.
    pub files: bool,
}

impl World {
    /// A world without files or arguments.
    pub fn new(seed: u64) -> Self {
        World {
            rng: Rng::new(seed),
            args: Vec::new(),
            clock: None,
            files: false,
        }
    }

    pub(super) fn now(&self) -> f64 {
        self.clock.unwrap_or_else(|| {
            let now = std::time::SystemTime::now();
            let since = now.duration_since(std::time::UNIX_EPOCH);
            since.map_or(0.0, |time| time.as_secs_f64())
        })
    }

    pub(super) fn read_file(&self, path: &str) -> Result<String> {
        self.check_files()?;
        fs::read_to_string(path).map_err(|e| Error::file(path, &e))
    }

    pub(super) fn write_file(&self, path: &str, content: &str) -> Result<()> {
        self.check_files()?;
        fs::write(path, content).map_err(|e| Error::file(path, &e))
    }

    fn check_files(&self) -> Result<()> {
        if self.files {
            return Ok(());
        }
        Err(Error::unavailable(
            "file hanya bisa dibuka lewat perintah mdl",
        ))
    }
}

/// SplitMix64. The host supplies the seed, which makes runs repeatable in
/// tests. Not suitable for security purposes.
#[derive(Debug, Clone)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed)
    }

    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    pub(super) fn between(&mut self, low: i64, high: i64) -> i64 {
        let span = i128::from(high) - i128::from(low) + 1;
        let step = (u128::from(self.next()) * span as u128) >> 64;
        (i128::from(low) + step as i128) as i64
    }
}
