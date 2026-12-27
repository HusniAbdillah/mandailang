// Culture stories. Each needs a source; docs/VOCABULARY.md tracks the facts
// and who has reviewed them.

export interface Story {
  title: string;
  paragraphs: string[];
  sources: { label: string; url: string }[];
  /** Title of the example that goes with the story. */
  example?: string;
}

export const STORIES: Story[] = [
  {
    title: "Gordang Sambilan",
    paragraphs: [
      "Ansambel sembilan gendang khas Mandailing. Gordang berarti gendang dan sambilan berarti sembilan.",
      "Di MandaiLang, sembilan gendang itu jadi latihan perulangan pertama: hitung dari 1 sampai 9.",
    ],
    sources: [
      { label: "Kamus Angkola Mandailing 2016, hlm. 110", url: "https://repositori.kemendikdasmen.go.id/16142/" },
      { label: "Wikipedia: Gordang sambilan", url: "https://en.wikipedia.org/wiki/Gordang_sambilan" },
    ],
    example: "Gordang Sambilan",
  },
  {
    title: "Bagas Godang dan Sopo Godang",
    paragraphs: [
      "Bagas Godang adalah rumah besar tempat tinggal raja. Sopo Godang adalah balai tempat musyawarah adat.",
      "Menurut Wikipedia bahasa Mandailing, tangga Bagas Godang berjumlah pitu sanga sambilan: tujuh atau sembilan. Kata sanga di kalimat itu sama dengan sanga di MandaiLang.",
    ],
    sources: [
      { label: "Wikipedia: Bagas Godang", url: "https://id.wikipedia.org/wiki/Bagas_Godang" },
      { label: "Wikipedia Mandailing: Bagas Godang", url: "https://btm.wikipedia.org/wiki/Bagas_Godang" },
    ],
    example: "Tangga Bagas Godang",
  },
  {
    title: "Dalihan Na Tolu",
    paragraphs: [
      "Arti harfiahnya tungku berkaki tiga: periuk baru tegak kalau ketiga penopangnya ada. Begitu pula kekerabatan Mandailing, yang bertumpu pada kahanggi, anak boru, dan mora.",
      "Kahanggi adalah kerabat semarga. Anak boru adalah keluarga yang mengambil istri dari pihak kita, dan mora adalah keluarga yang memberi istri kepada pihak kita.",
    ],
    sources: [
      { label: "Wikipedia Mandailing: Dalian Na Tolu", url: "https://btm.wikipedia.org/wiki/Dalian_Na_Tolu" },
    ],
    example: "Dalihan Na Tolu",
  },
  {
    title: "Marsialapari",
    paragraphs: [
      "Gotong royong bergilir di sawah, dari menanam sampai memanen padi. Namanya berasal dari alap (panggil, jemput) dan ari (hari): saling menjemput hari.",
      "Harinya dihitung. Kalau kita bekerja tujuh hari di sawah si A, si A datang ke sawah kita tujuh hari juga.",
    ],
    sources: [
      { label: "Kamus Angkola Mandailing 2016, hlm. 15", url: "https://repositori.kemendikdasmen.go.id/16142/" },
      { label: "Kemdikbud: Marsialapari", url: "https://web.archive.org/web/20210430130835/https://kebudayaan.kemdikbud.go.id/bpnbaceh/marsialapari-tradisi-gotong-royong-masyarakat-mandailing/" },
    ],
    example: "Marsialapari",
  },
  {
    title: "Lubuk Larangan",
    paragraphs: [
      "Bagian sungai yang ditutup bersama-sama. Selama ditutup tidak ada yang boleh mengambil ikannya, dan yang melanggar kena denda menurut kesepakatan kampung.",
      "Biasanya lubuk dibuka setahun sekali. Hari itu warga turun menangkap ikan beramai-ramai, dan hasilnya membantu keperluan kampung sekaligus menjaga ikan sungai tetap ada.",
    ],
    sources: [
      { label: "Wikipedia Mandailing: Lubuk Larangan", url: "https://btm.wikipedia.org/wiki/Lubuk_Larangan" },
      { label: "Merdeka: Serunya Lubuk Larangan", url: "https://www.merdeka.com/sumut/serunya-lubuk-larangan-tradisi-unik-tangkap-ikan-sambut-lebaran.html" },
    ],
    example: "Lubuk Larangan",
  },
  {
    title: "Toge Panyabungan",
    paragraphs: [
      "Meski namanya toge, tidak ada tauge di dalamnya. Isinya lupis, ketan hitam, tapai, dan cendol, disiram santan dan gula aren.",
      "Hidangan manis ini dulu hanya muncul di awal bulan puasa, dijual sore hari untuk berbuka. Sekarang ia bisa ditemui di pasar Panyabungan di luar Ramadan juga.",
    ],
    sources: [
      { label: "Wikipedia Mandailing: Toge Panyabungan", url: "https://btm.wikipedia.org/wiki/Toge_Panyabungan" },
      { label: "Good News From Indonesia", url: "https://www.goodnewsfromindonesia.id/2023/04/06/nikmatnya-buka-puasa-dengan-toge-panyabungan-santapan-ala-medan-yang-tak-mengandung-tauge" },
    ],
  },
  {
    title: "Surat tulak-tulak",
    paragraphs: [
      "Aksara Mandailing, salah satu bentuk surat Batak. Tiap huruf dasar berbunyi a, lalu tanda kecil mengubah vokalnya atau mematikannya.",
      "Aksaranya tersedia di Unicode, jadi bisa diketik dan ditampilkan seperti huruf lain. Tekan tombol Aksara di atas editor untuk melihat programmu ditulis dengannya.",
    ],
    sources: [
      { label: "Usulan Unicode N3320R, bagian 7.5", url: "https://www.unicode.org/wg2/docs/n3320.pdf" },
      { label: "Wikipedia Mandailing: Uruf Tulak-tulak", url: "https://btm.wikipedia.org/wiki/Uruf_Tulak-tulak" },
    ],
  },
  {
    title: "Willem Iskander",
    paragraphs: [
      "Lahir sebagai Sati Nasution di Pidoli pada 1840, ia belajar menjadi guru di Belanda lalu pulang. Pada 1862 ia mendirikan sekolah guru di Tano Bato, Mandailing.",
      "Murid-muridnya belajar berhitung, fisika, dan bahasa, termasuk bahasa dan aksara Mandailing. Kumpulan tulisannya, Si Bulus-bulus Si Rumbuk-rumbuk, masih dikaji sampai sekarang.",
    ],
    sources: [
      { label: "Tirto: Willem Iskander", url: "https://tirto.id/willem-iskander-guru-modern-tanah-batak-cwlr" },
      { label: "Wikipedia: Willem Iskander", url: "https://en.wikipedia.org/wiki/Willem_Iskander" },
    ],
  },
];
