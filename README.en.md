<a href="https://mandailang.pages.dev">
  <img src="brand/banner.webp" alt="MandaiLang" width="100%">
</a>

# MandaiLang

[![CI](https://github.com/mandailang/mandailang/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/mandailang/mandailang/actions/workflows/ci.yml)
[![MIT license](brand/badges/license.svg)](LICENSE)
[![Website: mandailang.pages.dev](brand/badges/website.svg)](https://mandailang.pages.dev)
[![Extension on the VS Code Marketplace](brand/badges/marketplace.svg)](https://marketplace.visualstudio.com/items?itemName=husniabdillah.mandailang)

[![Rust](brand/badges/rust.svg)](crates)
[![WebAssembly](brand/badges/webassembly.svg)](crates/wasm)
[![TypeScript](brand/badges/typescript.svg)](web)
[![CodeMirror](brand/badges/codemirror.svg)](https://codemirror.net)
[![Vite](brand/badges/vite.svg)](https://vite.dev)
[![Cloudflare Pages](brand/badges/cloudflare.svg)](https://pages.cloudflare.com)

[Bahasa Indonesia](README.md) | **English**

MandaiLang is a programming language whose keywords are in Mandailing, a language of North Sumatra, Indonesia. It teaches programming and the language together: the meaning of each word appears under the code, and errors come in Mandailing with an Indonesian translation.

**[Try it in the browser](https://mandailang.pages.dev/editor/)** | [Download](https://github.com/mandailang/mandailang/releases/latest) | [VS Code extension](https://marketplace.visualstudio.com/items?itemName=husniabdillah.mandailang) | [Examples](examples/README.md) | [Contributing](CONTRIBUTING.md#in-english)

[![The MandaiLang editor, with the meaning under each keyword and the output next to it](docs/images/editor.webp)](https://mandailang.pages.dev/editor/)

The website and the documentation are in Indonesian, because most of the learners are. This page covers what you need to try the language and to contribute.

## Examples

Ask for a name, then greet:

```mandailang jawaban=Rina
baen nama = sapai "Ise goarmu? "
tuliskon "Horas, " + nama + "!"
```

```hasil
Ise goarmu? Rina
Horas, Rina!
```

*Ise goarmu?* means "what is your name?", and *horas* is a greeting.

A record type, a function, and a loop:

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

*Eme* is rice, *lasiak* is chili, and *mahal* is expensive.

An error, with its translation and a suggestion:

```mandailang
baen huta = "Panyabungan"
tuliskon hutaa
```

```hasil
Sala [MDL002] baris 2: inda adong goar "hutaa"
  Artinya: nama "hutaa" belum dibuat.
  Saran: Mungkin maksudnya huta?
```

It says that the name "hutaa" does not exist, and asks whether you meant "huta".

## Keywords

| Word | Everyday meaning | In a program |
|---|---|---|
| `baen` | make | declare a variable |
| `totop` | fixed | declare a constant |
| `tuliskon` | write | print a value |
| `sapai` | ask | read an answer |
| `anggo`, `anggo inda` | if, if not | if, else |
| `ligi`, `cocok` | look, fit | switch, case |
| `salolot` | as long as | while |
| `ulaki` | do it again | do-while |
| `satiop` | each | for each |
| `saima`, `patorus` | that is enough, carry on | break, continue |
| `karejo` | work | define a function |
| `mulak` | go home, return | return a value |
| `bontuk` | shape | define a record type |
| `cubo` | try | handle an error |
| `pake` | use | include another file |
| `botul`, `sala`, `kosong` | right, wrong, empty | true, false, null |
| `dohot`, `sanga` | and, or | and, or |
| `sidung` | finished | end a block |

There are 59 built-in functions for lists, maps, sets, multisets, heaps, text, numbers, big integers, files, JSON, and dates. Common terms such as `sqrt` and `map` stay in English. The source of every word is in [docs/VOCABULARY.md](docs/VOCABULARY.md).

## Installing

Download the package for Windows, macOS, or Linux from the [releases page](https://github.com/mandailang/mandailang/releases/latest). Extract it, open a terminal in the `mandailang` folder, and run the first example:

```sh
./mdl examples/hello.mdlg
```

Or install from source with [Rust](https://rustup.rs) 1.88 or newer:

```sh
cargo install --git https://github.com/mandailang/mandailang mandailang-cli
```

`mdl` alone opens an interactive session, `mdl fmt file.mdlg` tidies the indentation, `mdl uji file.mdlg` checks a program against sample inputs and outputs, and `mdl cpp file.mdlg` turns it into a single C++ file. The VS Code extension is on the [Marketplace](https://marketplace.visualstudio.com/items?itemName=husniabdillah.mandailang).

## Built with

The core is written in Rust without any dependencies. The same code becomes the `mdl` command and the WebAssembly module on the website, so programs behave the same in both.

## Contributing

Issues and pull requests in English are welcome. Start with [Contributing, in English](CONTRIBUTING.md#in-english). Please report security problems privately, as described in [SECURITY.md](SECURITY.md).

## Contributors

<a href="https://github.com/mandailang/mandailang/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=mandailang/mandailang" alt="Profile pictures of the MandaiLang contributors">
</a>

## License

[MIT](LICENSE)
