# Remove customisation: implementation plan (redesign PR 1 of 4)

> **For agentic workers:** use superpowers:executing-plans. Steps use checkboxes.

**Goal:** remove theme, text colour, background image and custom font. The default look stays.

**Spec:** `intent/2026-12-22-quiet-graphite-redesign/spec.md`, R1 and "Removing customisation".
**Branch:** `feat/remove-customisation` (from `develop`).

## Constraints
- Old `config.json` files and imported configs still load; removed keys disappear on the next save.
- Uploaded files on disk are not deleted.
- No visual change beyond the settings screen for users on default settings.
- Commits: Conventional Commits, no attribution trailers. Do not stage `src-tauri/Cargo.toml`.

## Review focus
- Old config with a background image and a `sky` theme: loads, keeps language, depth and shortcut
  (test in Task 2).
- Language change on the Advanced tab re-renders Settings and stays on Advanced (test in Task 1).
- Save still applies index options and launch-with-Windows (existing code path, keep it).

---

### Task 1: Settings without customisation

**Files:** `src/views/settingsView.ts`, `src/styles/settings.css`, `src/tests/launcher.test.ts`.

- [ ] **Step 1: Failing tests**

```ts
test("Settings opens on Advanced and has no appearance controls", async () => {
  await press("s", { ctrlKey: true });
  const activeTab = document.querySelector<HTMLElement>(".settings-tab.active");
  expect(activeTab?.dataset.tab).toBe("advanced");
  expect(document.querySelectorAll(".settings-tab")).toHaveLength(2);
  expect(document.querySelector('input[type="range"], #theme-select, #bg-image-file, #app-font-file')).toBeNull();
  await press("Escape", {}, document);
});
```

  Second test: change `#language-select` to `vi`, dispatch `change`, flush; assert the active tab is
  still `advanced` and `#settings-back-btn` is in the document. Restore `en` the same way at the end.
- [ ] **Step 2:** `npm run test:ui`. Expected: the first test FAILS.
- [ ] **Step 3: Implement**
  - Drop `sliderRow`, `getRangeInputValue`, `getThemeTextPreset`, `setSliderValue`, the Appearance
    tab and panel, the four rows for image, font, blur and opacity, and their listeners.
  - Advanced tab and panel get `active`. `collectConfigFromForm` keeps only the remaining fields.
  - `settings.css`: tab grid to `repeat(2, minmax(0, 1fr))`; delete the `range`, `file` and
    `.settings-value` rules.
- [ ] **Step 4:** `npm run test:ui`. Expected: PASS.
- [ ] **Step 5:** commit `feat(settings)!: remove appearance, background and font controls`.

### Task 2: Config without customisation

**Files:** `src/services/config.ts`, `src/main.ts`, `src/views/settingsView.ts`,
`src/services/i18n.ts`, `src/styles/main.css`, `src/tests/config.test.ts`.

**Produces:** `AppConfig` is `{ advanced: { indexDepth, indexLimit, launchWithWindows, language },
shortcut: { openSettingsShortcut } }`.

- [ ] **Step 1: Failing test**; delete the `appearance` and background rows from the three
  `test.each` tables and point the `startupResolution` test at `advanced`.

```ts
test("an old config with theme and background loads without them", () => {
  const old = {
    appearance: { theme: "sky", textRed: 0.2 },
    advanced: { language: "vi", indexDepth: 9, backgroundImageDataUrl: "data:x", appFontFamily: "F" },
    shortcut: { openSettingsShortcut: "Alt+S" },
  };
  expect(normalizeConfig(old as never)).toEqual({
    advanced: { ...DEFAULT_CONFIG.advanced, language: "vi", indexDepth: 9 },
    shortcut: { openSettingsShortcut: "Alt+S" },
  });
});
```

- [ ] **Step 2:** `npm run test:ui`. Expected: FAIL (removed fields still present).
- [ ] **Step 3: Implement**
  - `config.ts`: drop `ThemeName`, `appearance`, the background and font fields, the mime and font
    helpers, `saveBackgroundImageFile`, `saveAppFontFile`, `applyTheme`, `applyConfigToUI`.
  - `main.ts`, `settingsView.ts`: remove every `applyConfigToUI` call and the live-preview function.
  - `i18n.ts`: delete `settings.text*`, `settings.theme*`, `settings.bg*`, `settings.appFont`,
    `settings.tab.appearance`; reword `settings.subtitle` to "Configure indexing and shortcuts" /
    "Tùy chỉnh lập chỉ mục và phím tắt".
  - `main.css`: delete the `#app::before` block.
- [ ] **Step 4:** `npm run test:ui` and `npx tsc --noEmit`. Expected: PASS, no errors.
- [ ] **Step 5:** commit `feat(config)!: drop theme, background and font settings`.

### Task 3: Backend asset commands

**Files:** `src-tauri/src/system/config_store.rs`, `src-tauri/src/commands/app_cmd.rs`,
`src-tauri/src/lib.rs`.

- [ ] **Step 1:** delete `save_background_image_asset_cmd`, `save_font_asset_cmd`, their
  `invoke_handler!` entries, `save_background_image_asset`, `save_font_asset`, `write_asset`, both
  asset directory and extension helpers, their three tests and the imports left unused. Deletion
  only, so no new test.
- [ ] **Step 2:** `npm test`. Expected: exit 0, no unused warnings from `cargo check`.
- [ ] **Step 3:** commit `refactor(config): remove unused asset commands`.

### Task 4: Docs and config calls (added during implementation)

Moved forward from redesign PR 4 so no doc describes removed settings in the meantime. `DESIGN.md` and
`.impeccable/design.json` still wait for PR 4, which replaces them.

- `AGENTS.md`, `README.md`, `PRODUCT.md`, `REVIEW.md`: drop themes, backgrounds, fonts and uploaded assets.
- `config.ts` calls `loadConfigJson` and `saveConfigJson` in `commands.ts` instead of `invoke()`.

## Verification
- `npm test` (paste output).
- `npm run tauri dev`: with an old config that has a background image, the launcher opens with the
  default look; Settings shows two tabs; change language, save, export and import a config.
