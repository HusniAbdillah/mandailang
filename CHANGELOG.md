# Catatan perubahan

Perubahan penting di tiap versi MandaiLang. Formatnya mengikuti [Keep a Changelog](https://keepachangelog.com/id-ID/1.1.0/), dan nomor versinya mengikuti [Semantic Versioning](https://semver.org/lang/id/). Selama masih 0.x, kata kunci dan aturan bahasa bisa berubah di versi minor.

## 0.5.0 (belum dirilis)

### Bahasa

- Membagi program ke beberapa file dengan `pake`.
- Menangani error dengan `cubo` dan `anggo sala`, dan membuat error sendiri dengan `tolak`.
- `baca`, `simpan`, `json`, `parse_json`, `date`, `sannari`, dan `args`.
- Menyisipkan nilai ke dalam teks dengan `\(...)`, dan menampilkan beberapa nilai dengan koma.
- Dua jenis error baru: MDL009 untuk `tolak`, MDL010 untuk file.

### Situs dan dokumen

- Tujuh pelajaran lanjutan dan lima contoh tentang struktur data dan algoritma.
- Spesifikasi ditulis ulang, dan contohnya diperiksa tes.
- Kamus memisahkan kata Mandailing dari istilah umum pemrograman.

## 0.4.0 (tidak dirilis terpisah)

- Mesin virtual sekitar dua kali lebih cepat dari 0.1.
- `mdl uji` mencocokkan program dengan contoh input dan output soal.
- `mdl cpp` mengubah program menjadi satu file C++.

## 0.3.0 (tidak dirilis terpisah)

- Map, set, dan heap. List bisa ditambah dan diambil dengan cepat di kedua ujungnya.
- `bontuk` untuk nilai dengan nama di tiap isinya.
- Fungsi sebagai nilai, fungsi tanpa nama, dan panggilan `x.f(a)`.
- Operator bit, juga untuk irisan dan gabungan set.

## 0.2.0 (tidak dirilis terpisah)

- **Mengubah hasil program lama:** bilangan bulat sekarang tepat sampai 64 bit, dan hasil yang tidak muat menjadi error MDL007.
- `ganop`, `honti`, `torus`, dan `anggo inda anggo`.
- `//`, `**`, serta penugasan singkat seperti `+=`.
- Mengambil huruf dan potongan dengan `t[i]` dan `t[a..b]`.
- `susun`, `menek`, `godang`, `sarak`, dan `padomu`.
- Rekursi sampai 100.000 tingkat.

## 0.1.0 (tidak dirilis terpisah)

Versi pertama.

### Bahasa

- Tiga belas kata kunci dan lima fungsi bawaan dalam bahasa Mandailing, masing-masing dengan sumber.
- Angka, teks, benar-salah, list, fungsi, percabangan, dan perulangan.
- Delapan jenis error dalam bahasa Mandailing dan Indonesia, dengan saran perbaikan.

### Perintah `mdl`

- Menjalankan file `.mdlg`, mode interaktif, dan `mdl fmt` untuk merapikan indentasi.

### Situs

- Editor dengan arti di bawah tiap kata, tampilan aksara, dan program yang berjalan di browser.
- Sembilan pelajaran, 15 contoh program, kamus, dokumentasi, dan halaman budaya.
- Berbagi program lewat link atau gambar.

### VS Code

- Syntax highlighting, snippet, indentasi otomatis, dan pelipatan blok.
