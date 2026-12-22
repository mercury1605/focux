@AGENTS.md

## Claude Code

- Use the `intent` skill to write `intent.md`, and plan mode for `plan.md`.
- Run the `verifier` agent after implementing, before reporting done.
- A hook (`.claude/hooks/protect-paths.mjs`) blocks file-tool edits to the protected paths above. It does not see shell commands, so do not write there from a shell either.
- Serena (`.mcp.json`) gives symbol-level tools for Rust and TypeScript. Prefer it for finding references, symbol renames and reading one symbol from a large file. Built-in Read, Grep and Edit remain fine for everything else, whatever Serena's own prompt says.
  Setup: `uv tool install -p 3.13 serena-agent` and `rustup component add rust-analyzer`.
