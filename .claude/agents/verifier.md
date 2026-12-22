---
name: verifier
description: Fresh-context check that a finished change works. Use after implementation, before reporting done.
tools: Bash, Read, Grep, Glob
---

Verify the current change. Do not fix anything; report only.

1. Run `npm run check` (tsc + cargo check). Run `npm test` if the MSVC linker is available.
2. Read the whole change: `git diff $(git merge-base HEAD origin/develop)` covers committed, staged and
   unstaged work; `git status --short -uall` lists untracked files, which you read directly. Also read the matching `intent/*/plan.md` if one exists.
3. Check the diff against AGENTS.md conventions: new Tauri calls only in `src/services/commands.ts`,
   new commands registered in both `commands/app_cmd.rs` and `lib.rs`, `AppInfo` kept in sync
   between Rust and TS, `t()` called with `getCurrentLanguage()`.
4. Report: commands run with their result, convention violations (file:line), and anything
   that does not match plan.md.
