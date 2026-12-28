// Every page of the site. The build, the menu, and the page titles read this.

export interface Page {
  /** Folder of the page, relative to the site root. */
  path: string;
  title: string;
  description: string;
  /** The two lines on the picture that apps show with a link to the page. */
  picture: readonly [string, string];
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
    picture: ["Ngoding dalam", "bahasa Mandailing"],
  },
  {
    path: "learn/",
    title: "Belajar ngoding dari nol dengan MandaiLang",
    description: "Pelajaran ngoding berbahasa Indonesia, dari nol sampai soal lomba. Baca penjelasannya, lalu langsung coba di editor.",
    picture: ["Belajar ngoding", "dari nol"],
    menu: "Belajar",
    app: true,
  },
  {
    path: "editor/",
    title: "Editor MandaiLang: jalankan program di browser",
    description: "Tulis, jalankan, dan bagikan program MandaiLang langsung di browser. Arti tiap kata Mandailing tampil di bawah kodenya.",
    picture: ["Tulis dan jalankan", "di browser"],
    menu: "Editor",
    main: true,
    app: true,
  },
  {
    path: "examples/",
    title: "Contoh program MandaiLang, dari dasar sampai algoritma",
    description: "Contoh program siap jalan, dari salam pertama sampai mencari rute termurah.",
    picture: ["Contoh program", "siap jalan"],
    menu: "Contoh",
  },
  {
    path: "dictionary/",
    title: "Kamus MandaiLang: arti kata Mandailing untuk ngoding",
    description: "Arti, aksara, contoh, dan sumber tiap kata Mandailing yang dipakai di MandaiLang.",
    picture: ["Kamus Mandailing", "untuk ngoding"],
    menu: "Kamus",
  },
  {
    path: "reference/",
    title: "Dokumentasi MandaiLang: aturan lengkap bahasanya",
    description: "Aturan lengkap bahasa MandaiLang: tata bahasa, nilai, operator, fungsi, dan error.",
    picture: ["Aturan lengkap", "bahasanya"],
    menu: "Dokumentasi",
  },
  {
    path: "install/",
    title: "Pasang MandaiLang di Windows, macOS, dan Linux",
    description: "Cara memasang MandaiLang di komputer dan VS Code, daftar perintah mdl, dan jawaban pertanyaan yang sering muncul.",
    picture: ["Pasang di komputer", "dan VS Code"],
    menu: "Pasang",
  },
  {
    path: "culture/",
    title: "Budaya Mandailing: motif bolang, warna, dan ceritanya",
    description: "Arti motif dan warna bolang, hata bulung-bulung atau bahasa daun, tulila, pakkat, dan cerita Mandailing lainnya.",
    picture: ["Budaya", "Mandailing"],
    menu: "Budaya",
  },
];

/** Where the picture of a page is, seen from the site root. */
export const pictureOf = ({ path }: Page): string => `share/${path.replace("/", "") || "home"}.jpg`;
