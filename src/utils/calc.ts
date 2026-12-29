// Arithmetic for the `=` mode: + - * / % (remainder) ^ (power), parentheses, unary signs and
// decimals. A small recursive-descent parser, never eval: the input is whatever the user types.

const NUMBER = /\d+(?:\.\d*)?|\.\d+/y;
const DIGITS = 15; // significant decimal digits a double always holds

// Drops the float noise of a sum or remainder: what lies beyond the digits that `scale`, the
// largest number it was made from, can hold.
function tidy(result: number, scale: number): number {
  const decimals = DIGITS - 1 - Math.floor(Math.log10(Math.abs(scale)));
  // toFixed takes at most 100 decimals; numbers that small are left alone.
  if (Number.isInteger(result) || !Number.isFinite(result) || decimals > 100) return result;
  return Number(result.toFixed(Math.max(0, decimals)));
}

// 1 % 0.1 is 0.09999999999999995 in floating point: a remainder as large as the divisor is 0.
function remainder(a: number, b: number): number {
  const rest = tidy(a % b, a);
  return Math.abs(rest) >= Math.abs(tidy(b, b)) ? 0 : rest;
}

// Returns null for an incomplete or invalid expression, or a result that is not finite
// (division by zero, overflow).
export function evaluate(input: string): number | null {
  const src = input.replace(/\s+/g, "").replace(/×/g, "*").replace(/÷/g, "/");
  let pos = 0;

  const expr = (): number => {
    let value = term();
    while (src[pos] === "+" || src[pos] === "-") {
      const op = src[pos++];
      const right = term();
      const scale = Math.max(Math.abs(value), Math.abs(right));
      value = tidy(op === "+" ? value + right : value - right, scale);
    }
    return value;
  };

  const term = (): number => {
    let value = unary();
    while (src[pos] === "*" || src[pos] === "/" || src[pos] === "%") {
      const op = src[pos++];
      const right = unary();
      value = op === "*" ? value * right : op === "/" ? value / right : remainder(value, right);
    }
    return value;
  };

  // Signs bind looser than ^, so -2^2 is -4.
  const unary = (): number => {
    if (src[pos] === "-") {
      pos++;
      return -unary();
    }
    if (src[pos] === "+") {
      pos++;
      return unary();
    }
    return power();
  };

  // Right-associative: 2^3^2 is 2^9.
  const power = (): number => {
    const base = primary();
    if (src[pos] !== "^") return base;
    pos++;
    return base ** unary();
  };

  const primary = (): number => {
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
    return Number(match[0]);
  };

  try {
    const value = expr();
    return pos === src.length && Number.isFinite(value) ? value : null;
  } catch {
    return null; // incomplete while typing, e.g. "2+" or "(1"
  }
}

// 12 significant digits hides float noise: 0.1 + 0.2 shows as 0.3.
export function formatResult(value: number): string {
  return String(Number(value.toPrecision(12)));
}
