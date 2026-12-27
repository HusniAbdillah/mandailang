//! The `mdl` command, also installed as `mandailang`.

mod repl;
mod runner;
mod samples;

use std::env;
use std::fs;
use std::io::{self, Write};
use std::process::ExitCode;

use mandailang_core::content::{PODA_NA_LIMA, PODA_NA_LIMA_SOURCE};
use mandailang_core::export::cpp;
use mandailang_core::{VERSION, tooling};

const HELP: &str = "\
MandaiLang, bahasa pemrograman berkata kunci Mandailing

Pemakaian:
  mdl file.mdlg       menjalankan program; kata setelahnya menjadi args()
  mdl                 membuka mode interaktif (REPL)
  mdl poda            menampilkan Poda Na Lima
  mdl fmt file.mdlg   merapikan indentasi
  mdl cpp file.mdlg   menampilkan program itu dalam C++, untuk kontes
  mdl uji file.mdlg   mencocokkan program dengan contoh file1.in dan file1.out
  mdl --version       menampilkan versi
  mdl --help          menampilkan bantuan ini
";

/// Exit codes promised by the specification.
enum Failure {
    /// The program has an error; the message is ready to print.
    Program(String),
    /// The command was used incorrectly.
    Usage(String),
}

type CliResult = Result<(), Failure>;

pub fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let args: Vec<_> = args.iter().map(|a| a.to_string_lossy()).collect();
    let args: Vec<&str> = args.iter().map(|a| &**a).collect();

    let (message, code) = match dispatch(&args) {
        Ok(()) => return ExitCode::SUCCESS,
        Err(Failure::Program(m)) => (m, 1),
        Err(Failure::Usage(m)) => (m, 2),
    };
    // Nothing useful is left to do if stderr itself is gone.
    let _ = writeln!(io::stderr(), "{message}");
    ExitCode::from(code)
}

fn dispatch(args: &[&str]) -> CliResult {
    match args {
        [] => repl::start(),
        ["--version" | "-V"] => print(&format!("mandailang {VERSION}\n")),
        ["--help" | "-h"] => print(HELP),
        ["poda"] => print(&poda()),
        ["fmt", file] => format_file(file),
        ["fmt", ..] => Err(Failure::Usage("Pemakaian: mdl fmt file.mdlg".into())),
        ["cpp", file] => export(file),
        ["cpp", ..] => Err(Failure::Usage(
            "Pemakaian: mdl cpp file.mdlg > file.cpp".into(),
        )),
        ["uji", file] => samples::check(file, None),
        ["uji", file, folder] => samples::check(file, Some(folder)),
        ["uji", ..] => Err(Failure::Usage(
            "Pemakaian: mdl uji file.mdlg, atau mdl uji file.mdlg folder_contoh".into(),
        )),
        [option, ..] if option.starts_with('-') => Err(Failure::Usage(format!(
            "Pilihan {option} tidak dikenal. Lihat mdl --help."
        ))),
        [file, args @ ..] => runner::run_file(file, args),
    }
}

/// A closed pipe (`mdl poda | head`) is not worth reporting.
fn print(text: &str) -> CliResult {
    let _ = io::stdout().write_all(text.as_bytes());
    Ok(())
}

fn poda() -> String {
    let mut out = String::from("Poda Na Lima, lima nasihat Mandailing\n\n");
    for (i, p) in PODA_NA_LIMA.iter().enumerate() {
        out += &format!("  {}. {:<20} {}\n", i + 1, p.mandailing, p.indonesian);
    }
    out + &format!("\nSumber: {PODA_NA_LIMA_SOURCE}\n")
}

fn read_source(file: &str) -> Result<String, Failure> {
    let bytes = fs::read(file).map_err(|e| {
        let reason = match e.kind() {
            io::ErrorKind::NotFound => "file tidak ditemukan".to_string(),
            io::ErrorKind::PermissionDenied => "tidak ada izin membaca".to_string(),
            _ => e.to_string(),
        };
        Failure::Usage(format!("Tidak bisa membuka {file}: {reason}."))
    })?;
    String::from_utf8(bytes).map_err(|_| {
        Failure::Usage(format!(
            "{file} bukan teks UTF-8. Simpan ulang dengan encoding UTF-8 di editor."
        ))
    })
}

/// Prints the program as C++.
fn export(file: &str) -> CliResult {
    let (program, sources) = runner::parse(file)?;
    let code = cpp(&program, &sources).map_err(|e| Failure::Program(e.to_string()))?;
    print(&code)
}

fn format_file(file: &str) -> CliResult {
    let source = read_source(file)?;
    let formatted = tooling::format(&source).map_err(|e| Failure::Program(e.to_string()))?;
    if formatted == source {
        return print(&format!("{file} sudah rapi\n"));
    }
    fs::write(file, formatted)
        .map_err(|e| Failure::Usage(format!("Tidak bisa menulis {file}: {e}.")))?;
    print(&format!("{file} dirapikan\n"))
}
