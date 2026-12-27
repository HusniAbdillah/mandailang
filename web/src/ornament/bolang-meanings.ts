// What each motif looks like and stands for. Sources: docs/DESIGN.md.

import type { MotifId } from "./bolang.ts";

export const MEANINGS: { motif: MotifId; shape: string; meaning: string }[] = [
  {
    motif: "bonaBulu",
    shape: "Batang bambu yang berjejer.",
    meaning: "Lambang huta, kampung yang unsur adatnya sudah lengkap.",
  },
  {
    motif: "bindu",
    shape: "Pucuk rebung, disebut juga pusuk ni robung.",
    meaning: "Lambang Dalihan Na Tolu, adat kekerabatan Mandailing.",
  },
  {
    motif: "sipatomuTomu",
    shape: "Mata panah yang searah. Namanya berarti yang menyatukan.",
    meaning: "Lambang hak dan kewajiban raja dan rakyatnya.",
  },
  {
    motif: "jagarJagar",
    shape: "Deretan silang.",
    meaning: "Lambang kepatuhan warga huta pada adat.",
  },
  {
    motif: "sancangDuri",
    shape: "Mata panah yang berhadapan.",
    meaning: "Lambang kejadian yang tidak disangka, seperti tamu yang tiba-tiba datang dan tetap dijamu.",
  },
  {
    motif: "burangir",
    shape: "Daun sirih, disebut juga aropik.",
    meaning: "Lambang raja dan namora natoras, tempat orang meminta pertimbangan.",
  },
];

export const DYES = [
  { name: "na rara", color: "merah", dye: "rara", meaning: "kekuatan, keberanian, kepahlawanan" },
  { name: "na bontar", color: "putih", dye: "bontar", meaning: "kesucian, kejujuran, kebaikan" },
  { name: "na lomlom", color: "hitam", dye: "lomlom", meaning: "artinya berbeda di tiap sumber" },
] as const;

export const SOURCES = [
  {
    label: "Edi Nasution, Bolang (2014)",
    url: "https://mandailingonline.com/bolang-ornamen-tradisional-mandailing-bagian-1/",
  },
  {
    label: "Hasibuan dan Misgiya, Gorga 9(2), 2020",
    url: "https://jurnal.unimed.ac.id/2012/index.php/gorga/article/download/22119/14840/49194",
  },
];
