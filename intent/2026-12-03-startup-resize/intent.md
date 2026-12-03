# Intent: Remove the startup window resize
Author: ThuyNguyen. Status: accepted.

## Problem
At startup the frontend resizes the window to `appearance.startupResolution` (default `800x600`).
The capability has no `core:window:allow-set-size`, so Tauri refuses the call, a warning is logged,
and the window keeps the `800x650` from `tauri.conf.json`. The setting has never worked.

Settings has no control for it; only an imported config can change it. Saved configs hold `800x600`,
so granting the permission would shrink every existing window by 50 px.

## Proposed outcome
Startup no longer tries to resize the window. The window opens at `800x650` as it does today,
no warning is logged, and no permission is added.

## Affected areas
- `src/services/config.ts`: delete `applyStartupResolution` and the `LogicalSize` import.
- `src/main.ts`: delete the call and its import.
- `src/tests/`: a test that startup does not call `setSize`.

## Constraints
- No new capability or permission.
- Configs containing `startupResolution` still load and import; the field is kept and ignored,
  so files round-trip unchanged.

## Out of scope
- A resolution control in Settings.
- Removing the `startupResolution` config field or its unused `settings.startupResolution` i18n key.
- Changing the size in `tauri.conf.json`.

## Open questions
None. The user chose removal over granting the permission (2026-12-03).

## Process
A deletion of about 15 lines with no design choices left: proposed to go straight from this
intent to code and PR, without `spec.md` and `plan.md`.
