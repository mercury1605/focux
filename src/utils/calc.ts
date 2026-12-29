// Arithmetic for the `=` mode: + - * / % (remainder) ^ (power), parentheses, unary signs and
// decimals. A small recursive-descent parser, never eval: the input is whatever the user types.

const NUMBER = /\d+(?:\.\d*)?|\.\d+/y;

// A number and how far floating point may have moved it from the exact value.
type Approx = [value: number, error: number];

// The most a result can be off when it is rounded to a double. Whole numbers up to 2^53 are exact.
function rounding(value: number): number {
  return Number.isSafeInteger(value) ? 0 : (Math.abs(value) * Number.EPSILON) / 2;
}

function multiply([a, da]: Approx, [b, db]: Approx): Approx {
  const value = a * b;
  return [value, Math.abs(a) * db + Math.abs(b) * da + rounding(value)];
}

function divide([a, da]: Approx, [b, db]: Approx): Approx {
  const value = a / b;
  return [value, (da + Math.abs(value) * db) / Math.abs(b) + rounding(value)];
}

// 1 % 0.1 is 0.09999999999999995 in floating point: a remainder that may equal the divisor is 0.
function remainder([a, da]: Approx, [b, db]: Approx): Approx {
  const value = a % b;
  const error = da + Math.abs(Math.trunc(a / b)) * db;
  // Whole numbers leave no noise, also above 2^53 (2^60 % 7). An error as large as the divisor
  // says nothing about the remainder.
  if ((Number.isInteger(a) && Number.isInteger(b)) || error >= Math.abs(b)) return [value, 0];
  return [Math.abs(b) - Math.abs(value) <= error + db ? 0 : value, error];
}

function raise([a, da]: Approx, [b, db]: Approx): Approx {
  const value = a ** b;
  // Relative errors; pow itself is less exact than the other operations.
  const error = a ? Math.abs(b / a) * da + Math.abs(Math.log(Math.abs(a))) * db : 0;
  return [value, Math.abs(value) * error + 2 * rounding(value)];
}

// Drops the digits that the error makes meaningless: 1234.56 - 1234.55 is 0.01, not 0.00999999999999.
function tidy([value, error]: Approx): number {
  // Too small to show in the 12 digits of formatResult: rounding twice could change the last one.
  if (Number.isInteger(value) || error < Math.abs(value) * 1e-14) return value;
  const decimals = Math.floor(-Math.log10(2 * error));
  if (!(decimals <= 100)) return value; // toFixed takes no more, and the error may be NaN
  return Number(value.toFixed(Math.max(0, decimals)));
}

// Returns null for an incomplete or invalid expression, or a result that is not finite
// (division by zero, overflow).
export function evaluate(input: string): number | null {
  const src = input.replace(/\s+/g, "").replace(/×/g, "*").replace(/÷/g, "/");
  let pos = 0;

  const expr = (): Approx => {
    let [value, error] = term();
    while (src[pos] === "+" || src[pos] === "-") {
      const op = src[pos++];
      const [right, rightError] = term();
      value = op === "+" ? value + right : value - right;
      error += rightError + rounding(value);
    }
    return [value, error];
  };

  const term = (): Approx => {
    let value = unary();
    while (src[pos] === "*" || src[pos] === "/" || src[pos] === "%") {
      const op = src[pos++];
      const right = unary();
      value = (op === "*" ? multiply : op === "/" ? divide : remainder)(value, right);
    }
    return value;
  };

  // Signs bind looser than ^, so -2^2 is -4.
  const unary = (): Approx => {
    if (src[pos] === "-") {
      pos++;
      const [value, error] = unary();
      return [-value, error];
    }
    if (src[pos] === "+") {
      pos++;
      return unary();
    }
    return power();
  };

  // Right-associative: 2^3^2 is 2^9.
  const power = (): Approx => {
    const base = primary();
    if (src[pos] !== "^") return base;
    pos++;
    return raise(base, unary());
  };

  const primary = (): Approx => {
    if (src[pos] === "(") {
      pos++;
      const value = expr();
      if (src[pos] !== ")") throw new Error("missing )");
      pos++;
      return value;
    }
    NUMBER.lastIndex = pos;
    const match = NUMBER.exec(src);
    if (!match) throw new Error("number expected");
    pos += match[0].length;
    const value = Number(match[0]);
    return [value, rounding(value)];
  };

  try {
    const value = tidy(expr());
    return pos === src.length && Number.isFinite(value) ? value : null;
  } catch {
    return null; // incomplete while typing, e.g. "2+" or "(1"
  }
}

// 12 significant digits hides float noise: 0.1 + 0.2 shows as 0.3.
export function formatResult(value: number): string {
  return String(Number(value.toPrecision(12)));
}
