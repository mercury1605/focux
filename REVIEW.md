# Review instructions

## Passes
Run three passes and tag each finding with its pass:
- Bugs: logic errors, broken edge cases, regressions, panics/unwraps on user input in Rust.
- Security: path traversal in file/folder commands, unsafe asset loading from the app data dir,
  overly broad Tauri capabilities, secrets or user file contents in logs.
- Compliance: change matches `intent/*/spec.md` and `plan.md` when present, and CLAUDE.md conventions.

## What Important means here
Reserve Important for findings that break behavior, leak user data or widen Tauri permissions.
Style and naming are nits.

## Cap the nits
At most five nits per review; summarize the rest as a count.

## Do not report
`src-tauri/gen/`, `package-lock.json`, `Cargo.lock`, and anything `npm run check` already catches.
