# Plan

1. Frontend regression tests, then fixes (config, search keys, settings Esc, copy command).
2. Rust clipboard tests, then fix; register the command.
3. Extract pure query/asset helpers in folders, files and config_store; test them and app scanning.
4. `npm test` = check + Vitest + cargo test, so CI covers all of it.

Proof: each regression test seen failing first; `npm run check`, `npm test`, `npm run build`, CI.
Risk: cargo test needs MSVC locally; UI behaviour needs a manual pass in `npm run tauri dev`.
