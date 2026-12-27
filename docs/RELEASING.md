# Merilis versi baru

Untuk pengelola proyek. Situs diterbitkan otomatis setiap ada perubahan di `main`. Panduan ini untuk paket yang bisa di-download.

## Langkah

1. Tulis perubahannya di `CHANGELOG.md`, di bawah `## 0.2.0 (belum dirilis)`. Isinya menjadi catatan rilis, disambung cara memasang dari [INSTALL-NOTES.md](INSTALL-NOTES.md).
2. Ganti semua nomor versi dan isi tanggalnya dengan satu perintah:

   ```sh
   bash scripts/prepare-release.sh 0.2.0
   ```

3. Gabungkan ke `main` dan tunggu CI lulus.
4. Buka workflow [Release](https://github.com/mandailang/mandailang/actions/workflows/release.yml), tekan **Run workflow**, dan pilih `main`. Workflow memeriksa versinya, menjalankan tes, lalu membuat draf rilis.
5. Buka drafnya di [halaman rilis](https://github.com/mandailang/mandailang/releases). Download, coba di tiap sistem yang kamu punya, lalu tekan **Publish release**. Tag `v0.2.0` dibuat saat itu juga.

Centang **Uji coba** kalau hanya ingin memeriksa paketnya. Hasilnya disimpan di halaman workflow, tidak menjadi rilis.

Kalau job macOS batal karena GitHub kehabisan mesin, tekan **Re-run failed jobs**. Kalau drafnya salah, hapus dulu sebelum menjalankan workflow lagi.

## Isi tiap rilis

| Bagian | Sumbernya |
|---|---|
| Judul, misalnya "MandaiLang 0.2.0" | nomor versi di `Cargo.toml` |
| Catatan perubahan | `CHANGELOG.md` |
| Cara memasang dan memeriksa file | `docs/INSTALL-NOTES.md` |
| Program untuk Windows, macOS, dan Linux | dibuat workflow |
| Ekstensi VS Code (`.vsix`) | dibuat workflow |
| `SHA256SUMS` dan bukti asal file | dibuat workflow |

## Memilih nomor versi

- `0.1.1`: hanya perbaikan bug.
- `0.2.0`: fitur baru, atau perubahan kata kunci dan aturan bahasa.
- `1.0.0`: bahasanya stabil dan kosakatanya sudah diperiksa penutur.

## Sesudah rilis pertama

- Ganti bagian "Di komputer" di `README.md` dan `README.en.md` dengan link ke halaman rilis.

## Yang diterbitkan dengan akun sendiri

- **Ekstensi VS Code**: unggah file `.vsix` di [Visual Studio Marketplace](https://marketplace.visualstudio.com/manage) dan [Open VSX](https://open-vsx.org). Nama penerbitnya `husniabdillah`.
- **crates.io**: opsional, dengan `cargo publish` untuk `mandailang-core`, lalu `mandailang-cli`.
