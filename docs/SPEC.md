# Spesifikasi MandaiLang 0.1

Dokumen ini menetapkan perilaku bahasa. Bila dokumen dan program berbeda, anggap itu bug dan laporkan. Arti dan sumber tiap kata ada di [VOCABULARY.md](VOCABULARY.md); alasan di balik keputusan ada di [DECISIONS.md](DECISIONS.md).

## Contoh

```
karejo gordang(n)
    baen i = 1
    salolot i <= n
        tuliskon i
        i = i + 1
    sidung
sidung

baen nama = sapai "Ise goarmu? "
tuliskon "Horas, " + nama
gordang(9)
```

## Teks program

- File berekstensi `.mdlg` dengan encoding UTF-8. BOM di awal file diabaikan.
- Satu baris berisi satu perintah. Baris baru di dalam `( )` dan `[ ]` diabaikan, jadi daftar panjang boleh ditulis di beberapa baris.
- Indentasi bebas. Komentar diawali `#` sampai akhir baris.
- Nama diawali huruf atau `_`, boleh berisi angka, dan membedakan huruf besar-kecil. Huruf Unicode boleh dipakai.
- Angka ditulis `12` atau `3.5`. Bentuk `.5`, `5.`, dan `1e5` tidak berlaku.
- Teks diapit kutip ganda dan selesai di baris yang sama. Escape: `\n`, `\t`, `\"`, `\\`.

Kata kunci berikut tidak bisa menjadi nama:

`baen` `tuliskon` `sapai` `anggo` `inda` `salolot` `karejo` `mulak` `botul` `sala` `dohot` `sanga` `sidung`

## Tata bahasa

```ebnf
program    = { pernyataan } ;
pernyataan = "baen" NAMA "=" ekspresi
           | NAMA "=" ekspresi
           | NAMA indeks { indeks } "=" ekspresi
           | "tuliskon" ekspresi
           | "anggo" ekspresi blok [ "anggo inda" blok ] "sidung"
           | "salolot" ekspresi blok "sidung"
           | "karejo" NAMA "(" [ parameter ] ")" blok "sidung"
           | "mulak" ekspresi
           | panggilan ;
blok       = { pernyataan } ;
parameter  = NAMA { "," NAMA } ;
ekspresi   = dan { "sanga" dan } ;
dan        = banding { "dohot" banding } ;
banding    = jumlah [ ("=="|"!="|"<"|"<="|">"|">=") jumlah ] ;
jumlah     = kali { ("+"|"-") kali } ;
kali       = unary { ("*"|"/"|"%") unary } ;
unary      = [ "-" | "!" ] akhiran ;
akhiran    = utama { indeks } ;
indeks     = "[" ekspresi "]" ;
utama      = ANGKA | TEKS | "botul" | "sala" | NAMA | panggilan
           | "sapai" TEKS | "(" ekspresi ")" | daftar ;
daftar     = "[" [ ekspresi { "," ekspresi } ] "]" ;
panggilan  = NAMA "(" [ ekspresi { "," ekspresi } ] ")" ;
```

Tiap pernyataan diakhiri baris baru; begitu juga syarat `anggo`, syarat `salolot`, dan kepala `karejo`.

`anggo inda` sendirian di satu baris berarti "jika tidak". `inda` tidak punya arti lain; negasi hanya `!` dan `!=`.

## Nilai

| Jenis | Contoh | Catatan |
|---|---|---|
| angka | `12`, `3.5` | floating point 64-bit; bilangan bulat ditampilkan tanpa `.0` |
| teks | `"horas"` | Unicode, tidak bisa diubah isinya |
| benar/salah | `botul`, `sala` | |
| daftar | `[1, "dua", [3]]` | isinya boleh campur; dibagi, bukan disalin |

Dua variabel bisa menunjuk daftar yang sama: setelah `baen b = a`, mengubah `b[0]` juga mengubah `a[0]`.

## Variabel dan blok

- `baen` membuat variabel di blok tempatnya ditulis. Variabel hilang saat blok ditutup.
- Memakai atau mengubah variabel yang belum dibuat adalah MDL002.
- Blok di dalam boleh membaca dan mengubah variabel di luarnya. `baen` dengan nama yang sama di blok dalam membuat variabel baru yang menutupi variabel luar sampai blok selesai.
- `baen` kedua dengan nama yang sama di blok yang sama mengganti nilainya.

## Operator

Dari yang paling lemah sampai paling kuat:

| Operator | Berlaku untuk |
|---|---|
| `sanga` | benar/salah; berhenti jika sisi kiri `botul` |
| `dohot` | benar/salah; berhenti jika sisi kiri `sala` |
| `==` `!=` | semua jenis; jenis berbeda berarti tidak sama; daftar dibandingkan isinya |
| `<` `<=` `>` `>=` | dua angka, atau dua teks (menurut urutan kode Unicode) |
| `+` `-` | dua angka; `+` juga menyambung dua teks |
| `*` `/` `%` | dua angka; tanda hasil `%` mengikuti angka yang dibagi |
| `-` `!` di depan | angka untuk `-`; benar/salah untuk `!` |

Perbandingan tidak bisa dirangkai: tulis `0 < x dohot x < 10`, bukan `0 < x < 10`. Angka dan teks tidak digabung otomatis; pakai `tulisan(...)`.

## Perintah

- `tuliskon x` menampilkan `x` lalu pindah baris. Teks di dalam daftar tampil berkutip.
- `sapai "..."` menampilkan pertanyaan tanpa pindah baris, lalu menunggu satu baris jawaban. Hasilnya selalu teks.
- `anggo` dan `salolot` memerlukan syarat bernilai benar/salah.

## Fungsi

- `karejo` hanya boleh di tingkat teratas dan bisa dipanggil sebelum baris definisinya. Nama fungsi tidak boleh dibuat dua kali.
- Nama fungsi dan nama variabel terpisah, jadi keduanya boleh sama.
- Fungsi bisa membaca dan mengubah variabel tingkat teratas, tetapi tidak variabel milik pemanggilnya.
- `mulak nilai` menghentikan fungsi dan mengembalikan nilai. `mulak` tanpa nilai adalah MDL001.
- Fungsi yang selesai tanpa `mulak` hanya bisa dipanggil sebagai perintah. Memakai hasilnya adalah MDL003.
- Fungsi buatan sendiri boleh memakai nama fungsi bawaan dan menggantikannya.

## Daftar

`d[i]` membaca dan `d[i] = nilai` mengubah isi daftar. Indeks adalah bilangan bulat mulai dari 0; di luar itu MDL006. Teks tidak bisa diindeks.

## Fungsi bawaan

| Fungsi | Hasil |
|---|---|
| `tulisan(x)` | `x` sebagai teks |
| `angko(t)` | teks menjadi angka; spasi di tepi diabaikan; MDL008 jika tidak bisa |
| `parbaeni(a, b)` | bilangan bulat acak dari `a` sampai `b`, keduanya ikut |
| `bahat(x)` | banyaknya karakter teks (titik kode Unicode) atau isi daftar |
| `tamba(d, x)` | menambah `x` di akhir daftar `d`; tidak mengembalikan nilai |

## Error

```
Sala [MDL002] baris 3: inda adong goar "nma"
  Artinya: nama "nma" belum dibuat.
  Saran: Mungkin maksudnya nama?
```

| Kode | Sebab |
|---|---|
| MDL001 | tulisan tidak sesuai tata bahasa, termasuk `sidung` yang kurang |
| MDL002 | nama belum dibuat |
| MDL003 | jenis nilai tidak cocok |
| MDL004 | dibagi nol, termasuk `%` |
| MDL005 | banyaknya isian fungsi tidak cocok |
| MDL006 | indeks di luar daftar |
| MDL007 | batas terlampaui |
| MDL008 | masukan tidak bisa menjadi angka, atau masukan sudah habis |

MDL001 ditemukan sebelum program berjalan. Error lain muncul saat barisnya dijalankan, jadi keluaran sebelumnya tetap tampil. Error untuk `sidung` atau kurung yang kurang menunjuk baris pembukanya.

## Batas

| Hal | Batas | Kode |
|---|---|---|
| panggilan fungsi bertingkat | 1.000 | MDL007 |
| panjang teks | 10.000.000 byte | MDL007 |
| isi daftar | 10.000.000 nilai | MDL007 |
| waktu jalan di web, di luar waktu menunggu jawaban | 5 detik | MDL007 |
| kurung atau blok bersarang | 100 tingkat | MDL001 |
| operator dalam satu perintah | 500 | MDL001 |
| isian satu panggilan | 255 | MDL001 |

## Perintah `mdl`

| Perintah | Fungsi |
|---|---|
| `mdl file.mdlg` | menjalankan program |
| `mdl` | mode interaktif; ketik `keluar` untuk berhenti |
| `mdl poda` | menampilkan Poda Na Lima |
| `mdl fmt file.mdlg` | merapikan indentasi; isi baris tidak diubah |
| `mdl --version` | menampilkan versi |

`mandailang` adalah nama lain untuk `mdl`. Kode keluar: 0 berhasil, 1 error program, 2 salah pemakaian (termasuk file tidak ada atau bukan UTF-8). Keluaran program masuk ke stdout, error ke stderr. Variabel lingkungan `MANDAILANG_SEED` membuat hasil `parbaeni` sama di setiap jalan.

Di mode interaktif, ekspresi tanpa perintah langsung ditampilkan nilainya. Blok yang belum ditutup menunggu baris berikutnya; dua baris kosong berturut-turut membatalkannya.

## Aksara

Playground bisa menampilkan program dalam aksara Batak bentuk Mandailing. Ini tampilan saja; program tetap ditulis dengan huruf Latin.

| Latin | Aksara | Latin | Aksara | Latin | Aksara |
|---|---|---|---|---|---|
| a | ᯀ | i | ᯤ | u | ᯥ |
| ha | ᯄ | ka | ᯄ᯦ | ba | ᯅ |
| pa | ᯇ | na | ᯊ | wa | ᯋ |
| ga | ᯎ | ja | ᯐ | da | ᯑ |
| ra | ᯒ | ma | ᯔ | ta | ᯖ |
| sa | ᯚ | ca | ᯚ᯦ | ya | ᯛ |
| nga | ᯝ | la | ᯞ | nya | ᯠ |

Tanda vokal: *e* ◌ᯩ, *i* ◌ᯪ, *o* ◌ᯬ, *u* ◌ᯮ. Bunyi *-ng* di akhir suku kata ditulis ◌ᯰ, dan ◌᯲ mematikan vokal. Tanda ◌᯦ (*tompi*) membedakan *ka* dari *ha* dan *ca* dari *sa*; sebagian naskah tidak memakainya, termasuk untuk *k* di akhir suku kata. Di sini tanda itu selalu ditulis supaya bacaannya tidak ganda. Bunyi serapan memakai huruf terdekat: *f* dan *v* menjadi *p*, *z* menjadi *j*, *q* menjadi *k*, *x* menjadi *ks*. Angka dan tanda baca tidak diubah.
