# Berkontribusi ke MandaiLang

Terima kasih sudah mau membantu. Kontribusi kecil juga berarti, misalnya satu kata yang dikoreksi atau satu kalimat yang diperjelas. Dengan ikut serta, kamu setuju mengikuti [Kode Etik](CODE_OF_CONDUCT.md).

[In English](#in-english)

## Pilih yang cocok

| Kamu ingin | Mulai dari |
|---|---|
| mengoreksi kata atau cerita budaya | [formulir koreksi](https://github.com/mandailang/mandailang/issues/new?template=word.yml), tidak perlu bisa ngoding |
| melaporkan bug | [formulir bug](https://github.com/mandailang/mandailang/issues/new?template=bug.yml) |
| mengusulkan fitur atau contoh | [formulir usulan](https://github.com/mandailang/mandailang/issues/new?template=feature.yml) |
| bertanya | [formulir pertanyaan](https://github.com/mandailang/mandailang/issues/new?template=question.yml) |
| memperbaiki kode atau dokumentasi | langkah di bawah ini |
| melaporkan celah keamanan | [SECURITY.md](SECURITY.md), jangan lewat issue |

Untuk perubahan besar, seperti kata kunci baru atau perubahan tata bahasa, buka issue dulu supaya arahnya disepakati sebelum kamu menulis kode. Perbaikan kecil boleh langsung lewat pull request.

## Menyiapkan komputer

Yang diperlukan:

- [Git](https://git-scm.com)
- [Rust](https://rustup.rs) 1.88 atau lebih baru
- [Node.js](https://nodejs.org) 22 atau lebih baru, hanya untuk mengubah situs

Fork repo ini di GitHub, lalu ganti `NAMAMU` dengan nama akunmu:

```sh
git clone https://github.com/NAMAMU/mandailang.git
cd mandailang
cargo run --bin mdl -- examples/hello.mdlg
```

Untuk menjalankan situsnya:

```sh
rustup target add wasm32-unknown-unknown
cd web
npm ci
npm run wasm
npm run dev
```

Buka alamat yang muncul di terminal. Jalankan `npm run wasm` lagi setiap kali kode Rust berubah.

## Alur kerja

1. Buat branch baru dari `main`, misalnya `git switch -c fix-list-error`.
2. Buat perubahannya, beserta tes yang membuktikannya.
3. Jalankan pemeriksaan di bawah.
4. Commit, push ke fork-mu, lalu buka pull request ke `main`.

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Kalau `g++` terpasang, tesnya juga menjalankan program lewat ekspor C++. Tanpa itu, bagian tersebut dilewati dan tetap diperiksa di pull request.

Kalau kamu mengubah `web`, `examples`, `docs`, atau kode Rust yang dipakai situs, jalankan juga:

```sh
cd web
npm run build
npm test
```

Pemeriksaan yang sama berjalan otomatis di pull request. Kalau gagal dan kamu bingung sebabnya, tulis saja di pull request.

## Mengubah atau menambah kata

Kata Mandailing perlu bukti, karena bahasa ini dekat dengan bahasa Batak lain tetapi tidak sama. Sertakan salah satu dari ini:

- kamus atau karya akademik, dengan nomor halaman;
- keterangan penutur Mandailing, dengan daerah asalnya.

Setelah katanya disepakati, ubah di tempat-tempat ini:

| File | Isi |
|---|---|
| `docs/VOCABULARY.md` | arti, sumber, dan tingkat keyakinan |
| `crates/core/src/syntax/lexer.rs` atau `crates/core/src/runtime/builtins/` | daftar kata kunci atau fungsi bawaan |
| `crates/core/src/content/glossary.rs` | isi Kamus dan arti di bawah kode |
| `crates/core/src/diagnostics/suggest.rs` | kata lama, supaya pesan error menyebut gantinya |
| `web/src/share/upgrade.ts` | kata lama, supaya link lama tetap jalan |
| `editors/vscode/syntaxes/mandailang.tmLanguage.json` | syntax highlighting |
| `examples`, `docs/TUTORIAL.md`, `docs/SPEC.md`, `README.md`, `README.en.md` | program yang memakainya |

Tes akan gagal kalau kamus, ekstensi VS Code, atau salah satu contoh tertinggal.

Istilah adat dan sakral tidak dipakai sebagai kata kunci, nama error, atau lelucon.

## Menambah contoh program

1. Buat `examples/nama-program.mdlg`. Nama file memakai bahasa Inggris, judul dan isinya bahasa Indonesia atau Mandailing.
2. Awali dengan keterangan ini:

   ```
   # title: Judul yang tampil di situs
   # about: Satu kalimat tentang isinya.
   # source: Sumber kata atau fakta budaya yang dipakai.
   ```

3. Kalau programnya bertanya, tulis jawabannya di `tests/input/nama-program.in`, satu per baris.
4. Buat file output-nya, lalu periksa apakah isinya benar:

   ```sh
   UPDATE_EXPECTED=1 cargo test --package mandailang-core --test programs
   ```

   Di PowerShell:

   ```powershell
   $env:UPDATE_EXPECTED = 1; cargo test --package mandailang-core --test programs; Remove-Item Env:UPDATE_EXPECTED
   ```

5. Masukkan ke kelompoknya di `web/src/content/examples.ts` dan ke tabel di `examples/README.md`.

## Gaya penulisan

- Komentar, nama file, dan nama di dalam kode memakai bahasa Inggris. Komentar menjelaskan alasan, bukan mengulang isi kode.
- Teks yang dibaca pengguna memakai bahasa Indonesia sehari-hari, ditambah bahasa Mandailing kalau ada sumbernya. Istilah yang sudah umum, seperti *browser*, *input*, dan *list*, tidak perlu diterjemahkan.
- Pesan error selalu berisi tiga hal: masalahnya, artinya, dan saran perbaikan.
- Inti bahasanya tidak memakai library Rust dari luar. Alasannya ada di [docs/DECISIONS.md](docs/DECISIONS.md).
- Satu commit berisi satu perubahan. Pesannya memakai bahasa Inggris dengan format [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/), misalnya `fix(core): point the error at the opening bracket`.

Peta kode ada di [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md), dan aturan tampilan di [docs/DESIGN.md](docs/DESIGN.md).

## Setelah pull request dibuka

Pengelola akan meninjau, dan mungkin meminta perubahan. Kalau seminggu belum ada kabar, silakan komentar untuk mengingatkan. Kontribusimu diterbitkan dengan [lisensi MIT](LICENSE), dan namamu tampil otomatis di daftar kontributor README.

## In English

Issues and pull requests in English are welcome.

1. Fork and clone the repository. You need [Rust](https://rustup.rs) 1.88 or newer, and [Node.js](https://nodejs.org) 22 or newer if you change the website.
2. For anything large, such as a new keyword, open an issue first.
3. Create a branch, make the change, and add a test for it.
4. Run the checks, then open a pull request to `main`:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
rustup target add wasm32-unknown-unknown
cd web
npm ci
npm run build
npm test
```

Code, comments, file names, and commit messages are in English. Text that users read is in Indonesian; write it in English if you cannot, and a maintainer will translate it. A change to a Mandailing word needs a source: a dictionary, an academic work, or a speaker and their region.
