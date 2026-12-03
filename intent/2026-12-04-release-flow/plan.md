# Plan: Release flow with Windows installers

Source: `intent.md` and `spec.md` in this folder. Spec approved 2026-12-04.

## Files that change
1. `.github/workflows/release.yml` (new): the workflow exactly as in `spec.md`.
2. `PRODUCT.md`: replace the "Undecided: distribution channel" line.

No app code, `tauri.conf.json` or `ci.yml` change.

## Order of work
1. Commit `spec.md` and this plan.
2. Add `release.yml`. Check the version guard locally in Git Bash with a matching and a
   mismatched `TAG`.
3. Update `PRODUCT.md`.
4. `npm run check`, then PR `feat/release-flow` into `develop`.
5. After merge: PR `develop` into `main`. After that merge, run
   `gh workflow run release.yml -f tag=v0.2.0` and check the draft release.

## Risks
- The workflow cannot run before it reaches `main` (spec concern 1), so the first real run is
  step 5. A failure there is fixed by a follow-up PR.
- MSI fails on pre-release tags (spec concern 2).

## Proof
- Version guard: exit 0 for `TAG=v0.2.0`, exit 1 with the error line for `TAG=v9.9.9`.
- `npm run check` exits 0.
- Step 5: a draft release `Focux v0.2.0` with one `.exe` and one `.msi`.
