//! Bilingual errors: a Mandailing sentence, its Indonesian meaning, and a hint.

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorCode {
    Syntax = 1,
    Name = 2,
    Type = 3,
    DivisionByZero = 4,
    Arity = 5,
    Index = 6,
    Limit = 7,
    Input = 8,
}

impl fmt::Display for ErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "MDL{:03}", *self as u8)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Error {
    pub code: ErrorCode,
    /// 1-based; 0 until the caller attaches a line with [`Error::at`].
    pub line: u32,
    pub message: String,
    pub meaning: String,
    pub hint: String,
    /// The program is merely cut short, so a REPL should ask for more input.
    pub incomplete: bool,
}

impl Error {
    pub fn new(
        code: ErrorCode,
        message: impl Into<String>,
        meaning: impl Into<String>,
        hint: impl Into<String>,
    ) -> Self {
        Error {
            code,
            line: 0,
            message: message.into(),
            meaning: meaning.into(),
            hint: hint.into(),
            incomplete: false,
        }
    }

    pub fn at(mut self, line: u32) -> Self {
        self.line = line;
        self
    }

    pub fn incomplete(mut self) -> Self {
        self.incomplete = true;
        self
    }

    pub fn syntax(meaning: impl Into<String>, hint: impl Into<String>) -> Self {
        Self::new(
            ErrorCode::Syntax,
            "inda mangarti au tulisan on",
            meaning,
            hint,
        )
    }

    pub fn undefined_name(name: &str, hint: impl Into<String>) -> Self {
        Self::new(
            ErrorCode::Name,
            format!("inda adong goar \"{name}\""),
            format!("nama \"{name}\" belum dibuat"),
            hint,
        )
    }

    pub fn type_mismatch(meaning: impl Into<String>, hint: impl Into<String>) -> Self {
        Self::new(ErrorCode::Type, "inda sarupo jenis na", meaning, hint)
    }

    pub fn division_by_zero() -> Self {
        Self::new(
            ErrorCode::DivisionByZero,
            "inda bisa mambagi tu nol",
            "angka tidak bisa dibagi nol",
            "Periksa pembaginya dengan anggo sebelum membagi.",
        )
    }

    pub fn arity(name: &str, expected: usize, given: usize) -> Self {
        Self::new(
            ErrorCode::Arity,
            "inda sarupo etongan ni isi na",
            format!("{name} memerlukan {expected} isian, tetapi diberi {given}"),
            format!("Isi tanda kurung {name}(...) dengan {expected} nilai."),
        )
    }

    pub fn index_out_of_range(index: &str, len: usize) -> Self {
        let hint = if len == 0 {
            "Daftarnya masih kosong; isi dulu dengan tamba(daftar, nilai).".to_string()
        } else {
            format!(
                "Indeks mulai dari 0, jadi yang tersedia 0 sampai {}.",
                len - 1
            )
        };
        Self::new(
            ErrorCode::Index,
            format!("inda adong isi i indeks {index}"),
            format!("daftar berisi {len} nilai, tidak ada indeks {index}"),
            hint,
        )
    }

    pub fn limit(meaning: impl Into<String>, hint: impl Into<String>) -> Self {
        Self::new(ErrorCode::Limit, "madung malewati batas", meaning, hint)
    }

    pub fn call_depth(function: &str) -> Self {
        Self::limit(
            format!("{function}(...) memanggil bertingkat lebih dari 1.000 kali"),
            format!("Pastikan {function} punya syarat untuk berhenti memanggil dirinya."),
        )
    }

    pub fn time_limit(seconds: u32) -> Self {
        Self::limit(
            format!("program berjalan lebih dari {seconds} detik"),
            "Periksa salolot: pastikan syaratnya suatu saat menjadi sala.",
        )
    }

    pub fn not_a_number(text: &str) -> Self {
        Self::new(
            ErrorCode::Input,
            format!("inda bisa manjadi angko: \"{text}\""),
            format!("\"{text}\" tidak bisa diubah ke angka"),
            "Tulis angka saja, misalnya 12 atau 3.5.",
        )
    }

    pub fn input_exhausted() -> Self {
        Self::new(
            ErrorCode::Input,
            "inda adong isi na",
            "sapai menunggu jawaban, tetapi masukan sudah habis",
            "Jalankan program lagi dan ketik jawabannya.",
        )
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Sala [{}] baris {}: {}\n  Artinya: {}.\n  Saran: {}",
            self.code, self.line, self.message, self.meaning, self.hint
        )
    }
}

impl std::error::Error for Error {}
