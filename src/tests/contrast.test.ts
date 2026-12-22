import { readFileSync, readdirSync } from "node:fs";
import { expect, test } from "vitest";
import { APP_ICON_DATA_URI, CLIPBOARD_ICON_DATA_URI, FOLDER_ICON_DATA_URI } from "../utils/constants";

// Vitest hands back an empty string for "*.css?raw", so read the files directly.
const css = (file: string) => readFileSync(`src/styles/${file}`, "utf8");

const tokens = new Map(
  [...css("variables.css").matchAll(/(--[\w-]+):\s*([^;]+);/g)].map((m) => [m[1], m[2]]),
);

/** Every colour in a token: one for a plain colour, all stops for a gradient. */
function colours(name: string): string[] {
  const value = tokens.get(name)?.replace(/var\((--[\w-]+)\)/g, (_, ref) => tokens.get(ref) ?? "");
  const found = value?.match(/#[0-9a-f]{6}\b/gi);
  if (!found) throw new Error(`No colour in ${name}`);
  return found;
}

function luminance(hex: string): number {
  const [r, g, b] = [1, 3, 5]
    .map((i) => parseInt(hex.slice(i, i + 2), 16) / 255)
    .map((c) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4));
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

function contrast(a: string, b: string): number {
  const [dark, light] = [luminance(a), luminance(b)].sort((x, y) => x - y);
  return (light + 0.05) / (dark + 0.05);
}

test.each([
  ["--text-color", "--panel-color"],
  ["--text-color", "--panel-hover"],
  ["--text-color", "--mode-color"],
  ["--text-color", "--window-bg"],
  ["--text-muted", "--panel-color"],
  ["--text-muted", "--panel-hover"],
  ["--text-muted", "--window-bg"],
  ["--on-accent", "--accent"],
  ["--on-accent", "--danger"],
  ["--danger", "--danger-bg"],
  ["--danger", "--panel-color"],
])("%s reaches 4.5:1 on %s", (text, surface) => {
  for (const stop of colours(surface)) {
    expect(contrast(colours(text)[0], stop)).toBeGreaterThanOrEqual(4.5);
  }
});

test("the window gradient has all four stops", () => {
  expect(colours("--window-bg")).toHaveLength(4);
});

test("colours live only in variables.css", () => {
  const others = readdirSync("src/styles").filter((f) => f !== "variables.css");
  for (const file of others) {
    expect(css(file).match(/#[0-9a-f]{3,8}\b|rgba?\(|hsla?\(/gi), file).toBeNull();
  }
});

test.each([
  ["folder", FOLDER_ICON_DATA_URI],
  ["clipboard", CLIPBOARD_ICON_DATA_URI],
  ["app fallback", APP_ICON_DATA_URI],
])("the %s icon is visible on the panel", (_, uri) => {
  const fills = decodeURIComponent(uri).match(/#[0-9a-f]{6}\b/gi) ?? [];
  const best = Math.max(...fills.map((c) => contrast(c, colours("--panel-color")[0])));
  expect(best).toBeGreaterThanOrEqual(1.5);
});
