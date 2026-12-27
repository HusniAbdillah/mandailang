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
pub const GLOSSARY: [Entry; 26] = [
    keyword("baen", "buat", "buat", "Membuat variabel.", "baen umur = 12", "Kamus BRIN, hlm. 57"),
    keyword("tuliskon", "tampilkan", "tuliskan", "Menampilkan nilai di layar.", "tuliskon \"Horas\"", "Wikipedia bahasa Mandailing"),
    keyword("sapai", "tanyakan", "tanyakan", "Meminta jawaban dari pengguna.", "baen nama = sapai \"Ise goarmu? \"", "Kamus Angkola Mandailing 2016, hlm. 234"),
    keyword("anggo", "jika", "kalau", "Menjalankan blok jika syaratnya benar.", "anggo umur > 17", "Kamus Angkola Mandailing 2016, hlm. 30"),
    keyword("anggo inda", "jika tidak", "kalau tidak", "Menjalankan blok jika syarat anggo salah.", "anggo inda", "Kamus BRIN, hlm. 130 dan 279"),
    keyword("salolot", "selama", "selama", "Mengulang blok selama syaratnya benar.", "salolot i <= 9", "Kamus Angkola Mandailing 2016, hlm. 152"),
    keyword("ganop", "setiap", "tiap, setiap", "Mengulang blok untuk tiap isi list, huruf, atau angka dalam rentang.", "ganop i : 1..=9", "Kamus Angkola Mandailing 2016, hlm. 105"),
    keyword("honti", "berhenti", "berhenti", "Keluar dari perulangan.", "honti", "Kamus BRIN, hlm. 111"),
    keyword("torus", "lanjut", "terus", "Langsung ke putaran berikutnya.", "torus", "Kamus BRIN, hlm. 279"),
    keyword("karejo", "fungsi", "kerja", "Membuat fungsi.", "karejo dua_kali(n)", "Kamus BRIN, hlm. 140"),
    keyword("mulak", "kembalikan", "pulang, kembali", "Mengembalikan nilai dari fungsi.", "mulak n * 2", "Kamus BRIN, hlm. 138"),
    keyword("botul", "benar", "betul, benar", "Nilai benar.", "baen siap = botul", "Kamus Angkola Mandailing 2016, hlm. 72"),
    keyword("sala", "salah", "salah", "Nilai salah, lawan botul.", "baen selesai = sala", "Kamus Angkola Mandailing 2016, hlm. 34"),
    keyword("dohot", "dan", "dan, dengan", "Benar jika kedua sisinya benar.", "x > 0 dohot x < 10", "Kamus BRIN, hlm. 77"),
    keyword("sanga", "atau", "atau", "Benar jika salah satu sisinya benar.", "x == 1 sanga x == 2", "Kamus Angkola Mandailing 2016, hlm. 69"),
    keyword("sidung", "selesai", "selesai", "Menutup blok.", "sidung", "Kamus Angkola Mandailing 2016, hlm. 203"),
    builtin("tulisan", "teks", "tulisan", "Mengubah nilai menjadi teks.", "\"umur \" + tulisan(12)", "Kamus Angkola Mandailing 2016, hlm. 233"),
    builtin("angko", "angka", "angka", "Mengubah teks menjadi angka, juga untuk seluruh isi list.", "angko(\"12\") + 1", "Wikipedia bahasa Mandailing"),
    builtin("parbaeni", "acak", "acak", "Bilangan bulat acak dari a sampai b.", "parbaeni(1, 6)", "Tinjauan pemilik proyek, 2026"),
    builtin("bahat", "banyaknya", "banyak", "Banyaknya huruf dalam teks atau isi list.", "bahat(\"horas\")", "Kamus Angkola Mandailing 2016, hlm. 46"),
    builtin("tamba", "tambah", "tambah", "Menambah isi di akhir list.", "tamba(d, 4)", "Kamus Angkola Mandailing 2016, hlm. 221"),
    builtin("susun", "urutkan", "susun, atur", "Mengurutkan isi list dari yang terkecil.", "susun(d)", "Kamus Angkola Mandailing 2016, hlm. 216"),
    builtin("menek", "terkecil", "kecil", "Nilai terkecil dari list atau dari beberapa nilai.", "menek(3, 5)", "Kamus BRIN, hlm. 135"),
    builtin("godang", "terbesar", "besar", "Nilai terbesar dari list atau dari beberapa nilai.", "godang(3, 5)", "Kamus BRIN, hlm. 52"),
    builtin("sarak", "pisahkan", "pisah", "Memecah teks menjadi list, di tiap spasi atau di tanda pemisahnya.", "sarak(\"3 5\")", "Kamus Angkola Mandailing 2016, hlm. 197"),
    builtin("padomu", "satukan", "satukan", "Menyambung isi list menjadi satu teks.", "padomu([3, 5], \" \")", "Kamus Angkola Mandailing 2016, hlm. 95"),
];
