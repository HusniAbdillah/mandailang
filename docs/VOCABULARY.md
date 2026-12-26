# Kosakata MandaiLang

Hasil riset Tahap 0, 26 Desember 2026. Dokumen ini adalah dasar semua kata kunci, fungsi bawaan, pesan error, dan label antarmuka.

> **Status: belum ditinjau penutur asli.** PRD mensyaratkan minimal 3 penutur dan 1 tokoh adat sebelum rilis publik. "Keyakinan tinggi" di bawah berarti *terbukti di sumber tertulis*, bukan *disetujui penutur*.

## Sumber

| Kode | Sumber | Catatan |
|---|---|---|
| **KAM** | *Kamus Angkola Mandailing–Indonesia*, Edisi Kedua, Balai Bahasa Sumatera Utara, 2016. [Repositori Kemendikdasmen](https://repositori.kemendikdasmen.go.id/16142/) (CC BY-NC) | Sumber utama. Memuat dialek Angkola dan Mandailing; entri berlabel `Mdl` khusus Mandailing. Nomor halaman mengikuti halaman tercetak (halaman PDF dikurangi 12). |
| **BRIN** | Kamus delapan bahasa etnis Sumatera Utara, Penerbit BRIN. [PDF](https://penerbit.brin.go.id/press/catalog/download/778/1110/26791?inline=1) | Memisahkan Mandailing (`Mdl`) dari Toba (`Tb`), Pesisir (`Psr`), dan lainnya. Nomor halaman = halaman PDF. |
| **WIKI** | [Wikipedia bahasa Mandailing](https://btm.wikipedia.org), dump Desember 2026, sekitar 1.200 artikel | Dipakai sebagai korpus: angka di tabel adalah jumlah kemunculan kata. Ditulis sukarelawan, sebagian artikel terpengaruh bahasa Indonesia. |
| **USU** | Nasution, Sembiring, Lubis (2018), *Norms and Cultural Value of Poda Na Lima in the Life of Mandailing People*, Universitas Sumatera Utara. [PDF](https://www.scitepress.org/PublishedPapers/2018/100692/100692.pdf) | Poda Na Lima. |
| **UNI** | Everson & Kozok (2008), *Proposal for encoding the Batak script*, [N3320R](https://www.unicode.org/wg2/docs/n3320.pdf), dan [bagan kode U+1BC0](https://www.unicode.org/charts/PDF/U1BC0.pdf) | Aksara, termasuk daftar huruf Mandailing (bagian 7.5). |

Skala keyakinan: **tinggi** = tercatat di kamus dengan arti yang sama; **sedang** = arti dasar tercatat, tetapi pemakaiannya digeser atau hanya ada di korpus; **[belum diverifikasi]** = tidak ditemukan sumbernya.

## Kata kunci

| Konsep | Usulan PRD | Terpilih | Arti | Sumber | Keyakinan |
|---|---|---|---|---|---|
| membuat variabel | baen | `baen` | buat | BRIN 57 (`Mdl baen`); KAM 15 "baen jolo alas ni huda i"; WIKI 221 | tinggi |
| menampilkan | suratkon | `suratkon` | tuliskan | KAM 215 *surat* "tulisan", *manyuratkon* "menuliskan" | tinggi |
| meminta input | sapai | `sapai` | tanyakan | KAM 234 "sapai tu bagian panorangan" = tanyakan ke bagian penerangan; KAM 197 *sapa* `Mdl` "tanya" | tinggi |
| jika | anggo | `anggo` | kalau | KAM 30 *anggo* "kalau"; BRIN 130 (`Mdl pala, anggo`); WIKI 64 | tinggi |
| jika tidak | anggo inda | `anggo inda` | kalau tidak | KAM *inda* "tidak"; BRIN 279 (`Mdl inda`); frasa utuh muncul di WIKI 2 kali | tinggi |
| selama | salolot | `salolot` | selama | KAM 152 *salolot* "selama; segenap waktu; semasa" | tinggi |
| fungsi | karejo | `karejo` | kerja | KAM *karejo* "kerja"; BRIN 140; WIKI 200 | sedang: "kerja" dipakai sebagai "fungsi" |
| kembalikan nilai | mulak | `mulak` | kembali | KAM *mulak* "1 pulang; 2 kembali"; BRIN 138, 220 | tinggi |
| benar | tutu | `tutu` | benar | KAM 237 *tutu* "(sangat) betul; (sangat) benar" | tinggi |
| salah | gabus | `gabus` | bohong | KAM 101 *gabus* "bohong; omong kosong"; BRIN 55 (`Mdl gabus`) | sedang: artinya "bohong", dipakai sebagai lawan *tutu* |
| dan | dohot | `dohot` | dan, dengan | BRIN 77 (`Mdl dohot`); KAM *dohot*; WIKI 3.153 | tinggi |
| atau | manang | **`sanga`** | atau | lihat di bawah | tinggi |
| akhir blok | sidung | `sidung` | selesai | KAM 203 *sidung* "selesai"; WIKI 155 | tinggi |

### Mengapa `manang` diganti `sanga`

PRD meminta agar Mandailing tidak disamakan dengan Batak Toba tanpa bukti. Buktinya justru menunjuk ke arah sebaliknya:

- BRIN 36 mencatat *manang* "atau" untuk **Pesisir, Toba, dan Dairi**, tidak untuk Mandailing.
- KAM tidak punya entri *manang*. WIKI hanya memuatnya 2 kali, salah satunya di artikel tentang Balige (daerah Toba).
- *sanga* berarti "atau" di KAM 69: "painte jolo hiang hodok **sanga** borgo pamatang niba" = "ditunggu kering dulu keringat **atau** dingin badan".
- *sanga* muncul 876 kali di WIKI, misalnya "tabu **sanga** gordang", "pitu **sanga** sambilan anak ni tangga".

Yang perlu ditanyakan ke penutur: BRIN 36 menulis `Mdl pala` untuk "atau", tetapi contoh kalimatnya berarti "kalau malu, kau miskin", jadi entri itu tampaknya keliru. KAM 40 juga mencatat *asa* sebagai "atau".

## Fungsi bawaan

| Konsep | Nama awal PRD | Terpilih | Arti | Sumber | Keyakinan |
|---|---|---|---|---|---|
| ubah ke teks | teks | **`surat`** | tulisan | KAM 215 *surat* "tulisan" | tinggi |
| ubah ke angka | angka | `angka` | angka | KAM 31 *angka* "angka (bilangan)"; WIKI 100 | tinggi |
| bilangan acak | acak | `acak` | acak | tidak ditemukan di KAM, BRIN, atau WIKI | **[belum diverifikasi]** |
| panjang | panjang | **`ginjang`** | panjang | KAM 107 *ginjang* "panjang"; BRIN 202 (`Mdl ginjang`) | tinggi |
| tambah ke daftar | tambah | **`tamba`** | tambah | KAM 221 *tamba* "tambah" | tinggi |

*ginjang* juga berarti "atas, tinggi" (KAM 107); konteks fungsi membuat artinya jelas. Nama lama dari PRD (`manang`, `teks`, `panjang`, `tambah`) tetap dikenali pesan error, yang lalu menyarankan kata baru.

## Pesan error

Setiap kalimat disusun dari kata yang tercatat di sumber, tetapi **susunan kalimatnya buatan pelaksana dan berstatus [belum diverifikasi]**.

| Kode | Kalimat Mandailing | Arti | Dasar kata |
|---|---|---|---|
| (awalan) | Sala | salah | KAM 34 "na sala pangantusan do ho"; BRIN 238 *salah* |
| MDL001 | inda mangarti au surat on | aku tidak mengerti tulisan ini | KAM 39 "inda mangarti au palajaran matematika on" |
| MDL001 | inda adong `sidung` | tidak ada `sidung` | BRIN 30 *adong*; WIKI "inda adong" 68 |
| MDL002 | inda adong goar "x" | tidak ada nama "x" | BRIN 190 (`Mdl gorar, goar`); KAM 92 "ise de goarmu" |
| MDL003 | inda sarupo jenis na | jenisnya tidak sama | BRIN 238 (`Mdl sarupo`); *jenis* WIKI 80 (serapan) |
| MDL004 | inda bisa mambagi tu nol | tidak bisa membagi dengan nol | BRIN 54 *inda bisa*; *mambagi* WIKI 6, *nol* WIKI 4 (serapan) |
| MDL005 | inda sarupo etongan ni isi na | hitungan isinya tidak sama | KAM 100 *etongan* "hitungan"; KAM 129 *isi* |
| MDL006 | inda adong isi i indeks 5 | tidak ada isi di indeks 5 | *indeks* WIKI 32 (serapan) |
| MDL007 | madung malewati batas | sudah melewati batas | KAM *madung* "sudah"; BRIN 122 *malewati*, 43 *batas* |
| MDL008 | inda bisa manjadi angka | tidak bisa menjadi angka | BRIN 54; *manjadi* WIKI 1.398 |
| MDL008 | inda adong isi na | tidak ada isinya (masukan habis) | BRIN 30 *adong*; KAM 129 *isi* |

## Antarmuka web

Label utama memakai bahasa Indonesia agar pemula tidak tersesat; padanan Mandailing tampil sebagai pendamping.

| Indonesia | Mandailing | Sumber | Keyakinan |
|---|---|---|---|
| Jalankan | Dalankon | KAM 87 "mandalankon masin i" = menjalankan mesin; WIKI 1 | sedang |
| Henti | Honti | BRIN 111 (`Mdl honti`) | tinggi |
| Rapikan | Pature | KAM 237 *paturehon* "memperbaiki"; WIKI 74 | sedang |
| Hasil | Hasil | WIKI 92 (serapan) | sedang |
| Contoh | Contoh | WIKI 55 (serapan) | sedang |
| Belajar | Marsiajar | KAM 12 *marsiajar* "belajar"; WIKI 71 | tinggi |
| Arti kata | Arti ni hata | KAM 117 *hata* "kata; bahasa"; *arti* WIKI 38 | sedang |
| Bagikan, Kartu, Aksara | belum ada | tidak dicari paksa | **[belum diverifikasi]** |

## Kosakata contoh program

| Kata | Arti | Sumber |
|---|---|---|
| horas | selamat (salam) | KAM 120 |
| ise goarmu | siapa namamu | KAM 92 "ise de goarmu" |
| sada, dua, tolu, opat, lima | 1–5 | BRIN 242, 82, 280, 86, 160 |
| onom | 6 | KAM 171; BRIN 86 |
| pitu | 7 | KAM 181 |
| salapan | 8 | KAM 40 (BRIN 76: *lapan*) |
| sambilan | 9 | BRIN 249; KAM 109 |
| sapulu | 10 | BRIN 255 "sapuluh"; ejaan KAM 110 "pitu pulu" |
| amang, inang | ayah, ibu | KAM 8, 33 |
| angkang, anggi | kakak, adik | KAM 31, 30 |
| ompung | kakek/nenek | KAM 56, 78 |
| aek, saba, eme | air, sawah, padi | KAM 9, 10, 99 |
| manuk, horbo | ayam, kerbau | KAM 43, 120 |
| bagas, huta, lopo | rumah, kampung, kedai | KAM pendahuluan, 2, 153 |
| arga, hepeng | harga, uang | KAM 37, 117 |
| poken | pasar | KAM "poken on", "parbalanjoan na di poken"; BRIN 203 |
| lasiak | cabai | BRIN 61 (`Mdl lasiak`) |
| bahat | banyak | BRIN 27; KAM 22 "bahat doma aeran ni ..." |

PRD menulis "Ise goarmu? "; bentuk itu dipertahankan. KAM menyisipkan partikel penegas *de* ("ise de goarmu").

## Fakta budaya yang dipakai di produk

| Fakta | Sumber | Status |
|---|---|---|
| Poda Na Lima: *paias rohamu, pamatangmu, parabitonmu, bagasmu, pakaranganmu* (bersihkan hati, badan, pakaian, rumah, halamanmu) | USU, hlm. 1–2; *paias* "bersihkan" KAM 124 | bersumber, menunggu tokoh adat |
| Gordang Sambilan adalah ansambel sembilan gendang; *gordang* `Mdl` "gendang" | KAM 110; [Wikipedia Inggris](https://en.wikipedia.org/wiki/Gordang_sambilan) | bersumber, menunggu tokoh adat |
| Nama tiap gendang berbeda antardaerah (*eneng-eneng … jangat*) | [Aural Archipelago](https://www.auralarchipelago.com/auralarchipelago/gordangsambilan) dan Wikipedia Inggris tidak sepakat | **tidak dipakai** di produk sampai ditinjau |
| Bagas Godang: rumah raja; Sopo Godang: balai musyawarah adat | [Wikipedia: Bagas Godang](https://id.wikipedia.org/wiki/Bagas_Godang); [detik](https://www.detik.com/sumut/budaya/d-7115931/gordang-sambilan-alat-musik-khas-mandailing-pemanggil-roh-nenek-moyang) | bersumber, menunggu tokoh adat |
| Bagas Godang bertangga "pitu sanga sambilan" (tujuh atau sembilan) anak tangga | [WIKI: Bagas Godang](https://btm.wikipedia.org/wiki/Bagas_Godang) | satu sumber, menunggu tokoh adat |
| Dalian Na Tolu: *kahanggi, anak boru, mora* | [WIKI: Dalian Na Tolu](https://btm.wikipedia.org/wiki/Dalian_Na_Tolu); USU menulis *Nalihan/Nalian na Tolu* | **ditahan**: PRD mensyaratkan tinjauan tokoh adat lebih dulu |

Ejaannya beragam: PRD memakai "Dalihan Na Tolu", WIKI "Dalian Na Tolu", USU "Nalian na Tolu". Ini pertanyaan untuk peninjau.

## Aksara (surat tulak-tulak)

Daftar huruf Mandailing diambil dari UNI bagian 7.5, dicocokkan dengan tiga contoh di [WIKI: Uruf Tulak-tulak](https://btm.wikipedia.org/wiki/Uruf_Tulak-tulak): ᯄᯬᯒᯚ᯲ *horas*, ᯖᯬᯊ᯲ᯑᯪ *tondi*, ᯔᯑᯪᯝᯪᯊ᯲ *madingin*. Rinciannya ada di [SPEC.md](SPEC.md#aksara).

## Daftar pertanyaan untuk peninjau

Formulir siap kirim, tersedia dalam Word dan PDF:

- Penutur asli (minimal 3 orang): [Word](review/speaker-review.docx), [PDF](review/speaker-review.pdf)
- Tokoh adat (minimal 1 orang): [Word](review/culture-review.docx), [PDF](review/culture-review.pdf)

Jawaban yang memuat nama atau nomor telepon peninjau tidak disimpan di repo ini. Cukup catat keputusannya di tabel di atas. Pertanyaan pokoknya:

1. Apakah `sanga` wajar untuk "atau" di antara dua syarat?
2. Apakah `gabus` (bohong) terasa pantas sebagai lawan `tutu`, atau ada kata lain untuk "salah" yang netral?
3. Apakah `karejo` dimengerti sebagai "tugas/fungsi"?
4. Apa padanan Mandailing untuk "acak"?
5. Apakah kalimat-kalimat pesan error di atas alami?
6. Apakah contoh budaya di galeri sudah tepat dan pantas?
