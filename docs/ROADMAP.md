# Peta jalan

Arah MandaiLang. Isinya usulan yang masih bisa dibahas, bukan janji tanggal.

## Tujuan

**MandaiLang cukup lengkap untuk belajar algoritma, mengerjakan soal competitive programming (CP), dan menulis alat kecil sehari-hari.**

CP menjadi ukuran pertamanya karena batasnya jelas: input teks, output teks, dan jawaban yang bisa diperiksa. Hampir semua yang diperlukan CP juga diperlukan software, jadi tidak ada kerja yang terbuang.

## Yang tidak ditiru dari Rust

Rust punya ownership, lifetime, dan trait supaya program aman tanpa garbage collector dan bisa menyentuh perangkat keras. MandaiLang mengurus memori sendiri, jadi fitur itu hanya menambah beban pemula. Yang diambil dari Rust adalah pilihan struktur datanya, kebiasaan menolak hasil yang salah, dan pesan error yang membantu.

## Yang sudah ada

| Bagian | Isi | Buktinya |
|---|---|---|
| Dasar untuk lomba | bilangan bulat yang tepat, `//` dan `**`, potongan teks dan list, semua bentuk pilihan dan perulangan, mengurutkan, rekursi 100.000 tingkat | 34 soal pemula di `tests/problems` |
| Struktur data | map, lugut (himpunan), multiset, heap, `bontuk`, fungsi sebagai nilai, operator bit | BFS, Dijkstra, disjoint set, dan segment tree di `examples` |
| Hitungan untuk lomba | `gcd`, `lcm`, `next_permutation`, `permutations`, dan bilangan besar | program acak yang hasilnya dicocokkan di kedua mesin dan di C++ |
| Kecepatan dan alat lomba | mesin sekitar dua kali lebih cepat dari rancangan awal, `mdl uji`, dan `mdl cpp` | tabel di bawah, dan semua program acuan juga dijalankan lewat C++ |
| Alat sehari-hari | `pake`, `baca`, `simpan`, `cubo`, JSON, tanggal, dan `args` | `tests/programs` dan tes perintah `mdl` |

## Kecepatan

Diukur pada 27 Desember 2026 di satu laptop Windows, dengan kode yang sama di tiap bahasa. Yang dicatat adalah waktu terbaik dari tiga kali jalan, termasuk membuka program.

| Program | Mesin awal | `mdl` sekarang | Lewat `mdl cpp` | Python 3.11 | C++ tulisan tangan |
|---|---|---|---|---|---|
| Sieve bilangan prima sampai 5 juta | 2,27 detik | 1,16 detik | 0,47 detik | 2,49 detik | 0,06 detik |
| Fibonacci rekursif, n = 32 | 0,46 detik | 0,32 detik | 0,09 detik | 0,74 detik | 0,02 detik |
| Knapsack, 200 barang, kapasitas 100.000 | 4,30 detik | 1,77 detik | 0,53 detik | 4,74 detik | 0,03 detik |

C++ dibangun dengan `g++ -O2`. Panggilan fungsi baru 1,5 kali lebih cepat dari mesin awal, sedangkan perulangan dan list 2 sampai 2,5 kali.

## Berikutnya

- **Tinjauan kosakata.** Makin banyak penutur yang memeriksa kata dan kalimat error, makin baik. Daftarnya di [VOCABULARY.md](VOCABULARY.md).
- **Ekspor C++ yang lebih cepat.** Variabel yang pasti bilangan bulat bisa ditulis sebagai `long long`, tidak perlu nilai serba guna.
- **Panggilan fungsi yang lebih cepat** di mesin virtual.
- **Alat untuk editor**: saran kata dan error saat mengetik di VS Code.
- **Paket**: cara memakai kode orang lain dengan aman.
- **Tanda tangan paket** yang dikenali Windows dan macOS, supaya peringatannya hilang.

Aplikasi web, GUI, dan jaringan belum direncanakan. Punya usulan? Tulis lewat [formulir fitur](https://github.com/mandailang/mandailang/issues/new?template=feature.yml).

## Bahasa lain yang dipelajari

- [Rust, `std::collections`](https://doc.rust-lang.org/std/collections/index.html): struktur data mana yang dipakai untuk apa.
- [Python, Data Structures](https://docs.python.org/3/tutorial/datastructures.html): satu jenis list yang juga bisa menjadi tumpukan.
- [Scala 3, Control Structures](https://docs.scala-lang.org/scala3/book/control-structures.html): perulangan atas isi koleksi.
- [Lua 5.4](https://www.lua.org/manual/5.4/manual.html): bilangan bulat 64-bit dan pecahan dalam satu jenis angka.
- [Nim, Backend](https://nim-lang.org/docs/backends.html): mengubah program menjadi C++.
