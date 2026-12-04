# Intent: Rank apps by how often and how recently they are launched
Author: ThuyNguyen. Status: accepted.

## Problem
App search always lists apps in the same order: the empty list follows the order the backend
returns, and a query ranks only by how well the name matches. An app the user opens ten times a
day sits below apps never used, so every launch needs more typing or arrow presses.

Affected: everyone; app search is the default mode.

## Proposed outcome
- Each app launch from Focux is recorded (launch count and last launch time, per app path).
- The empty list shows the most used apps first; apps never launched keep today's order.
- Short queries (one character) list matching apps most used first.
- Longer queries still rank mainly by match quality; usage lifts a match slightly, so a much-used
  app beats a similar match but not a far better one.
- Recent launches count more than old ones (frecency), so habits that change are followed.

## Affected areas
- `src/services/usage.ts` (new): record launches, compute scores, stored in `localStorage`.
- `src/views/searchView.ts`: `searchApps` ranking, record on launch.

## Constraints
- Local only: usage stays in `localStorage` on this machine, never in exported config.
- Bounded: at most 300 apps tracked, the least recently launched are forgotten.
- Search must stay instant: scores are computed from at most 300 records per keystroke.
- A corrupt or hand-edited usage record must not break search.

## Out of scope
- Folders and files (`@d`, `@f`): ranking happens in Rust; decided 2026-12-05, apps only.
- A setting to turn tracking off or clear it.
- Moving usage into `config.json`.

## Decisions
Decided 2026-12-05: apps only, stored in `localStorage`.

## Process
A frontend-only change of about 60 lines plus tests, with the design decided above: proposed to go
straight from this intent to code and PR, without `spec.md` and `plan.md`.
