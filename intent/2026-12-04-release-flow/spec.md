# Spec: Release flow with Windows installers

Source: `intent.md` in this folder (accepted 2026-12-04).

## Requirements
- R1. Pushing a tag matching `v*` runs a release workflow on `windows-latest`.
- R2. The workflow builds the app with `tauri build` and produces an NSIS `setup.exe` and an MSI.
- R3. It creates a **draft** GitHub Release for that tag, named `Focux vX.Y.Z`, and uploads both
  installers to it. The maintainer publishes it by hand.
- R4. The build fails before compiling if the tag does not equal `v` + `version` in
  `src-tauri/tauri.conf.json`.
- R5. The workflow can be started by hand for an existing tag (`workflow_dispatch` with a `tag`
  input), to backfill `v0.2.0`.
- R6. Only `GITHUB_TOKEN` is used, with `contents: write`. No other secrets.
- R7. `ci.yml` is unchanged. Untagged pushes and PRs never run the release workflow.

## Design

### New file: `.github/workflows/release.yml`
```yaml
name: Release

on:
  push:
    tags: ['v*']
  workflow_dispatch:
    inputs:
      tag:
        description: Existing tag to build, e.g. v0.2.0
        required: true

permissions:
  contents: write

jobs:
  release:
    runs-on: windows-latest
    env:
      TAG: ${{ inputs.tag || github.ref_name }}
    steps:
      - uses: actions/checkout@v4
        with:
          ref: ${{ env.TAG }}
      - name: Tag matches app version
        shell: bash
        run: |
          version=$(node -p "require('./src-tauri/tauri.conf.json').version")
          [ "$TAG" = "v$version" ] || { echo "::error::tag $TAG != v$version"; exit 1; }
      - uses: actions/setup-node@v4
        with:
          node-version: 22
          cache: npm
      - uses: dtolnay/rust-toolchain@stable
      - uses: Swatinem/rust-cache@v2
        with:
          workspaces: src-tauri
      - run: npm ci
      - uses: tauri-apps/tauri-action@v1
        env:
          GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}
        with:
          tagName: ${{ env.TAG }}
          releaseName: Focux ${{ env.TAG }}
          releaseDraft: true
          generateReleaseNotes: true
```

Notes:
- Setup steps copy `ci.yml` (Node 22, stable Rust, rust-cache, `npm ci`) so both build the same way.
- `tauri-action@v1` runs `npm run tauri build` and, with `releaseDraft: true`, finds an existing
  draft for the tag or creates one. A rerun uploads to the same draft instead of creating a second.
- `bundle.targets: "all"` already yields NSIS and MSI on Windows, so `tauri.conf.json` is unchanged.
- No updater is configured, so the action uploads no `latest.json`.
- `generateReleaseNotes` fills the body from merged PRs. The maintainer edits it before publishing.

### `PRODUCT.md`
Replace "Undecided: distribution channel (no release or installer flow yet)." with: GitHub
Releases, unsigned NSIS and MSI installers, built by CI on version tags.

### Release steps for the maintainer (goes in the PR description, not a new doc)
1. Bump the version on a `release/vX.Y.Z` branch and merge it to `main`, as done for v0.2.0.
2. Tag the merge commit and push the tag. The workflow then builds a draft release.
3. Install the build from the draft, check it, then publish the release.

## Areas of concern
1. **Backfill needs the workflow on the default branch.** GitHub only offers `workflow_dispatch` for
   a workflow file that exists on the default branch (`main`). Until this lands on `main`, `v0.2.0`
   cannot be backfilled. Pushing the old tag again does not help: the run uses the workflow from
   the tagged commit, which has no `release.yml`. So the `v0.2.0` backfill happens after the next
   release PR merges to `main`, or right after this change is merged to `main` by its own PR.
2. **MSI rejects pre-release versions.** WiX needs a numeric version, so a tag like `v0.3.0-beta.1`
   fails the MSI build. Releases use plain `X.Y.Z` tags. Pre-releases are out of scope.
3. **Unsigned installers.** SmartScreen warns on first run. Accepted in the intent. The draft step
   lets the maintainer see the warning before users do.
4. **Third-party action with write access.** `tauri-apps/tauri-action@v1` gets `contents: write`.
   It is the official Tauri action. Pinning to a commit SHA is safer but adds update work; the
   default proposal is the major tag `@v1`, the same trust level as the other actions in `ci.yml`.
5. **No tests in the release run.** The tagged commit is on `main`, which only receives PRs that
   passed CI. Running `npm test` again would add several minutes for no new information.

## Proof
- `npm run check` still passes (no app code changes).
- The YAML parses: the workflow appears in `gh workflow list` after merge.
- A real run: after merge to `main`, `gh workflow run release.yml -f tag=v0.2.0` creates a draft
  release `Focux v0.2.0` with one `.exe` and one `.msi`; the `.exe` installs and starts Focux.
- The version guard: running the workflow for `v0.1.0` would also pass (its config says 0.1.0),
  so the guard is checked by a dry run of the shell step locally with a mismatched `TAG`.
