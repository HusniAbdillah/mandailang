# Contoh program

Ada 25 program, dikelompokkan seperti di [halaman Contoh](https://mandailang.pages.dev/examples/). Klik judulnya untuk membukanya di browser, atau jalankan dari folder utama repo:

```sh
mdl examples/hello.mdlg
```

## Langkah pertama

| Program | Isi | Yang dipelajari | Kode |
|---|---|---|---|
| [Horas](https://mandailang.pages.dev/editor/#contoh=hello) | bertanya nama lalu memberi salam | `sapai`, `tuliskon`, menyambung teks | [hello.mdlg](hello.mdlg) |
| [Bilangan](https://mandailang.pages.dev/editor/#contoh=counting) | berhitung satu sampai sepuluh dalam bahasa Mandailing | list, `salolot` | [counting.mdlg](counting.mdlg) |
| [Gordang Sambilan](https://mandailang.pages.dev/editor/#contoh=gordang-sambilan) | perulangan untuk sembilan gendang | `karejo`, `salolot` | [gordang-sambilan.mdlg](gordang-sambilan.mdlg) |
| [Poda Na Lima](https://mandailang.pages.dev/editor/#contoh=poda-na-lima) | menampilkan lima nasihat | list, `bahat` | [poda-na-lima.mdlg](poda-na-lima.mdlg) |

## Kehidupan di huta

| Program | Isi | Yang dipelajari | Kode |
|---|---|---|---|
| [Belanja di poken](https://mandailang.pages.dev/editor/#contoh=market) | total belanja dan kembalian | tiga list sejajar | [market.mdlg](market.mdlg) |
| [Panen di saba](https://mandailang.pages.dev/editor/#contoh=rice-field) | rata-rata hasil panen | `tamba`, `karejo`, `mulak` | [rice-field.mdlg](rice-field.mdlg) |
| [Marsialapari](https://mandailang.pages.dev/editor/#contoh=work-exchange) | hari kerja yang harus dibalas | list sejajar, `anggo` | [work-exchange.mdlg](work-exchange.mdlg) |
| [Lubuk Larangan](https://mandailang.pages.dev/editor/#contoh=river-harvest) | jumlah ikan setelah setahun | `parbaeni`, sisa bagi `%` | [river-harvest.mdlg](river-harvest.mdlg) |
| [Bagas Godang dan Sopo Godang](https://mandailang.pages.dev/editor/#contoh=village-map) | memilih bangunan adat dan membaca kegunaannya | `anggo` bertingkat, `angko` | [village-map.mdlg](village-map.mdlg) |
| [Tangga Bagas Godang](https://mandailang.pages.dev/editor/#contoh=house-stairs) | menggambar tujuh atau sembilan anak tangga | fungsi yang memanggil fungsi lain | [house-stairs.mdlg](house-stairs.mdlg) |
| [Urutkan arga](https://mandailang.pages.dev/editor/#contoh=sort-prices) | mengurutkan harga dengan bubble sort | mengubah isi list, perulangan bertingkat | [sort-prices.mdlg](sort-prices.mdlg) |

## Keluarga dan permainan

| Program | Isi | Yang dipelajari | Kode |
|---|---|---|---|
| [Sapaan keluarga](https://mandailang.pages.dev/editor/#contoh=family-terms) | kamus kecil sebutan anggota keluarga | mencari di list | [family-terms.mdlg](family-terms.mdlg) |
| [Dalihan Na Tolu](https://mandailang.pages.dev/editor/#contoh=dalihan-na-tolu) | tiga unsur kekerabatan Mandailing | `anggo`, `anggo inda` | [dalihan-na-tolu.mdlg](dalihan-na-tolu.mdlg) |
| [Hata bulung-bulung](https://mandailang.pages.dev/editor/#contoh=leaf-language) | membaca pesan rahasia yang disusun dari daun | map, `satiop` | [leaf-language.mdlg](leaf-language.mdlg) |
| [Tebak arti kata](https://mandailang.pages.dev/editor/#contoh=vocabulary-quiz) | kuis kosakata dengan nilai | perulangan yang bertanya | [vocabulary-quiz.mdlg](vocabulary-quiz.mdlg) |
| [Tebak angka](https://mandailang.pages.dev/editor/#contoh=guess-number) | menebak angka rahasia | `parbaeni`, `salolot` tanpa jumlah pasti | [guess-number.mdlg](guess-number.mdlg) |

## Struktur data dan algoritma

| Program | Isi | Yang dipelajari | Kode |
|---|---|---|---|
| [Buku tabungan](https://mandailang.pages.dev/editor/#contoh=savings) | menyimpan dan menarik uang | `bontuk` bergaya OOP, merangkai panggilan | [savings.mdlg](savings.mdlg) |
| [Hitung kata](https://mandailang.pages.dev/editor/#contoh=word-count) | menghitung kemunculan tiap kata | map, `susun` dengan aturan sendiri | [word-count.mdlg](word-count.mdlg) |
| [Jalan keluar tersingkat](https://mandailang.pages.dev/editor/#contoh=maze) | langkah paling sedikit di peta kotak | antrean, BFS | [maze.mdlg](maze.mdlg) |
| [Rute termurah](https://mandailang.pages.dev/editor/#contoh=shortest-path) | ongkos terkecil antarkampung | heap, Dijkstra | [shortest-path.mdlg](shortest-path.mdlg) |
| [Siapa satu kelompok](https://mandailang.pages.dev/editor/#contoh=groups) | menggabungkan pasangan teman | disjoint set | [groups.mdlg](groups.mdlg) |
| [Panen terbesar di rentang hari](https://mandailang.pages.dev/editor/#contoh=segment-tree) | mengubah nilai dan mencari yang terbesar | `bontuk`, segment tree | [segment-tree.mdlg](segment-tree.mdlg) |
| [Urutan berfoto](https://mandailang.pages.dev/editor/#contoh=photo-order) | semua urutan berdiri yang mungkin | `permutations` | [photo-order.mdlg](photo-order.mdlg) |
| [Memilih bibit](https://mandailang.pages.dev/editor/#contoh=seedlings) | bibit termahal yang cukup dengan uangnya | multiset, `itoru` | [seedlings.mdlg](seedlings.mdlg) |
| [Faktorial besar](https://mandailang.pages.dev/editor/#contoh=big-factorial) | menghitung 50! dengan tepat | `big` | [big-factorial.mdlg](big-factorial.mdlg) |

Baris `# source:` di tiap file menyebut sumber kata dan fakta budayanya. Output yang seharusnya muncul ada di [tests/expected](../tests/expected).

Punya ide program lain? Caranya ada di [CONTRIBUTING.md](../CONTRIBUTING.md#menambah-contoh-program).
