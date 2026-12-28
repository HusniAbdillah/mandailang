# Spesifikasi MandaiLang

Dokumen ini menetapkan perilaku bahasa. Bila dokumen dan program berbeda, anggap itu bug dan laporkan. Arti dan sumber tiap kata ada di [VOCABULARY.md](VOCABULARY.md), sedangkan alasan di balik keputusan ada di [DECISIONS.md](DECISIONS.md).

## Contoh

```mandailang
bontuk Barang(nama, arga)

karejo total(belanja)
    mulak etong(gonti(belanja, karejo(b): b.arga))
sidung

baen belanja = [Barang("lasiak", 12000), Barang("eme", 65000)]
satiop b : belanja
    anggo b.arga > 50000
        tuliskon "\(b.nama) mahal"
    sidung
sidung
tuliskon "Total:", total(belanja)
```

```hasil
eme mahal
Total: 77000
```

## Teks program

- File berekstensi `.mdlg` dengan encoding UTF-8. BOM di awal file diabaikan.
- Satu baris berisi satu perintah. Baris baru di dalam `( )`, `[ ]`, dan `{ }` diabaikan, jadi list panjang boleh ditulis di beberapa baris.
- Indentasi bebas. Komentar diawali `#` sampai akhir baris.
- Nama diawali huruf atau `_`, boleh berisi angka, dan membedakan huruf besar-kecil. Huruf Unicode boleh dipakai.
- Angka ditulis `12` atau `3.5`. Bentuk `.5`, `5.`, dan `1e5` tidak berlaku.
- Teks diapit kutip ganda dan selesai di baris yang sama. Escape: `\n`, `\t`, `\"`, `\\`.
- `\(ekspresi)` di dalam teks diganti dengan nilainya: `"Horas \(nama)"`.

Kata kunci berikut tidak bisa menjadi nama:

`baen` `totop` `tuliskon` `sapai` `anggo` `inda` `ligi` `cocok` `salolot` `ulaki` `satiop` `saima` `patorus` `karejo` `mulak` `bontuk` `cubo` `pake` `botul` `sala` `kosong` `dohot` `sanga` `sidung`

## Tata bahasa

```ebnf
program    = { pernyataan } ;
pernyataan = ( "baen" | "totop" ) NAMA { "," NAMA } "=" nilai
           | tujuan { "," tujuan } "=" nilai
           | tujuan OPERATOR "=" ekspresi
           | tujuan ( "++" | "--" )
           | "tuliskon" nilai [ "," ]
           | "anggo" ekspresi blok { "anggo inda anggo" ekspresi blok }
             [ "anggo inda" blok ] "sidung"
           | "ligi" ekspresi cocok { cocok } [ "anggo inda" blok ] "sidung"
           | "salolot" ekspresi blok "sidung"
           | "ulaki" blok "sidung" "salolot" ekspresi
           | "satiop" NAMA { "," NAMA } ":" ( ekspresi | rentang ) blok "sidung"
           | "saima" | "patorus"
           | "cubo" blok "anggo sala" NAMA blok "sidung"
           | "karejo" NAMA parameter blok "sidung"
           | "bontuk" NAMA "(" [ NAMA { "," NAMA } ] ")"
           | "mulak" nilai
           | "pake" TEKS
           | panggilan ;
blok       = { pernyataan } ;
cocok      = "cocok" ( ekspresi | rentang ) { "," ( ekspresi | rentang ) } blok ;
parameter  = "(" [ satu { "," satu } ] ")" ;
satu       = NAMA [ "=" ekspresi ] ;
nilai      = ekspresi { "," ekspresi } ;
tujuan     = NAMA | akhiran "[" ekspresi "]" | akhiran "." NAMA ;
rentang    = ekspresi ( ".." | "..=" ) ekspresi ;
ekspresi   = unary { OPERATOR unary } ;
unary      = [ "-" | "!" | "~" ] pangkat ;
pangkat    = akhiran [ "**" unary ] ;
akhiran    = utama { "[" indeks "]" | "." NAMA | argumen } ;
indeks     = ekspresi | [ ekspresi ] ".." [ ekspresi ] | [ ekspresi ] "..=" ekspresi ;
argumen    = "(" [ nilai ] ")" ;
utama      = ANGKA | TEKS | "botul" | "sala" | "kosong" | NAMA
           | "sapai" [ TEKS ] | "(" ekspresi ")" | "[" [ nilai ] "]"
           | "{" [ nilai ] "}" | "{" isi { "," isi } "}"
           | "karejo" parameter ":" ekspresi
           | "anggo" ekspresi ":" ekspresi "anggo inda" [ "anggo" ekspresi ] ":" ekspresi ;
isi        = ekspresi ":" ekspresi ;
panggilan  = akhiran argumen ;
```

Tiap pernyataan diakhiri baris baru. Begitu juga syarat `anggo` dan `salolot`, isi `ligi` dan `cocok`, `ulaki`, serta kepala `satiop` dan `karejo`. Urutan `OPERATOR` ada di bagian [Operator](#operator).

`anggo inda` berarti "jika tidak". `inda` tidak punya arti lain. Negasi hanya `!` dan `!=`. `anggo sala` di dalam `cubo` menangani error. Di tempat lain artinya syarat yang selalu salah.

## Nilai

| Jenis | Contoh | Catatan |
|---|---|---|
| angka | `12`, `3.5` | bilangan bulat 64-bit yang tepat, atau pecahan 64-bit |
| big | `big("123456789012345678901")` | bilangan bulat sampai 100.000 angka, lihat [Bilangan besar](#bilangan-besar) |
| teks | `"horas"` | Unicode, tidak bisa diubah isinya |
| benar/salah | `botul`, `sala` | |
| kosong | `kosong` | tidak ada isinya, dan hanya sama dengan `kosong` |
| list | `[1, "dua", [3]]` | berurutan, isinya boleh campur |
| map | `{"aek": 3, "dolok": 5}` | pasangan kunci dan nilai, selalu urut menurut kunci |
| lugut | `{3, 5}` | himpunan (*set*): tiap isi hanya sekali, selalu urut. Yang kosong ditulis `lugut()` |
| multiset | `multiset([3, 5, 3])` | seperti lugut, tetapi isi yang sama boleh berulang |
| heap | `heap([5, 3])` | antrean prioritas, yang terkecil keluar lebih dulu |
| bontuk | `Titik(3, 4)` | nilai dengan nama untuk tiap isinya |
| karejo | `karejo(x): x * 2` | fungsi juga sebuah nilai |

Bilangan bulat tepat dari -9223372036854775808 sampai 9223372036854775807. Kalau hasil hitungannya di luar itu, program berhenti dengan MDL007, bukan memberi angka yang salah. Pecahan yang nilainya bulat menjadi bilangan bulat, jadi `6 / 3` adalah `2`.

List, map, lugut, multiset, heap, dan bontuk dibagi, bukan disalin: setelah `baen b = a`, mengubah `b[0]` juga mengubah `a[0]`. Pakai `tiru(a)` untuk salinan yang terpisah.

Kunci map serta isi lugut, multiset, dan heap harus angka, big, teks, benar/salah, `kosong`, atau list dan bontuk yang berisi itu. Kunci disalin saat disimpan, jadi tidak bisa berubah dari luar.

## Variabel dan blok

- `baen` membuat variabel di blok tempatnya ditulis. Variabel hilang saat blok ditutup.
- `baen a, b = [1, 2]` membuat beberapa variabel dari isi list. Banyaknya harus sama. `baen a, b = 1, 2` artinya sama.
- `a, b = b, a` menukar isi. Semua nilai di kanan dihitung lebih dulu.
- `x += 1` berarti `x = x + 1`. Bentuk ini berlaku untuk semua operator hitung dan bit, juga untuk `d[i]` dan `p.x`.
- `x++` menambah satu dan `x--` mengurangi satu. Keduanya perintah di baris sendiri, bukan bagian dari hitungan.
- Memakai atau mengubah variabel yang belum dibuat adalah MDL002.
- Blok di dalam boleh membaca dan mengubah variabel di luarnya. `baen` dengan nama yang sama di blok dalam membuat variabel baru yang menutupi variabel luar sampai blok selesai.
- `baen` kedua dengan nama yang sama di blok yang sama mengganti nilainya.

Bagian-bagian sebuah perintah selalu dihitung dari kiri ke kanan.

### Nilai tetap

`totop` membuat nama yang nilainya tidak bisa diganti. Mencoba menggantinya, atau membuat nama yang sama lagi di blok itu, adalah MDL001 dan ditemukan sebelum program berjalan.

```mandailang
totop PI = 3.14
totop SENIN, SELASA, RABU = 0, 1, 2
totop warna = ["merah", "hitam"]

tamba(warna, "putih")
tuliskon PI * 2, RABU, warna
```

```hasil
6.28 2 ["merah", "hitam", "putih"]
```

Yang tetap adalah namanya. Isi list, map, atau bontuk di dalamnya masih bisa diubah. Fungsi dan blok di dalam boleh membuat variabel sendiri dengan nama yang sama.

## Operator

Dari yang paling lemah sampai paling kuat:

| Operator | Berlaku untuk |
|---|---|
| `sanga` | benar/salah, berhenti jika sisi kiri `botul` |
| `dohot` | benar/salah, berhenti jika sisi kiri `sala` |
| `==` `!=` | semua jenis. Jenis berbeda berarti tidak sama, sedangkan list dan sejenisnya dibandingkan isinya |
| `<` `<=` `>` `>=` | dua angka, dua teks (menurut kode Unicode), dua list, atau dua bontuk yang sama |
| `\|` | bit atau, gabungan dua lugut |
| `^` | bit yang berbeda, isi yang hanya ada di salah satu lugut |
| `&` | bit dan, irisan dua lugut |
| `<<` `>>` | menggeser bit sejauh 0 sampai 63 |
| `+` `-` | dua angka. `+` juga menyambung dua teks atau dua list, dan `-` juga selisih dua lugut |
| `*` `/` `//` `%` | dua angka. `[0] * 5` mengulang isi list |
| `-` `!` `~` di depan | angka untuk `-`, benar/salah untuk `!`, bilangan bulat untuk `~` |
| `**` | pangkat, dihitung dari kanan: `2 ** 3 ** 2` adalah 512 |

- `/` memberi pecahan kalau tidak habis dibagi. `//` membuang pecahannya, dan `%` memberi sisanya dengan tanda angka yang dibagi: `-7 // 2` adalah `-3` dan `-7 % 2` adalah `-1`.
- `-2 ** 2` adalah `-4`, karena pangkat lebih kuat.
- Perbandingan tidak bisa dirangkai: tulis `0 < x dohot x < 10`, bukan `0 < x < 10`.
- Angka dan teks tidak digabung otomatis. Pakai `tulisan(...)` atau `\(...)`.

## Perintah

- `tuliskon x` menampilkan `x` lalu pindah baris. `tuliskon a, b` memberi satu spasi di antaranya. Teks di dalam list tampil berkutip.
- `sapai "..."` menampilkan pertanyaan tanpa pindah baris, lalu menunggu satu baris jawaban. `sapai` tanpa teks langsung menunggu. Hasilnya selalu teks.
- `tuliskon x,` dengan koma di akhir tidak pindah baris, dan tidak menambah spasi.
- `anggo` dan `salolot` memerlukan syarat bernilai benar/salah.
- `satiop x : d` mengulang untuk tiap isi list, huruf teks, kunci map, atau isi lugut, multiset, dan heap. `satiop k, v : m` mengambil kunci dan nilai map sekaligus, dan memecah isi list berupa list.
- `satiop i : a..b` menghitung dari `a` sampai sebelum `b`, dan `a..=b` sampai `b`. Rentang yang terbalik tidak diulang sama sekali.
- `saima` keluar dari perulangan terdalam, dan `patorus` langsung ke putaran berikutnya. Kata di versi 1.0.0, `honti` dan `torus`, masih diterima.

- `ulaki` menjalankan bloknya sekali, lalu mengulangnya selama syarat di `sidung salolot` bernilai `botul`. Variabel yang dibuat di dalam bloknya tidak bisa dipakai di syarat itu.

Isi yang ditambahkan ke list selama `satiop` berjalan ikut dikunjungi. Untuk map, lugut, multiset, dan heap, yang dikunjungi adalah isinya saat perulangan dimulai.

### Memilih menurut nilai

`ligi` menghitung nilainya sekali, lalu menjalankan `cocok` pertama yang sama dengannya. Isi `cocok` boleh beberapa nilai atau rentang, dan dihitung hanya kalau `cocok` sebelumnya tidak sesuai. `anggo inda` di akhir berjalan kalau tidak ada yang sesuai.

```mandailang
karejo jenis_hari(hari)
    ligi hari
    cocok "sabtu", "minggu"
        mulak "libur"
    cocok "senin"
        mulak "mulai lagi"
    anggo inda
        mulak "biasa"
    sidung
sidung

tuliskon jenis_hari("minggu"), jenis_hari("senin"), jenis_hari("rabu")
baen suhu = 31
tuliskon anggo suhu < 20: "ngali" anggo inda anggo suhu < 30: "sejuk" anggo inda: "milas"
```

```hasil
libur mulai lagi biasa
milas
```

- Hanya satu `cocok` yang berjalan. Tidak perlu `saima` di akhirnya, dan `saima` di dalam `ligi` keluar dari perulangan di luarnya.
- Nilai dibandingkan seperti `==`, jadi teks dan list juga bisa. Rentang dibandingkan dengan `>=` dan `<`, jadi pecahan di dalamnya ikut sesuai, dan jenisnya harus sama dengan nilai yang dilihat.
- `anggo syarat: nilai anggo inda: nilai_lain` adalah pilihan sebagai nilai. Hanya nilai yang terpilih yang dihitung, dan `anggo inda` selalu wajib.

## Fungsi

- `karejo nama(...)` hanya boleh di luar blok dan bisa dipanggil sebelum baris definisinya. Nama fungsi tidak boleh dibuat dua kali.
- Fungsi bisa membaca dan mengubah variabel global, tetapi tidak variabel milik pemanggilnya.
- `mulak nilai` menghentikan fungsi dan mengembalikan nilai. `mulak a, b` mengembalikan list. `mulak` tanpa nilai adalah MDL001.
- Parameter boleh punya nilai bawaan, misalnya `karejo sapa(nama, salam = "Horas")`. Nilainya dihitung di setiap panggilan yang tidak mengisinya, dan boleh memakai parameter sebelumnya. Yang punya nilai bawaan ditulis paling akhir.
- Fungsi yang selesai tanpa `mulak` hanya bisa dipanggil sebagai perintah. Memakai hasilnya adalah MDL003.
- Fungsi buatan sendiri boleh memakai nama fungsi bawaan dan menggantikannya.
- Nama fungsi tanpa kurung adalah nilai, jadi `susun(d, bahat)` mengurutkan menurut panjangnya.
- `karejo(x): x * 2` adalah fungsi tanpa nama yang isinya satu ekspresi. Fungsi ini mengingat nilai variabel di sekitarnya saat dibuat, sedangkan variabel global dibaca saat dipanggil.
- Nama fungsi dan nama variabel terpisah, jadi keduanya boleh sama. Kalau variabelnya berisi fungsi, variabel itu yang dipanggil.
- `x.f(a)` sama dengan `f(x, a)`, sehingga pekerjaan bisa dirangkai: `t.trim().sarak()`.

## Bontuk

`bontuk Titik(x, y)` membuat jenis nilai baru. `Titik(3, 4)` membuat nilainya, `p.x` membaca, dan `p.x = 5` mengubah isinya.

```mandailang
bontuk Titik(x, y)

karejo geser(titik, dx)
    titik.x += dx
sidung

baen p = Titik(3, 4)
p.geser(10)
tuliskon p, p == Titik(13, 4)
```

```hasil
Titik(x: 13, y: 4) botul
```

Dua bontuk sama kalau jenis dan semua isinya sama. Urutannya mengikuti isi pertama, lalu kedua, dan seterusnya. Tanda titik juga membaca map dengan kunci teks: `m.nama` sama dengan `m["nama"]`.

### Dari class ke bontuk

MandaiLang tidak punya class. Yang biasa dikerjakan dengan class ditulis begini:

| Dengan class | Di MandaiLang |
|---|---|
| class dan isinya | `bontuk Tabungan(nama, saldo)` |
| constructor | `Tabungan("Nia", 0)`, atau fungsi yang mengisi nilai awalnya |
| method | fungsi yang menerima nilainya di depan, dipanggil `t.simpan(5000)` |
| inheritance | tidak ada. Simpan bontuk lain sebagai isi, misalnya `t.pemilik.nama` |
| method yang berbeda di tiap jenis (polymorphism) | simpan fungsinya sebagai isi, lalu panggil `(b.luas)()` |
| private | tidak ada. Semua isi bisa dibaca dan diubah |

Nama fungsi hanya bisa dipakai sekali di seluruh program, jadi dua bontuk tidak bisa punya fungsi `luas` sendiri-sendiri. Kalau caranya harus berbeda, simpan fungsinya di dalam nilainya:

```mandailang
bontuk Bidang(nama, luas)

karejo persegi(sisi)
    mulak Bidang("persegi", karejo(): sisi * sisi)
sidung

karejo persegi_panjang(p, l)
    mulak Bidang("persegi panjang", karejo(): p * l)
sidung

satiop b : [persegi(4), persegi_panjang(3, 5)]
    tuliskon b.nama, (b.luas)()
sidung
```

```hasil
persegi 16
persegi panjang 15
```

Tanda kurung di `(b.luas)()` perlu, karena `b.luas()` mencari fungsi yang bernama `luas`.

## List dan teks

| Bentuk | Hasil |
|---|---|
| `d[i]` | isi di indeks `i`, mulai dari 0. Di luar itu MDL006 |
| `d[a..b]`, `d[a..=b]` | potongan baru dari `a` sampai sebelum `b`, atau sampai `b` |
| `d[a..]`, `d[..b]` | potongan sampai akhir, atau dari awal |
| `d[i] = x` | mengubah isi list. Huruf di dalam teks tidak bisa diubah |

`tamba` dan `buat` di kedua ujung list sama cepatnya, jadi satu list bisa menjadi tumpukan maupun antrean:

```mandailang
baen d = [3, 4]
tamba(d, 5)
tamba(d, 0, 2)
tuliskon d
tuliskon buat(d), buat(d, 0), d
tuliskon "Panyabungan"[0..=2], [1, 2, 3][1..]
```

```hasil
[2, 3, 4, 5]
5 2 [3, 4]
Pan [2, 3]
```

## Map, lugut, multiset, dan heap

```mandailang
baen umur = {"Lokot": 12, "Butet": 9}
umur["Togu"] = 10
apus(umur, "Lokot")
satiop nama, u : umur
    tuliskon nama, u
sidung
tuliskon adong(umur, "Lokot"), isi(umur, "Lokot", 0)

tuliskon {1, 2, 3} & {2, 3, 4}, lugut([5, 5, 1])

baen antrean = heap([[5, "dolok"], [2, "aek"]])
tamba(antrean, [3, "ulu"])
tuliskon buat(antrean)

baen harga = multiset([5, 3, 5])
tuliskon bahat(harga, 5), apus(harga, 5), harga
```

```hasil
Butet 9
Togu 10
sala 0
{2, 3} {1, 5}
[2, "aek"]
2 botul multiset([3, 5])
```

Membaca kunci yang tidak ada adalah MDL006. Mencari, menambah, dan menghapus di map, lugut, multiset, dan heap memerlukan waktu sebanding dengan logaritma banyaknya isi.

## Bilangan besar

`big(...)` membuat bilangan bulat yang boleh melewati batas 64 bit. Isinya bilangan bulat biasa, atau teks kalau angkanya lebih dari 19.

```mandailang
baen a = big("123456789012345678901234567890")
tuliskon a + 1, a % 1000
tuliskon big(2) ** 100
tuliskon a > 5, big(5) == 5, gcd(a, 30)
```

```hasil
123456789012345678901234567891 890
1267650600228229401496703205376
botul botul 30
```

- Hasil hitungan yang melibatkan `big` tetap `big`. Pasangannya boleh `big` lain atau bilangan bulat biasa. Dengan pecahan menjadi MDL003.
- `/` hanya untuk pembagian yang habis. Selain itu pakai `//` dan `%`.
- Operator bit tidak tersedia. `angko(a)` mengubahnya ke angka biasa, atau MDL007 kalau tidak muat.
- Angka biasa tidak pernah berubah menjadi `big` dengan sendirinya. Hasil yang tidak muat tetap MDL007, supaya kesalahan hitung cepat terlihat.

## Fungsi bawaan

### Semua jenis

| Fungsi | Hasil |
|---|---|
| `tulisan(x)` | `x` sebagai teks. `tulisan(x, n)` dengan `n` angka di belakang koma |
| `angko(t)` | teks menjadi angka, atau seluruh isi list. MDL008 jika tidak bisa |
| `big(x)` | teks atau bilangan bulat menjadi bilangan besar, atau seluruh isi list. MDL008 jika tidak bisa |
| `jenis(x)` | nama jenisnya, misalnya `"angka"` atau `"list"` |
| `tiru(x)` | salinan sampai ke isi terdalam |
| `tolak(pesan)` | menghentikan program dengan MDL009 dan pesan itu |

### List, map, lugut, multiset, heap, dan teks

| Fungsi | Hasil |
|---|---|
| `bahat(x)` | banyaknya huruf atau isi. `bahat(x, k)` menghitung berapa kali `k` ada di list, teks, atau multiset |
| `tamba(d, x)` | menambah di akhir list, atau ke lugut, multiset, dan heap. `tamba(d, i, x)` menyisipkan di indeks `i` |
| `buat(d)` | mengeluarkan isi terakhir list, atau yang terkecil dari heap. `buat(d, i)` mengeluarkan isi di indeks atau kunci `i` |
| `apus(m, k)` | menghapus dari map atau lugut, atau satu saja dari multiset. Hasilnya `botul` jika tadinya ada |
| `adong(x, k)` | apakah kunci, isi, atau bagian teks itu ada |
| `isi(x, k, lain)` | `x[k]`, atau `lain` jika tidak ada |
| `jalaki(x, k)` | indeks pertama di list atau teks, atau -1 |
| `susun(d)` | mengurutkan list itu sendiri. `susun(d, f)` mengurutkan menurut hasil `f` |
| `gonti(d, f)` | list baru berisi hasil `f` untuk tiap isi. `gonti(t, lama, baru)` mengganti bagian teks |
| `pili(d, f)` | list baru berisi yang membuat `f` bernilai `botul` |
| `etong(d)` | jumlah semua isi |
| `menek(d)`, `godang(d)` | isi terkecil dan terbesar, juga `menek(a, b, ...)` |
| `itoru(s, x)`, `iginjang(s, x)` | di lugut, multiset, dan map: isi terbesar yang tidak lebih dari `x`, dan isi terkecil yang tidak kurang dari `x`, atau `kosong`. Di list yang urut, hasilnya indeks |
| `list(x)`, `map(d)`, `lugut(x)`, `multiset(x)`, `heap(x)` | koleksi baru dari isi `x`. Tanpa argumen berarti kosong, dan `map` memerlukan list pasangan |
| `balik(x)` | teks atau list yang dibalik |
| `next_permutation(d)` | mengubah list itu ke urutan berikutnya. Hasilnya `sala` jika sudah yang terakhir, dan listnya kembali ke urutan pertama |
| `permutations(x)` | list berisi semua urutan isi `x`, mulai dari yang terkecil. Urutan yang sama hanya sekali |

### Teks

| Fungsi | Hasil |
|---|---|
| `sarak(t)` | list kata, dipisah di spasi. `sarak(t, p)` memisah di `p`, dan `sarak(t, "")` per huruf |
| `padomu(d, p)` | isi list disambung menjadi teks dengan `p` di antaranya |
| `upper(t)`, `lower(t)`, `trim(t)` | huruf besar, huruf kecil, tanpa spasi di tepi |
| `ord(h)`, `chr(n)` | huruf menjadi nomor Unicode, dan sebaliknya |

### Angka

| Fungsi | Hasil |
|---|---|
| `abs(x)`, `sqrt(x)`, `exp(x)`, `log(x)` | nilai mutlak, akar, pangkat dari *e*, logaritma natural |
| `hibul(x)`, `floor(x)`, `ceil(x)` | dibulatkan ke yang terdekat, ke bawah, ke atas |
| `gcd(a, b, ...)`, `lcm(a, b, ...)` | FPB dan KPK bilangan bulat, atau isi satu list. Hasilnya tidak pernah negatif, dan `gcd(0, 0)` adalah 0 |
| `sin(x)`, `cos(x)`, `tan(x)`, `asin(x)`, `acos(x)`, `atan2(y, x)` | dalam radian. `asin` dan `acos` memerlukan angka dari -1 sampai 1 |
| `parbaeni(a, b)` | bilangan bulat acak dari `a` sampai `b`, keduanya ikut |

### Waktu, data, dan file

| Fungsi | Hasil |
|---|---|
| `sannari()` | detik sejak 1 Januari 1970 |
| `ari(s)` | map berisi `tahun`, `bulan`, `tanggal`, `hari`, `jam`, `menit`, `detik` menurut UTC |
| `json(x)`, `parse_json(t)` | nilai menjadi teks JSON, dan sebaliknya |
| `baca(nama)`, `simpan(nama, x)` | membaca dan menulis file teks, hanya di `mdl` |
| `args()` | list kata setelah nama program di perintah `mdl` |

## Menangani error

`cubo` menjalankan bloknya. Kalau ada error, sisanya dilewati dan blok `anggo sala` berjalan dengan keterangan error itu.

```mandailang
karejo bagi(a, b)
    cubo
        mulak a / b
    anggo sala e
        tuliskon e.kode, e.arti
        mulak kosong
    sidung
sidung

tuliskon bagi(6, 0)
```

```hasil
MDL004 angka tidak bisa dibagi nol
kosong
```

Keterangannya berupa map dengan `kode`, `pesan`, `arti`, `saran`, dan `baris`, ditambah `file` kalau terjadi di file lain. Error dari `tolak(...)` ditangani dengan cara yang sama. MDL001 tidak bisa ditangani karena ditemukan sebelum program berjalan.

## Beberapa file

`pake "alat/hitung.mdlg"` memasukkan fungsi, bontuk, dan variabel global dari file lain di titik itu. Alamatnya dihitung dari file yang menulisnya. File yang sama hanya dimasukkan sekali, jadi dua file boleh saling memakai. `pake` hanya boleh di luar blok, dan hanya tersedia di `mdl`.

## Error

```hasil
Sala [MDL002] baris 3: inda adong goar "nma"
  Artinya: nama "nma" belum dibuat.
  Saran: Mungkin maksudnya nama?
```

| Kode | Sebab |
|---|---|
| MDL001 | tulisan tidak sesuai tata bahasa, termasuk `sidung` yang kurang |
| MDL002 | nama belum dibuat, atau bontuk tidak punya isi itu |
| MDL003 | jenis nilai tidak cocok |
| MDL004 | dibagi nol, termasuk `//` dan `%` |
| MDL005 | banyaknya argumen atau nama tidak cocok |
| MDL006 | indeks atau kunci tidak ada |
| MDL007 | batas terlampaui, termasuk bilangan bulat yang terlalu besar |
| MDL008 | input tidak bisa menjadi angka atau JSON, atau input sudah habis |
| MDL009 | program memanggil `tolak(...)` |
| MDL010 | file tidak bisa dibaca atau ditulis, atau tidak tersedia di sini |

MDL001 ditemukan sebelum program berjalan. Error lain muncul saat barisnya dijalankan, jadi output sebelumnya tetap tampil. Error untuk `sidung` atau kurung yang kurang menunjuk baris pembukanya.

## Batas

| Hal | Batas | Kode |
|---|---|---|
| panggilan fungsi bertingkat | 100.000 | MDL007 |
| panjang teks | 10.000.000 byte | MDL007 |
| panjang `big` | sekitar 100.000 angka | MDL007 |
| isi list, map, lugut, multiset, atau heap | 10.000.000 nilai | MDL007 |
| list yang disalin, dibandingkan, atau dijadikan JSON | 200 tingkat | MDL007 |
| waktu jalan di web, di luar waktu menunggu jawaban | 10 detik | MDL007 |
| kurung atau blok bertingkat | 100 tingkat | MDL001 |
| operator dalam satu perintah | 500 | MDL001 |
| argumen satu panggilan | 255 | MDL001 |

## Perintah `mdl`

| Perintah | Fungsi |
|---|---|
| `mdl file.mdlg` | menjalankan program. Kata setelahnya menjadi `args()` |
| `mdl` | mode interaktif. Ketik `keluar` untuk berhenti |
| `mdl uji file.mdlg` | mencocokkan program dengan contoh `file1.in` dan `file1.out`, `file2.in`, dan seterusnya |
| `mdl cpp file.mdlg` | menampilkan program itu sebagai satu file C++ |
| `mdl fmt file.mdlg` | merapikan indentasi tanpa mengubah isi baris |
| `mdl poda` | menampilkan Poda Na Lima |
| `mdl --version` | menampilkan versi |

`mandailang` adalah nama lain untuk `mdl`. Kode keluar: 0 berhasil, 1 error program atau contoh yang tidak cocok, 2 salah pemakaian (termasuk file tidak ada atau bukan UTF-8). Output program masuk ke stdout, error ke stderr. Variabel lingkungan `MANDAILANG_SEED` membuat hasil `parbaeni` sama di setiap jalan.

Di mode interaktif, ekspresi tanpa perintah langsung ditampilkan nilainya. Blok yang belum ditutup menunggu baris berikutnya. Dua baris kosong berturut-turut membatalkannya.

## Dari C++ ke MandaiLang

| C++ | MandaiLang |
|---|---|
| `int umur = 12;` | `baen umur = 12` |
| `const double PI = 3.14;` | `totop PI = 3.14` |
| `enum Hari { SENIN, SELASA };` | `totop SENIN, SELASA = 0, 1` |
| `cout << x << "\n";` | `tuliskon x` |
| `cout << x;` | `tuliskon x,` |
| `cin >> n;` | `baen n = angko(sapai)` |
| `// komentar` | `# komentar` |
| `a && b`, `a \|\| b`, `!a` | `a dohot b`, `a sanga b`, `!a` |
| `x++;`, `x += 5;` | `x++`, `x += 5` |
| `a / b` untuk bilangan bulat | `a // b` |
| `pow(a, b)` | `a ** b` |
| `x > 0 ? "ya" : "tidak"` | `anggo x > 0: "ya" anggo inda: "tidak"` |
| `if`, `else if`, `else` | `anggo`, `anggo inda anggo`, `anggo inda` |
| `switch`, `case`, `default` | `ligi`, `cocok`, `anggo inda` |
| `while (i < 9) { }` | `salolot i < 9` |
| `do { } while (i < 9);` | `ulaki`, ditutup `sidung salolot i < 9` |
| `for (int i = 0; i < n; i++)` | `satiop i : 0..n` |
| `for (auto x : d)` | `satiop x : d` |
| `break`, `continue` | `saima`, `patorus` |
| `int luas(int p, int l = 1) { return p * l; }` | `karejo luas(p, l = 1)`, `mulak p * l`, `sidung` |
| `[](int x) { return x * 2; }` | `karejo(x): x * 2` |
| `struct Titik { int x, y; };` | `bontuk Titik(x, y)` |
| `vector`, `map`, `set`, `multiset` | `[1, 2]`, `{"a": 1}`, `{1, 2}`, `multiset(d)` |
| `stack`, `queue`, `deque` | list dengan `tamba` dan `buat` |
| `priority_queue` | `heap(d)`, yang terkecil keluar lebih dulu |
| `try`, `catch`, `throw` | `cubo`, `anggo sala e`, `tolak(pesan)` |
| `#include "alat.h"` | `pake "alat.mdlg"` |

Pointer, reference, template, dan tipe variabel tidak ada, karena memori diurus sendiri dan satu variabel boleh berisi jenis apa pun. Pengganti class dibahas di bagian [Bontuk](#bontuk).

## Ekspor ke C++

`mdl cpp soal.mdlg > soal.cpp` menghasilkan satu file untuk GCC atau Clang dengan C++17. Hasil, urutan hitung, dan pesan errornya sama dengan aslinya. Ukurannya di bawah 64 KB untuk program soal biasa, sesuai batas Codeforces.

`baca`, `simpan`, `ari`, `json`, `parse_json`, dan `args` tidak tersedia di sana. Ekspornya berhenti dengan MDL010. `upper` dan `lower` hanya mengenal huruf Latin dasar dan Eropa Barat.

Periksa aturan lombanya dulu: ada lomba yang membatasi kode buatan alat.

## Aksara

Playground bisa menampilkan program dalam aksara Batak bentuk Mandailing. Ini tampilan saja. Program tetap ditulis dengan huruf Latin.

| Latin | Aksara | Latin | Aksara | Latin | Aksara |
|---|---|---|---|---|---|
| a | ᯀ | i | ᯤ | u | ᯥ |
| ha | ᯄ | ka | ᯄ᯦ | ba | ᯅ |
| pa | ᯇ | na | ᯊ | wa | ᯋ |
| ga | ᯎ | ja | ᯐ | da | ᯑ |
| ra | ᯒ | ma | ᯔ | ta | ᯖ |
| sa | ᯚ | ca | ᯚ᯦ | ya | ᯛ |
| nga | ᯝ | la | ᯞ | nya | ᯠ |

Tanda vokal: *e* ◌ᯩ, *i* ◌ᯪ, *o* ◌ᯬ, *u* ◌ᯮ. Bunyi *-ng* di akhir suku kata ditulis ◌ᯰ, dan ◌᯲ mematikan vokal. Tanda ◌᯦ (*tompi*) membedakan *ka* dari *ha* dan *ca* dari *sa*. Sebagian naskah tidak memakainya, termasuk untuk *k* di akhir suku kata. Di sini tanda itu selalu ditulis supaya bacaannya tidak ganda. Bunyi serapan memakai huruf terdekat: *f* dan *v* menjadi *p*, *z* menjadi *j*, *q* menjadi *k*, *x* menjadi *ks*. Angka dan tanda baca tidak diubah.
