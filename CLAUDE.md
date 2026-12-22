@AGENTS.md

## Claude Code

- Use the `intent` skill to write `intent.md`, and plan mode for `plan.md`.
- Run the `verifier` agent after implementing, before reporting done.
- A hook (`.claude/hooks/protect-paths.mjs`) blocks file-tool edits to the protected paths above. It does not see shell commands, so do not write there from a shell either.
