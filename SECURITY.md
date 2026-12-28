# Keamanan

## Versi yang didukung

Perbaikan keamanan diberikan untuk [rilis terbaru](https://github.com/mandailang/mandailang/releases/latest) dan untuk situs [mandailang.pages.dev](https://mandailang.pages.dev).

## Melaporkan celah

Jangan menulis celah keamanan di issue, karena issue bisa dibaca semua orang. Pakai [formulir laporan pribadi](https://github.com/mandailang/mandailang/security/advisories/new). Isinya hanya terlihat oleh kamu dan pengelola proyek.

Sertakan:

- bagian yang terkena: situs, perintah `mdl`, atau ekstensi VS Code
- langkah atau program untuk mengulanginya
- akibatnya bagi pengguna
- versi dan sistem operasi atau browser

Kami berusaha membalas dalam tujuh hari. Celahnya diumumkan setelah perbaikannya terbit, dengan menyebut namamu kalau kamu mau.

## Yang termasuk celah

- Program MandaiLang di situs yang bisa membaca atau mengubah file, mengakses jaringan, atau menyentuh halaman.
- Program MandaiLang di `mdl` yang bisa mengakses jaringan atau menjalankan perintah lain.
- Link program atau isi program yang bisa menjalankan JavaScript di situs.
- Program yang membuat `mdl` atau browser mogok, padahal seharusnya berhenti dengan error MDL007.

Di `mdl`, program memang bisa membaca dan menulis file lewat `baca` dan `simpan`, dengan izin akun yang menjalankannya. Jadi periksa dulu program dari orang yang tidak kamu kenal, atau jalankan di situs.

Perulangan tanpa akhir di `mdl` bukan celah. Hentikan dengan Ctrl+C. Di situs, program berhenti sendiri setelah sepuluh detik.

*In English: please report vulnerabilities through the private form linked above, not in a public issue. We aim to answer within seven days.*
