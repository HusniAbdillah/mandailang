# Keamanan

## Versi yang didukung

Perbaikan keamanan diberikan untuk versi terbaru di `main`, yang juga tampil di [mandailang.pages.dev](https://mandailang.pages.dev).

## Melaporkan celah

Jangan menulis celah keamanan di issue, karena issue bisa dibaca semua orang. Pakai [formulir laporan pribadi](https://github.com/mandailang/mandailang/security/advisories/new). Isinya hanya terlihat oleh kamu dan pengelola proyek.

Sertakan:

- bagian yang terkena: situs, perintah `mdl`, atau ekstensi VS Code;
- langkah atau program untuk mengulanginya;
- akibatnya bagi pengguna;
- versi dan sistem operasi atau browser.

Kami berusaha membalas dalam tujuh hari. Celahnya diumumkan setelah perbaikannya terbit, dengan menyebut namamu kalau kamu mau.

## Yang termasuk celah

- Program MandaiLang yang bisa membaca atau mengubah file, mengakses jaringan, atau menjalankan perintah lain. Bahasanya sengaja tidak punya kemampuan itu.
- Link program atau isi program yang bisa menjalankan JavaScript di situs.
- Program yang membuat `mdl` atau browser mogok, padahal seharusnya berhenti dengan error MDL007.

Perulangan tanpa akhir di `mdl` bukan celah; hentikan dengan Ctrl+C. Di situs, program berhenti sendiri setelah lima detik.

*In English: please report vulnerabilities through the private form linked above, not in a public issue. We aim to answer within seven days.*
