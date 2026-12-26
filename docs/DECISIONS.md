# Keputusan

Catatan keputusan yang belum diatur PRD, atau yang menyimpang darinya.

## Menyimpang dari PRD

| Keputusan | Alasan |
|---|---|
| `manang` diganti `sanga` | Kamus BRIN mencatat *manang* untuk Pesisir, Toba, dan Dairi. *sanga* tercatat di kamus Angkola Mandailing dan muncul 876 kali di Wikipedia Mandailing. Rinciannya di [VOCABULARY.md](VOCABULARY.md). |
| `teks`, `panjang`, `tambah` diganti `surat`, `ginjang`, `tamba` | Padanan Mandailing yang bersumber tersedia. Nama lama tetap dikenali dan pesan error menyarankan kata barunya. |
| Nama file dokumen berbahasa Inggris | Permintaan pemilik. KOSAKATA.md menjadi `docs/VOCABULARY.md`, KEPUTUSAN.md menjadi `docs/DECISIONS.md`. Isinya tetap berbahasa Indonesia karena pembacanya penutur dan peninjau. |
| Komentar dan identifier kode berbahasa Inggris | Permintaan pemilik. Kata kunci, pesan error, dan contoh program tetap Mandailing dan Indonesia karena itu isi produk. |
| Mesin virtual dibuat sebelum playground | Playground perlu program yang bisa dijeda untuk Henti, batas waktu, dan `sapai`. Mesin virtual bisa berhenti di tengah jalan; interpreter pohon tidak, kecuali dengan SharedArrayBuffer yang butuh header server khusus. |

## Bahasa

- **Baris baru di dalam kurung diabaikan.** Daftar panjang jadi mudah dibaca, tanpa tanda sambung.
- **`baen` ulang di blok yang sama diperbolehkan.** Pemula sering menempel ulang baris yang sama, terutama di mode interaktif.
- **Nama fungsi terpisah dari nama variabel.** `baen gordang = 1` tidak merusak `gordang(9)`.
- **Fungsi buatan sendiri boleh menggantikan fungsi bawaan.** Menambah fungsi bawaan di versi berikutnya tidak akan merusak program lama.
- **Nama yang tidak ada baru jadi error saat dijalankan.** Bagian yang benar tetap menghasilkan keluaran, jadi pemula melihat sejauh mana programnya jalan.
- **Perbandingan tidak bisa dirangkai.** `0 < x < 10` ditolak dengan saran memakai `dohot`, bukan diam-diam salah arti.
- **Teks tidak bisa diindeks.** Potongan teks bisa menyusul bila ada kebutuhan nyata.
- **Masukan habis memakai MDL008.** Kode yang ada paling dekat dengan masalahnya, jadi tidak perlu kode baru.
- **Batas ukuran 10 juta** menghentikan program yang kabur sebelum memori habis.

## Arsitektur

- **Tanpa dependensi Rust.** Inti, CLI, dan WebAssembly hanya memakai pustaka standar. Build cepat, ukuran kecil, dan tidak ada rantai pasok yang perlu diawasi.
- **Dua mesin di inti.** Interpreter pohon dipertahankan sebagai pembanding: 4.000 program acak dijalankan di keduanya dan hasilnya harus sama. Produk hanya memakai mesin virtual.
- **Mesin virtual bisa dijeda.** `run(anggaran)` kembali saat selesai, saat butuh jawaban, atau saat anggarannya habis. CLI dan web memakai antarmuka yang sama.
- **Instruksi gabungan.** Perbandingan yang diikuti lompatan dan `x = x + konstanta` masing-masing menjadi satu instruksi, karena muncul di hampir setiap perulangan.
- **WebAssembly tanpa wasm-bindgen.** Antarmukanya sekitar sepuluh fungsi yang bertukar teks JSON. Pembungkus TypeScript-nya pendek dan tidak perlu alat tambahan saat build.
- **File keluaran yang sama untuk semua platform.** `tests/expected` diperiksa oleh tes inti, tes CLI, dan tes WebAssembly. Itu cara memastikan komputer dan web berperilaku sama.
- **Playground diterbitkan lewat GitHub Pages** di `mandailang.github.io`: gratis, alamatnya pendek, dan tidak perlu layanan lain. Alamat tanpa garis miring hanya diberikan untuk repo yang bernama `mandailang.github.io`, jadi itulah nama repo ini. Workflow-nya hanya jalan bila dipicu manual. Situsnya statis dengan alamat relatif, jadi pindah hosting cukup dengan menyalin `web/dist`.
- **Mode terjemahan berupa arti di bawah kata**, bukan salinan program dalam bahasa Indonesia. Pembaca melihat kata Mandailing dan artinya sekaligus, dan programnya tetap bisa diubah.
- **Nama paket.** Per 26 Desember 2026 `mandailang` belum terdaftar di crates.io dan npm, sedangkan `mdl` sudah dipakai di keduanya. Paketnya memakai nama `mandailang`; `mdl` hanya nama perintah.
- **Perakitan rilis memakai GitHub Actions** karena macOS tidak bisa dibangun dari Windows.

## Budaya

- Contoh Dalian Na Tolu sudah ditulis tetapi disimpan di `examples/pending-review/`, tidak tampil di playground, sampai tokoh adat meninjaunya.
- Nama tiap gendang di Gordang Sambilan tidak dipakai karena sumbernya tidak sepakat.
- Tiap contoh dan kartu cerita menampilkan sumbernya. Status tinjauan dicatat di [VOCABULARY.md](VOCABULARY.md), tidak di playground, atas permintaan pemilik.
- Nama produk ditulis MandaiLang. Perintah, paket, dan repositori tetap huruf kecil.
