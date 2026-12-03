# Intent: Release flow with Windows installers
Author: ThuyNguyen. Status: accepted.

## Problem
Focux has version tags (`v0.1.0`, `v0.2.0`) but nothing a user can download and install.
The only way to run it is to clone the repo and build it with Node, Rust and the MSVC toolchain.
`PRODUCT.md` lists this as undecided: "no release or installer flow yet".

Affected: anyone who wants to use Focux without building it, and the maintainer, who has no
repeatable way to publish a build.

## Proposed outcome
- Pushing a tag `v*` produces a GitHub Release for that tag with Windows installers attached
  (NSIS `.exe` and/or MSI), built by CI, not on a developer machine.
- The installed app's version matches the tag.
- `v0.2.0` gets its installers too, built from the existing tag.
- A user can download from the Releases page, install, and launch Focux with `Alt + Space`.

## Affected areas
- `.github/workflows/`: new release workflow (CI workflow `ci.yml` unchanged).
- `src-tauri/tauri.conf.json`: `bundle.targets` is `"all"`; may narrow to Windows installer targets.
- `PRODUCT.md`: distribution channel no longer undecided.

## Constraints
- Windows only (`windows-latest` runner), matching CI.
- Distribution: GitHub Releases only.
- No code signing: users will see a SmartScreen warning on first install. Accepted for now.
- No secrets beyond the default `GITHUB_TOKEN`.
- Release must not run on untagged pushes or PRs.

## Out of scope
- Auto-update (`tauri-plugin-updater`).
- Code signing.
- winget, Scoop, Microsoft Store.
- Release notes beyond what GitHub generates or the PR description already covers.

## Decisions
Decided 2026-12-04:
- Build both installers: NSIS `.exe` and MSI.
- Create the release as a draft. The maintainer installs it, checks it, then publishes it by hand,
  since unsigned builds trigger SmartScreen.
