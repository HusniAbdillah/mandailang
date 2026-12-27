# Belajar MandaiLang

Sembilan langkah pendek dari nol. Setiap contoh bisa langsung dijalankan di playground, atau disimpan sebagai file `.mdlg` lalu dijalankan dengan `mdl nama-file.mdlg`.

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

Jawaban dari `sapai` selalu berupa teks, juga ketika isinya angka. Ubah dulu dengan `angko(...)` sebelum dihitung. Kebalikannya `tulisan(...)`, yang mengubah angka menjadi teks supaya bisa disambung.

```mandailang jawaban=12
baen umur = angko(sapai "Umurmu berapa? ")
tuliskon "Lima tahun lagi umurmu " + tulisan(umur + 5)
```

```hasil
Umurmu berapa? 12
Lima tahun lagi umurmu 17
```

## 5. Memilih

`anggo` berarti "kalau". Isi bloknya hanya jalan jika syaratnya benar. `anggo inda` berarti "kalau tidak". `sidung`, yang berarti "selesai", menutup blok.

```mandailang
baen hepeng = 20000
baen arga = 15000

anggo hepeng >= arga
    tuliskon "Uangnya cukup"
anggo inda
    tuliskon "Uangnya kurang"
sidung
```

```hasil
Uangnya cukup
```

*Hepeng* berarti uang dan *arga* berarti harga. Untuk membandingkan, pakai `==` (sama), `!=` (tidak sama), `<`, `<=`, `>`, dan `>=`. Dua syarat bisa digabung dengan `dohot` (dan) atau `sanga` (atau).

## 6. Mengulang

`salolot` berarti "selama". Bloknya diulang terus selama syaratnya benar.

```mandailang
baen i = 1
salolot i <= 9
    tuliskon "Gordang " + tulisan(i)
    i = i + 1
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

Gordang Sambilan adalah ansambel sembilan gendang khas Mandailing; *sambilan* berarti sembilan. Baris `i = i + 1` penting: tanpa itu `i` tetap 1 dan perulangannya tidak pernah berhenti.

## 7. Membuat fungsi

`karejo` berarti "kerja". Fungsi adalah pekerjaan yang diberi nama, sehingga bisa dipanggil berkali-kali. `mulak` ("kembali") menyerahkan hasilnya ke pemanggil.

```mandailang
karejo luas(panjang, lebar)
    mulak panjang * lebar
sidung

tuliskon "Luas saba: " + tulisan(luas(20, 15))
tuliskon "Luas bagas: " + tulisan(luas(8, 6))
```

```hasil
Luas saba: 300
Luas bagas: 48
```

*Saba* berarti sawah dan *bagas* berarti rumah.

## 8. Menyimpan banyak nilai

Daftar ditulis di dalam kurung siku. Isinya dibaca dengan nomor urut yang dimulai dari 0. `bahat(...)` ("banyak") menghitung isinya dan `tamba(...)` ("tambah") menambah isi di akhir.

```mandailang
baen bilangan = ["sada", "dua", "tolu"]
tamba(bilangan, "opat")

baen i = 0
salolot i < bahat(bilangan)
    tuliskon tulisan(i + 1) + " = " + bilangan[i]
    i = i + 1
sidung
```

```hasil
1 = sada
2 = dua
3 = tolu
4 = opat
```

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

## Latihan

Tiga latihan yang memakai semua yang sudah kamu pelajari:

1. Tampilkan angka 1 sampai 20, tetapi hanya yang genap. Petunjuk: `i % 2 == 0`.
2. Tanyakan dua angka, lalu tampilkan mana yang lebih besar.
3. Buat daftar lima makanan kesukaanmu, lalu tampilkan bernomor.

Setelah itu, buka contoh di galeri dan ubah sesukamu. Aturan lengkap bahasanya ada di [SPEC.md](SPEC.md).
