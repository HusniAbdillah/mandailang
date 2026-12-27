# Peta jalan

Arah MandaiLang setelah versi 0.1. Isinya usulan yang masih bisa dibahas, bukan janji tanggal.

## Tujuan

**Versi 1.0 cukup lengkap untuk belajar algoritma dan mengerjakan soal competitive programming (CP).** Setelah itu barulah kebutuhan software umum, seperti file dan modul.

CP dipilih dulu karena batasnya jelas: input teks, output teks, dan jawaban yang bisa diperiksa. Hampir semua yang diperlukan CP juga diperlukan software, jadi tidak ada kerja yang terbuang.

## Yang tidak ditiru dari Rust

Rust punya ownership, lifetime, dan trait supaya program aman tanpa garbage collector dan bisa menyentuh perangkat keras. MandaiLang mengurus memori sendiri, jadi fitur itu hanya menambah beban pemula. Yang diambil dari Rust adalah pilihan struktur datanya, kebiasaan menolak hasil yang salah, dan pesan error yang membantu.

## Keadaan sekarang

Diukur pada 27 Desember 2026 di satu laptop Windows, versi 0.1.0. Waktunya termasuk membuka program.

| Program | MandaiLang | Python 3.11 | C++ (`-O2`) |
|---|---|---|---|
| Sieve bilangan prima sampai 5 juta | 2,3 detik | 2,5 detik | 0,06 detik |
| Fibonacci rekursif, n = 32 | 0,5 detik | 0,8 detik | 0,02 detik |
| Knapsack, 200 barang, kapasitas 100.000 | 4,3 detik | 4,9 detik | 0,03 detik |
| Membaca dan menampilkan 200.000 baris | 0,7 detik | tidak diukur | tidak diukur |

Kecepatannya sudah setara Python dengan kode yang sama. Yang menahan justru bahasanya:

| Masalah | Akibatnya di CP |
|---|---|
| Angka hanya tepat sampai sekitar 9 kuadriliun (2⁵³) | `1000000006 * 1000000005 % 1000000007` menghasilkan 999999979, padahal jawabannya 2. Tidak ada peringatan. |
| Satu baris input tidak bisa dipecah | Baris `3 5` tidak bisa dibaca sebagai dua angka |
| Huruf dalam teks tidak bisa diambil | Soal teks tidak bisa dikerjakan |
| Rekursi paling dalam 1.000 | DFS di graf besar berhenti dengan MDL007 |
| Tidak ada map, set, dan antrean prioritas | Dijkstra dan menghitung kemunculan harus dibuat dari nol, dan lambat |
| Tidak ada fungsi pengurut | Harus menulis sendiri |
| Tidak ada `else if`, `break`, dan `for` | Kode panjang dan bertingkat |

## Tahap

### 0.2: hasil benar dan soal dasar bisa dikerjakan

- **Bilangan bulat 64-bit yang tepat.** Kalau hasilnya terlalu besar, program berhenti dengan error, bukan memberi angka yang salah. Pecahan tetap ada.
- Pembagian bulat `//`, pangkat `**`, dan penugasan singkat `+=` `-=` `*=`.
- Teks: ambil huruf dengan `t[i]`, potong, pecah menjadi list, dan gabungkan.
- Membaca beberapa angka dalam satu baris, dan `sapai` tanpa pertanyaan.
- `anggo inda anggo` untuk syarat berikutnya, perulangan atas isi list atau rentang angka, menghentikan dan melewati perulangan.
- Fungsi untuk mengurutkan, terkecil, terbesar, nilai mutlak, dan akar.
- Rekursi sampai 100.000 tingkat.

Tahap ini selesai kalau 30 soal pemula, dari jumlah dua angka sampai binary search, bisa diselesaikan dan masuk ke tes.

### 0.3: struktur data

- Map dan set dengan pencarian cepat.
- Tumpukan, antrean dua ujung, dan antrean prioritas.
- Struktur dengan nama kolom, misalnya titik dengan `x` dan `y`.
- Fungsi sebagai nilai, supaya bisa mengurutkan dengan aturan sendiri.
- Operator bit.

Tahap ini selesai kalau BFS, Dijkstra, disjoint set, dan segment tree masuk ke folder contoh.

### 0.4: kecepatan dan ekspor ke C++

- Mesin virtual: instruksi khusus untuk bilangan bulat dan akses list, sasarannya dua kali lebih cepat dari 0.1.
- **`mdl` bisa mengubah program menjadi satu file C++.** Situs CP hanya menerima bahasa yang mereka daftarkan. C++ selalu ada di sana, dan program di tabel atas berjalan 20 sampai 170 kali lebih cepat dalam C++. Nim memakai cara yang sama. Periksa aturan lombanya dulu, karena ada lomba yang membatasi kode hasil alat.
- `mdl uji` untuk mencocokkan program dengan contoh input dan output soal.

### 0.5 dan sesudahnya: software

- Membagi program ke beberapa file.
- Membaca dan menulis file, hanya di `mdl`, tidak di browser.
- Menangani error tanpa menghentikan program.
- JSON, tanggal, dan perintah dengan argumen.

Aplikasi web, GUI, dan jaringan tidak direncanakan sebelum 1.0.

## Kata baru yang perlu diputuskan

Kebanyakan fitur di atas cukup dengan fungsi bawaan atau tanda baca, supaya kata kuncinya tetap sedikit. Enam kata ini memang diperlukan. Usulannya belum dipakai, dan menunggu keputusan pemilik proyek dan penutur.

| Konsep | Usulan | Arti di sumber | Sumber |
|---|---|---|---|
| ulangi untuk setiap isi (`for`) | `ganop` | tiap, setiap | KAM 117 |
| berhenti mengulang (`break`) | `honti` | berhenti | BRIN 111 |
| lanjut ke putaran berikutnya (`continue`) | `torus` | terus | contoh kalimat Mandailing di BRIN, entri *nilai* |
| urutkan | `susun` | susun, atur | KAM 228 |
| cari | `jalaki` | cari | KAM 144; BRIN, entri *cari* |
| map | belum ada | | |

Kode sumbernya dijelaskan di [VOCABULARY.md](VOCABULARY.md). Punya usulan yang lebih tepat? Tulis lewat [formulir koreksi](https://github.com/mandailang/mandailang/issues/new?template=word.yml).

## Bahasa lain yang dipelajari

- [Rust, `std::collections`](https://doc.rust-lang.org/std/collections/index.html): struktur data mana yang dipakai untuk apa.
- [Python, Data Structures](https://docs.python.org/3/tutorial/datastructures.html): satu jenis list yang juga bisa menjadi tumpukan.
- [Scala 3, Control Structures](https://docs.scala-lang.org/scala3/book/control-structures.html): perulangan atas isi koleksi.
- [Lua 5.4](https://www.lua.org/manual/5.4/manual.html): bilangan bulat 64-bit dan pecahan dalam satu jenis angka.
- [Nim, Backend](https://nim-lang.org/docs/backends.html): mengubah program menjadi C++.
