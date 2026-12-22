# Plan: scanning message
Intent: `intent.md`. No separate spec: the design is the list below.

1. `index.rs`: `read_with_status` returns the entries and whether a scan is running, under one lock, so a
   scan that ends during a search cannot turn an outdated empty answer into "No results found".
2. `search_files` and `search_folders` return `SearchResults { items, scanning }` (in `apps.rs`),
   mirrored by `SearchResults` in `commands.ts`.
3. `searchView.ts`: an empty answer with `scanning` shows `search.scanning` without the phone and repeats
   the search every 500 ms. It stops when something is found, the scan ends, or the text changes.
4. Startup: text that changes while the first search runs is searched again. Without this the message could stay
   up for good, because nothing listens for typing yet.
5. `AGENTS.md` (data flow) and `DESIGN.md` (empty state) updated.

## Proof
- Rust test: `scanning` through first scan, publish, rescan and reset.
- UI tests: message, results appearing by themselves, phone only after the scan, no repeats after the text
  changes or the search closes.
- `npm run check`, `npm test`, `npm run test:e2e`, and the real app.
