<a href="https://mandailang.pages.dev">
  <img src="brand/banner.svg" alt="MandaiLang: ngoding dalam bahasa Mandailing" width="100%">
</a>

# MandaiLang

[![CI](https://github.com/mandailang/mandailang/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/mandailang/mandailang/actions/workflows/ci.yml)
[![Lisensi MIT](https://img.shields.io/badge/lisensi-MIT-c8201e)](LICENSE)
[![Situs](https://img.shields.io/website?url=https%3A%2F%2Fmandailang.pages.dev&label=situs&up_message=online&down_message=offline&up_color=c8201e)](https://mandailang.pages.dev)

**Bahasa Indonesia** | [English](README.en.md)

MandaiLang adalah bahasa pemrograman dengan kata kunci bahasa Mandailing. Kamu belajar ngoding sambil mengenal bahasanya: arti tiap kata tampil di bawah kode, dan pesan error ditulis dalam bahasa Mandailing dengan terjemahan Indonesia.

**[Coba di browser](https://mandailang.pages.dev/editor/)** | [Belajar dari nol](https://mandailang.pages.dev/learn/) | [Contoh program](examples/README.md) | [Dokumentasi](#dokumentasi) | [Berkontribusi](CONTRIBUTING.md)

[![Beranda MandaiLang: editor dengan arti di bawah tiap kata kunci dan hasil program, di depan atap Bagas Godang yang bercahaya](docs/images/playground.png)](https://mandailang.pages.dev)

> Versi 0.1 masih versi awal. Kata kunci bisa berubah kalau ada koreksi dari penutur Mandailing.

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

Ada 23 program lain di [examples](examples/README.md), dari menyapa sampai Dijkstra dan segment tree.

## Kata kunci

| Kata | Arti sehari-hari | Di program | Contoh |
|---|---|---|---|
| `baen` | buat | membuat variabel | `baen umur = 12` |
| `tuliskon` | tuliskan | menampilkan nilai | `tuliskon "Horas"` |
| `sapai` | tanyakan | meminta jawaban | `sapai "Ise goarmu? "` |
| `anggo`, `anggo inda` | kalau, kalau tidak | jika, jika tidak | `anggo umur > 17` |
| `salolot` | selama | mengulang selama syaratnya benar | `salolot i <= 9` |
| `satiop` | setiap | mengulang untuk tiap isi | `satiop i : 1..=9` |
| `honti`, `torus` | berhenti, terus | keluar, lanjut ke putaran berikutnya | `honti` |
| `karejo` | kerja | membuat fungsi | `karejo dua_kali(n)` |
| `mulak` | pulang, kembali | mengembalikan nilai | `mulak n * 2` |
| `bontuk` | bentuk | membuat jenis nilai sendiri | `bontuk Titik(x, y)` |
| `cubo` | coba | menangani error | `cubo` |
| `pake` | pakai | memakai file lain | `pake "bantu.mdlg"` |
| `botul`, `sala`, `kosong` | betul, salah, kosong | benar, salah, tidak ada isinya | `baen siap = botul` |
| `dohot`, `sanga` | dan, atau | dan, atau | `x > 0 dohot x < 10` |
| `sidung` | selesai | menutup blok | `sidung` |

Ada 56 fungsi bawaan untuk list, map, lugut (himpunan), multiset, heap, teks, angka, bilangan besar, file, JSON, dan tanggal. Arti dan contohnya ada di [Kamus](https://mandailang.pages.dev/dictionary/), sedangkan sumber tiap kata ada di [docs/VOCABULARY.md](docs/VOCABULARY.md).

## Memakai MandaiLang

### Di browser

Buka [mandailang.pages.dev/editor](https://mandailang.pages.dev/editor/). Tidak perlu instalasi atau akun, dan programmu tidak dikirim ke server.

### Di komputer

File download belum dirilis. Untuk sekarang, pasang dari source code dengan [Rust](https://rustup.rs) 1.88 atau lebih baru:

```sh
git clone https://github.com/mandailang/mandailang.git
cd mandailang
cargo install --path crates/cli
mdl examples/hello.mdlg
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

Syntax highlighting, snippet, dan indentasi otomatis ada di [editors/vscode](editors/vscode/README.md).

## Dokumentasi

| Dokumen | Isi |
|---|---|
| [Tutorial](docs/TUTORIAL.md) | enam belas pelajaran, dari nol sampai soal lomba |
| [Contoh program](examples/README.md) | 23 program beserta konsep yang dipelajari |
| [Spesifikasi](docs/SPEC.md) | aturan lengkap bahasanya |
| [Kosakata](docs/VOCABULARY.md) | arti dan sumber tiap kata |
| [Arsitektur](docs/ARCHITECTURE.md) | cara kerja kode dan isi tiap folder |
| [Sistem desain](docs/DESIGN.md) | warna, huruf, ornamen bolang, dan logo |
| [Keputusan](docs/DECISIONS.md) | alasan di balik rancangannya |
| [Peta jalan](docs/ROADMAP.md) | yang sudah ada dan yang berikutnya |
| [Catatan perubahan](CHANGELOG.md) | yang baru di tiap versi |

## Berkontribusi

Tidak harus bisa Rust. Kamu bisa:

- [mengoreksi kata atau cerita budaya](https://github.com/mandailang/mandailang/issues/new?template=word.yml), terutama kalau kamu penutur Mandailing;
- [melaporkan bug](https://github.com/mandailang/mandailang/issues/new?template=bug.yml);
- [mengusulkan fitur atau contoh](https://github.com/mandailang/mandailang/issues/new?template=feature.yml);
- memperbaiki dokumentasi atau kode lewat pull request.

Langkahnya ada di [CONTRIBUTING.md](CONTRIBUTING.md). Semua yang ikut serta mengikuti [Kode Etik](CODE_OF_CONDUCT.md). Celah keamanan jangan ditulis di issue; ikuti [SECURITY.md](SECURITY.md).

## Kontributor

Terima kasih untuk semua yang ikut membangun MandaiLang.

<a href="https://github.com/mandailang/mandailang/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=mandailang/mandailang" alt="Foto profil para kontributor MandaiLang">
</a>

## Lisensi

[MIT](LICENSE). Kalau memakai MandaiLang di tulisan ilmiah, data sitasinya ada di [CITATION.cff](CITATION.cff).
