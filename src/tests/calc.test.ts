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

test.each([
  ["0.1+0.2-0.3", "0"],
  ["1234.56-1234.55-0.01", "0"],
  ["(1234.56-1234.55)-0.01", "0"],
  ["0.1*3-0.3", "0"],
  ["1234.56-1234.55", "0.01"],
  ["1000000.1-1000000", "0.1"],
  ["1%0.1", "0"],
  ["-1%0.1", "0"],
  ["1.1%0.1", "0"],
  ["0.7%(0.1*7)", "0"],
  // Not noise: these must stay as they are.
  ["5.5%2", "1.5"],
  ["-7%3", "-1"],
  ["0.5%1000000000000000", "0.5"],
  ["5.5%9^999", "5.5"],
  ["9007199254740991-9007199254740990", "1"],
  ["0.000001-0.0000009", "1e-7"],
  ["10^-110+10^-110", "2e-110"],
])("%s shows %s", (input, want) => {
  expect(formatResult(evaluate(input)!)).toBe(want);
});

test("no remainder by zero", () => {
  expect(evaluate("1%0")).toBeNull();
});
