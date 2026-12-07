// Arithmetic for the `=` mode: + - * / % (remainder) ^ (power), parentheses, unary signs and
// decimals. A small recursive-descent parser, never eval: the input is whatever the user types.

const NUMBER = /\d+(?:\.\d*)?|\.\d+/y;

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
      value = op === "+" ? value + right : value - right;
    }
    return value;
  };

  const term = (): number => {
    let value = unary();
    while (src[pos] === "*" || src[pos] === "/" || src[pos] === "%") {
      const op = src[pos++];
      const right = unary();
      value = op === "*" ? value * right : op === "/" ? value / right : value % right;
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
