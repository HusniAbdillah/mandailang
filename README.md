<a href="https://mandailang.pages.dev">
  <img src="brand/banner.webp" alt="MandaiLang: ngoding dalam bahasa Mandailing" width="100%">
</a>

# MandaiLang

[![CI](https://github.com/mandailang/mandailang/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/mandailang/mandailang/actions/workflows/ci.yml)
[![Lisensi MIT](brand/badges/license.svg)](LICENSE)
[![Situs: mandailang.pages.dev](brand/badges/website.svg)](https://mandailang.pages.dev)
[![Ekstensi di VS Code Marketplace](brand/badges/marketplace.svg)](https://marketplace.visualstudio.com/items?itemName=husniabdillah.mandailang)

[![Rust](brand/badges/rust.svg)](crates)
[![WebAssembly](brand/badges/webassembly.svg)](crates/wasm)
[![TypeScript](brand/badges/typescript.svg)](web)
[![CodeMirror](brand/badges/codemirror.svg)](https://codemirror.net)
[![Vite](brand/badges/vite.svg)](https://vite.dev)
[![Cloudflare Pages](brand/badges/cloudflare.svg)](https://pages.cloudflare.com)

**Bahasa Indonesia** | [English](README.en.md)

MandaiLang adalah bahasa pemrograman dengan kata kunci bahasa Mandailing. Kamu belajar ngoding sambil mengenal bahasanya: arti tiap kata tampil di bawah kode, dan pesan error ditulis dalam bahasa Mandailing dengan terjemahan Indonesia.

**[Coba di browser](https://mandailang.pages.dev/editor/)** | [Belajar dari nol](https://mandailang.pages.dev/learn/) | [Pasang di komputer](https://mandailang.pages.dev/install/) | [Ekstensi VS Code](https://marketplace.visualstudio.com/items?itemName=husniabdillah.mandailang) | [Contoh program](examples/README.md) | [Dokumentasi](#dokumentasi) | [Berkontribusi](CONTRIBUTING.md)

[![Editor MandaiLang: arti tampil di bawah tiap kata kunci, dan hasil program di sebelahnya](docs/images/editor.webp)](https://mandailang.pages.dev/editor/)

- **Langsung jalan.** Editornya ada di browser, tanpa instalasi dan tanpa akun.
- **Cukup untuk lomba.** Ada map, himpunan, multiset, heap, bilangan besar, dan ekspor ke satu file C++.
- **Error yang menuntun.** Tiap error menyebut barisnya, artinya, dan saran perbaikannya.
- **Katanya bersumber.** Tiap kata dicatat bersama kamus atau penuturnya.

## Contoh

### Bertanya dan menyapa

```mandailang jawaban=Rina
baen nama = sapai "Ise goarmu? "
tuliskon "Horas, " + nama + "!"
```

```hasil
Ise goarmu? Rina
Horas, Rina!
```

*Ise goarmu?* artinya "siapa namamu?". `baen` membuat variabel, `sapai` bertanya, dan `tuliskon` menampilkan.

### Fungsi, perulangan, dan bentuk sendiri

```mandailang
bontuk Barang(nama, arga)

karejo total(belanja)
    mulak etong(gonti(belanja, karejo(b): b.arga))
sidung

baen belanja = [Barang("eme", 65000), Barang("lasiak", 12000)]
satiop b : belanja
    anggo b.arga > 50000
        tuliskon "\(b.nama) mahal"
    sidung
sidung
tuliskon "Total:", total(belanja)
```

```hasil
eme mahal
Total: 77000
```

`bontuk` membuat jenis nilai dengan nama di tiap isinya, `karejo` membuat fungsi, dan `satiop` mengulang untuk tiap isi. *Eme* artinya padi, *lasiak* cabai, dan *arga* harga.

### Pesan error

```mandailang
baen huta = "Panyabungan"
tuliskon hutaa
```

```hasil
Sala [MDL002] baris 2: inda adong goar "hutaa"
  Artinya: nama "hutaa" belum dibuat.
  Saran: Mungkin maksudnya huta?
```

Ada 25 program lain di [examples](examples/README.md), dari menyapa sampai Dijkstra dan segment tree.

## Kata kunci

| Kata | Arti sehari-hari | Di program | Contoh |
|---|---|---|---|
| `baen` | buat | membuat variabel | `baen umur = 12` |
| `totop` | tetap | membuat nilai yang tidak bisa diganti | `totop PI = 3.14` |
| `tuliskon` | tuliskan | menampilkan nilai | `tuliskon "Horas"` |
| `sapai` | tanyakan | meminta jawaban | `sapai "Ise goarmu? "` |
| `anggo`, `anggo inda` | kalau, kalau tidak | jika, jika tidak | `anggo umur > 17` |
| `ligi`, `cocok` | lihat, cocok | memilih blok menurut suatu nilai | `cocok 6, 7` |
| `salolot` | selama | mengulang selama syaratnya benar | `salolot i <= 9` |
| `ulaki` | ulangi | mengulang, paling sedikit sekali | `sidung salolot i < 9` |
| `satiop` | setiap | mengulang untuk tiap isi | `satiop i : 1..=9` |
| `saima`, `patorus` | sudah cukup, teruskan | keluar, lanjut ke putaran berikutnya | `saima` |
| `karejo` | kerja | membuat fungsi | `karejo dua_kali(n)` |
| `mulak` | pulang, kembali | mengembalikan nilai | `mulak n * 2` |
| `bontuk` | bentuk | membuat jenis nilai sendiri | `bontuk Titik(x, y)` |
| `cubo` | coba | menangani error | `cubo` |
| `pake` | pakai | memakai file lain | `pake "bantu.mdlg"` |
| `botul`, `sala`, `kosong` | betul, salah, kosong | benar, salah, tidak ada isinya | `baen siap = botul` |
| `dohot`, `sanga` | dan, atau | dan, atau | `x > 0 dohot x < 10` |
| `sidung` | selesai | menutup blok | `sidung` |

Ada 59 fungsi bawaan untuk list, map, lugut (himpunan), multiset, heap, teks, angka, bilangan besar, file, JSON, dan tanggal. Arti dan contohnya ada di [Kamus](https://mandailang.pages.dev/dictionary/), sedangkan sumber tiap kata ada di [docs/VOCABULARY.md](docs/VOCABULARY.md).

## Memakai MandaiLang

### Di browser

Buka [mandailang.pages.dev/editor](https://mandailang.pages.dev/editor/). Tidak perlu instalasi atau akun, dan programmu tidak dikirim ke server.

### Di komputer

Ikuti [langkah untuk sistemmu](https://mandailang.pages.dev/install/), atau download paketnya di [halaman rilis](https://github.com/mandailang/mandailang/releases/latest). Ekstrak, buka terminal di folder `mandailang`, lalu jalankan contoh pertama:

```sh
./mdl examples/hello.mdlg
```

Atau pasang dari source code dengan [Rust](https://rustup.rs) 1.88 atau lebih baru:

```sh
cargo install --git https://github.com/mandailang/mandailang mandailang-cli
```

| Perintah | Fungsi |
|---|---|
| `mdl file.mdlg` | menjalankan program |
| `mdl` | membuka mode interaktif |
| `mdl uji file.mdlg` | mencocokkan program dengan contoh input dan output soal |
| `mdl cpp file.mdlg` | mengubah program menjadi satu file C++ |
| `mdl fmt file.mdlg` | merapikan indentasi |
| `mdl poda` | menampilkan Poda Na Lima |

### Di VS Code

Pasang [MandaiLang dari Marketplace](https://marketplace.visualstudio.com/items?itemName=husniabdillah.mandailang), atau cari "MandaiLang" di panel Extensions. Ekstensinya memberi syntax highlighting, snippet, dan indentasi otomatis.

```sh
code --install-extension husniabdillah.mandailang
```

[![Program MandaiLang di VS Code, dengan kata kunci berwarna](docs/images/vscode.png)](https://marketplace.visualstudio.com/items?itemName=husniabdillah.mandailang)

## Dokumentasi

| Dokumen | Isi |
|---|---|
| [Tutorial](docs/TUTORIAL.md) | sembilan belas pelajaran, dari nol sampai soal lomba |
| [Contoh program](examples/README.md) | 25 program beserta konsep yang dipelajari |
| [Spesifikasi](docs/SPEC.md) | aturan lengkap bahasanya |
| [Kosakata](docs/VOCABULARY.md) | arti dan sumber tiap kata |
| [Arsitektur](docs/ARCHITECTURE.md) | cara kerja kode dan isi tiap folder |
| [Sistem desain](docs/DESIGN.md) | warna, huruf, ornamen bolang, dan logo |
| [Keputusan](docs/DECISIONS.md) | alasan di balik rancangannya |
| [Peta jalan](docs/ROADMAP.md) | yang sudah ada dan yang berikutnya |
| [Catatan perubahan](CHANGELOG.md) | yang baru di tiap versi |

## Dibuat dengan

Intinya ditulis dengan Rust tanpa library luar. Kode yang sama menjadi perintah `mdl` dan modul WebAssembly di situs, jadi hasil program selalu sama di keduanya. Penjelasan lengkapnya ada di [Arsitektur](docs/ARCHITECTURE.md).

## Berkontribusi

Tidak harus bisa Rust. Kamu bisa:

- [mengoreksi kata atau cerita budaya](https://github.com/mandailang/mandailang/issues/new?template=word.yml), terutama kalau kamu penutur Mandailing
- [melaporkan bug](https://github.com/mandailang/mandailang/issues/new?template=bug.yml)
- [mengusulkan fitur atau contoh](https://github.com/mandailang/mandailang/issues/new?template=feature.yml)
- memperbaiki dokumentasi atau kode lewat pull request

Langkahnya ada di [CONTRIBUTING.md](CONTRIBUTING.md). Semua yang ikut serta mengikuti [Kode Etik](CODE_OF_CONDUCT.md). Celah keamanan jangan ditulis di issue. Ikuti [SECURITY.md](SECURITY.md).

## Kontributor

Terima kasih untuk semua yang ikut membangun MandaiLang.

<a href="https://github.com/mandailang/mandailang/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=mandailang/mandailang" alt="Foto profil para kontributor MandaiLang">
</a>

## Lisensi

[MIT](LICENSE). Kalau memakai MandaiLang di tulisan ilmiah, data sitasinya ada di [CITATION.cff](CITATION.cff).
