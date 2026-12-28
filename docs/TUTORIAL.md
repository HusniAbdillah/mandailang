# Belajar MandaiLang

Sembilan langkah pendek dari nol, lalu sepuluh pelajaran lanjutan. Setiap contoh bisa langsung dijalankan di playground, atau disimpan sebagai file `.mdlg` lalu dijalankan dengan `mdl nama-file.mdlg`.

## 1. Menampilkan tulisan

`tuliskon` berarti "tuliskan". Apa pun setelahnya muncul di layar.

```mandailang
tuliskon "Horas!"
tuliskon 7 + 2
```

```hasil
Horas!
9
```

Tulisan diapit kutip ganda. Angka dan hitungan tidak perlu kutip. Coba ganti isi kutipnya dengan salammu sendiri.

## 2. Menyimpan nilai

`baen` berarti "buat". Dengan `baen` kamu memberi nama pada sebuah nilai supaya bisa dipakai lagi. Nama itu disebut variabel.

```mandailang
baen huta = "Panyabungan"
baen umur = 12
umur = umur + 1
tuliskon huta
tuliskon umur
```

```hasil
Panyabungan
13
```

`baen` hanya dipakai saat pertama kali membuat. Untuk mengubah isinya, cukup tulis nama, tanda `=`, lalu nilai baru. *Huta* berarti kampung.

## 3. Bertanya

`sapai` berarti "tanyakan". Program berhenti sebentar, menunggu jawaban, lalu lanjut.

```mandailang jawaban=Rina
baen nama = sapai "Ise goarmu? "
tuliskon "Horas, " + nama + "!"
```

```hasil
Ise goarmu? Rina
Horas, Rina!
```

*Ise goarmu?* artinya "siapa namamu?". Tanda `+` menyambung dua teks.

## 4. Angka dan teks

Jawaban dari `sapai` selalu berupa teks, juga ketika isinya angka. Ubah dulu dengan `angko(...)` sebelum dihitung. Sebaliknya, `\(...)` di dalam kutip menyisipkan nilai apa pun ke dalam teks.

```mandailang jawaban=12
baen umur = angko(sapai "Umurmu berapa? ")
tuliskon "Lima tahun lagi umurmu \(umur + 5)"
```

```hasil
Umurmu berapa? 12
Lima tahun lagi umurmu 17
```

## 5. Memilih

`anggo` berarti "kalau". Isi bloknya hanya jalan jika syaratnya benar. `anggo inda` berarti "kalau tidak", dan `anggo inda anggo` memeriksa syarat berikutnya. `sidung`, yang berarti "selesai", menutup blok.

```mandailang
baen hepeng = 20000
baen arga = 15000

anggo hepeng > arga
    tuliskon "Uangnya lebih"
anggo inda anggo hepeng == arga
    tuliskon "Uangnya pas"
anggo inda
    tuliskon "Uangnya kurang"
sidung
```

```hasil
Uangnya lebih
```

*Hepeng* berarti uang dan *arga* berarti harga. Untuk membandingkan, pakai `==` (sama), `!=` (tidak sama), `<`, `<=`, `>`, dan `>=`. Dua syarat bisa digabung dengan `dohot` (dan) atau `sanga` (atau).

## 6. Mengulang

`salolot` berarti "selama". Bloknya diulang terus selama syaratnya benar.

```mandailang
baen i = 1
salolot i <= 9
    tuliskon "Gordang \(i)"
    i += 1
sidung
```

```hasil
Gordang 1
Gordang 2
Gordang 3
Gordang 4
Gordang 5
Gordang 6
Gordang 7
Gordang 8
Gordang 9
```

Gordang Sambilan adalah ansambel sembilan gendang khas Mandailing, dan *sambilan* berarti sembilan. Baris `i += 1`, singkatan dari `i = i + 1`, penting: tanpa itu `i` tetap 1 dan perulangannya tidak pernah berhenti.

## 7. Membuat fungsi

`karejo` berarti "kerja". Fungsi adalah pekerjaan yang diberi nama, sehingga bisa dipanggil berkali-kali. `mulak` ("kembali") menyerahkan hasilnya ke pemanggil.

```mandailang
karejo luas(panjang, lebar)
    mulak panjang * lebar
sidung

tuliskon "Luas saba:", luas(20, 15)
tuliskon "Luas bagas:", luas(8, 6)
```

```hasil
Luas saba: 300
Luas bagas: 48
```

*Saba* berarti sawah dan *bagas* berarti rumah. Koma di `tuliskon` menampilkan beberapa nilai dalam satu baris.

## 8. Menyimpan banyak nilai

List ditulis di dalam kurung siku. `satiop` berarti "setiap": bloknya diulang untuk tiap isi list.

```mandailang
baen bilangan = ["sada", "dua", "tolu"]
tamba(bilangan, "opat")

satiop kata : bilangan
    tuliskon kata
sidung
tuliskon "Yang pertama: \(bilangan[0]), banyaknya: \(bahat(bilangan))"
```

```hasil
sada
dua
tolu
opat
Yang pertama: sada, banyaknya: 4
```

`tamba(...)` ("tambah") menambah isi di akhir, dan `bahat(...)` ("banyak") menghitung isinya. Nomor urutnya dimulai dari 0, jadi `bilangan[0]` adalah isi pertama.

## 9. Membaca pesan error

Semua orang salah ketik. MandaiLang menyebut barisnya, artinya dalam bahasa Indonesia, dan saran perbaikannya.

```mandailang
baen nama = "Rina"
tuliskon nma
```

```hasil
Sala [MDL002] baris 2: inda adong goar "nma"
  Artinya: nama "nma" belum dibuat.
  Saran: Mungkin maksudnya nama?
```

*Inda adong goar* berarti "tidak ada nama". Perbaiki barisnya, lalu jalankan lagi.

## 10. Menghitung dengan rentang

`1..=9` berarti dari 1 sampai 9, dan `0..9` berhenti sebelum 9. Di dalam perulangan, `patorus` ("teruskan") langsung ke putaran berikutnya, sedangkan `saima` ("sudah cukup") keluar.

```mandailang
satiop i : 1..=9
    anggo i % 2 == 0
        patorus
    sidung
    anggo i > 6
        saima
    sidung
    tuliskon i
sidung
```

```hasil
1
3
5
```

`%` adalah sisa bagi. Angka genap bersisa 0 kalau dibagi 2, jadi dilewati.

## 11. Mengolah teks

`sarak(...)` ("pisah") memecah teks menjadi list, dan `padomu(...)` ("satukan") menyambungnya lagi. Huruf diambil dengan nomor, sama seperti isi list.

```mandailang
baen kalimat = "aek milas tu dolok"
baen kata = sarak(kalimat)

tuliskon kata
tuliskon padomu(kata, "-")
tuliskon kalimat[0], kalimat[4..9], upper(kata[3])
tuliskon gonti(kalimat, "milas", "ngali")
```

```hasil
["aek", "milas", "tu", "dolok"]
aek-milas-tu-dolok
a milas DOLOK
aek ngali tu dolok
```

`kalimat[4..9]` mengambil huruf ke-4 sampai sebelum ke-9. *Aek milas* berarti air panas, dan *ngali* berarti dingin.

## 12. Mencari dengan kunci

Map menyimpan pasangan kunci dan nilai, seperti kamus. Kuncinya ditulis di dalam kurung siku. `adong(...)` ("ada") memeriksa apakah kuncinya ada.

```mandailang
baen arga = {"eme": 65000, "lasiak": 12000}
arga["manuk"] = 48000

satiop barang, rupiah : arga
    tuliskon barang + ":", rupiah
sidung
tuliskon adong(arga, "horbo"), isi(arga, "horbo", 0)
```

```hasil
eme: 65000
lasiak: 12000
manuk: 48000
sala 0
```

`isi(arga, "horbo", 0)` mengambil harganya, atau 0 kalau tidak ada. Untuk kumpulan tanpa nilai, pakai lugut (himpunan): `{"eme", "lasiak"}`. *Lasiak* berarti cabai dan *horbo* kerbau.

## 13. Membuat bentuk sendiri

`bontuk` berarti "bentuk". Dengan ini beberapa nilai yang selalu bersama menjadi satu, dan tiap isinya punya nama.

```mandailang
bontuk Saba(pemilik, panjang, lebar)

karejo luas(s)
    mulak s.panjang * s.lebar
sidung

baen s = Saba("Lokot", 20, 15)
s.lebar += 5
tuliskon s.pemilik, s.luas()
```

```hasil
Lokot 400
```

`s.luas()` sama dengan `luas(s)`. Pilih yang lebih enak dibaca. Kalau pernah memakai class di bahasa lain, `bontuk` adalah datanya dan fungsi seperti `luas` adalah method-nya.

## 14. Fungsi sebagai nilai

Fungsi bisa disimpan dan diberikan ke fungsi lain. Yang pendek boleh ditulis langsung tanpa nama: `karejo(x): x * 2`.

```mandailang
baen kata = ["panyabungan", "aek", "dolok"]
susun(kata, bahat)
tuliskon kata

baen angka = [4, 7, 10, 3]
tuliskon gonti(angka, karejo(n): n * n)
tuliskon pili(angka, karejo(n): n > 3)
susun(angka, karejo(n): -n)
tuliskon angka
```

```hasil
["aek", "dolok", "panyabungan"]
[16, 49, 100, 9]
[4, 7, 10]
[10, 7, 4, 3]
```

`susun` mengurutkan menurut hasil fungsinya, `gonti` ("ganti") mengubah tiap isi, dan `pili` ("pilih") menyaringnya.

## 15. Menangani error

`cubo` berarti "coba". Kalau bloknya gagal, program tidak berhenti, tetapi melanjutkan ke `anggo sala`.

```mandailang
satiop jawaban : ["12", "dua belas"]
    cubo
        tuliskon angko(jawaban) + 1
    anggo sala e
        tuliskon e.kode, e.arti
    sidung
sidung
```

```hasil
13
MDL008 "dua belas" tidak bisa diubah ke angka
```

`e` berisi keterangan error-nya. Untuk membuat error sendiri, pakai `tolak("pesannya")`.

## 16. Mengerjakan soal lomba

Soal pemrograman biasanya memberi banyak angka dalam satu baris. `sapai` tanpa pertanyaan membaca satu baris, dan `angko(sarak(...))` mengubahnya menjadi list angka.

```mandailang jawaban=4 9 1 7
baen d = angko(sarak(sapai))
susun(d)
tuliskon "Jumlah:", etong(d)
tuliskon "Terkecil dan terbesar:", menek(d), godang(d)
tuliskon "Urut:", padomu(d, " ")
```

```hasil
4 9 1 7
Jumlah: 21
Terkecil dan terbesar: 1 9
Urut: 1 4 7 9
```

Di komputer, `mdl uji soal.mdlg` mencocokkan program dengan contoh soal di `soal1.in` dan `soal1.out`. Kalau situs lombanya hanya menerima C++, `mdl cpp soal.mdlg` mengubah programmu menjadi satu file C++. Periksa dulu apakah lombanya mengizinkan.

## 17. Memilih dari banyak kemungkinan

`ligi` berarti "lihat". Perintah ini melihat satu nilai, lalu menjalankan `cocok` pertama yang isinya sama. Satu `cocok` boleh berisi beberapa nilai atau rentang, dan `anggo inda` jalan kalau tidak ada yang cocok.

```mandailang
satiop nilai : [95, 70, 40]
    ligi nilai
    cocok 90..=100
        tuliskon nilai, "bagus sekali"
    cocok 60..90
        tuliskon nilai, "bagus"
    anggo inda
        tuliskon nilai, "coba lagi"
    sidung
sidung

baen umur = 12
tuliskon anggo umur < 17: "anak-anak" anggo inda: "dewasa"
```

```hasil
95 bagus sekali
70 bagus
40 coba lagi
anak-anak
```

Bentuk `anggo syarat: nilai anggo inda: nilai_lain` di baris terakhir memilih satu dari dua nilai tanpa membuka blok.

## 18. Mengulang paling sedikit sekali

`ulaki` berarti "ulangi". Bloknya jalan dulu, baru syaratnya diperiksa di `sidung salolot`. Ini berguna untuk pertanyaan yang diulang sampai jawabannya benar.

```mandailang jawaban=9
baen tebakan = 0
baen kali = 0
ulaki
    tebakan = angko(sapai "Gordang Sambilan ada berapa gendang? ")
    kali++
sidung salolot tebakan != 9
tuliskon "Benar di tebakan ke-\(kali)"

satiop i : 1..=kali
    tuliskon "*",
sidung
tuliskon ""
```

```hasil
Gordang Sambilan ada berapa gendang? 9
Benar di tebakan ke-1
*
```

`kali++` menambah satu, dan `kali--` mengurangi satu. Koma di akhir `tuliskon` membuat tampilan berikutnya tetap di baris yang sama. Variabel yang dipakai di syarat harus dibuat sebelum `ulaki`.

## 19. Nilai tetap dan nilai bawaan

`totop` berarti "tetap". Pakai ini untuk nilai yang tidak boleh berubah, dan MandaiLang akan menolak program yang mencoba menggantinya. Parameter fungsi juga boleh punya nilai bawaan, yang dipakai kalau pemanggilnya tidak mengisinya.

```mandailang
totop PI = 3.14159

karejo luas_lingkaran(jari, digit = 2)
    mulak tulisan(PI * jari ** 2, digit)
sidung

tuliskon luas_lingkaran(10)
tuliskon luas_lingkaran(10, 0)
```

```hasil
314.16
314
```

Parameter dengan nilai bawaan ditulis paling akhir. Nama nilai tetap biasanya ditulis dengan huruf besar supaya mudah dikenali.

## Latihan

Lima latihan, dari yang paling mudah:

1. Tampilkan angka 1 sampai 20, tetapi hanya yang genap.
2. Tanyakan dua angka, lalu tampilkan mana yang lebih besar.
3. Buat list lima makanan kesukaanmu, lalu tampilkan bernomor.
4. Tanyakan satu kalimat, lalu hitung berapa kali tiap katanya muncul. Petunjuk: pakai map.
5. Cari semua bilangan prima di bawah 100.

Setelah itu, buka program contoh dan ubah sesukamu. Aturan lengkap bahasanya ada di [dokumentasi](SPEC.md).
