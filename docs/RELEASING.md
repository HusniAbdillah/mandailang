# Merilis versi baru

Untuk pengelola proyek. Situs diterbitkan otomatis setiap ada perubahan di `main`. Panduan ini untuk paket yang bisa di-download.

## Langkah

1. Ganti nomor versi di `Cargo.toml`, `web/package.json`, `editors/vscode/package.json`, dan `CITATION.cff`. Jalankan `cargo check` dan `npm install` di `web` supaya file lock ikut berubah.
2. Di `CHANGELOG.md`, ganti "belum dirilis" dengan tanggalnya, misalnya `## 0.1.0 (2027-01-15)`. Isi bagian itu menjadi catatan rilis.
3. Jalankan `cargo test --workspace`. Tesnya gagal kalau ada nomor versi yang tertinggal.
4. Gabungkan ke `main` dan tunggu CI lulus.
5. Buat tag dengan nomor versi yang sama:

   ```sh
   git tag -a v0.1.0 -m "MandaiLang 0.1.0"
   git push origin v0.1.0
   ```

6. Workflow [Packages](https://github.com/mandailang/mandailang/actions/workflows/packages.yml) membuat paket untuk Windows, macOS, dan Linux, ekstensi VS Code, dan `SHA256SUMS`, lalu menyimpannya sebagai draf rilis.
7. Buka drafnya di [halaman rilis](https://github.com/mandailang/mandailang/releases). Download, coba di tiap sistem yang kamu punya, lalu tekan **Publish release**.

Workflow yang sama bisa dijalankan tanpa tag lewat tombol **Run workflow**. Hasilnya hanya disimpan di halaman workflow, tidak menjadi rilis.

## Sesudah rilis pertama

- Ganti bagian "Di komputer" di `README.md` dan `README.en.md` dengan link ke halaman rilis.
- Paketnya belum ditandatangani, jadi Windows dan macOS menampilkan peringatan saat pertama dibuka. Tulis cara membukanya di catatan rilis.

## Yang diterbitkan dengan akun sendiri

- **Ekstensi VS Code**: unggah file `.vsix` di [Visual Studio Marketplace](https://marketplace.visualstudio.com/manage) dan [Open VSX](https://open-vsx.org). Nama penerbitnya `husniabdillah`.
- **crates.io**: opsional, dengan `cargo publish` untuk `mandailang-core`, lalu `mandailang-cli`.
