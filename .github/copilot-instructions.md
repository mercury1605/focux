# Focux AI coding guide

Tauri 2 desktop launcher for Windows: Rust backend, vanilla TypeScript frontend.

[CLAUDE.md](../CLAUDE.md) is the single source for commands, architecture and conventions; read it first. Related: [PRODUCT.md](../PRODUCT.md), [DESIGN.md](../DESIGN.md), [REVIEW.md](../REVIEW.md), [intent/](../intent/README.md).

Essentials:

- New Rust commands: implement in `src-tauri/src/system/`, expose in `commands/app_cmd.rs`, register in `lib.rs`.
- New `invoke()` calls go in `src/services/commands.ts`.
- Keep `AppInfo` in sync between Rust and TypeScript.
- Every user-facing string exists in English and Vietnamese (`src/services/i18n.ts`).
- Run `npm run check` before finishing.
