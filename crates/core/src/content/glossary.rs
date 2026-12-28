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
    /// `None` for terms that programmers everywhere use, such as `sqrt`.
    pub source: Option<&'static str>,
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
        source: Some(source),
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
        source: Some(source),
    }
}

const fn common(
    word: &'static str,
    indonesian: &'static str,
    literal: &'static str,
    usage: &'static str,
    example: &'static str,
) -> Entry {
    Entry {
        word,
        kind: Kind::Builtin,
        indonesian,
        literal,
        usage,
        example,
        source: None,
    }
}

#[rustfmt::skip]
pub const GLOSSARY: [Entry; 83] = [
    keyword("baen", "buat", "buat", "Membuat variabel.", "baen umur = 12", "Kamus BRIN, hlm. 57"),
    keyword("totop", "tetap", "tetap", "Membuat nilai yang tidak bisa diganti.", "totop PI = 3.14", "Kamus BRIN, hlm. 202"),
    keyword("tuliskon", "tampilkan", "tuliskan", "Menampilkan nilai di layar. Koma di akhir membuat tampilan berikutnya tetap di baris yang sama.", "tuliskon \"Horas\"", "Wikipedia bahasa Mandailing"),
    keyword("sapai", "tanyakan", "tanyakan", "Meminta jawaban dari pengguna.", "baen nama = sapai \"Ise goarmu? \"", "Kamus Angkola Mandailing 2016, hlm. 234"),
    keyword("anggo", "jika", "kalau", "Menjalankan blok jika syaratnya benar.", "anggo umur > 17", "Kamus Angkola Mandailing 2016, hlm. 30"),
    keyword("anggo inda", "jika tidak", "kalau tidak", "Menjalankan blok jika syarat anggo salah.", "anggo inda", "Kamus BRIN, hlm. 130 dan 279"),
    keyword("ligi", "lihat", "lihat", "Memilih blok menurut suatu nilai.", "ligi hari", "Kamus Angkola Mandailing 2016, hlm. 151"),
    keyword("cocok", "cocok", "cocok", "Blok yang dijalankan ligi jika nilainya sama atau ada di rentangnya.", "cocok 6, 7", "Kamus BRIN, hlm. 70"),
    keyword("salolot", "selama", "selama", "Mengulang blok selama syaratnya benar.", "salolot i <= 9", "Kamus Angkola Mandailing 2016, hlm. 152"),
    keyword("ulaki", "ulangi", "ulangi", "Menjalankan blok sekali, lalu mengulangnya selama syarat di akhirnya benar.", "ulaki", "Kamus BRIN, hlm. 290"),
    keyword("satiop", "setiap", "setiap", "Mengulang blok untuk tiap isi list, huruf, atau angka dalam rentang.", "satiop i : 1..=9", "Kamus BRIN, hlm. 258"),
    keyword("saima", "berhenti", "sudah cukup", "Keluar dari perulangan.", "saima", "Kamus BRIN, hlm. 71"),
    keyword("patorus", "lanjut", "teruskan", "Langsung ke putaran berikutnya.", "patorus", "Kamus Angkola Mandailing 2016, hlm. 52"),
    keyword("karejo", "fungsi", "kerja", "Membuat fungsi.", "karejo dua_kali(n)", "Kamus BRIN, hlm. 140"),
    keyword("mulak", "kembalikan", "pulang, kembali", "Mengembalikan nilai dari fungsi.", "mulak n * 2", "Kamus BRIN, hlm. 138"),
    keyword("bontuk", "bentuk", "bentuk", "Membuat jenis nilai baru yang isinya punya nama.", "bontuk Titik(x, y)", "Kamus Angkola Mandailing 2016, hlm. 69"),
    keyword("cubo", "coba", "coba", "Menjalankan blok, lalu menangani error-nya di anggo sala.", "cubo", "Kamus Angkola Mandailing 2016, hlm. 84"),
    keyword("pake", "pakai", "pakai", "Memakai fungsi dari file lain.", "pake \"bantu.mdlg\"", "Kamus Angkola Mandailing 2016, hlm. 175"),
    keyword("botul", "benar", "betul, benar", "Nilai benar.", "baen siap = botul", "Kamus Angkola Mandailing 2016, hlm. 72"),
    keyword("sala", "salah", "salah", "Nilai salah, lawan botul.", "baen selesai = sala", "Kamus Angkola Mandailing 2016, hlm. 34"),
    keyword("kosong", "kosong", "kosong", "Nilai yang berarti tidak ada isinya.", "baen hasil = kosong", "Kamus BRIN, hlm. 142"),
    keyword("dohot", "dan", "dan, dengan", "Benar jika kedua sisinya benar.", "x > 0 dohot x < 10", "Kamus BRIN, hlm. 77"),
    keyword("sanga", "atau", "atau", "Benar jika salah satu sisinya benar.", "x == 1 sanga x == 2", "Kamus Angkola Mandailing 2016, hlm. 69"),
    keyword("sidung", "selesai", "selesai", "Menutup blok.", "sidung", "Kamus Angkola Mandailing 2016, hlm. 203"),
    builtin("tulisan", "teks", "tulisan", "Mengubah nilai menjadi teks, juga dengan banyaknya angka di belakang koma.", "tulisan(3.14159, 2)", "Kamus Angkola Mandailing 2016, hlm. 233"),
    builtin("angko", "angka", "angka", "Mengubah teks menjadi angka, juga untuk seluruh isi list.", "angko(\"12\") + 1", "Wikipedia bahasa Mandailing"),
    builtin("jenis", "jenis", "jenis", "Nama jenis suatu nilai.", "jenis([1, 2])", "Wikipedia bahasa Mandailing"),
    builtin("bahat", "banyaknya", "banyak", "Banyaknya huruf dalam teks atau isi list, map, dan lugut. Dengan nilai kedua: berapa kali nilai itu ada.", "bahat(\"horas\")", "Kamus Angkola Mandailing 2016, hlm. 46"),
    builtin("tamba", "tambah", "tambah", "Menambah isi list, lugut, atau heap.", "tamba(d, 4)", "Kamus Angkola Mandailing 2016, hlm. 221"),
    builtin("buat", "ambil", "ambil", "Mengeluarkan isi terakhir list, isi di suatu indeks, atau yang terkecil dari heap.", "buat(d)", "Kamus Angkola Mandailing 2016, hlm. 73"),
    builtin("apus", "hapus", "hapus", "Menghapus isi lugut atau kunci map.", "apus(m, \"aek\")", "Kamus Angkola Mandailing 2016, hlm. 36"),
    builtin("adong", "ada", "ada", "Benar jika isinya ada.", "adong(m, \"aek\")", "Kamus Angkola Mandailing 2016, hlm. 7"),
    builtin("isi", "isi", "isi", "Isi list atau map, atau nilai cadangan jika tidak ada.", "isi(m, \"aek\", 0)", "Kamus Angkola Mandailing 2016, hlm. 129"),
    builtin("jalaki", "cari", "cari", "Indeks pertama suatu isi, atau -1 jika tidak ada.", "jalaki(d, 4)", "Kamus Angkola Mandailing 2016, hlm. 132"),
    builtin("susun", "urutkan", "susun, atur", "Mengurutkan isi list dari yang terkecil, atau menurut hasil suatu fungsi.", "susun(d, karejo(x): -x)", "Kamus Angkola Mandailing 2016, hlm. 216"),
    builtin("gonti", "ganti", "ganti", "Mengganti bagian teks, atau tiap isi list dengan hasil suatu fungsi.", "gonti(\"a-b\", \"-\", \" \")", "Kamus Angkola Mandailing 2016, hlm. 110"),
    builtin("pili", "pilih", "pilih", "Memilih isi yang memenuhi syarat.", "pili(d, karejo(x): x > 3)", "Kamus Angkola Mandailing 2016, hlm. 179"),
    builtin("menek", "terkecil", "kecil", "Nilai terkecil dari list atau dari beberapa nilai.", "menek(3, 5)", "Kamus BRIN, hlm. 135"),
    builtin("godang", "terbesar", "besar", "Nilai terbesar dari list atau dari beberapa nilai.", "godang(3, 5)", "Kamus BRIN, hlm. 52"),
    builtin("itoru", "di bawah", "di bawah", "Isi terbesar yang tidak lebih dari suatu nilai. Di list yang urut, hasilnya indeks.", "itoru(s, 7)", "Kamus BRIN, hlm. 44"),
    builtin("iginjang", "di atas", "di atas", "Isi terkecil yang tidak kurang dari suatu nilai. Di list yang urut, hasilnya indeks.", "iginjang(s, 7)", "Kamus BRIN, hlm. 36"),
    builtin("lugut", "himpunan", "kumpul, himpun", "Himpunan baru: tiap isi hanya sekali, selalu urut.", "lugut([3, 5, 3])", "Kamus Angkola Mandailing 2016, hlm. 153"),
    builtin("tiru", "salin", "tiru, contoh", "Salinan yang bisa diubah tanpa mengubah aslinya.", "tiru(d)", "Kamus Angkola Mandailing 2016, hlm. 229"),
    builtin("balik", "balik", "balik", "Teks atau list dengan urutan terbalik.", "balik(\"aek\")", "Kamus Angkola Mandailing 2016, hlm. 48"),
    builtin("etong", "jumlahkan", "hitung", "Jumlah seluruh isi.", "etong([3, 5])", "Kamus Angkola Mandailing 2016, hlm. 100"),
    builtin("hibul", "bulatkan", "bulat", "Membulatkan ke bilangan bulat terdekat.", "hibul(2.6)", "Kamus Angkola Mandailing 2016, hlm. 118"),
    builtin("sarak", "pisahkan", "pisah", "Memecah teks menjadi list, di tiap spasi atau di tanda pemisahnya.", "sarak(\"3 5\")", "Kamus Angkola Mandailing 2016, hlm. 197"),
    builtin("padomu", "satukan", "satukan", "Menyambung isi list menjadi satu teks.", "padomu([3, 5], \" \")", "Kamus Angkola Mandailing 2016, hlm. 95"),
    builtin("parbaeni", "acak", "acak", "Bilangan bulat acak dari a sampai b.", "parbaeni(1, 6)", "Tinjauan pemilik proyek, 2026"),
    builtin("tolak", "tolak", "tolak", "Menghentikan program dengan pesan sendiri, atau melompat ke anggo sala.", "tolak(\"stok habis\")", "Kamus BRIN, hlm. 282"),
    builtin("baca", "baca", "baca", "Membaca seluruh isi file. Hanya di mdl.", "baca(\"data.txt\")", "Kamus BRIN, hlm. 38"),
    builtin("simpan", "simpan", "simpan", "Menyimpan teks ke file. Hanya di mdl.", "simpan(\"hasil.txt\", \"3 5\")", "Kamus BRIN, hlm. 260"),
    builtin("sannari", "sekarang", "sekarang", "Waktu sekarang, dalam detik sejak awal 1970.", "ari(sannari())", "Kamus Angkola Mandailing 2016, hlm. 197"),
    builtin("ari", "tanggal", "hari, tanggal", "Tanggal dan jam dari suatu waktu, menurut UTC.", "ari(0).tahun", "Kamus Angkola Mandailing 2016, hlm. 37"),
    common("big", "bilangan besar", "besar", "Bilangan bulat yang boleh lebih panjang dari 19 angka.", "big(\"123456789012345678901\")"),
    common("list", "list", "daftar", "List baru dari isi teks, lugut, heap, atau kunci map.", "list({3, 5})"),
    common("map", "map", "peta", "Map baru dari list berisi pasangan.", "map([[\"a\", 1]])"),
    common("multiset", "multihimpunan", "himpunan yang boleh berulang", "Seperti lugut, tetapi nilai yang sama tetap dihitung sendiri-sendiri.", "multiset([3, 1, 3])"),
    common("heap", "heap", "tumpukan", "Antrean yang selalu mengeluarkan isi terkecil lebih dulu.", "heap([5, 3])"),
    common("upper", "huruf besar", "atas", "Teks dengan huruf besar.", "upper(\"aek\")"),
    common("lower", "huruf kecil", "bawah", "Teks dengan huruf kecil.", "lower(\"AEK\")"),
    common("trim", "pangkas", "pangkas", "Teks tanpa spasi di kedua ujungnya.", "trim(\"  aek \")"),
    common("ord", "kode huruf", "urutan", "Nomor suatu huruf dalam Unicode.", "ord(\"a\")"),
    common("chr", "huruf", "huruf", "Huruf dengan nomor tertentu dalam Unicode.", "chr(97)"),
    common("abs", "nilai mutlak", "mutlak", "Angka tanpa tanda minusnya.", "abs(-3)"),
    common("sqrt", "akar", "akar kuadrat", "Akar kuadrat.", "sqrt(16)"),
    common("floor", "bulatkan ke bawah", "lantai", "Membulatkan ke bawah.", "floor(2.6)"),
    common("ceil", "bulatkan ke atas", "langit-langit", "Membulatkan ke atas.", "ceil(2.1)"),
    common("sin", "sinus", "sinus", "Sinus sudut dalam radian.", "sin(0)"),
    common("cos", "kosinus", "kosinus", "Kosinus sudut dalam radian.", "cos(0)"),
    common("tan", "tangen", "tangen", "Tangen sudut dalam radian.", "tan(0)"),
    common("asin", "arkus sinus", "arkus sinus", "Sudut dalam radian dengan sinus tertentu.", "asin(1)"),
    common("acos", "arkus kosinus", "arkus kosinus", "Sudut dalam radian dengan kosinus tertentu.", "acos(1)"),
    common("atan2", "sudut", "arkus tangen", "Sudut titik (x, y) dalam radian, ditulis y lebih dulu.", "atan2(1, 1)"),
    common("log", "logaritma", "logaritma", "Logaritma natural.", "log(10)"),
    common("exp", "eksponensial", "eksponensial", "Bilangan e dipangkatkan.", "exp(1)"),
    common("gcd", "FPB", "faktor persekutuan terbesar", "Pembagi terbesar dari beberapa bilangan bulat atau isi list.", "gcd(12, 18)"),
    common("lcm", "KPK", "kelipatan persekutuan terkecil", "Kelipatan terkecil dari beberapa bilangan bulat atau isi list.", "lcm(4, 6)"),
    common("next_permutation", "urutan berikutnya", "permutasi berikutnya", "Mengubah list ke urutan berikutnya. Setelah yang terakhir, listnya kembali ke urutan pertama dan hasilnya sala.", "next_permutation(d)"),
    common("permutations", "semua urutan", "permutasi", "List berisi semua urutan yang mungkin.", "permutations([1, 2, 3])"),
    common("json", "ke JSON", "JSON", "Menulis nilai sebagai JSON.", "json({\"a\": 1})"),
    common("parse_json", "dari JSON", "urai JSON", "Membaca nilai dari teks JSON.", "parse_json(\"[1, 2]\")"),
    common("args", "argumen", "argumen", "Kata yang ditulis setelah nama program di mdl.", "args()"),
];
