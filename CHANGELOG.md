# Catatan perubahan

Perubahan penting di tiap versi MandaiLang. Formatnya mengikuti [Keep a Changelog](https://keepachangelog.com/id-ID/1.1.0/), dan nomor versinya mengikuti [Semantic Versioning](https://semver.org/lang/id/).

## 1.1.0 (2026-12-28)

- Keluar dari perulangan kini ditulis `saima`, dan langsung ke putaran berikutnya ditulis `patorus`. `honti` dan `torus` dari versi 1.0.0 masih diterima.
- Nilai yang tidak bisa diganti dengan `totop`. Menggantinya ditolak sebelum program berjalan.
- Memilih blok menurut suatu nilai dengan `ligi` dan `cocok`, termasuk beberapa nilai dan rentang sekaligus.
- Mengulang paling sedikit sekali dengan `ulaki`, yang ditutup `sidung salolot syarat`.
- Memilih satu dari dua nilai dalam satu baris: `anggo syarat: nilai anggo inda: nilai_lain`.
- Nilai bawaan untuk parameter fungsi: `karejo sapa(nama, salam = "Horas")`.
- `x++` dan `x--` untuk menambah atau mengurangi satu.
- Koma di akhir `tuliskon` membuat tampilan berikutnya tetap di baris yang sama.
- Fungsi bawaan `tan`, `asin`, dan `acos`.
- `totop`, `ligi`, `cocok`, dan `ulaki` tidak bisa lagi menjadi nama. Program lama yang memakainya sebagai nama variabel perlu mengganti namanya. Di situs, penggantiannya otomatis.
- Tiga pelajaran baru, dan tabel dari C++ ke MandaiLang di dokumentasi.
- Di editor situs, Enter setelah baris yang membuka blok langsung menjorok.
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
