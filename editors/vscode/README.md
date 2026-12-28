# MandaiLang for Visual Studio Code

[MandaiLang](https://mandailang.pages.dev) is a programming language whose keywords come from Mandailing, a language spoken in North Sumatra, Indonesia. This extension adds support for `.mdlg` files.

![A MandaiLang program in VS Code, with its Mandailing keywords highlighted](https://raw.githubusercontent.com/mandailang/mandailang/main/docs/images/vscode.png)

*Bahasa Indonesia: ekstensi ini untuk menulis program MandaiLang di VS Code. Panduannya ada di [mandailang.pages.dev/install](https://mandailang.pages.dev/install/).*

## Features

- **Syntax highlighting** for keywords, built-in functions, text, numbers, and comments
- **Snippets** for the common shapes of a program
- **Automatic indentation** when a block opens or closes with `sidung`
- **Folding** for functions, loops, and conditions
- **Brackets and quotes** that close themselves, and `Ctrl+/` to turn lines into comments

## Install

Search for "MandaiLang" in the Extensions view, or run:

```sh
code --install-extension husniabdillah.mandailang
```

## Your first program

Create a file called `hello.mdlg`:

```mandailang
baen goar = sapai "Ise goarmu? "

satiop i : 1..=3
    tuliskon "Horas, " + goar + "!"
sidung
```

It asks for a name (*Ise goarmu?* means "What is your name?") and greets that person three times.

This extension helps you write programs. To run them, use one of these:

- **In the browser**: paste the program into the [online editor](https://mandailang.pages.dev/editor/). There is nothing to install.
- **On your computer**: [download `mdl`](https://mandailang.pages.dev/install/), then run `mdl hello.mdlg` in the VS Code terminal.

## Snippets

Type the prefix and pick a snippet from the list.

| Prefix | Inserts |
|---|---|
| `baen` | a variable |
| `totop` | a constant |
| `sapai` | a question to the user |
| `anggo` | a condition |
| `anggo inda` | a condition with an alternative |
| `ligi` | a choice between several values |
| `satiop` | a loop over numbers or a list, or over the pairs of a map |
| `salolot` | a loop that runs while a condition holds |
| `ulaki` | a loop that runs at least once |
| `karejo` | a function, with or without a name |
| `bontuk` | a type with named fields |
| `cubo` | a block that handles errors |

## Keywords

| MandaiLang | Everyday meaning | In other languages |
|---|---|---|
| `baen` | make | `let` |
| `totop` | fixed | `const` |
| `tuliskon` | write | `print` |
| `sapai` | ask | `input` |
| `anggo`, `anggo inda` | if, if not | `if`, `else` |
| `ligi`, `cocok` | look, fit | `switch`, `case` |
| `salolot` | as long as | `while` |
| `ulaki` | do it again | `do` |
| `satiop` | every | `for` |
| `saima`, `patorus` | that is enough, carry on | `break`, `continue` |
| `karejo`, `mulak` | work, go home | `function`, `return` |
| `bontuk` | shape | `struct` |
| `cubo` | try | `try` |
| `pake` | use | `import` |
| `botul`, `sala`, `kosong` | right, wrong, empty | `true`, `false`, `null` |
| `dohot`, `sanga` | and, or | `and`, `or` |
| `sidung` | finished | `end` |

Every word is listed with its meaning, script, and source in the [dictionary](https://mandailang.pages.dev/dictionary/) (in Indonesian).

## Learn more

- [Lessons](https://mandailang.pages.dev/learn/), from the first line to competitive programming
- [Example programs](https://mandailang.pages.dev/examples/)
- [Language reference](https://mandailang.pages.dev/reference/)
- [Source code](https://github.com/mandailang/mandailang)

The website is in Indonesian. The [English overview](https://github.com/mandailang/mandailang/blob/main/README.en.md) is on GitHub.

## Feedback

Found a mistake or missing something? [Open an issue](https://github.com/mandailang/mandailang/issues). The extension collects no data and is released under the [MIT license](https://github.com/mandailang/mandailang/blob/main/LICENSE).
