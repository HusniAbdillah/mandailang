# Merilis versi baru

Untuk pengelola proyek. Situs diterbitkan otomatis setiap ada perubahan di `main`. Panduan ini untuk paket yang bisa di-download.

## Langkah

1. Tulis perubahannya di `CHANGELOG.md`, di bawah `## 1.1.0 (belum dirilis)`. Isinya menjadi catatan rilis, disambung cara memasang dari [INSTALL-NOTES.md](INSTALL-NOTES.md).
2. Ganti semua nomor versi dan isi tanggalnya dengan satu perintah:

   ```sh
   bash scripts/prepare-release.sh 1.1.0
   ```

3. Gabungkan ke `main` dan tunggu CI lulus.
4. Buka workflow [Release](https://github.com/mandailang/mandailang/actions/workflows/release.yml), tekan **Run workflow**, dan pilih `main`. Workflow memeriksa versinya, menjalankan tes, lalu membuat draf rilis.
5. Buka drafnya di [halaman rilis](https://github.com/mandailang/mandailang/releases). Download, coba di tiap sistem yang kamu punya, lalu tekan **Publish release**. Tag `v1.1.0` dibuat saat itu juga.

Centang **Uji coba** kalau hanya ingin memeriksa paketnya. Hasilnya disimpan di halaman workflow, tidak menjadi rilis.

Kalau job macOS batal karena GitHub kehabisan mesin, tekan **Re-run failed jobs**. Kalau drafnya salah, hapus dulu sebelum menjalankan workflow lagi.

## Isi tiap rilis

| Bagian | Sumbernya |
|---|---|
| Judul, misalnya "MandaiLang 1.1.0" | nomor versi di `Cargo.toml` |
| Catatan perubahan | `CHANGELOG.md` |
| Cara memasang dan memeriksa file | `docs/INSTALL-NOTES.md` |
| Program untuk Windows, macOS, dan Linux | dibuat workflow |
| Ekstensi VS Code (`.vsix`) | dibuat workflow |
| `SHA256SUMS` dan bukti asal file | dibuat workflow |

## Memilih nomor versi

- `1.0.1`: hanya perbaikan bug.
- `1.1.0`: fitur baru, dan program lama tetap jalan.
- `2.0.0`: ada kata kunci atau aturan bahasa yang berubah, sehingga program lama perlu disesuaikan.

## Yang diterbitkan dengan akun sendiri

- **Ekstensi VS Code**: unggah file `.vsix` di [Visual Studio Marketplace](https://marketplace.visualstudio.com/manage) dan [Open VSX](https://open-vsx.org). Nama penerbitnya `husniabdillah`.
- **crates.io**: opsional, dengan `cargo publish` untuk `mandailang-core`, lalu `mandailang-cli`.

## Tanda tangan paket

Tiap rilis sudah punya bukti asal dari GitHub, yang bisa diperiksa dengan `gh attestation verify`. Bukti itu tidak dibaca oleh Windows dan macOS, jadi keduanya masih menampilkan peringatan saat `mdl` pertama dibuka. Untuk menghilangkannya, paket perlu ditandatangani dengan sertifikat atas nama pengelola:

| Sistem | Jalurnya | Biaya |
|---|---|---|
| Windows | [SignPath Foundation](https://signpath.org/terms), khusus proyek open source. Nama penerbit yang tampil adalah SignPath Foundation. | gratis, setelah pengajuan diterima |
| macOS | [Apple Developer Program](https://developer.apple.com/programs/), lalu notarisasi di workflow | biaya tahunan |

Sertifikat dan kuncinya disimpan sebagai secret di GitHub, tidak pernah di repositori. Penandatanganan berjalan di workflow Release, sebelum `SHA256SUMS` dihitung.
