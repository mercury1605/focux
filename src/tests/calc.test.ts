import { expect, test } from "vitest";
import { evaluate, formatResult } from "../utils/calc";

test.each([
  ["2+3*4", 14],
  ["(2+3)*4", 20],
  ["10 - 4 - 3", 3],
  ["8/4/2", 1],
  ["7 % 3", 1],
  ["2^3^2", 512],
  ["-2^2", -4],
  ["2^-1", 0.5],
  ["--3", 3],
  ["+4", 4],
  [".5 + 1.", 1.5],
  ["3 × 4 ÷ 2", 6],
  ["((1))", 1],
])("%s = %d", (input, want) => {
  expect(evaluate(input)).toBe(want);
});

test.each(["", "2+", "(1", "1)", "2**3", "abc", "1/0", "0/0", "1e3", "alert(1)", "9^999"])(
  "%j has no result",
  (input) => {
    expect(evaluate(input)).toBeNull();
  },
);

test.each([
  [0.1 + 0.2, "0.3"],
  [1 / 3, "0.333333333333"],
  [-0, "0"],
  [1e21, "1e+21"],
])("%d formats as %s", (value, want) => {
  expect(formatResult(value)).toBe(want);
});
