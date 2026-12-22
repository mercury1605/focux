import { expect, test } from "vitest";
import { GRIDS, PALETTE } from "../utils/pixelArt";

test.each(Object.entries(GRIDS))("the %s grid is rectangular and uses only palette letters", (_, grid) => {
  const rows = grid.split("|");
  expect(new Set(rows.map((r) => r.length)).size).toBe(1);
  for (const letter of rows.join("")) expect(`.${Object.keys(PALETTE).join("")}`).toContain(letter);
});

test.each(["app", "folder", "file", "clipboard", "system", "calc"] as const)("the %s icon is 12 by 12", (name) => {
  const rows = GRIDS[name].split("|");
  expect([rows[0].length, rows.length]).toEqual([12, 12]);
});
