//! Guesses what the author meant by an unknown word.

use crate::runtime::BUILTINS;
use crate::syntax::KEYWORDS;

/// Words from other languages, plus early names that were replaced after review.
const EQUIVALENTS: &[(&str, &str)] = &[
    ("manang", "sanga"),
    ("atau", "sanga"),
    ("or", "sanga"),
    ("dan", "dohot"),
    ("and", "dohot"),
    ("teks", "tulisan"),
    ("surat", "tulisan"),
    ("str", "tulisan"),
    ("string", "tulisan"),
    ("panjang", "bahat"),
    ("ginjang", "bahat"),
    ("banyak", "bahat"),
    ("len", "bahat"),
    ("length", "bahat"),
    ("tambah", "tamba"),
    ("push", "tamba"),
    ("append", "tamba"),
    ("count", "bahat"),
    ("hitung", "etong"),
    ("fpb", "gcd"),
    ("kpk", "lcm"),
    ("permutasi", "permutations"),
    ("bigint", "big"),
    ("urutkan", "susun"),
    ("urut", "susun"),
    ("sort", "susun"),
    ("sorted", "susun"),
    ("kecil", "menek"),
    ("terkecil", "menek"),
    ("min", "menek"),
    ("besar", "godang"),
    ("terbesar", "godang"),
    ("max", "godang"),
    ("pisah", "sarak"),
    ("pecah", "sarak"),
    ("split", "sarak"),
    ("satukan", "padomu"),
    ("gabung", "padomu"),
    ("join", "padomu"),
    ("int", "angko"),
    ("angka", "angko"),
    ("float", "angko"),
    ("random", "parbaeni"),
    ("acak", "parbaeni"),
    ("buat", "baen"),
    ("bahen", "baen"),
    ("let", "baen"),
    ("var", "baen"),
    ("const", "totop"),
    ("constexpr", "totop"),
    ("final", "totop"),
    ("tetap", "totop"),
    ("konstanta", "totop"),
    ("print", "tuliskon"),
    ("suratkon", "tuliskon"),
    ("cetak", "tuliskon"),
    ("tampilkan", "tuliskon"),
    ("tulis", "tuliskon"),
    ("input", "sapai"),
    ("tanya", "sapai"),
    ("jika", "anggo"),
    ("kalau", "anggo"),
    ("if", "anggo"),
    ("else", "anggo inda"),
    ("lainnya", "anggo inda"),
    ("selama", "salolot"),
    ("while", "salolot"),
    ("setiap", "satiop"),
    ("tiap", "satiop"),
    ("tiop", "satiop"),
    ("ganop", "satiop"),
    ("untuk", "satiop"),
    ("for", "satiop"),
    ("foreach", "satiop"),
    ("berhenti", "saima"),
    ("antak", "saima"),
    ("break", "saima"),
    ("terus", "patorus"),
    ("lanjut", "patorus"),
    ("continue", "patorus"),
    ("do", "ulaki"),
    ("repeat", "ulaki"),
    ("ulangi", "ulaki"),
    ("ulang", "ulaki"),
    ("switch", "ligi"),
    ("match", "ligi"),
    ("lihat", "ligi"),
    ("case", "cocok"),
    ("when", "cocok"),
    ("default", "anggo inda"),
    ("elif", "anggo inda anggo"),
    ("elseif", "anggo inda anggo"),
    ("fungsi", "karejo"),
    ("function", "karejo"),
    ("def", "karejo"),
    ("kembalikan", "mulak"),
    ("return", "mulak"),
    ("benar", "botul"),
    ("tutu", "botul"),
    ("true", "botul"),
    ("false", "sala"),
    ("salah", "sala"),
    ("gabus", "sala"),
    ("end", "sidung"),
    ("struct", "bontuk"),
    ("class", "bontuk"),
    ("type", "bontuk"),
    ("try", "cubo"),
    ("coba", "cubo"),
    ("catch", "anggo sala e"),
    ("except", "anggo sala e"),
    ("rescue", "anggo sala e"),
    ("import", "pake"),
    ("include", "pake"),
    ("require", "pake"),
    ("impor", "pake"),
    ("pakai", "pake"),
    ("null", "kosong"),
    ("none", "kosong"),
    ("nil", "kosong"),
    ("undefined", "kosong"),
    ("lambda", "karejo"),
    ("fn", "karejo"),
    ("func", "karejo"),
    ("pop", "buat"),
    ("ambil", "buat"),
    ("delete", "apus"),
    ("remove", "apus"),
    ("erase", "apus"),
    ("hapus", "apus"),
    ("del", "apus"),
    ("contains", "adong"),
    ("includes", "adong"),
    ("has", "adong"),
    ("ada", "adong"),
    ("in", "adong"),
    ("get", "isi"),
    ("find", "jalaki"),
    ("indexof", "jalaki"),
    ("cari", "jalaki"),
    ("index", "jalaki"),
    ("filter", "pili"),
    ("saring", "pili"),
    ("pilih", "pili"),
    ("replace", "gonti"),
    ("ganti", "gonti"),
    ("sum", "etong"),
    ("jumlah", "etong"),
    ("jumlahkan", "etong"),
    ("lower_bound", "itoru"),
    ("bisect", "itoru"),
    ("upper_bound", "iginjang"),
    ("typeof", "jenis"),
    ("tipe", "jenis"),
    ("raise", "tolak"),
    ("throw", "tolak"),
    ("error", "tolak"),
    ("panic", "tolak"),
    ("lempar", "tolak"),
    ("read", "baca"),
    ("readfile", "baca"),
    ("open", "baca"),
    ("write", "simpan"),
    ("writefile", "simpan"),
    ("now", "sannari"),
    ("time", "sannari"),
    ("waktu", "sannari"),
    ("sekarang", "sannari"),
    ("range", "0..n"),
    ("dict", "map"),
    ("dictionary", "map"),
    ("hashmap", "map"),
    ("object", "map"),
    ("hashset", "lugut"),
    ("himpunan", "lugut"),
    ("stack", "list"),
    ("queue", "list"),
    ("deque", "list"),
    ("vector", "list"),
    ("array", "list"),
    ("priority_queue", "heap"),
    ("heapq", "heap"),
    ("clone", "tiru"),
    ("salin", "tiru"),
    ("reversed", "balik"),
    ("toupper", "upper"),
    ("uppercase", "upper"),
    ("tolower", "lower"),
    ("lowercase", "lower"),
    ("strip", "trim"),
    ("tanggal", "ari"),
    ("akar", "sqrt"),
    ("bulatkan", "hibul"),
    ("copy", "tiru"),
    ("reverse", "balik"),
    ("date", "ari"),
    ("round", "hibul"),
    ("set", "lugut"),
    ("argv", "args"),
];

fn equivalent(word: &str) -> Option<&'static str> {
    let lower = word.to_lowercase();
    EQUIVALENTS
        .iter()
        .find(|(foreign, _)| *foreign == lower)
        .map(|(_, m)| *m)
}

/// The keyword probably meant, whether foreign or misspelled.
pub fn keyword(word: &str) -> Option<&'static str> {
    equivalent(word).or_else(|| closest(word, KEYWORDS.iter().map(|(k, _)| *k)))
}

/// Hint for an undefined name (MDL002).
pub fn for_name<'a>(name: &str, declared: impl Iterator<Item = &'a str> + Clone) -> String {
    if declared.clone().any(|d| d == name) {
        return format!(
            "{name} dibuat di blok lain atau di baris setelah ini. Buat dulu di luar blok."
        );
    }
    let guess = equivalent(name).or_else(|| {
        let builtins = BUILTINS.iter().map(|(n, ..)| *n);
        let keywords = KEYWORDS.iter().map(|(k, _)| *k);
        closest(name, builtins.chain(keywords))
    });
    match closest(name, declared).or(guess) {
        Some(g) => format!("Mungkin maksudnya {g}?"),
        None => format!("Buat dulu sebelum dipakai: baen {name} = ..."),
    }
}

fn closest<'a>(word: &str, candidates: impl Iterator<Item = &'a str>) -> Option<&'a str> {
    let len = word.chars().count();
    let limit = match len {
        0..=2 => return None,
        3..=5 => 1,
        _ => 2,
    };
    candidates
        .filter(|c| *c != word)
        .map(|c| (distance(word, c), c))
        .filter(|(j, _)| *j <= limit)
        .min_by_key(|(j, _)| *j)
        .map(|(_, c)| c)
}

/// Edit distance in which swapping two adjacent letters counts as one step.
fn distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.to_lowercase().chars().collect();
    let b: Vec<char> = b.to_lowercase().chars().collect();
    if a.len().abs_diff(b.len()) > 2 {
        return usize::MAX;
    }
    let mut t = vec![vec![0usize; b.len() + 1]; a.len() + 1];
    for i in 0..=a.len() {
        for j in 0..=b.len() {
            t[i][j] = if i == 0 || j == 0 {
                i + j
            } else {
                let substitute = t[i - 1][j - 1] + usize::from(a[i - 1] != b[j - 1]);
                let mut n = substitute.min(t[i - 1][j] + 1).min(t[i][j - 1] + 1);
                if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                    n = n.min(t[i - 2][j - 2] + 1);
                }
                n
            };
        }
    }
    t[a.len()][b.len()]
}
