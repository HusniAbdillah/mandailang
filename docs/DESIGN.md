# Sistem desain MandaiLang

Tampilan MandaiLang berangkat dari bolang, ragam hias di *tutup ari*, yaitu bagian depan atap Bagas Godang dan Sopo Godang. Ornamennya digambar sendiri sebagai vektor berdasarkan uraian di sumber, bukan disalin dari foto atau kain milik orang lain.

## Warna

| Nama | Kode | Dipakai untuk |
|---|---|---|
| na lomlom (hitam) | `#17110f` | kepala halaman, editor, teks |
| na rara (merah) | `#c8201e` | tombol utama, ornamen, logo |
| na bontar (putih) | `#fffaf3` | teks di atas hitam dan merah, ornamen |
| omas (emas) | `#e9b24a` | papan atap, kata kunci, penanda fokus |

Tiga warna pertama adalah warna bolang. Emas diambil dari perhiasan kepala pengantin (*bulang*) dan hanya menjadi aksen.

Arti yang tampil di situs mengikuti Edi Nasution: merah untuk kekuatan, keberanian, dan kepahlawanan; putih untuk kesucian, kejujuran, dan kebaikan. Arti hitam tidak ditulis karena sumbernya berbeda. Nasution mengaitkannya dengan alam gaib dalam kepercayaan lama, sedangkan Liputan6 menulis kewibawaan.

Warna turunan ada di `web/src/styles/base.css` (halaman) dan `web/src/styles/code.css` (kode).

### Kontras

WCAG AA meminta minimal 4,5 untuk teks dan 3 untuk bentuk.

| Pasangan | Rasio |
|---|---|
| teks hitam di latar halaman `#f3f0ef` | 16,5 |
| teks pendamping `#63554f` di latar halaman | 6,3 |
| putih di tombol merah | 5,5 |
| kata kunci `#f7ca6c` di editor | 12,1 |
| tulisan `#ffb3a1` di editor | 10,9 |
| angka `#9fdcb8` di editor | 11,9 |
| nomor baris `#a08e85` di editor | 6,0 |
| ornamen merah di atas hitam | 3,3 |

Merah di atas hitam tidak dipakai untuk teks. Karena merah juga warna merek, pesan error selalu punya judul, nomor baris, dan kotaknya sendiri, jadi tidak bergantung pada warna.

## Huruf

| Huruf | Dipakai untuk |
|---|---|
| Atkinson Hyperlegible Next, 400, 700, dan 800 | semua teks; 800 untuk judul besar dan logo |
| Atkinson Hyperlegible Mono, 400 dan 700 | kode |
| Noto Sans Batak | aksara Mandailing |

Atkinson Hyperlegible dirancang agar huruf yang mirip, seperti I, l, dan 1, mudah dibedakan. Itu penting saat pemula membaca kode. Ketiganya berlisensi OFL 1.1 dan disajikan dari situs sendiri.

## Ornamen

Bentuknya ada di satu berkas, `web/src/ornament/bolang.ts`, dan dipakai oleh halaman, segitiga atap, serta gambar program.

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

- Pita ornamen dipakai di batas bagian halaman, tidak di belakang teks.
- Urutan motif di segitiga atap tidak diacak.
- Motif tidak dipakai untuk menandai error atau sebagai lelucon.
- Bentuk yang khas Toba, seperti topeng gorga dan atap pelana melengkung, tidak dipakai.

## Logo

Logo terdiri dari tiga unsur:

1. atap Bagas Godang dengan ujung papan yang bersilang;
2. aksara ᯔ (ma), huruf pertama Mandailing;
3. huruf I berbentuk kursor teks di nama MandaiLang.

| Berkas di `brand/` | Dipakai untuk |
|---|---|
| `logo-on-dark.svg`, `logo-on-light.svg` | logo dengan nama |
| `mark-on-dark.svg`, `mark-on-light.svg` | lambang saja, mulai 32 px |
| `mark-black.svg`, `mark-white.svg` | cetak satu warna |
| `app-icon.svg`, `app-icon-square.svg` | ikon aplikasi |
| `favicon.svg` | ukuran di bawah 32 px, tanpa aksara |
| `social.svg` | gambar pratinjau tautan |
| `banner.svg` | kepala README dan profil organisasi |

Jangan mengubah warna, memiringkan, atau memberi bayangan pada logo. Beri ruang kosong di sekelilingnya paling sedikit selebar huruf I.

## Tata letak dan gerak

- Sudut hampir siku (3–4 px), mengikuti anyaman bambu.
- Di layar lebar, editor dan panduan mengisi satu layar. Di ponsel keduanya bersusun.
- Tautan program yang dibagikan langsung menuju editor.
- Hanya ada satu gerakan pembuka: pita di segitiga atap muncul dari bawah ke atas. Gerakan ini mati bila perangkat meminta gerak dikurangi.

## Sumber

- Edi Nasution, "Bolang, Ornamen Tradisional Mandailing", *Mandailing Online*, [bagian 1](https://mandailingonline.com/bolang-ornamen-tradisional-mandailing-bagian-1/) dan [bagian 2](https://mandailingonline.com/bolang-ornamen-tradisional-mandailing-bagian-2/). Dipakai untuk arti warna dan motif.
- Hasibuan dan Misgiya (2020), *Gorga: Jurnal Seni Rupa* 9(2), hlm. 457–459, [PDF](https://jurnal.unimed.ac.id/2012/index.php/gorga/article/download/22119/14840/49194). Dipakai untuk bentuk dan urutan motif.
- Liputan6, [baju adat Mandailing](https://www.liputan6.com/hot/read/6234057/baju-adat-mandailing). Dipakai untuk emas dan arti hitam yang berbeda.

## Perlu ditanyakan ke tokoh adat

- Ujung atap bersilang di logo mirip *tanduk ni orbo*, tanda rumah raja. Bolehkah dipakai sebagai logo umum?
- Tepatkah bentuk, urutan, dan arti enam motif di atas?
- Apa arti warna hitam menurut adat setempat?
