/// <reference types="vite/client" />
// The notes of the installed version, one file per language. `release.yml` uses en.md for the GitHub release.
import en from "./en.md?raw";
import vi from "./vi.md?raw";
import type { LanguageCode } from "../services/config";
import { escapeHtml } from "../utils/html";

export const RELEASE_NOTES: Record<LanguageCode, string> = { en, vi };

/** Only what the notes use: `#` and `##` headings, `-` lists, one-line paragraphs, **bold** and `code`. */
export function renderNotes(markdown: string): string {
  return markdown
    .split(/\r?\n/)
    .filter((line) => line.trim())
    .map((line) => {
      const [, mark, text] = line.match(/^(##?|-) (.*)$/) ?? [null, "", line];
      const tag = { "#": "h2", "##": "h3", "-": "li" }[mark] ?? "p";
      const html = escapeHtml(text)
        .replace(/\*\*(.+?)\*\*/g, "<strong>$1</strong>")
        .replace(/`(.+?)`/g, "<code>$1</code>");
      return `<${tag}>${html}</${tag}>`;
    })
    .join("")
    .replace(/(<li>.*?<\/li>)(?!<li>)/g, "<ul>$1</ul>");
}
