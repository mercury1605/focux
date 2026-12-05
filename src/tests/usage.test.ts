// @vitest-environment jsdom
import { beforeEach, expect, test } from "vitest";
import { recordLaunch, USAGE_KEY, usageScores } from "../services/usage";

const DAY = 24 * 60 * 60 * 1000;
const now = 1_000 * DAY;

beforeEach(() => localStorage.clear());

test("never launched apps have no score", () => {
  expect(usageScores(now).get("C:\\a.exe")).toBeUndefined();
});

test("more launches score higher", () => {
  recordLaunch("C:\\a.exe", now);
  recordLaunch("C:\\b.exe", now);
  recordLaunch("C:\\b.exe", now);
  const scores = usageScores(now);
  expect(scores.get("C:\\b.exe")).toBeGreaterThan(scores.get("C:\\a.exe")!);
});

test("recent launches outweigh old ones", () => {
  for (let i = 0; i < 3; i++) recordLaunch("C:\\old.exe", now - 100 * DAY);
  recordLaunch("C:\\new.exe", now);
  const scores = usageScores(now);
  expect(scores.get("C:\\new.exe")).toBeGreaterThan(scores.get("C:\\old.exe")!);
});

test("only the most recently launched 300 apps are kept", () => {
  for (let i = 0; i < 305; i++) recordLaunch(`C:\\app${i}.exe`, now + i);
  const scores = usageScores(now + 305);
  expect(scores.size).toBe(300);
  expect(scores.has("C:\\app0.exe")).toBe(false);
  expect(scores.has("C:\\app304.exe")).toBe(true);
});

test.each(["not json", "[1,2]", '{"C:\\\\a.exe":{"count":"x","last":1}}'])(
  "corrupt stored usage %s is ignored",
  (stored) => {
    localStorage.setItem(USAGE_KEY, stored);
    expect(usageScores(now).size).toBe(0);
    recordLaunch("C:\\a.exe", now);
    expect(usageScores(now).get("C:\\a.exe")).toBe(100);
  },
);
