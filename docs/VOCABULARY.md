# Kosakata MandaiLang

Hasil riset Tahap 0, 26 Desember 2026, dikoreksi lewat tinjauan pertama pada 27 Desember 2026. Dokumen ini adalah dasar semua kata kunci, fungsi bawaan, pesan error, dan label antarmuka.

> **Status: satu tinjauan selesai.** Pemilik proyek menjawab kedua formulir peninjau pada 27 Desember 2026, dan jawabannya sudah diterapkan. Targetnya minimal 3 penutur dan 1 tokoh adat, jadi tinjauan dari orang lain masih diperlukan. "Keyakinan tinggi" di bawah berarti *terbukti di sumber tertulis*. Kode **TPP** berarti *dipilih dalam tinjauan pemilik proyek*.

## Sumber

| Kode | Sumber | Catatan |
|---|---|---|
| **KAM** | *Kamus Angkola Mandailing–Indonesia*, Edisi Kedua, Balai Bahasa Sumatera Utara, 2016. [Repositori Kemendikdasmen](https://repositori.kemendikdasmen.go.id/16142/) (CC BY-NC) | Sumber utama. Memuat dialek Angkola dan Mandailing. Entri berlabel `Mdl` khusus Mandailing. Nomor halaman mengikuti halaman tercetak (halaman PDF dikurangi 12). |
| **BRIN** | Kamus delapan bahasa etnis Sumatera Utara, Penerbit BRIN. [PDF](https://penerbit.brin.go.id/press/catalog/download/778/1110/26791?inline=1) | Memisahkan Mandailing (`Mdl`) dari Toba (`Tb`), Pesisir (`Psr`), dan lainnya. Nomor halaman = halaman PDF. |
| **WIKI** | [Wikipedia bahasa Mandailing](https://btm.wikipedia.org), dump Desember 2026, sekitar 1.200 artikel | Dipakai sebagai korpus: angka di tabel adalah jumlah kemunculan kata. Ditulis sukarelawan, sebagian artikel terpengaruh bahasa Indonesia. |
| **USU** | Nasution, Sembiring, Lubis (2018), *Norms and Cultural Value of Poda Na Lima in the Life of Mandailing People*, Universitas Sumatera Utara. [PDF](https://www.scitepress.org/PublishedPapers/2018/100692/100692.pdf) | Poda Na Lima. |
| **UNI** | Everson & Kozok (2008), *Proposal for encoding the Batak script*, [N3320R](https://www.unicode.org/wg2/docs/n3320.pdf), dan [bagan kode U+1BC0](https://www.unicode.org/charts/PDF/U1BC0.pdf) | Aksara, termasuk daftar huruf Mandailing (bagian 7.5). |
| **TPP** | Tinjauan pemilik proyek, 27 Desember 2026 | Jawaban atas formulir penutur dan formulir budaya. |

Skala keyakinan: **tinggi** = tercatat di kamus dengan arti yang sama. **Sedang** = arti dasar tercatat, tetapi pemakaiannya digeser atau hanya ada di korpus. **[belum diverifikasi]** = tidak ditemukan sumbernya.

## Kata kunci

| Konsep | Usulan PRD | Terpilih | Arti | Sumber | Keyakinan |
|---|---|---|---|---|---|
| membuat variabel | baen | `baen` | buat | BRIN 57 (`Mdl baen`), KAM 15 "baen jolo alas ni huda i", WIKI 221 | tinggi |
| menampilkan | suratkon | **`tuliskon`** | tuliskan | TPP, WIKI *tuliskon* 2, *manuliskon* 12 ("manuliskon ilmu pangubatan") | tinggi |
| meminta input | sapai | `sapai` | tanyakan | KAM 234 "sapai tu bagian panorangan" = tanyakan ke bagian penerangan, KAM 197 *sapa* `Mdl` "tanya" | tinggi |
| jika | anggo | `anggo` | kalau | KAM 30 *anggo* "kalau", BRIN 130 (`Mdl pala, anggo`), WIKI 64 | tinggi |
| jika tidak | anggo inda | `anggo inda` | kalau tidak | KAM *inda* "tidak", BRIN 279 (`Mdl inda`), frasa utuh muncul di WIKI 2 kali | tinggi |
| selama | salolot | `salolot` | selama | KAM 152 *salolot* "selama; segenap waktu; semasa" | tinggi |
| fungsi | karejo | `karejo` | kerja | KAM *karejo* "kerja", BRIN 140, WIKI 200 | sedang: "kerja" dipakai sebagai "fungsi" |
| kembalikan nilai | mulak | `mulak` | kembali | KAM *mulak* "1 pulang; 2 kembali", BRIN 138, 220 | tinggi |
| benar | tutu | **`botul`** | betul | TPP, KAM 72 *botul* "betul", BRIN 46 (`Mdl botul`), WIKI 30, sedangkan *tutu* 8 | tinggi |
| salah | gabus | **`sala`** | salah | TPP, KAM 34 "sala pangantusan", WIKI 188, sedangkan *gabus* ("bohong") 1 | tinggi |
| dan | dohot | `dohot` | dan, dengan | BRIN 77 (`Mdl dohot`), KAM *dohot*, WIKI 3.153 | tinggi |
| atau | manang | **`sanga`** | atau | lihat di bawah | tinggi |
| akhir blok | sidung | `sidung` | selesai | KAM 203 *sidung* "selesai", WIKI 155 | tinggi |

### Kata kunci tambahan

Kata di tabel ini dipilih dari sumber tertulis dan **menunggu keputusan pemilik proyek**.

| Konsep | Terpilih | Arti | Sumber | Keyakinan |
|---|---|---|---|---|
| ulangi untuk tiap isi | **`satiop`** | setiap | TPP, BRIN 258 (`Mdl satiop`: "Satiop saat ita mangan" = setiap saat kita makan), KAM 14 *satiop dot ari rayo* "setiap menyambut lebaran". Menggantikan *ganop*, yang di KAM 105 berarti "tiap; setiap" tetapi juga "genap" | tinggi |
| keluar dari perulangan | **`saima`** | sudah cukup | Pilihan pemilik proyek, 28 Desember 2026. BRIN 71 (`Mdl cukup, saima`) "Saima ulang bainbe" = sudah cukup, jangan lakukan lagi. Menggantikan *honti* (BRIN 111) dari versi 1.0.0, yang masih diterima | tinggi |
| ke putaran berikutnya | **`patorus`** | teruskan | Pilihan pemilik proyek, 28 Desember 2026. KAM 52 "hita patorus pambangunan" = kita lanjutkan pembangunan. Menggantikan *torus* (BRIN 279) dari versi 1.0.0, yang masih diterima | tinggi |
| nilai yang tidak bisa diganti | `totop` | tetap | BRIN 202 (`Mdl totop`) "Totop tonang ulang panik" = tetap tenang, jangan panik. Menunggu keputusan | tinggi |
| memilih menurut nilai | `ligi` | lihat | KAM 151 *ligi* "lihat". *Pili* "pilih" sudah menjadi fungsi bawaan. Menunggu keputusan | tinggi |
| kemungkinan di dalam `ligi` | `cocok` | cocok | BRIN 70 (`Mdl cocok`). Menunggu keputusan | tinggi |
| ulangi, paling sedikit sekali | `ulaki` | ulangi | BRIN 290 (`Mdl ulaki`) "Ulaki ulang sude karejomu" = lakukan ulang seluruh pekerjaanmu. Menunggu keputusan | tinggi |
| jenis nilai buatan sendiri | `bontuk` | bentuk | KAM 69, BRIN 46 | tinggi |
| menangani error | `cubo` | coba | KAM 84 *cubo* "coba" | tinggi |
| memakai file lain | `pake` | pakai | KAM 175 *pake* "pakai" | tinggi |
| tidak ada isinya | `kosong` | kosong | BRIN 142 (`Mdl kosong`) "Tong kosong" | tinggi |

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
| ubah ke teks | teks | **`tulisan`** | tulisan | TPP, KAM 233 "inda torang be huida tulisan ni buku on", WIKI 85 | tinggi |
| ubah ke angka | angka | **`angko`** | angka | TPP, WIKI 17 ("angko on sian The World Factbook"). KAM 32 mencatat *angko* "tanda (pada pohon)" dan KAM 31 *angka* "bilangan" | sedang: kamus dan pemakaian berbeda |
| bilangan acak | acak | **`parbaeni`** | acak | TPP, tidak ditemukan di KAM, BRIN, atau WIKI | sedang: hanya satu peninjau |
| banyaknya isi | panjang | **`bahat`** | banyak | TPP, KAM 46 *bahat* "banyak", BRIN 47 "sajia bahat" = berapa banyak, WIKI 348 | tinggi |
| tambah ke list | tambah | **`tamba`** | tambah | KAM 221 *tamba* "tambah" | tinggi |

### Fungsi bawaan tambahan

Juga **menunggu keputusan pemilik proyek**.

| Konsep | Terpilih | Arti | Sumber | Keyakinan |
|---|---|---|---|---|
| urutkan | `susun` | susun, atur | KAM 216 | tinggi |
| terkecil | `menek` | kecil | KAM 157, BRIN 135 | sedang: "kecil" dipakai sebagai "terkecil" |
| terbesar | `godang` | besar | KAM 108, BRIN 52 | sedang: "besar" dipakai sebagai "terbesar" |
| pecah teks | `sarak` | pisah | KAM 197 | tinggi |
| gabung menjadi teks | `padomu` | satukan | KAM 95 | tinggi |
| keluarkan isi | `buat` | ambil | KAM 73. Bukan "buat" bahasa Indonesia, yang di sini `baen` | tinggi |
| hapus | `apus` | hapus | KAM 36 (`Mdl`) | tinggi |
| apakah ada | `adong` | ada | KAM 7, BRIN 30 | tinggi |
| isi | `isi` | isi | KAM 129 | tinggi |
| cari | `jalaki` | cari | KAM 132 | tinggi |
| ganti | `gonti` | ganti | KAM 110 | tinggi |
| saring | `pili` | pilih | KAM 179 | tinggi |
| jumlahkan | `etong` | hitung | KAM 100 | sedang: "hitung" dipakai sebagai "jumlahkan" |
| terbesar di bawah nilai | `itoru` | di bawah | BRIN 44 | tinggi |
| terkecil di atas nilai | `iginjang` | di atas | BRIN 36, KAM 107 *ginjang* "atas" | tinggi |
| jenis nilai | `jenis` | jenis | WIKI 80 (serapan) | sedang |
| gagal dengan pesan | `tolak` | tolak | BRIN 282 (`Mdl tolak`) | tinggi |
| baca file | `baca` | baca | BRIN 38 (`Mdl baca`) | tinggi |
| tulis file | `simpan` | simpan | BRIN 260 (`Mdl simpan`) | tinggi |
| waktu sekarang | `sannari` | sekarang | KAM 197 | tinggi |

### Kata pengganti istilah Inggris

Dipilih pemilik proyek pada 27 Desember 2026: hanya kata yang artinya sama di kamus. *Baris* untuk `list`, *ias* "bersih" untuk `trim`, dan *udut* "sambung" untuk `next_permutation` tidak dipakai karena artinya bergeser.

| Konsep | Nama awal | Terpilih | Arti | Sumber | Keyakinan |
|---|---|---|---|---|---|
| himpunan | set | **`lugut`** | kumpul, himpun | TPP, KAM 153 (`Mdl`). Bentuk Angkolanya *luhut* | tinggi |
| salin | copy | **`tiru`** | tiru, contoh | TPP, KAM 229 | tinggi |
| balik urutan | reverse | **`balik`** | balik | TPP, KAM 48 *mambalik* "membalik" | tinggi |
| bulatkan | round | **`hibul`** | bulat | TPP, KAM 118 *pahibulkon* "membulatkan" | tinggi |
| tanggal dan jam | date | **`ari`** | hari, tanggal | TPP, KAM 37 | tinggi |

Istilah yang dipakai programmer di mana pun tidak diterjemahkan, supaya pengetahuannya terbawa ke bahasa lain: `list`, `map`, `multiset`, `heap`, `big`, `gcd`, `lcm`, `next_permutation`, `permutations`, `upper`, `lower`, `trim`, `ord`, `chr`, `abs`, `sqrt`, `floor`, `ceil`, `sin`, `cos`, `tan`, `asin`, `acos`, `atan2`, `log`, `exp`, `json`, `parse_json`, dan `args`.

Semua nama lama (`manang`, `suratkon`, `tutu`, `gabus`, `teks`, `surat`, `angka`, `acak`, `panjang`, `ginjang`, `tambah`) tetap dikenali pesan error, yang lalu menyarankan kata barunya. Link program yang dibagikan sebelum kosakata berubah jadi mudah diperbaiki.

## Pesan error

MDL009 menampilkan pesan yang ditulis pemrogram di `tolak(...)`, jadi tidak punya kalimat sendiri. Setiap kalimat disusun dari kata yang tercatat di sumber. Susunannya buatan pelaksana dan sudah diterima dalam TPP, dengan dua koreksi: *tulisan* menggantikan *surat* dan *angko* menggantikan *angka*.

| Kode | Kalimat Mandailing | Arti | Dasar kata |
|---|---|---|---|
| (awalan) | Sala | salah | KAM 34 "na sala pangantusan do ho", BRIN 238 *salah* |
| MDL001 | inda mangarti au tulisan on | aku tidak mengerti tulisan ini | KAM 39 "inda mangarti au palajaran matematika on", TPP |
| MDL001 | inda adong `sidung` | tidak ada `sidung` | BRIN 30 *adong*, WIKI "inda adong" 68 |
| MDL002 | inda adong goar "x" | tidak ada nama "x" | BRIN 190 (`Mdl gorar, goar`), KAM 92 "ise de goarmu" |
| MDL003 | inda sarupo jenis na | jenisnya tidak sama | BRIN 238 (`Mdl sarupo`), *jenis* WIKI 80 (serapan) |
| MDL004 | inda bisa mambagi tu nol | tidak bisa membagi dengan nol | BRIN 54 *inda bisa*, *mambagi* WIKI 6, *nol* WIKI 4 (serapan) |
| MDL005 | inda sarupo etongan ni isi na | hitungan isinya tidak sama | KAM 100 *etongan* "hitungan", KAM 129 *isi* |
| MDL006 | inda adong isi i indeks 5 | tidak ada isi di indeks 5 | *indeks* WIKI 32 (serapan) |
| MDL006 | inda adong isi na | tidak ada isinya (list kosong) | BRIN 30 *adong*, KAM 129 *isi* |
| MDL007 | madung malewati batas | sudah melewati batas | KAM *madung* "sudah", BRIN 122 *malewati*, 43 *batas* |
| MDL008 | inda bisa manjadi angko | tidak bisa menjadi angka | BRIN 54, *manjadi* WIKI 1.398, TPP |
| MDL008 | inda adong isi na | tidak ada isinya (input habis) | BRIN 30 *adong*, KAM 129 *isi* |
| MDL010 | inda bisa mambuka "x" | tidak bisa membuka "x" | BRIN 54 *inda bisa*, KAM 192 "ise mambuka pintu on", menunggu keputusan |
| MDL010 | inda bisa di son | tidak bisa di sini | KAM 208 "ambil kayu bakar: di son mada", BRIN 261 *son*, menunggu keputusan |

## Antarmuka web

Label utama memakai bahasa Indonesia agar pemula tidak tersesat. Padanan Mandailing tampil sebagai pendamping.

| Indonesia | Mandailing | Sumber | Keyakinan |
|---|---|---|---|
| Jalankan | Dalankon | KAM 87 "mandalankon masin i" = menjalankan mesin, WIKI 1, TPP | tinggi |
| Hentikan | Antak | Pilihan pemilik proyek, 28 Desember 2026. KAM 33 *antak* "hentikan": "madung hu antak na mangidup" = aku sudah hentikan merokok. Menggantikan *so* dari TPP | tinggi |
| Rapikan | Pature | KAM 237 *paturehon* "memperbaiki", WIKI 74 | sedang |
| Hasil | Hasil | WIKI 92 (serapan) | sedang |
| Contoh | Contoh | WIKI 55 (serapan) | sedang |
| Belajar | Marsiajar | KAM 12 *marsiajar* "belajar", WIKI 71 | tinggi |
| Arti kata | Arti ni hata | KAM 117 *hata* "kata; bahasa", *arti* WIKI 38 | sedang |
| Bagikan, Kartu, Aksara | belum ada | tidak dicari paksa | **[belum diverifikasi]** |

## Kosakata contoh program

| Kata | Arti | Sumber |
|---|---|---|
| horas | selamat (salam) | KAM 120 |
| ise goarmu | siapa namamu | KAM 92 "ise de goarmu" |
| sada, dua, tolu, opat, lima | 1–5 | BRIN 242, 82, 280, 86, 160 |
| onom | 6 | KAM 171, BRIN 86 |
| pitu | 7 | KAM 181 |
| salapan | 8 | KAM 40 (BRIN 76: *lapan*) |
| sambilan | 9 | BRIN 249, KAM 109 |
| sapulu | 10 | BRIN 255 "sapuluh", ejaan KAM 110 "pitu pulu" |
| amang, inang | ayah, ibu | KAM 8, 33 |
| angkang, anggi | kakak, adik | KAM 31, 30 |
| ompung | kakek/nenek | KAM 56, 78 |
| aek, saba, eme | air, sawah, padi | KAM 9, 10, 99 |
| manuk, horbo | ayam, kerbau | KAM 43, 120 |
| bagas, huta, lopo | rumah, kampung, kedai | KAM pendahuluan, 2, 153 |
| arga, hepeng | harga, uang | KAM 37, 117 |
| poken | pasar | KAM "poken on", "parbalanjoan na di poken", BRIN 203 |
| lasiak | cabai | BRIN 61 (`Mdl lasiak`) |
| bahat | banyak | KAM 46, BRIN 41 |
| dongan, ari | teman, hari | KAM 95, 37 |
| dolok | gunung, bukit | KAM 94 |
| milas, ngali | panas, dingin | KAM 158, 163, BRIN 80 |

PRD menulis "Ise goarmu? ", dan bentuk itu dipertahankan. KAM menyisipkan partikel penegas *de* ("ise de goarmu").

## Fakta budaya yang dipakai di produk

| Fakta | Sumber | Status |
|---|---|---|
| Poda Na Lima: *paias rohamu, pamatangmu, parabitonmu, bagasmu, pakaranganmu* (bersihkan hati, badan, pakaian, rumah, halamanmu) | USU, hlm. 1–2, *paias* "bersihkan" KAM 124 | bersumber, tepat menurut TPP |
| Gordang Sambilan adalah ansambel sembilan gendang, *gordang* `Mdl` "gendang" | KAM 110, [Wikipedia Inggris](https://en.wikipedia.org/wiki/Gordang_sambilan) | bersumber, tepat menurut TPP |
| Nama tiap gendang berbeda antardaerah (*eneng-eneng … jangat*) | [Aural Archipelago](https://www.auralarchipelago.com/auralarchipelago/gordangsambilan) dan Wikipedia Inggris tidak sepakat | **tidak dipakai**, dikesampingkan dalam TPP |
| Bagas Godang: rumah raja, dan Sopo Godang: balai musyawarah adat | [Wikipedia: Bagas Godang](https://id.wikipedia.org/wiki/Bagas_Godang), [detik](https://www.detik.com/sumut/budaya/d-7115931/gordang-sambilan-alat-musik-khas-mandailing-pemanggil-roh-nenek-moyang) | bersumber, tepat menurut TPP |
| Bagas Godang *martangga* "pitu sanga sambilan" (tujuh atau sembilan) anak tangga | [WIKI: Bagas Godang](https://btm.wikipedia.org/wiki/Bagas_Godang) | satu sumber, tepat menurut TPP |
| Dalihan Na Tolu: *kahanggi, anak boru, mora*, harfiahnya tungku berkaki tiga | [WIKI: Dalian Na Tolu](https://btm.wikipedia.org/wiki/Dalian_Na_Tolu) | boleh tampil menurut TPP |
| Marsialapari: gotong royong bergilir di sawah. Jumlah harinya dibalas sama | KAM 15 *marsialap ari*, [Kemdikbud (arsip)](https://web.archive.org/web/20210430130835/https://kebudayaan.kemdikbud.go.id/bpnbaceh/marsialapari-tradisi-gotong-royong-masyarakat-mandailing/), Rahmawati dkk. (2025), *Jurnal Budaya Nusantara* 7(2): 129–135 | bersumber, belum ditinjau |
| Lubuk Larangan: bagian sungai yang ditutup, biasanya dibuka "sakali sataon", dengan denda menurut kesepakatan | [WIKI: Lubuk Larangan](https://btm.wikipedia.org/wiki/Lubuk_Larangan), [Merdeka](https://www.merdeka.com/sumut/serunya-lubuk-larangan-tradisi-unik-tangkap-ikan-sambut-lebaran.html) mencatat ada yang 1–2 tahun atau lebih | bersumber, belum ditinjau |
| Toge Panyabungan: takjil berisi lupis, ketan hitam, tapai, dan cendol, tanpa tauge | [WIKI: Toge Panyabungan](https://btm.wikipedia.org/wiki/Toge_Panyabungan), mengutip *Katalog Warisan Budaya Takbenda Indonesia 2018*, [GNFI](https://www.goodnewsfromindonesia.id/2023/04/06/nikmatnya-buka-puasa-dengan-toge-panyabungan-santapan-ala-medan-yang-tak-mengandung-tauge) | bersumber, belum ditinjau |
| Hata bulung-bulung: daun mewakili kata yang bunyinya mirip dengan namanya. Enam pasangan daun dan satu pesan utuh, "dung hita marsarak tangis au jolo anso modom" | [Edi Nasution (2014)](https://edi-nasution.blogspot.com/2014/09/nasal-sound-on-mandailing-people-when.html). Artinya cocok dengan KAM: *dung* 97, *hita* 119, *modom* 158, *marsarak* 198, *tangis* 223, *anso* 33, dan *podom-podom* 181 tercatat sebagai nama tumbuhan. *Jurnal Ranah* (Desember 2015) memuat pasangan yang sama, tetapi baru terbaca dari cuplikan hasil pencarian | bersumber, belum ditinjau |
| Tulila: alat tiup bambu berlubang empat, dimainkan saat *markusip*, berpacaran sambil berbisik pada tengah malam, dengan *ende-ende* | Edi Nasution (2014), [resensi Lawrence Ross](https://arecabooks.com/2014/04/30/reviews-tulila-muzik-bujukan-mandailing/) di *Asian Music* 45(1), 2014, dan [New Straits Times (2008)](https://edi-nasution.blogspot.com/2014/06/young-courting-in-mandailing.html). KAM 99 *ende* "lagu, nyanyian" | bersumber, belum ditinjau |
| Pakkat: pucuk rotan muda bakar, terutama di bulan puasa | Mongabay [2020](https://mongabay.co.id/2020/05/19/pakkat-makanan-dari-rotan-muda-khas-mandailing/) dan [2021](https://mongabay.co.id/2021/12/29/menjaga-pakkat-merawat-tradisi-pangan-khas-mandailing/), mengutip Zulkifli Lubis (USU). Katanya tidak ada di KAM | bersumber, belum ditinjau |
| Willem Iskander (Sati Nasution, 1840–1876) mendirikan sekolah guru di Tano Bato pada 1862. Pelajarannya memuat bahasa dan aksara Mandailing | [Tirto](https://tirto.id/willem-iskander-guru-modern-tanah-batak-cwlr), mengutip Basyral Hamidy Harahap, [Wikipedia Inggris](https://en.wikipedia.org/wiki/Willem_Iskander) | bersumber, belum ditinjau |
| Enam motif bolang dan arti warna merah serta putih | Nasution, Hasibuan dan Misgiya (2020), rinciannya di [DESIGN.md](DESIGN.md#sumber) | bersumber, belum ditinjau |

Ejaan *Dalihan Na Tolu* mengikuti PRD dan TPP. WIKI menulis "Dalian Na Tolu" dan USU "Nalian na Tolu".

## Aksara (surat tulak-tulak)

Daftar huruf Mandailing diambil dari UNI bagian 7.5, dicocokkan dengan tiga contoh di [WIKI: Uruf Tulak-tulak](https://btm.wikipedia.org/wiki/Uruf_Tulak-tulak): ᯄᯬᯒᯚ᯲ *horas*, ᯖᯬᯊ᯲ᯑᯪ *tondi*, ᯔᯑᯪᯝᯪᯊ᯲ *madingin*. Rinciannya ada di [SPEC.md](SPEC.md#aksara).

Pemeriksaan ulang 27 Desember 2026:

- **Huruf.** Semua huruf cocok dengan UNI 7.5. *ka* dan *ca* memang *ha* dan *sa* yang diberi *tompi*. WIKI mencatat hal yang sama: "Tompi ima pula get mangubah uruf Ha manjadi uruf Ka, dohot uruf Sa mandaji Ca".
- **Urutan tanda.** UNI menetapkan vokal disimpan sebelum huruf mati (*tip* = ta, i, pa, pangolat), dan font yang memindahkan letaknya di layar. Output kita mengikuti urutan itu.
- **Huruf *k* di akhir.** [Wikipedia Inggris](https://en.wikipedia.org/wiki/Batak_script) mencatat tompi bersifat opsional, dan *ha* tanpa tompi dibaca *k* di akhir suku kata. Kita tetap menulis tompi agar bacaannya tidak ganda. Pembaca aksara yang terbiasa dengan naskah lama mungkin lebih suka tanpa tompi. Ini masih perlu ditanyakan.
