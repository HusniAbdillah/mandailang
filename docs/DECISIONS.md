# Keputusan

Catatan keputusan penting beserta alasannya. PRD adalah rancangan awal yang ditulis pemilik proyek.

## Menyimpang dari PRD

| Keputusan | Alasan |
|---|---|
| `manang` diganti `sanga` | Kamus BRIN mencatat *manang* untuk Pesisir, Toba, dan Dairi. *sanga* tercatat di kamus Angkola Mandailing dan muncul 876 kali di Wikipedia Mandailing. Rinciannya di [VOCABULARY.md](VOCABULARY.md). |
| `suratkon`, `tutu`, `gabus` diganti `tuliskon`, `botul`, `sala` | Koreksi pemilik proyek saat meninjau kosakata. *botul* dan *sala* juga jauh lebih sering muncul di Wikipedia Mandailing. |
| `teks`, `angka`, `acak`, `panjang`, `tambah` diganti `tulisan`, `angko`, `parbaeni`, `bahat`, `tamba` | Padanan Mandailing dari kamus dan tinjauan yang sama. |
| Kata lama tidak dijadikan sinonim | Satu konsep satu kata membuat program mudah dibaca dan diajarkan. Kata lama tetap dikenali, dan pesan error menyebutkan kata barunya. Playground memperbarui sendiri program simpanan dan link lama saat dibuka. |
| Nama file dokumen berbahasa Inggris | Permintaan pemilik. KOSAKATA.md menjadi `docs/VOCABULARY.md`, KEPUTUSAN.md menjadi `docs/DECISIONS.md`. Isinya tetap berbahasa Indonesia karena pembacanya penutur dan peninjau. |
| README punya versi Inggris, dokumen lain hanya berbahasa Indonesia | Pembaca utamanya pelajar dan penutur di Indonesia. `README.en.md` dan bagian Inggris di `CONTRIBUTING.md` cukup bagi kontributor dari luar. Menerjemahkan semuanya berarti dua salinan yang mudah berbeda. |
| Komentar dan identifier kode berbahasa Inggris | Permintaan pemilik. Kata kunci, pesan error, dan contoh program tetap Mandailing dan Indonesia karena itu isi produk. |
| Mesin virtual dibuat sebelum playground | Playground perlu program yang bisa dijeda untuk Henti, batas waktu, dan `sapai`. Mesin virtual bisa berhenti di tengah jalan. Interpreter pohon tidak, kecuali dengan SharedArrayBuffer yang butuh header server khusus. |

## Bahasa

- **Baris baru di dalam kurung diabaikan.** List panjang jadi mudah dibaca, tanpa tanda sambung.
- **`baen` ulang di blok yang sama diperbolehkan.** Pemula sering menempel ulang baris yang sama, terutama di mode interaktif.
- **Nama fungsi terpisah dari nama variabel.** `baen gordang = 1` tidak merusak `gordang(9)`.
- **Fungsi buatan sendiri boleh menggantikan fungsi bawaan.** Menambah fungsi bawaan di versi berikutnya tidak akan merusak program lama.
- **Nama yang tidak ada baru jadi error saat dijalankan.** Bagian yang benar tetap menghasilkan output, jadi pemula melihat sejauh mana programnya jalan.
- **Perbandingan tidak bisa dirangkai.** `0 < x < 10` ditolak dengan saran memakai `dohot`, bukan diam-diam salah arti.
- **Bilangan bulat tepat, dan berhenti kalau tidak muat.** Rancangan awal memakai pecahan 64-bit untuk semua angka, jadi `1000000006 * 1000000005 % 1000000007` salah tanpa peringatan. Sekarang hasil yang tidak muat menjadi MDL007.
- **Pemula melihat satu jenis angka.** Bilangan bulat dan pecahan disimpan berbeda, tetapi keduanya bernama "angka", dan `6 / 3` tetap `2`.
- **Bilangan besar harus diminta dengan `big(...)`.** Python mengubah setiap bilangan yang tidak muat secara otomatis. Di sini angka biasa tetap 64 bit, jadi perulangan tetap cepat dan lupa memakai `%` langsung terlihat sebagai MDL007, bukan sebagai program yang makin lambat.
- **`permutations` tidak mengulang urutan yang sama.** Hasilnya sama dengan mengurutkan list lalu memanggil `next_permutation` sampai `sala`.
- **Teks dihitung per huruf, bukan per byte.** `bahat("é")` adalah 1. Isinya tidak bisa diubah, jadi aman dipakai sebagai kunci.
- **Map dan lugut selalu urut.** Outputnya sama di setiap jalan dan di semua platform, `itoru` serta `iginjang` jadi mungkin, dan tidak ada input yang sengaja membuatnya lambat.
- **Satu list untuk tumpukan dan antrean.** Menambah dan mengambil di kedua ujungnya sama cepat, jadi tidak perlu jenis lain.
- **Kunci dibekukan.** List yang menjadi kunci disalin. Mengubah list aslinya tidak bisa merusak urutan map.
- **Nilai dihitung dari kiri ke kanan.** Ini ditetapkan karena `sapai`, `buat`, dan `tamba` di satu baris memberi hasil yang bergantung pada urutannya.
- **Istilah umum tidak diterjemahkan.** `sqrt`, `map`, dan `json` sama di hampir semua bahasa, jadi pengetahuannya terbawa. Kata Mandailing dipakai kalau kamus mencatat padanan yang pas, seperti `lugut` untuk himpunan dan `balik` untuk membalik urutan. Nama bahasa Inggrisnya tetap dikenali pesan error, yang lalu menyarankan kata Mandailingnya.
- **Tanpa class dan inheritance.** `bontuk`, fungsi, dan `x.f(a)` sudah cukup untuk program sampai ukuran sedang, dan aturannya jauh lebih sedikit.
- **`x++` hanya perintah.** Di dalam hitungan, urutan membaca dan menambahnya sering membingungkan. `x++` di baris sendiri cukup untuk hampir semua pemakaiannya, dan `5 --2` tetap berarti 5 dikurangi -2.
- **`ligi` tidak jatuh ke `cocok` berikutnya.** Lupa menulis `break` adalah kesalahan lama di C++. Di sini satu `cocok` boleh berisi beberapa nilai atau rentang, dan `saima` di dalamnya tetap keluar dari perulangan.
- **`totop` diperiksa sebelum program berjalan.** Mengganti nilainya selalu salah, jadi tidak perlu menunggu barisnya dijalankan. Kumpulan pilihan (*enum*) ditulis `totop MERAH, KUNING, HIJAU = 0, 1, 2`, tanpa kata kunci tambahan.
- **Tidak ada fungsi bernama sama dengan parameter berbeda.** Nilai bawaan parameter dan `jenis(x)` sudah mencakup pemakaiannya.
- **Memilih nilai memakai kata yang sama dengan memilih blok.** `anggo x > 0: "ya" anggo inda: "tidak"` lebih mudah ditebak daripada tanda `? :`, dan tanda titik duanya sama dengan di `karejo(x): x * 2`.
- **Fungsi tanpa nama hanya satu ekspresi.** Yang lebih panjang lebih mudah dibaca kalau punya nama.
- **`pake` menyatukan nama.** Tidak ada ruang nama terpisah. Dua fungsi dengan nama sama ditolak dengan menyebut kedua tempatnya.
- **File hanya bisa dipakai di `mdl`.** Situs menjalankan program orang lain dari link, jadi program di sana tidak boleh menyentuh apa pun di luar layarnya.
- **Input habis memakai MDL008.** Kode yang ada paling dekat dengan masalahnya, jadi tidak perlu kode baru.
- **Batas ukuran 10 juta** menghentikan program yang kabur sebelum memori habis.

## Arsitektur

- **Tanpa dependensi Rust.** Inti, CLI, dan WebAssembly hanya memakai pustaka standar. Build cepat, ukuran kecil, dan tidak ada rantai pasok yang perlu diawasi.
- **Dua mesin di inti.** Interpreter pohon dipertahankan sebagai pembanding: ribuan program acak dijalankan di keduanya dan hasilnya harus sama. Produk hanya memakai mesin virtual.
- **Mesin virtual bisa dijeda.** `run(anggaran)` kembali saat selesai, saat butuh jawaban, atau saat anggarannya habis. CLI dan web memakai antarmuka yang sama.
- **Operan di dalam instruksi.** Instruksi membaca variabel dan konstanta langsung, tanpa menaruhnya di tumpukan lebih dulu. Perbandingan yang diikuti lompatan menjadi satu instruksi. Bersama jalan pintas untuk bilangan bulat, ini membuat mesinnya sekitar dua kali lebih cepat dari rancangan awal.
- **`susun`, `gonti`, dan `pili` ditulis dalam MandaiLang sendiri** di `engine/prelude.mdlg`, sepanjang menerima fungsi. Mesinnya jadi tidak perlu memanggil fungsi pengguna dari dalam fungsi bawaan, sehingga jeda dan batas waktunya tetap berlaku.
- **Ekspor C++ membawa aturan bahasa, bukan menebaknya.** `mdl cpp` menyertakan versi C++ dari nilai dan fungsi bawaan, jadi hasil dan pesan errornya sama, termasuk saat angka tidak muat. Harganya: programnya tetap lebih lambat dari C++ yang ditulis tangan. Bagian yang tidak dipakai dibuang supaya muat di batas 64 KB Codeforces.
- **WebAssembly tanpa wasm-bindgen.** Antarmukanya sekitar sepuluh fungsi yang bertukar teks JSON. Pembungkus TypeScript-nya pendek dan tidak perlu alat tambahan saat build.
- **File output yang sama untuk semua platform.** `tests/expected` diperiksa oleh tes inti, tes CLI, dan tes WebAssembly. Itu cara memastikan komputer dan web berperilaku sama.
- **Playground diterbitkan lewat Cloudflare Pages** di `mandailang.pages.dev`: gratis, kunjungan tanpa batas, dan alamatnya pendek. Cloudflare menjalankan `scripts/build-site.sh` setiap ada push ke `main`. Situsnya statis dengan alamat relatif, jadi pindah hosting cukup dengan menyalin `web/dist`.
- **Mode terjemahan berupa arti di bawah kata**, bukan salinan program dalam bahasa Indonesia. Pembaca melihat kata Mandailing dan artinya sekaligus, dan programnya tetap bisa diubah.
- **Nama paket.** Per 26 Desember 2026 `mandailang` belum terdaftar di crates.io dan npm, sedangkan `mdl` sudah dipakai di keduanya. Paketnya memakai nama `mandailang`, dan `mdl` hanya nama perintah.
- **Perakitan rilis memakai GitHub Actions** karena macOS tidak bisa dibangun dari Windows.

## Budaya

- Contoh Dalihan Na Tolu tampil sejak 27 Desember 2026, setelah pemilik proyek mengizinkannya lewat formulir budaya.
- Nama tiap gendang di Gordang Sambilan tidak dipakai karena sumbernya tidak sepakat.
- Tiap contoh dan kartu cerita menampilkan sumbernya. Status tinjauan dicatat di [VOCABULARY.md](VOCABULARY.md), tidak di playground, atas permintaan pemilik.
- Nama produk ditulis MandaiLang. Perintah, paket, dan repositori tetap huruf kecil.
- Warna, huruf, ornamen, dan logo dijelaskan di [DESIGN.md](DESIGN.md). Motifnya digambar sendiri dari uraian sumber.
