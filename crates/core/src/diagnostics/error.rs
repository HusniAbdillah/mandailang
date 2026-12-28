//! Bilingual errors: a Mandailing sentence, its Indonesian meaning, and a hint.

use std::fmt;
use std::io::{self, ErrorKind};
use std::rc::Rc;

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
    /// Raised by the program itself with `tolak`.
    Refused = 9,
    File = 10,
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
    /// The used file that the line belongs to, unless it is the main program.
    pub file: Option<Rc<str>>,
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
            file: None,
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

    /// `most` is `usize::MAX` if there is no limit.
    pub fn arity(name: &str, fewest: usize, most: usize, given: usize) -> Self {
        let expected = match most {
            usize::MAX => format!("paling sedikit {fewest}"),
            _ if fewest == most => fewest.to_string(),
            _ if fewest + 1 == most => format!("{fewest} atau {most}"),
            _ => format!("{fewest} sampai {most}"),
        };
        Self::new(
            ErrorCode::Arity,
            "inda sarupo etongan ni isi na",
            format!("{name} memerlukan {expected} argumen, tetapi diberi {given}"),
            format!("Isi tanda kurung {name}(...) dengan {expected} nilai."),
        )
    }

    /// `baen a, b = list` with a list of another length.
    pub fn unpack(names: usize, items: usize) -> Self {
        Self::new(
            ErrorCode::Arity,
            "inda sarupo etongan ni isi na",
            format!("ada {names} nama, tetapi listnya berisi {items} nilai"),
            "Samakan banyaknya nama dengan banyaknya isi list.",
        )
    }

    /// `kind` is "list" or "teks".
    pub fn index_out_of_range(kind: &str, index: i64, len: usize) -> Self {
        let hint = match (len, kind) {
            (0, "list") => "Listnya masih kosong. Isi dulu dengan tamba(list, nilai).".into(),
            (0, _) => "Teksnya kosong. Periksa dulu dengan bahat(...).".into(),
            _ => format!(
                "Indeks mulai dari 0, jadi yang tersedia 0 sampai {}.",
                len - 1
            ),
        };
        Self::new(
            ErrorCode::Index,
            format!("inda adong isi i indeks {index}"),
            format!(
                "{kind} berisi {len} {}, tidak ada indeks {index}",
                unit(kind)
            ),
            hint,
        )
    }

    /// `map[key]` where there is no such key.
    pub fn missing_key(key: impl fmt::Display) -> Self {
        Self::new(
            ErrorCode::Index,
            format!("inda adong isi i indeks {key}"),
            format!("map ini tidak punya kunci {key}"),
            "Periksa dulu dengan adong(map, kunci), atau pakai isi(map, kunci, nilai_lain).",
        )
    }

    /// `range` is the slice as the program states it, such as `2..9`.
    pub fn slice_out_of_range(kind: &str, range: &str, backwards: bool, len: usize) -> Self {
        let hint = if backwards {
            "Batas awalnya harus lebih kecil dari batas akhirnya.".to_string()
        } else {
            format!("Potongan yang terpanjang adalah [0..{len}], tanpa batas akhirnya.")
        };
        Self::new(
            ErrorCode::Index,
            format!("inda adong isi i indeks {range}"),
            format!(
                "{kind} berisi {len} {}, jadi potongan {range} tidak ada",
                unit(kind)
            ),
            hint,
        )
    }

    /// `function` needs at least one item to choose from.
    pub fn empty_list(function: &str) -> Self {
        Self::new(
            ErrorCode::Index,
            "inda adong isi na",
            format!("list untuk {function}(...) masih kosong"),
            "Periksa dulu dengan bahat(list) > 0.",
        )
    }

    pub fn refused(message: &str) -> Self {
        Self::new(
            ErrorCode::Refused,
            message,
            "program ini sendiri yang berhenti dengan tolak(...)",
            "Baca pesannya, atau tangani dengan cubo.",
        )
    }

    pub fn file(path: &str, error: &io::Error) -> Self {
        let reason = match error.kind() {
            ErrorKind::NotFound => "file atau foldernya tidak ditemukan".into(),
            ErrorKind::PermissionDenied => "tidak ada izin membukanya".into(),
            ErrorKind::InvalidData => "isinya bukan teks UTF-8".into(),
            _ => error.to_string(),
        };
        Self::new(
            ErrorCode::File,
            format!("inda bisa mambuka \"{path}\""),
            format!("file \"{path}\" tidak bisa dipakai: {reason}"),
            "Periksa nama file dan foldernya.",
        )
    }

    /// Something this platform does not offer.
    pub fn unavailable(meaning: &str) -> Self {
        Self::new(
            ErrorCode::File,
            "inda bisa di son",
            meaning,
            "Pasang mdl di komputermu, lalu jalankan programnya di sana.",
        )
    }

    /// A built-in function that `mdl cpp` cannot export.
    pub fn not_in_cpp(function: &str) -> Self {
        Self::new(
            ErrorCode::File,
            "inda bisa di son",
            format!("{function}(...) tidak tersedia di C++"),
            "Jalankan program ini dengan mdl, atau tulis tanpa fungsi itu.",
        )
    }

    pub fn not_json(found: String) -> Self {
        Self::new(
            ErrorCode::Input,
            "inda sarupo jenis na",
            format!("teks ini bukan JSON yang benar: {found}"),
            "Periksa tanda kutip, koma, dan kurungnya.",
        )
    }

    pub fn limit(meaning: impl Into<String>, hint: impl Into<String>) -> Self {
        Self::new(ErrorCode::Limit, "madung malewati batas", meaning, hint)
    }

    pub fn number_too_large() -> Self {
        Self::limit(
            "hasil hitungannya terlalu besar",
            format!(
                "Bilangan bulat paling besar adalah {}. Untuk sisa bagi, pakai % setelah tiap perkalian. Untuk yang lebih besar, pakai big(...).",
                i64::MAX
            ),
        )
    }

    pub fn big_too_long() -> Self {
        Self::limit(
            "bilangannya lebih dari 100.000 angka",
            "Untuk sisa bagi, pakai % setelah tiap perkalian.",
        )
    }

    pub fn text_too_long() -> Self {
        Self::limit(
            "teksnya terlalu panjang",
            "Periksa perulangan yang terus menyambung teks.",
        )
    }

    pub fn list_too_long() -> Self {
        Self::limit(
            "isi listnya terlalu banyak",
            "Periksa perulangan yang terus menambah isi list.",
        )
    }

    pub fn call_depth(function: &str) -> Self {
        Self::limit(
            format!("{function}(...) memanggil bertingkat lebih dari 100.000 kali"),
            format!("Pastikan {function} punya syarat untuk berhenti memanggil dirinya."),
        )
    }

    pub fn time_limit(seconds: u32) -> Self {
        Self::limit(
            format!("program berjalan lebih dari {seconds} detik"),
            "Periksa perulangan: pastikan salolot suatu saat selesai.",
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

    pub fn not_a_whole_number(text: &str) -> Self {
        Self::new(
            ErrorCode::Input,
            format!("inda bisa manjadi big: \"{text}\""),
            format!("\"{text}\" bukan bilangan bulat"),
            "Tulis angka 0 sampai 9 saja, boleh diawali tanda minus.",
        )
    }

    pub fn input_exhausted() -> Self {
        Self::new(
            ErrorCode::Input,
            "inda adong isi na",
            "sapai menunggu jawaban, tetapi input sudah habis",
            "Jalankan program lagi dan ketik jawabannya.",
        )
    }
}

/// What a list or a text consists of.
fn unit(kind: &str) -> &'static str {
    if kind == "teks" { "huruf" } else { "nilai" }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Sala [{}] ", self.code)?;
        if let Some(file) = &self.file {
            write!(f, "{file} ")?;
        }
        write!(
            f,
            "baris {}: {}\n  Artinya: {}.\n  Saran: {}",
            self.line, self.message, self.meaning, self.hint
        )
    }
}

impl std::error::Error for Error {}
