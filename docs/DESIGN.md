# Sistem desain MandaiLang

Gambaran dasarnya adalah Bagas Godang pada malam hari: rumah gelap dengan cahaya hangat dari balik anyaman bambu di tutup ari, bagian depan atapnya. Karena itu situsnya gelap, dan cahayanya hanya satu. Ornamen bolang digambar sendiri sebagai vektor berdasarkan uraian di sumber, bukan disalin dari foto atau kain milik orang lain.

## Warna

| Nama | Kode | Dipakai untuk |
|---|---|---|
| na lomlom (hitam) | `#17110f`, latar `#0e0a09` | latar, jendela editor |
| na rara (merah) | `#c8201e` | tombol Jalankan, cahaya atap, ornamen, logo |
| na bontar (putih) | `#fffaf3` | teks, tombol utama, ornamen |
| omas (emas) | `#e9b24a`, terang `#f7ca6c` | papan atap, kata kunci, penanda halaman dan fokus |

Tiga warna pertama adalah warna bolang. Emas diambil dari perhiasan kepala pengantin (*bulang*) dan hanya menjadi aksen.

Arti yang tampil di situs mengikuti Edi Nasution: merah untuk kekuatan, keberanian, dan kepahlawanan, putih untuk kesucian, kejujuran, dan kebaikan. Arti hitam tidak ditulis karena sumbernya berbeda. Nasution mengaitkannya dengan alam gaib dalam kepercayaan lama, sedangkan Liputan6 menulis kewibawaan.

Warna turunan ada di `web/src/styles/base.css` (halaman) dan `web/src/styles/code.css` (kode).

### Kontras

WCAG AA meminta minimal 4,5 untuk teks dan 3 untuk bentuk.

| Pasangan | Rasio |
|---|---|
| teks di latar halaman | 19,0 |
| teks pendamping `#b7a9a1` di latar halaman | 8,6 |
| teks pendamping di jendela terang `#211917` | 7,6 |
| teks gelap di tombol utama | 14,1 |
| putih di tombol Jalankan | 4,5 |
| kata kunci `#f7ca6c` di editor | 12,1 |
| tulisan `#ffb3a1` di editor | 10,9 |
| angka `#9fdcb8` di editor | 11,9 |
| nomor baris `#a08e85` di editor | 6,0 |
| judul error `#ff9d8f` di kotaknya | 8,8 |

Merah di atas hitam tidak dipakai untuk teks. Karena merah juga warna merek, pesan error selalu punya judul, nomor baris, dan kotaknya sendiri, jadi tidak bergantung pada warna.

## Huruf

| Huruf | Dipakai untuk |
|---|---|
| Host Grotesk | semua teks, dengan tebal 600 untuk judul, 400 sampai 500 untuk selebihnya |
| Geist Mono | kode |
| Noto Sans Batak | aksara Mandailing |

Host Grotesk dipilih setelah delapan huruf dibandingkan dengan judul situs ini. Bentuknya tenang di ukuran besar, dan a serta g-nya punya watak sendiri. Geist Mono membedakan 0 dari O dan 1 dari l, yang penting saat pemula membaca kode. Ketiganya berlisensi OFL 1.1 dan disajikan dari situs sendiri.

## Ornamen

Bentuknya ada di satu berkas, `web/src/ornament/bolang.ts`, dan dipakai untuk pita di tiap halaman dan segitiga atap di halaman Budaya.

| Motif | Bentuk | Arti |
|---|---|---|
| Bona Bulu | batang bambu berjejer | huta yang lengkap unsur adatnya |
| Bindu (*pusuk ni robung*) | pucuk rebung | Dalihan Na Tolu |
| Sipatomu-tomu | mata panah searah | hak dan kewajiban raja dan rakyatnya |
| Jagar-jagar | deretan silang | kepatuhan warga huta pada adat |
| Sancang Duri | mata panah berhadapan | kejadian yang tidak disangka |
| Burangir (*aropik*) | daun sirih | raja dan namora natoras, tempat meminta pertimbangan |

Urutan di segitiga atap mengikuti catatan Hasibuan dan Misgiya tentang tutup ari, dari bawah ke atas sesuai urutan tabel. Motif lain yang mereka catat (bendera, bintang, bulan, matahari, podang) belum digambar.

Aturan pemakaian:

- Artinya hanya dijelaskan di halaman Budaya. Di halaman lain motif tampil sebagai pita: satu motif di tengah, diapit Bindu (`web/src/ornament/woven.ts`).
- Contoh memakai Sipatomu-tomu, Kamus memakai Jagar-jagar, Dokumentasi dan kaki halaman memakai Sancang Duri, Pasang memakai Bona Bulu, dan beranda memakai Burangir.
- Layar pertama beranda tidak memakai motif. Atap bercahayanya memakai bilah anyaman polos.
- Pita tidak dipasang di Belajar dan Editor, karena layarnya dipakai penuh untuk menulis program.
- Urutan motif di segitiga atap tidak diacak.
- Motif tidak dipakai untuk menandai error atau sebagai lelucon.
- Bentuk yang khas Toba, seperti topeng gorga dan atap pelana melengkung, tidak dipakai.

## Logo

Logo terdiri dari tiga unsur:

1. atap Bagas Godang dengan ujung papan yang bersilang
2. aksara ᯔ (ma), huruf pertama Mandailing
3. huruf I berbentuk kursor teks di nama MandaiLang.

| Berkas di `brand/` | Dipakai untuk |
|---|---|
| `logo-on-dark.svg`, `logo-on-light.svg` | logo dengan nama |
| `mark-on-dark.svg`, `mark-on-light.svg` | lambang saja, mulai 32 px |
| `mark-black.svg`, `mark-white.svg` | cetak satu warna |
| `app-icon.svg`, `app-icon-square.svg` | ikon aplikasi |
| `favicon.svg` | ukuran di bawah 32 px, tanpa aksara |
| `banner.webp` | kepala README dan profil organisasi |
| `badges/` | label tech stack, lisensi, situs, dan Marketplace di README |

Jangan mengubah warna, memiringkan, atau memberi bayangan pada logo. Beri ruang kosong di sekelilingnya paling sedikit selebar huruf I.

## Atap bercahaya

`web/src/ornament/roof-light.ts` menggambar dua papan bersilang dan bilah bambu di baliknya dengan WebGL. Cahayanya bergerak pelan dan condong ke arah kursor. Ini satu-satunya hiasan besar di situs:

- dipakai di beranda, di gambar program yang dibagikan, dan di gambar link tiap halaman (`web/public/share/`, digambar oleh `web/scripts/share-pictures.html`)
- halaman lain hanya mendapat sisa cahayanya di sudut atas
- berhenti saat tidak terlihat, dan diam bila perangkat meminta gerak dikurangi
- di perangkat tanpa kartu grafis, CSS menggantinya dengan segitiga polos.

## Cahaya yang mengikuti pembaca

`web/src/ui/pointer-light.ts` menyalakan cahaya hangat di belakang daftar dan teks. Di dalamnya tampak bilah anyaman polos yang sama dengan atap beranda. Anyamannya diam, hanya cahayanya yang bergerak.

| Perangkat | Yang diikuti |
|---|---|
| dengan mouse atau trackpad | kursor, dengan sedikit jeda supaya halus |
| layar sentuh | bacaan: cahaya berada di 42% tinggi layar dan bergeser pelan saat halaman digulir, dan baris di sana ikut menyala |

- Dipakai di beranda, Contoh, Kamus, Budaya, Dokumentasi, serta daftar dan teks pelajaran.
- Tidak dipakai di area kode, supaya tidak mengganggu orang yang sedang menulis program.
- Satu halaman hanya punya satu cahaya.
- Tidak dibuat sama sekali bila perangkat meminta gerak dikurangi.

## Tata letak

- Menu melayang di atas halaman. Di editor dan Belajar, yang mengisi satu layar, menu menempel di tepi atas.
- Garis tipis memisahkan isi. Kotak hanya dipakai untuk sesuatu yang berupa jendela: editor, hasil, dan preview kode.
- Sudut mengikuti ukuran bendanya: 6 px untuk potongan kode, 10 px untuk alat, 16 sampai 20 px untuk jendela. Tombol dan menu berbentuk pil.
- Ikon dipakai bila tidak ada tempat untuk kata, atau bila bentuknya lebih dikenal daripada katanya (GitHub, cari, jalankan). Ikon tidak dipasang di samping kata sebagai hiasan.

## Gerak

| Gerak | Lama | Gunanya |
|---|---|---|
| pembuka beranda: judul naik, atap menyala, demo mengetik | sekitar 1,5 detik, sekali | memperkenalkan bahasa ini |
| pindah halaman: menu tetap, garis penanda bergeser, isi berganti | 0,4 detik | menunjukkan bahwa kita masih di situs yang sama |
| tangga pelajaran tersusun saat terlihat | 0,8 detik, sekali | menunjukkan urutannya |
| pita bolang membuka dari tengah | mengikuti scroll | menandai pergantian bagian |
| cahaya di belakang daftar dan teks | mengikuti kursor atau scroll | menunjukkan baris yang sedang dibaca |
| tombol, menu, dan toast | 0,1 sampai 0,3 detik | menjawab tindakan |

Halaman tujuan disiapkan browser sejak kursor berhenti di link. Selama mesin bahasa dimuat, editor menampilkan bentuk program, bukan tulisan "Memuat", dan baru muncul setelah seperempat detik supaya tidak berkedip. Semua gerak mati bila perangkat meminta gerak dikurangi.

## Gambar yang dibagikan

| Bentuk | Ukuran | Dipakai untuk |
|---|---|---|
| Story dan status | 1080 x 1920 | Status WhatsApp, Story Instagram |
| Mendatar | 1920 x 1080 | kiriman, grup, presentasi |

Di bentuk tegak, jendela dan logo berada di luar bagian yang tertutup nama akun dan kotak balasan. Baris yang terlalu panjang dilipat, dan program yang terlalu panjang diberi keterangan jumlah baris sisanya.

## Sumber

- Edi Nasution, "Bolang, Ornamen Tradisional Mandailing", *Mandailing Online*, [bagian 1](https://mandailingonline.com/bolang-ornamen-tradisional-mandailing-bagian-1/) dan [bagian 2](https://mandailingonline.com/bolang-ornamen-tradisional-mandailing-bagian-2/). Dipakai untuk arti warna dan motif.
- Hasibuan dan Misgiya (2020), *Gorga: Jurnal Seni Rupa* 9(2), hlm. 457–459, [PDF](https://jurnal.unimed.ac.id/2012/index.php/gorga/article/download/22119/14840/49194). Dipakai untuk bentuk dan urutan motif.
- Liputan6, [baju adat Mandailing](https://www.liputan6.com/hot/read/6234057/baju-adat-mandailing). Dipakai untuk emas dan arti hitam yang berbeda.

## Perlu ditanyakan ke tokoh adat

- Ujung atap bersilang di logo mirip *tanduk ni orbo*, tanda rumah raja. Bolehkah dipakai sebagai logo umum?
- Tepatkah bentuk, urutan, dan arti enam motif di atas?
- Apa arti warna hitam menurut adat setempat?
