// Where the parts of the image go in each of its shapes.

import type { Point } from "../../ornament/roof-light.ts";

export type Shape = "upright" | "wide";

export interface Box {
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface Layout {
  width: number;
  height: number;
  roofScale: number;
  /** The room for the windows. */
  room: { x: number; width: number; most: number };
  /** The output stands below the program, or beside it. */
  stacked: boolean;
  outputWidth: number;
  /** The least the output takes when it has many lines. */
  leastOutput: number;
  /** Whether the logo is centred. */
  centred: boolean;
  /** Arranges the picture around windows of this height. */
  frame: (windows: number) => Frame;
}

export interface Frame {
  /** Where the boards of the roof cross. */
  apex: Point;
  /** The top of the windows and of the logo. */
  windows: number;
  logo: number;
}

export const LOGO_HEIGHT = 76;

function wideFrame(windows: number): Frame {
  return { apex: { x: 1525, y: 190 }, windows: 196 + (800 - windows) / 2, logo: 72 };
}

/**
 * Apps cover the top and bottom of a story with their own controls, so the
 * windows keep to the middle. Only a long program reaches further, up to the
 * edges.
 */
const CLEAR = { top: 400, bottom: 1720 };
const EDGE = { top: 130, bottom: 1850 };
const UPRIGHT_LOGO = 58 + LOGO_HEIGHT;

function uprightFrame(windows: number): Frame {
  const needed = windows + UPRIGHT_LOGO;
  const spare = CLEAR.bottom - CLEAR.top - needed;
  const above = CLEAR.top - EDGE.top;
  const share = spare >= 0 ? 1 / 2 : above / (above + EDGE.bottom - CLEAR.bottom);
  const top = CLEAR.top + spare * share;
  // With room to spare, more of the roof rises above the windows.
  const apex = Math.max(top - 190 - Math.max(spare, 0) / 5, 120);
  return { apex: { x: 540, y: apex }, windows: top, logo: top + needed - LOGO_HEIGHT };
}

export const LAYOUTS: Record<Shape, Layout> = {
  upright: {
    width: 1080,
    height: 1920,
    roofScale: 2,
    room: { x: 64, width: 952, most: EDGE.bottom - EDGE.top - UPRIGHT_LOGO },
    stacked: true,
    outputWidth: 952,
    leastOutput: 331,
    centred: true,
    frame: uprightFrame,
  },
  wide: {
    width: 1920,
    height: 1080,
    roofScale: 1.75,
    room: { x: 110, width: 1700, most: 800 },
    stacked: false,
    outputWidth: 570,
    leastOutput: 646,
    centred: false,
    frame: wideFrame,
  },
};

export const GAP = 40;
export const PADDING = 52;
