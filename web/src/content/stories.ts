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
];
