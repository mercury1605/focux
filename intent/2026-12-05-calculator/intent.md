# Intent: Calculator mode (`=`)
Author: ThuyNguyen. Status: accepted.

## Problem
A quick calculation means leaving the launcher for the Calculator app or a browser. Focux is
summoned dozens of times a day and already has one input; arithmetic is a natural prefix mode
(Product Principle 3: one input, many modes).

Affected: everyone.

## Proposed outcome
- Typing `=` followed by an expression shows its result as the only result, updated as the user
  types. Example: `=2+3*4` shows `14`.
- Supported: `+ - * /`, `%` (remainder), `^` (power, right-associative), parentheses, unary signs,
  decimals with `.`, and `×` `÷` as aliases.
- An incomplete or invalid expression (`=2+`, `=(1`), or a result that is not finite (`=1/0`),
  shows no result.
- Enter copies the result to the clipboard and shows the "Copied" toast; the window stays open.
- The mode badge, placeholder and tips follow the other modes, in English and Vietnamese.

## Affected areas
- `src/utils/calc.ts` (new): parser and formatting.
- `src/views/searchView.ts`: mode detection, results, Enter action.
- `src/utils/constants.ts`: `CALC_PREFIX`.
- `src/services/i18n.ts`: placeholder, tips, badge, copy-failed message.

## Constraints
- Never `eval` or `Function`: the input is arbitrary text.
- Frontend only, no new dependency.
- Results show at most 12 significant digits, so `0.1+0.2` reads `0.3`.

## Out of scope
- Functions and constants (`sqrt`, `sin`, `pi`). Decided 2026-12-05: basic arithmetic only.
- Unit and currency conversion, comma as decimal separator, exponent notation input (`1e3`).

## Decisions
Decided 2026-12-05: basic arithmetic; Enter copies the result.

## Process
A frontend change of about 100 lines plus tests, with the design decided above: proposed to go
straight from this intent to code and PR, without `spec.md` and `plan.md`.
