//! Checks a program against sample input and output, as contests give them.

use std::fmt::Write;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use std::{fs, io};

use crate::runner::{Stop, directory, drive, load};
use crate::{CliResult, Failure, print, read_source};

const LIMIT: Duration = Duration::from_secs(10);

/// Runs `file` on every sample in `folder`, or beside the program without one.
/// A sample is a pair such as `soal1.in` and `soal1.out`.
pub fn check(file: &str, folder: Option<&str>) -> CliResult {
    // A mistake in the program itself should not be reported once per sample.
    load(file)?;
    let samples = find(file, folder)?;
    let mut passed = 0;
    for (name, input, expected) in &samples {
        let (input, expected) = (read(input)?, read(expected)?);
        let mut vm = load(file)?;
        let mut output = Vec::new();
        let start = Instant::now();
        let result = drive(
            &mut vm,
            &mut BufReader::new(input.as_bytes()),
            &mut output,
            Some(LIMIT),
        );
        let time = start.elapsed().as_millis();
        let output = String::from_utf8_lossy(&output);

        let problem = match result {
            Err(Stop::Program(e)) => Some(indent(&e.to_string())),
            _ => difference(&expected, &output),
        };
        let verdict = if problem.is_none() { "benar" } else { "salah" };
        passed += usize::from(problem.is_none());
        let problem = problem.unwrap_or_default();
        print(&format!("{name}: {verdict}, {time} milidetik\n{problem}"))?;
    }
    let summary = format!("{passed} dari {} contoh benar", samples.len());
    if passed < samples.len() {
        return Err(Failure::Program(summary));
    }
    print(&(summary + "\n"))
}

type Sample = (String, PathBuf, PathBuf);

fn find(file: &str, folder: Option<&str>) -> Result<Vec<Sample>, Failure> {
    let program = Path::new(file).file_stem().unwrap_or_default();
    let program = program.to_string_lossy();
    let directory = folder.map_or_else(|| directory(file), PathBuf::from);
    let mut samples = Vec::new();
    let entries = fs::read_dir(&directory).map_err(|e| unreadable(&directory, &e))?;
    for entry in entries.flatten() {
        let input = entry.path();
        let expected = input.with_extension("out");
        let name = input.file_stem().unwrap_or_default().to_string_lossy();
        // `soal` must not pick up the samples of `soalan`.
        let belongs = folder.is_some()
            || name
                .strip_prefix(&*program)
                .is_some_and(|rest| !rest.starts_with(char::is_alphabetic));
        if belongs && input.extension().is_some_and(|e| e == "in") && expected.exists() {
            samples.push((name.into_owned(), input, expected));
        }
    }
    if samples.is_empty() {
        return Err(Failure::Usage(format!(
            "Tidak ada contoh di {}. Simpan input di {program}1.in dan jawabannya di {program}1.out.",
            directory.display()
        )));
    }
    // Shorter names first, so that 10 comes after 9.
    samples.sort_by_key(|(name, ..)| (name.len(), name.clone()));
    Ok(samples)
}

fn read(path: &Path) -> Result<String, Failure> {
    read_source(&path.to_string_lossy())
}

fn unreadable(path: &Path, error: &io::Error) -> Failure {
    Failure::Usage(format!("Tidak bisa membuka {}: {error}.", path.display()))
}

fn indent(text: &str) -> String {
    text.lines().map(|line| format!("  {line}\n")).collect()
}

/// Describes the first line that differs. Judges ignore space at the end of a
/// line and empty lines at the end, and so does this.
fn difference(expected: &str, actual: &str) -> Option<String> {
    let lines = |text: &str| -> Vec<String> {
        let trimmed = text.trim_end().lines();
        trimmed.map(|line| line.trim_end().to_string()).collect()
    };
    let (expected, actual) = (lines(expected), lines(actual));
    let at = (0..expected.len().max(actual.len())).find(|i| expected.get(*i) != actual.get(*i))?;
    let show = |line: Option<&String>| line.map_or("(tidak ada)".into(), Clone::clone);
    let mut out = String::new();
    let _ = writeln!(out, "  Beda di baris {}", at + 1);
    let _ = writeln!(out, "  Seharusnya: {}", show(expected.get(at)));
    let _ = writeln!(out, "  Hasilnya:   {}", show(actual.get(at)));
    Some(out)
}
