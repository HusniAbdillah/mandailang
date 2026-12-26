<p>
  <img src="web/public/icon.svg" alt="" width="96" height="96">
</p>

# MandaiLang

Bahasa pemrograman dengan kata kunci bahasa Mandailing, untuk pemula sampai developer ahli. Tujuannya mengenalkan bahasa Mandailing lewat ngoding.

Coba langsung di browser: <https://mandailang.github.io/>

*A programming language whose keywords are in Mandailing, a language of North Sumatra, Indonesia. Errors come in Mandailing with an Indonesian translation.*

```
baen nama = sapai "Ise goarmu? "

baen i = 1
salolot i <= 3
    suratkon "Horas, " + nama + "!"
    i = i + 1
sidung
```

| Kata | Arti sehari-hari | Di program |
|---|---|---|
| `baen` | buat | membuat variabel |
| `suratkon` | tuliskan | menampilkan nilai |
| `sapai` | tanyakan | meminta jawaban |
| `anggo`, `anggo inda` | kalau, kalau tidak | jika, jika tidak |
| `salolot` | selama | mengulang |
| `karejo`, `mulak` | kerja, kembali | fungsi, kembalikan nilai |
| `tutu`, `gabus` | benar, bohong | benar, salah |
| `dohot`, `sanga` | dan, atau | dan, atau |
| `sidung` | selesai | menutup blok |

Sumber tiap kata ada di [docs/VOCABULARY.md](docs/VOCABULARY.md).

## Memakai di komputer

Perlu [Rust](https://rustup.rs) 1.88 atau lebih baru.

```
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

## Playground

Perlu Node.js 22 atau lebih baru dan target WebAssembly untuk Rust.

```
rustup target add wasm32-unknown-unknown
cd web
npm install
npm run wasm
npm run dev
```

`npm run build` menghasilkan situs statis di `web/dist` yang bisa ditaruh di hosting mana pun. Di mesin tanpa Rust, jalankan `scripts/build-site.sh` dari akar repo.

## Dokumentasi

- [Tutorial](docs/TUTORIAL.md): sembilan langkah dari nol
- [Spesifikasi](docs/SPEC.md): aturan lengkap bahasanya
- [Kosakata](docs/VOCABULARY.md): arti dan sumber tiap kata
- [Keputusan](docs/DECISIONS.md): alasan di balik desainnya

## Mengembangkan

```
crates/core      lexer, parser, kompilator, mesin virtual, perapi
crates/cli       perintah mdl dan mandailang
crates/wasm      antarmuka WebAssembly
web              playground
editors/vscode   ekstensi VS Code
examples         contoh program, juga tampil di playground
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

Koreksi dari penutur Mandailing sangat dinanti, terutama untuk [daftar pertanyaan di kosakata](docs/VOCABULARY.md#daftar-pertanyaan-untuk-peninjau).

## Lisensi

[MIT](LICENSE)
