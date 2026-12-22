// Original pixel art: one letter per pixel, rows separated by "|", "." is empty.

export const PALETTE: Record<string, string> = {
  k: "#1c2c6e",
  w: "#ffffff",
  b: "#2b57e8",
  s: "#9ccbff",
  y: "#ffe95c",
  p: "#ff8fb8",
};

export const GRIDS = {
  app:
    ".kkkk..kkkk.|" +
    "kbbbbkkssssk|" +
    "kbbbbkkssssk|" +
    "kbbbbkkssssk|" +
    "kbbbbkkssssk|" +
    ".kkkk..kkkk.|" +
    ".kkkk..kkkk.|" +
    "kyyyykkppppk|" +
    "kyyyykkppppk|" +
    "kyyyykkppppk|" +
    "kyyyykkppppk|" +
    ".kkkk..kkkk.",
  folder:
    "............|" +
    ".kkkk.......|" +
    "kyyyyk......|" +
    "kyyyyykkkkk.|" +
    "kyyyyyyyyyyk|" +
    "kwwwwwwwwwwk|" +
    "kyyyyyyyyyyk|" +
    "kyyyyyyyyyyk|" +
    "kyyyyyyyyyyk|" +
    "kyyyyyyyyyyk|" +
    ".kkkkkkkkkk.|" +
    "............",
  file:
    ".kkkkkkk....|" +
    ".kwwwwwkk...|" +
    ".kwwwwwksk..|" +
    ".kwwwwwkkkk.|" +
    ".kwwwwwwwwk.|" +
    ".kwbbbbbbwk.|" +
    ".kwwwwwwwwk.|" +
    ".kwbbbbbbwk.|" +
    ".kwwwwwwwwk.|" +
    ".kwbbbbwwwk.|" +
    ".kwwwwwwwwk.|" +
    ".kkkkkkkkkk.",
  clipboard:
    "....kkkk....|" +
    ".kkkkyykkkk.|" +
    ".kppkkkkppk.|" +
    ".kpwwwwwwpk.|" +
    ".kpwbbbbwpk.|" +
    ".kpwwwwwwpk.|" +
    ".kpwbbbbwpk.|" +
    ".kpwwwwwwpk.|" +
    ".kpwbbwwwpk.|" +
    ".kpwwwwwwpk.|" +
    ".kppppppppk.|" +
    ".kkkkkkkkkk.",
  system:
    "............|" +
    ".....kk.....|" +
    "..k..kk..k..|" +
    ".kk..kk..kk.|" +
    "kk...kk...kk|" +
    "kk........kk|" +
    "kk........kk|" +
    "kk........kk|" +
    ".kk......kk.|" +
    "..kkkkkkkk..|" +
    "...kkkkkk...|" +
    "............",
  calc:
    ".kkkkkkkkkk.|" +
    ".kssssssssk.|" +
    ".kswwwwwwsk.|" +
    ".kswwwwwwsk.|" +
    ".kssssssssk.|" +
    ".kswwswwysk.|" +
    ".kswwswwysk.|" +
    ".kssssssssk.|" +
    ".kswwswwbsk.|" +
    ".kswwswwbsk.|" +
    ".kssssssssk.|" +
    ".kkkkkkkkkk.",
  up:
    "..k..|" +
    ".kkk.|" +
    "k.k.k|" +
    "..k..|" +
    "..k..",
  down:
    "..k..|" +
    "..k..|" +
    "k.k.k|" +
    ".kkk.|" +
    "..k..",
  phone:
    "..............k.|" +
    "..............k.|" +
    "..kkkkkkkkkkkkk.|" +
    ".kssssssssssssk.|" +
    ".kswwwwwwwwwwsk.|" +
    ".kswwwwwwwwwwsk.|" +
    ".kswwkwwwwkwwsk.|" +
    ".kswwkwwwwkwwsk.|" +
    ".kswpwwwwwwpwsk.|" +
    ".kswwwwkkwwwwsk.|" +
    ".kswwwkwwkwwwsk.|" +
    ".kswwwwwwwwwwsk.|" +
    ".kssssssssssssk.|" +
    "..kkkkkkkkkkkk..|" +
    "..kbbkkkkkkbbk..|" +
    ".kkkkkkkkkkkkkk.|" +
    ".kssssssssssssk.|" +
    ".kswwswwwwswwsk.|" +
    ".kssssssssssssk.|" +
    ".kswwswwwwswwsk.|" +
    ".kssssssssssssk.|" +
    ".kswwswwwwswwsk.|" +
    ".kssssssssssssk.|" +
    "..kkkkkkkkkkkk..",
  cloud:
    ".......wwwww..........|" +
    ".....wwwwwwwww........|" +
    ".....wwwwwwwwwwww.....|" +
    "..wwwwwwwwwwwwwwwww...|" +
    "wwwwwwwwwwwwwwwwwwwwww|" +
    "wwwwwwwwwwwwwwwwwwwwww",
  ringSmall:
    "kk..|" +
    ".kk.|" +
    "..kk|" +
    "..kk|" +
    "..kk|" +
    "..kk|" +
    ".kk.|" +
    "kk..",
  ringLarge:
    "kk....|" +
    ".kkk..|" +
    "...kk.|" +
    "....kk|" +
    "....kk|" +
    "....kk|" +
    "....kk|" +
    "....kk|" +
    "....kk|" +
    "...kk.|" +
    ".kkk..|" +
    "kk....",
};

export type PixelArtName = keyof typeof GRIDS;

/** An SVG data URI, so the art works in any <img>. */
function toDataUri(grid: string, pixelSize: number): string {
  const rows = grid.split("|");
  const width = rows[0].length;
  const rects = rows.flatMap((row, y) =>
    [...row.matchAll(/([a-z])\1*/g)].map(
      (run) =>
        `<rect x="${run.index}" y="${y}" width="${run[0].length}" height="1" fill="${PALETTE[run[1]]}"/>`,
    ),
  );
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${width * pixelSize}" height="${rows.length * pixelSize}" viewBox="0 0 ${width} ${rows.length}" shape-rendering="crispEdges">${rects.join("")}</svg>`;
  return `data:image/svg+xml,${encodeURIComponent(svg)}`;
}

export const PIXEL_ART = Object.fromEntries(
  Object.entries(GRIDS).map(([name, grid]) => [name, toDataUri(grid, name === "phone" ? 6 : 2)]),
) as Record<PixelArtName, string>;
