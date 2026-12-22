import { expect, test } from "vitest";
import { renderTips } from "../utils/html";

test("brackets become keycaps and everything else is escaped", () => {
  expect(renderTips("[Enter] open  [@c] <b>&")).toBe(
    "<span><kbd>Enter</kbd> open</span><span><kbd>@c</kbd> &lt;b&gt;&amp;</span>",
  );
  expect(renderTips("[<i>] x")).toBe("<span><kbd>&lt;i&gt;</kbd> x</span>");
});

test("arrow keys are drawn and keep a text alternative", () => {
  const html = renderTips("[↑↓] navigate");
  expect(html).toContain(`alt="↑"`);
  expect(html).toContain(`alt="↓"`);
});
