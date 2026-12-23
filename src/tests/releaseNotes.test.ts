// @vitest-environment jsdom
import { expect, test } from "vitest";
import { version } from "../../package.json";
import { RELEASE_NOTES, renderNotes } from "../releaseNotes";

// Fails on a version bump until both files describe the new version.
test.each(["en", "vi"] as const)("the %s notes are for this version", (lang) => {
  expect(RELEASE_NOTES[lang].split(/\r?\n/)[0]).toBe(`# Focux ${version}`);
});

test("both languages have the same sections and points", () => {
  const shape = (md: string) => md.match(/^(#+|-) /gm);
  expect(shape(RELEASE_NOTES.vi)).toEqual(shape(RELEASE_NOTES.en));
});

test("headings, paragraphs, lists, bold and code are rendered", () => {
  expect(renderNotes("# Focux 1\r\n\r\n## New\r\n\r\nSome **bold** text.\r\n\r\n- `@f` one\r\n- two\r\n\r\nEnd")).toBe(
    "<h2>Focux 1</h2><h3>New</h3><p>Some <strong>bold</strong> text.</p>" +
      "<ul><li><code>@f</code> one</li><li>two</li></ul><p>End</p>",
  );
});

test("a list at the end is closed and HTML is shown as text", () => {
  expect(renderNotes("- <img src=x onerror=alert(1)>")).toBe(
    "<ul><li>&lt;img src=x onerror=alert(1)&gt;</li></ul>",
  );
});
