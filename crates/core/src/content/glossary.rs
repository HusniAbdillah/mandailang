#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Keyword,
    Builtin,
}

pub struct Entry {
    pub word: &'static str,
    pub kind: Kind,
    /// Shown under the word in the playground.
    pub indonesian: &'static str,
    /// Meaning of the word in everyday Mandailing.
    pub literal: &'static str,
    /// What it does in a program.
    pub usage: &'static str,
    pub example: &'static str,
    pub source: &'static str,
}

const fn keyword(
    word: &'static str,
    indonesian: &'static str,
    literal: &'static str,
    usage: &'static str,
    example: &'static str,
    source: &'static str,
) -> Entry {
    Entry {
        word,
        kind: Kind::Keyword,
        indonesian,
        literal,
        usage,
        example,
        source,
    }
}

const fn builtin(
    word: &'static str,
    indonesian: &'static str,
    literal: &'static str,
    usage: &'static str,
    example: &'static str,
    source: &'static str,
) -> Entry {
    Entry {
        word,
        kind: Kind::Builtin,
        indonesian,
        literal,
        usage,
        example,
        source,
    }
}

#[rustfmt::skip]
pub const GLOSSARY: [Entry; 18] = [
    keyword("baen", "buat", "buat", "Membuat variabel.", "baen umur = 12", "Kamus BRIN, hlm. 57"),
    keyword("suratkon", "tampilkan", "tuliskan", "Menampilkan nilai di layar.", "suratkon \"Horas\"", "Kamus Angkola Mandailing 2016, hlm. 215"),
    keyword("sapai", "tanyakan", "tanyakan", "Meminta jawaban dari pengguna.", "baen nama = sapai \"Ise goarmu? \"", "Kamus Angkola Mandailing 2016, hlm. 234"),
    keyword("anggo", "jika", "kalau", "Menjalankan blok jika syaratnya benar.", "anggo umur > 17", "Kamus Angkola Mandailing 2016, hlm. 30"),
    keyword("anggo inda", "jika tidak", "kalau tidak", "Menjalankan blok jika syarat anggo salah.", "anggo inda", "Kamus BRIN, hlm. 130 dan 279"),
    keyword("salolot", "selama", "selama", "Mengulang blok selama syaratnya benar.", "salolot i <= 9", "Kamus Angkola Mandailing 2016, hlm. 152"),
    keyword("karejo", "fungsi", "kerja", "Membuat fungsi.", "karejo dua_kali(n)", "Kamus BRIN, hlm. 140"),
    keyword("mulak", "kembalikan", "pulang, kembali", "Mengembalikan nilai dari fungsi.", "mulak n * 2", "Kamus BRIN, hlm. 138"),
    keyword("tutu", "benar", "betul, benar", "Nilai benar.", "baen siap = tutu", "Kamus Angkola Mandailing 2016, hlm. 237"),
    keyword("gabus", "salah", "bohong", "Nilai salah, lawan tutu.", "baen selesai = gabus", "Kamus Angkola Mandailing 2016, hlm. 101"),
    keyword("dohot", "dan", "dan, dengan", "Benar jika kedua sisinya benar.", "x > 0 dohot x < 10", "Kamus BRIN, hlm. 77"),
    keyword("sanga", "atau", "atau", "Benar jika salah satu sisinya benar.", "x == 1 sanga x == 2", "Kamus Angkola Mandailing 2016, hlm. 69"),
    keyword("sidung", "selesai", "selesai", "Menutup blok.", "sidung", "Kamus Angkola Mandailing 2016, hlm. 203"),
    builtin("surat", "teks", "tulisan", "Mengubah nilai menjadi teks.", "\"umur \" + surat(12)", "Kamus Angkola Mandailing 2016, hlm. 215"),
    builtin("angka", "angka", "angka", "Mengubah teks menjadi angka.", "angka(\"12\") + 1", "Kamus Angkola Mandailing 2016, hlm. 31"),
    builtin("acak", "acak", "belum diverifikasi", "Bilangan bulat acak dari a sampai b.", "acak(1, 6)", "belum ditemukan di kamus"),
    builtin("ginjang", "panjang", "panjang", "Panjang teks atau banyaknya isi daftar.", "ginjang(\"horas\")", "Kamus Angkola Mandailing 2016, hlm. 107"),
    builtin("tamba", "tambah", "tambah", "Menambah isi di akhir daftar.", "tamba(d, 4)", "Kamus Angkola Mandailing 2016, hlm. 221"),
];
