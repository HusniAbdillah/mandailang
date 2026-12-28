## Memasang

| Sistem | File |
|---|---|
| Windows | `mandailang-VERSION-x86_64-pc-windows-msvc.zip` |
| macOS dengan Apple Silicon (M1 ke atas) | `mandailang-VERSION-aarch64-apple-darwin.tar.gz` |
| macOS dengan Intel | `mandailang-VERSION-x86_64-apple-darwin.tar.gz` |
| Linux | `mandailang-VERSION-x86_64-unknown-linux-musl.tar.gz` |
| Linux ARM, misalnya Raspberry Pi 64-bit | `mandailang-VERSION-aarch64-unknown-linux-musl.tar.gz` |
| VS Code | `mandailang-VERSION.vsix` |

Ekstrak filenya, buka terminal di folder `mandailang`, lalu jalankan contoh program:

```sh
./mdl examples/hello.mdlg
```

Supaya `mdl` bisa dipanggil dari folder mana pun, tambahkan folder itu ke `PATH`.

Paket ini belum ditandatangani, jadi sistem operasi bisa memperingatkanmu saat pertama membukanya:

- **Windows**: pilih **More info**, lalu **Run anyway**.
- **macOS**: jalankan `xattr -d com.apple.quarantine mdl` di folder itu.

Untuk VS Code, pasang [MandaiLang dari Marketplace](https://marketplace.visualstudio.com/items?itemName=husniabdillah.mandailang). Tanpa internet, buka panel Extensions, pilih **Install from VSIX...** di menu titik tiga, lalu pilih file `.vsix`-nya.

## Memeriksa file

`SHA256SUMS` berisi checksum tiap file. Dengan [GitHub CLI](https://cli.github.com), kamu juga bisa memastikan bahwa file itu dibuat dari repositori ini:

```sh
gh attestation verify NAMA_FILE --repo mandailang/mandailang
```
