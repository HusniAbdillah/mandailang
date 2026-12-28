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
| Disusun | `syntax/parser` | pohon di atas, dan blok tanpa `sidung` ditolak di sini |
| Digabung | `syntax/link.rs` | file dari `pake` masuk ke pohon yang sama |
| Diperiksa | `syntax/constants.rs` | nilai `totop` yang diganti ditolak di sini |
| Diubah menjadi bytecode | `engine/compiler` | kalikan, tambahkan, tampilkan |
| Dijalankan | `engine/vm` | 12, lalu 14, lalu `14` tampil di layar |

Bytecode untuk baris itu, dengan nama instruksi dari `engine/bytecode.rs`:

| Instruksi | Isi tumpukan setelahnya |
|---|---|
| `Const` 2 | 2 |
| `BinaryBoth` kali, 3, 4 | 2, 12 |
| `Binary` tambah | 14 |
| `Print` | kosong, dan `14` masuk ke output |
| `Halt` | program selesai |

Error saat program berjalan, misalnya pembagian dengan nol, muncul di tahap terakhir dengan nomor barisnya.

## Di dalam mesin virtual

Mesin virtual memakai tumpukan (*stack*): instruksi mengambil nilai dari atas tumpukan dan menaruh hasilnya di sana.

- **Dua lintasan.** Kompilator mendaftarkan semua fungsi dulu, jadi fungsi boleh dipanggil sebelum baris yang membuatnya.
- **Instruksi gabungan.** Urutan yang sering muncul di perulangan dijadikan satu instruksi, misalnya `BinaryBoth` dan `LoopRange`. Hasilnya sama, hanya lebih cepat.
- **Nilai.** Tipe dicek saat berjalan. Bilangan bulat disimpan dalam 64 bit, sedangkan teks dan koleksi memakai penghitung referensi (`Rc`), jadi tidak ada *garbage collector*.
- **Penanganan error.** `Try` mencatat tinggi tumpukan. Saat ada error, tumpukan dikembalikan ke tinggi itu dan program lanjut ke bagian penanganannya.
- **Nomor baris.** Tiap instruksi menyimpan nomor barisnya. Baris file dari `pake` dinomori mulai 2^24, lalu `Sources::place` mengubahnya kembali menjadi nama file dan baris.
- **Bisa dijeda.** Semua keadaan ada di tumpukan milik mesin, bukan tumpukan Rust. Jadi `run(budget)` bisa berhenti di tengah program dan dilanjutkan nanti.

## Di dalam penulis C++

`mdl cpp` menulis bagian `export/cpp/runtime` yang diperlukan, lalu program penggunanya. `shake.rs` menelusuri nama yang dipakai program, dan bagian runtime yang tidak terpakai dibuang karena situs lomba membatasi ukuran kiriman. C++ boleh menghitung argumen fungsi dalam urutan apa pun, jadi operand selalu ditulis dalam kurung kurawal, yang urutannya pasti.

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
| `docs` | dokumentasi, yang sebagian juga tampil di situs |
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

## Tanpa backend dan database

Cloudflare Pages hanya mengirim file. Program dijalankan di browser pengunjung, jadi tidak ada server aplikasi maupun database.

```mermaid
flowchart TD
    push["Push ke main"] --> build["Cloudflare Pages<br>membangun dan menguji situs"]
    build --> files["HTML, CSS, JavaScript,<br>dan mesin WebAssembly"]
    files --> page["Halaman di browser"]
    page -->|"kode program"| worker["Web Worker<br>menjalankan mesin"]
    worker -->|"hasil"| page
    page <-->|"program terakhir"| storage["localStorage"]
```

| Kebutuhan | Cara memenuhinya |
|---|---|
| Menjalankan program | WebAssembly di Web Worker |
| Menyimpan program dan kemajuan belajar | `localStorage` di browser itu saja, dan hilang kalau datanya dihapus |
| Membagikan program | kode ada di link setelah `#kode=`, dan bagian setelah `#` tidak dikirim ke server |
| Pelajaran, contoh, dan kamus | dimasukkan saat situs dibangun |

Akun, papan peringkat, dan penyimpanan lintas perangkat baru bisa dibuat kalau ada backend.

### Dari tombol Jalankan sampai hasil

```mermaid
sequenceDiagram
    participant H as Halaman
    participant W as Web Worker
    participant M as Mesin WebAssembly
    H->>W: run dengan kode program
    W->>M: mdl_load
    loop potongan sekitar 12 milidetik
        W->>M: mdl_run(10000)
        M-->>W: status dan output
        W-->>H: output
    end
    M-->>W: needs-input
    W-->>H: ask
    H->>W: answer
    W->>M: mdl_answer
    M-->>W: done atau failed
    W-->>H: done atau failed
```

| Bagian | Cara kerjanya |
|---|---|
| Memuat mesin | halaman mengompilasi `mandailang.wasm` sekali, lalu mengirim modulnya ke worker |
| Mengirim teks | `mdl_input` menyediakan tempat di memori mesin, lalu teksnya disalin sebagai UTF-8 |
| Menerima hasil | mesin menulis JSON, dibaca lewat `mdl_result` dan `mdl_result_len` |
| Jatah kerja | satu `mdl_run` paling banyak 10.000 satuan, yaitu putaran perulangan, panggilan, dan pekerjaan besar |
| Jeda | `MessageChannel` melanjutkan potongan berikutnya tanpa jeda minimum seperti pada `setTimeout` |
| Output | dikirim kira-kira tiap 50 milidetik. Kiriman yang lewat 20.000 karakter dipotong dan ditandai |

Pesannya didefinisikan di `web/src/engine/protocol.ts`. Dua sisi penghubung mesinnya adalah `crates/wasm/src/lib.rs` dan `web/src/engine/wasm.ts`.

### Keamanan

- Modul WebAssembly tidak mengimpor satu fungsi pun. Jadi program tidak punya jalan ke jaringan, file, atau halaman. Waktu dan angka acak awal pun diberikan oleh worker.
- `baca` dan `simpan` ditolak dengan MDL010, karena `World.files` hanya dinyalakan oleh `mdl`.
- Program berhenti setelah 10 detik menghitung, tidak termasuk waktu menunggu jawaban. Worker yang tidak menjawab tombol Hentikan dalam 1 detik diganti baru.
- Angka acaknya memakai SplitMix64, yang tidak cocok untuk kata sandi atau keperluan keamanan.
- Program dan hasilnya ditampilkan sebagai teks, bukan HTML.
- `web/public/_headers` melarang situs ditampilkan di dalam situs lain dan melarang browser menebak jenis file.
- Tiap halaman punya Content-Security-Policy, yang ditulis di `web/src/site/layout.ts`. Browser hanya menjalankan script, gaya, dan worker dari situs ini sendiri. Worker tidak ikut aturan halaman, jadi `_headers` memberinya aturan yang lebih ketat: hanya boleh memuat script dan WebAssembly.

### Saat pengunjung ramai

File dikirim dari jaringan Cloudflare, dan tiap pengunjung menjalankan programnya sendiri. Jadi pengunjung yang banyak tidak saling memperlambat. Permintaan file statis [gratis dan tidak dibatasi](https://developers.cloudflare.com/pages/functions/pricing/). Yang dibatasi adalah [pembangunan situs](https://developers.cloudflare.com/pages/platform/limits/): 500 kali sebulan di paket gratis.

File di `assets` memakai nama yang berubah bersama isinya, jadi browser boleh menyimpannya lama. Halaman HTML selalu diperiksa ulang supaya versi baru langsung terpakai.

### Race condition

Tidak ada data bersama antarpengunjung, jadi tidak ada yang bisa saling menimpa di server. Di dalam satu browser:

| Keadaan | Yang terjadi |
|---|---|
| Jalankan ditekan berkali-kali | hanya satu program berjalan, dan tombolnya kembali setelah program selesai |
| Hentikan ditekan saat program sibuk | program bekerja dalam potongan sekitar 12 milidetik, jadi perintah berhenti sempat masuk |
| Program dijalankan lagi | mesin dan memorinya baru, tanpa sisa program sebelumnya |
| Editor dibuka di dua tab | tiap tab punya simpanan sendiri, dan Web Locks memastikan satu simpanan hanya ditulis satu tab |

Simpanannya diatur `web/src/share/draft.ts`. Program dari tab lain dan kunjungan sebelumnya bisa dibuka lagi dari menu Contoh. Browser menyimpan delapan program terbaru.

## Tes

| Tes | Yang dijaga |
|---|---|
| `crates/core/tests/programs.rs` | output semua program di `examples` dan `tests/programs` |
| `crates/core/tests/errors.rs` | isi pesan error |
| `crates/core/tests/differential.rs` | 4.000 program acak: mesin virtual dan interpreter pohon selalu sepakat |
| `crates/core/tests/cpp.rs` | program acuan dan program acak memberi hasil yang sama lewat C++, kecuali kalau tidak ada `g++` |
| `crates/core/tests/documents.rs` | contoh di README, tutorial, dan spesifikasi menampilkan output yang sebenarnya |
| `crates/core/tests/release.rs` | nomor versi sama di semua paket |
| `crates/core/tests/tooling.rs`, `vscode.rs` | perapi, aksara, kamus, dan ekstensi mengikuti bahasanya |
| `crates/cli/tests/cli.rs` | perintah `mdl`, termasuk kode keluarnya |
| `web/tests/parity.test.ts` | hasil di WebAssembly sama dengan di komputer |
| `web/tests` lainnya | link, pewarnaan kode, halaman, dan gambar |

Kecepatan dua versi `mdl` dibandingkan dengan `python scripts/benchmark.py lama/mdl baru/mdl`, memakai program di `tests/benchmarks`. `cargo bench --package mandailang-core` membandingkan mesin virtual dengan interpreter pohon.
