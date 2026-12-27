<a href="https://mandailang.pages.dev">
  <img src="brand/banner.svg" alt="MandaiLang" width="100%">
</a>

# MandaiLang

[![CI](https://github.com/mandailang/mandailang/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/mandailang/mandailang/actions/workflows/ci.yml)
[![MIT license](https://img.shields.io/badge/license-MIT-c8201e)](LICENSE)
[![Website](https://img.shields.io/website?url=https%3A%2F%2Fmandailang.pages.dev&label=website&up_message=online&down_message=offline&up_color=c8201e)](https://mandailang.pages.dev)

[Bahasa Indonesia](README.md) | **English**

MandaiLang is a programming language whose keywords are in Mandailing, a language of North Sumatra, Indonesia. It teaches programming and the language together: the meaning of each word appears under the code, and errors come in Mandailing with an Indonesian translation.

**[Try it in the browser](https://mandailang.pages.dev/editor/)** | [Examples](examples/README.md) | [Contributing](CONTRIBUTING.md#in-english)

[![The MandaiLang home page: an editor with the meaning under each keyword and the output of the program](docs/images/playground.png)](https://mandailang.pages.dev)

The website and the documentation are in Indonesian, because most of the learners are. This page covers what you need to try the language and to contribute.

> Version 0.1 is an early version. Keywords may change when Mandailing speakers correct them.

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

A function, a loop, and a list:

```mandailang
karejo total(arga)
    baen jumlah = 0
    baen i = 0
    salolot i < bahat(arga)
        jumlah = jumlah + arga[i]
        i = i + 1
    sidung
    mulak jumlah
sidung

tuliskon total([65000, 12000, 8000])
```

```hasil
85000
```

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
| `tuliskon` | write | print a value |
| `sapai` | ask | read an answer |
| `anggo`, `anggo inda` | if, if not | if, else |
| `salolot` | as long as | while |
| `karejo` | work | define a function |
| `mulak` | go home, return | return a value |
| `botul`, `sala` | right, wrong | true, false |
| `dohot`, `sanga` | and, or | and, or |
| `sidung` | finished | end a block |

The built-in functions are `tulisan` (to text), `angko` (to number), `parbaeni` (random integer), `bahat` (length), and `tamba` (append). The source of every word is in [docs/VOCABULARY.md](docs/VOCABULARY.md).

## Installing

There are no downloads yet. Install from source with [Rust](https://rustup.rs) 1.88 or newer:

```sh
git clone https://github.com/mandailang/mandailang.git
cd mandailang
cargo install --path crates/cli
mdl examples/hello.mdlg
```

`mdl` alone opens an interactive session, and `mdl fmt file.mdlg` tidies the indentation. The VS Code extension is in [editors/vscode](editors/vscode/README.md).

## Contributing

Issues and pull requests in English are welcome. Start with [Contributing, in English](CONTRIBUTING.md#in-english). Please report security problems privately, as described in [SECURITY.md](SECURITY.md).

## Contributors

<a href="https://github.com/mandailang/mandailang/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=mandailang/mandailang" alt="Profile pictures of the MandaiLang contributors">
</a>

## License

[MIT](LICENSE)
