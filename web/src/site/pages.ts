// Every page of the site. The build, the menu, and the page titles read this.

export interface Page {
  /** Folder of the page, relative to the site root. */
  path: string;
  title: string;
  description: string;
  /** Label in the menu. The home page is reached through the logo. */
  menu?: string;
  /** The main destination: a button in the header instead of a menu entry. */
  main?: boolean;
  /** Fills the window like an application, without a footer. */
  app?: boolean;
}

export const PAGES: readonly Page[] = [
  {
    path: "",
    title: "MandaiLang: belajar ngoding dengan bahasa Mandailing",
    description:
      "Bahasa pemrograman dengan kata kunci bahasa Mandailing. Tulis dan jalankan programnya langsung di browser, gratis, tanpa instalasi dan tanpa akun.",
  },
  {
    path: "learn/",
    title: "Belajar ngoding dari nol dengan MandaiLang",
    description: "Pelajaran ngoding berbahasa Indonesia, dari nol sampai soal lomba. Baca penjelasannya, lalu langsung coba di editor.",
    menu: "Belajar",
    app: true,
  },
  {
    path: "editor/",
    title: "Editor MandaiLang: jalankan program di browser",
    description: "Tulis, jalankan, dan bagikan program MandaiLang langsung di browser. Arti tiap kata Mandailing tampil di bawah kodenya.",
    menu: "Editor",
    main: true,
    app: true,
  },
  {
    path: "examples/",
    title: "Contoh program MandaiLang, dari dasar sampai algoritma",
    description: "Contoh program siap jalan, dari salam pertama sampai mencari rute termurah.",
    menu: "Contoh",
  },
  {
    path: "dictionary/",
    title: "Kamus MandaiLang: arti kata Mandailing untuk ngoding",
    description: "Arti, aksara, contoh, dan sumber tiap kata Mandailing yang dipakai di MandaiLang.",
    menu: "Kamus",
  },
  {
    path: "reference/",
    title: "Dokumentasi MandaiLang: aturan lengkap bahasanya",
    description: "Aturan lengkap bahasa MandaiLang: tata bahasa, nilai, operator, fungsi, dan error.",
    menu: "Dokumentasi",
  },
  {
    path: "install/",
    title: "Pasang MandaiLang di Windows, macOS, dan Linux",
    description: "Cara memasang MandaiLang di komputer dan VS Code, daftar perintah mdl, dan jawaban pertanyaan yang sering muncul.",
    menu: "Pasang",
  },
  {
    path: "culture/",
    title: "Budaya Mandailing: motif bolang, warna, dan ceritanya",
    description: "Cerita di balik contoh program, serta arti warna dan motif bolang.",
    menu: "Budaya",
  },
];
