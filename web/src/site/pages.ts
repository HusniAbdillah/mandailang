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
      "Tulis dan jalankan program dengan kata kunci bahasa Mandailing, langsung di browser, tanpa instalasi dan tanpa akun.",
  },
  {
    path: "learn/",
    title: "Belajar MandaiLang",
    description: "Belajar ngoding dari nol sampai soal lomba. Baca penjelasannya, lalu langsung coba di editor.",
    menu: "Belajar",
    app: true,
  },
  {
    path: "editor/",
    title: "Editor MandaiLang",
    description: "Tulis, jalankan, dan bagikan program MandaiLang langsung di browser.",
    menu: "Editor",
    main: true,
    app: true,
  },
  {
    path: "examples/",
    title: "Contoh program MandaiLang",
    description: "Contoh program siap jalan, dari salam pertama sampai mencari rute termurah.",
    menu: "Contoh",
  },
  {
    path: "dictionary/",
    title: "Kamus MandaiLang",
    description: "Arti, aksara, contoh, dan sumber tiap kata Mandailing yang dipakai di MandaiLang.",
    menu: "Kamus",
  },
  {
    path: "reference/",
    title: "Dokumentasi MandaiLang",
    description: "Aturan lengkap bahasa MandaiLang: tata bahasa, nilai, operator, fungsi, dan error.",
    menu: "Dokumentasi",
  },
  {
    path: "culture/",
    title: "Budaya Mandailing di MandaiLang",
    description: "Cerita di balik contoh program, serta arti warna dan motif bolang.",
    menu: "Budaya",
  },
];
