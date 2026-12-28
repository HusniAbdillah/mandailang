# Catatan perubahan

Perubahan penting di tiap versi MandaiLang. Formatnya mengikuti [Keep a Changelog](https://keepachangelog.com/id-ID/1.1.0/), dan nomor versinya mengikuti [Semantic Versioning](https://semver.org/lang/id/).

## Belum dirilis

- Keluar dari perulangan kini ditulis `saima`, dan langsung ke putaran berikutnya ditulis `patorus`. `honti` dan `torus` dari versi 1.0.0 masih diterima.
- Contoh baru: hata bulung-bulung, membaca pesan yang disusun dari daun.

## 1.0.0 (2026-12-28)

Rilis pertama.

### Bahasa

- Kata kunci dan fungsi bawaan dalam bahasa Mandailing, masing-masing dengan sumber.
- Bilangan bulat yang tepat sampai 64 bit, pecahan, teks, benar-salah, dan `kosong`.
- `big` untuk bilangan bulat yang lebih panjang dari 19 angka.
- List, map, lugut (himpunan), multiset, heap, dan jenis nilai sendiri dengan `bontuk`.
- Percabangan dengan `anggo`, serta perulangan dengan `salolot` dan `satiop`.
- FPB, KPK, dan semua urutan isi list dengan `gcd`, `lcm`, dan `permutations`.
- Fungsi dengan `karejo`, juga sebagai nilai dan tanpa nama. Rekursinya bisa sampai 100.000 tingkat.
- Menangani error dengan `cubo`, dan membagi program ke beberapa file dengan `pake`.
- Pesan error dalam bahasa Mandailing dan Indonesia, dengan saran perbaikan.

### Perintah `mdl`

- Menjalankan file `.mdlg` dan mode interaktif.
- `mdl uji` mencocokkan program dengan contoh input dan output soal.
- `mdl cpp` mengubah program menjadi satu file C++ untuk situs lomba.
- `mdl fmt` merapikan indentasi.
- Membaca dan menulis file, JSON, tanggal, dan argumen perintah.

### Situs

- Editor dengan arti di bawah tiap kata, tampilan aksara, dan program yang berjalan di browser.
- Pelajaran dari nol sampai soal lomba, contoh program, kamus, dokumentasi, dan halaman budaya.
- Berbagi program lewat link atau gambar.

### VS Code

- Syntax highlighting, snippet, indentasi otomatis, dan pelipatan blok.
