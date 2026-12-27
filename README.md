<a href="https://mandailang.pages.dev">
  <img src="brand/banner.svg" alt="MandaiLang: ngoding dalam bahasa Mandailing" width="100%">
</a>

# MandaiLang

Bahasa pemrograman dengan kata kunci bahasa Mandailing, untuk pemula sampai developer ahli. Tujuannya mengenalkan bahasa Mandailing lewat ngoding.

**[Coba di mandailang.pages.dev](https://mandailang.pages.dev)**. Programnya langsung jalan di peramban, tanpa instalasi dan tanpa akun.

*A programming language whose keywords are in Mandailing, a language of North Sumatra, Indonesia. Errors come in Mandailing with an Indonesian translation. Try it at [mandailang.pages.dev](https://mandailang.pages.dev).*

## Contoh

```
baen nama = sapai "Ise goarmu? "

baen i = 1
salolot i <= 3
    tuliskon "Horas, " + nama + "!"
    i = i + 1
sidung
```

Program ini menanyakan nama, lalu menyapa tiga kali.

[![Playground MandaiLang: editor dengan arti di bawah tiap kata kunci, hasil program, dan pelajaran](docs/images/playground.png)](https://mandailang.pages.dev)

## Kata kunci

| Kata | Arti sehari-hari | Di program |
|---|---|---|
| `baen` | buat | membuat variabel |
| `tuliskon` | tuliskan | menampilkan nilai |
| `sapai` | tanyakan | meminta jawaban |
| `anggo`, `anggo inda` | kalau, kalau tidak | jika, jika tidak |
| `salolot` | selama | mengulang |
| `karejo`, `mulak` | kerja, kembali | fungsi, kembalikan nilai |
| `botul`, `sala` | betul, salah | benar, salah |
| `dohot`, `sanga` | dan, atau | dan, atau |
| `sidung` | selesai | menutup blok |

Sumber tiap kata ada di [docs/VOCABULARY.md](docs/VOCABULARY.md).

## Memakai di komputer

Paket unduhan belum dirilis. Untuk sekarang, pasang dari kode sumber dengan [Rust](https://rustup.rs) 1.88 atau lebih baru.

```
git clone https://github.com/mandailang/mandailang.git
cd mandailang
cargo install --path crates/cli
mdl examples/hello.mdlg
```

| Perintah | Fungsi |
|---|---|
| `mdl file.mdlg` | menjalankan program |
| `mdl` | mode interaktif |
| `mdl poda` | menampilkan Poda Na Lima |
| `mdl fmt file.mdlg` | merapikan indentasi |

Pewarnaan sintaks untuk VS Code ada di [editors/vscode](editors/vscode).

## Menjalankan playground sendiri

Perlu Node.js 22 atau lebih baru dan target WebAssembly untuk Rust.

```
rustup target add wasm32-unknown-unknown
cd web
npm install
npm run wasm
npm run dev
```

`npm run build` menghasilkan situs statis di `web/dist` yang bisa ditaruh di hosting mana pun. Cloudflare Pages membangunnya dengan `scripts/build-site.sh`.

## Dokumentasi

- [Tutorial](docs/TUTORIAL.md): sembilan langkah dari nol
- [Spesifikasi](docs/SPEC.md): aturan lengkap bahasanya
- [Kosakata](docs/VOCABULARY.md): arti dan sumber tiap kata
- [Sistem desain](docs/DESIGN.md): warna, huruf, ornamen bolang, dan logo
- [Keputusan](docs/DECISIONS.md): alasan di balik rancangannya

## Mengembangkan

```
crates/core      lexer, parser, kompilator, mesin virtual, perapi
crates/cli       perintah mdl dan mandailang
crates/wasm      antarmuka WebAssembly
web              playground
editors/vscode   ekstensi VS Code
examples         contoh program, juga tampil di playground
brand            logo dan gambar merek
tests            program acuan dan keluaran yang diharapkan
```

Sebelum mengirim perubahan, jalankan:

```
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cd web && npm run build && npm test
```

Keluaran di `tests/expected` diperiksa di komputer dan di WebAssembly, jadi keduanya selalu berperilaku sama. Kalau perubahan keluaran memang disengaja, jalankan `UPDATE_EXPECTED=1 cargo test --package mandailang-core --test programs`, lalu periksa selisihnya.

## Mengoreksi kata

Koreksi dari penutur Mandailing sangat dinanti. [Tulis di sini](https://github.com/mandailang/mandailang/issues/new) kata yang keliru, bentuk yang benar, dan daerah asalmu. Yang paling perlu dijawab ada di [daftar pertanyaan](docs/VOCABULARY.md#daftar-pertanyaan-untuk-peninjau).

## Lisensi

[MIT](LICENSE)
