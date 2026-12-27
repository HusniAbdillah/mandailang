# Arsitektur

Peta kode untuk kontributor. Alasan di balik rancangannya ada di [DECISIONS.md](DECISIONS.md).

## Gambaran besar

Satu inti bahasa dalam Rust dipakai oleh dua tampilan: perintah `mdl` di komputer dan situs di browser. Karena mesinnya sama, hasil programnya juga sama.

```mermaid
flowchart TD
    source["Program .mdlg"] --> parser["Pembaca kode<br>teks menjadi pohon program"]
    parser --> vm["Kompilator dan mesin virtual<br>bytecode, lalu dijalankan"]
    parser --> export["Penulis C++<br>menerjemahkan pohon"]
    vm --> cli["Terminal<br>perintah mdl"]
    vm --> web["Browser<br>WebAssembly di Web Worker"]
    export --> cpp["Satu file .cpp<br>untuk situs lomba"]
```

| Tujuan | Yang terjadi |
|---|---|
| Terminal | `mdl` menjalankan mesin virtual. Hanya di sini program bisa membaca dan menulis file. |
| Browser | Mesin yang sama berjalan di komputer pengguna, terpisah dari tampilan supaya halaman tidak macet. Kode tidak dikirim ke server. |
| C++ | Program tidak dijalankan, tetapi ditulis ulang sebagai satu file C++. |

## Perjalanan satu baris kode

Contohnya `tuliskon 2 + 3 * 4`. Lexer memecah teksnya menjadi kata dan tanda, lalu parser menyusunnya menjadi pohon:

```mermaid
flowchart TD
    print["tuliskon"] --> plus["+"]
    plus --> two["2"]
    plus --> times["*"]
    times --> three["3"]
    times --> four["4"]
```

Pohon dikerjakan dari bawah, jadi `3 * 4` dihitung sebelum ditambah 2.

| Tahap | Kode | Hasil untuk contoh ini |
|---|---|---|
| Dipecah | `syntax/lexer.rs` | `tuliskon`, `2`, `+`, `3`, `*`, `4` |
| Disusun | `syntax/parser` | pohon di atas; blok tanpa `sidung` ditolak di sini |
| Digabung | `syntax/link.rs` | file dari `pake` masuk ke pohon yang sama |
| Diubah menjadi bytecode | `engine/compiler` | kalikan, tambahkan, tampilkan |
| Dijalankan | `engine/vm` | 12, lalu 14, lalu `14` tampil di layar |

Error saat program berjalan, misalnya pembagian dengan nol, muncul di tahap terakhir dengan nomor barisnya.

## Isi folder

| Folder | Isi |
|---|---|
| `crates/core` | bahasa: lexer, parser, kompilator, mesin virtual, penulis C++, dan `mdl fmt` |
| `crates/cli` | perintah `mdl` dan nama lainnya, `mandailang` |
| `crates/wasm` | penghubung inti ke browser |
| `web` | situs: beranda, pelajaran, editor, contoh, kamus, dokumentasi, dan budaya |
| `editors/vscode` | ekstensi VS Code |
| `examples` | contoh program, juga tampil di situs |
| `tests` | program acuan, jawaban untuk `sapai`, dan output yang diharapkan |
| `docs` | dokumentasi; tutorial dan spesifikasinya juga tampil di situs |
| `brand` | logo dan banner |

## Inti bahasa

Tiap modul di `crates/core/src` hanya bergantung pada modul di atasnya dalam tabel ini.

| Modul | Tugas |
|---|---|
| `diagnostics` | pesan error dua bahasa dan saran untuk salah ketik |
| `runtime` | nilai, operator, dan fungsi bawaan |
| `syntax` | lexer, pohon sintaks, parser, dan penyatuan file lewat `pake` |
| `engine` | kompilator bytecode, mesin virtual, dan interpreter pohon |
| `export` | menulis program sebagai satu file C++ |
| `tooling` | perapi indentasi dan pengubah ke aksara |
| `content` | isi kamus dan Poda Na Lima |

Pengguna hanya memakai mesin virtual (`engine/vm/`). Interpreter pohon (`engine/tree.rs`) lebih sederhana dan dipakai sebagai pembanding di tes: ribuan program acak harus memberi hasil yang sama di keduanya. Jadi perubahan perilaku bahasa selalu dibuat di dua tempat.

Penulis C++ adalah tempat ketiga. `export/cpp` menerjemahkan pohon sintaks, sedangkan `export/cpp/runtime` berisi aturan nilai dan fungsi bawaan dalam C++, satu file untuk satu urusan. Hanya bagian yang dipakai program yang ikut ditulis.

Mesin virtual bekerja sedikit demi sedikit. `run(budget)` kembali saat program selesai, saat butuh jawaban, atau saat jatahnya habis. Itu sebabnya tombol Henti dan batas waktu bisa bekerja di browser.

## Situs

Situsnya statis dan memakai TypeScript tanpa framework, dibangun dengan Vite.

| Folder di `web/src` | Isi |
|---|---|
| `site` | daftar halaman, kepala, menu, dan kaki halaman |
| `pages` | satu file untuk tiap halaman |
| `playground` | editor beserta tombol dan hasilnya, dipakai di beranda, pelajaran, dan editor |
| `editor` | CodeMirror: warna kode dan arti di bawah kata |
| `engine` | menjalankan WebAssembly di Web Worker |
| `share` | link program, gambar, dan program yang tersimpan di browser |
| `content` | contoh, pelajaran, dan cerita budaya |
| `ornament` | motif bolang dan atap bercahaya |
| `ui`, `styles` | komponen kecil dan CSS |

Pelajaran diambil dari `docs/TUTORIAL.md`, dokumentasi dari `docs/SPEC.md`, dan contoh dari `examples`. Mengubah file itu langsung mengubah situsnya.

## Tes

| Tes | Yang dijaga |
|---|---|
| `crates/core/tests/programs.rs` | output semua program di `examples` dan `tests/programs` |
| `crates/core/tests/errors.rs` | isi pesan error |
| `crates/core/tests/differential.rs` | mesin virtual dan interpreter pohon selalu sepakat |
| `crates/core/tests/cpp.rs` | program acuan dan program acak memberi hasil yang sama lewat C++; dilewati kalau tidak ada `g++` |
| `crates/core/tests/documents.rs` | contoh di README, tutorial, dan spesifikasi menampilkan output yang sebenarnya |
| `crates/core/tests/release.rs` | nomor versi sama di semua paket |
| `crates/core/tests/tooling.rs`, `vscode.rs` | perapi, aksara, kamus, dan ekstensi mengikuti bahasanya |
| `crates/cli/tests/cli.rs` | perintah `mdl`, termasuk kode keluarnya |
| `web/tests/parity.test.ts` | hasil di WebAssembly sama dengan di komputer |
| `web/tests` lainnya | link, pewarnaan kode, halaman, dan gambar |

Kecepatan dua versi `mdl` dibandingkan dengan `python scripts/benchmark.py lama/mdl baru/mdl`, memakai program di `tests/benchmarks`. `cargo bench --package mandailang-core` membandingkan mesin virtual dengan interpreter pohon.
