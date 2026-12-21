# Copy and launch feedback: implementation plan (PR 1 of 3)

> **For agentic workers:** use superpowers:executing-plans. Steps use checkboxes.

**Goal:** a successful copy hides the launcher; a failed copy or launch keeps it open and says so.

**Spec:** `intent/2026-12-22-launcher-refine/spec.md`, R1 and R2.
**Branch:** `fix/copy-and-launch-feedback` (from `develop`).

## Constraints
- Every new string exists in `en` and `vi`.
- A failed launch records no usage and leaves window, query and selection as they are.
- No new dependency. Restart confirm, labels and colours belong to later PRs.
- Commits: Conventional Commits, no attribution trailers. Do not stage `src-tauri/Cargo.toml`
  (line-ending noise).

## Review focus
- Double-click on a clipboard row also copies and hides (test in Task 1).
- After a failed launch, a second `Enter` tries again (test in Task 2).
- A path Windows will not let us inspect (access denied) must still launch (Task 3 rejects only a
  definite "does not exist").
- Held `Enter` on a slow launch can start an app twice. Existing behaviour, not changed here.

---

### Task 1: Copy hides the window

**Files:** `src/utils/html.ts`, `src/views/searchView.ts`, `src/styles/content.css`,
`src/tests/launcher.test.ts`.

**Produces:** `showToast(message: string, kind: "success" | "error" = "success"): void`; the error
toast element has class `error`.

- [ ] **Step 1: Update the three copy tests and add one**
  - "Enter in @c copies ... shows the toast": rename to "... and hides"; replace the toast assertion
    with `expect(hide).toHaveBeenCalled()` and `expect(input().value).toBe("")`.
  - "Ctrl+C in @c ...": add `expect(hide).toHaveBeenCalled()`.
  - "a failed copy shows no success toast": rename to "a failed copy shows an error and stays open";
    assert `hide` not called, `input().value` is `"@c"`, toast text `"Could not copy"` with class
    `error`.
  - "= shows the result and Enter copies it without hiding the window": rename to "... and hides";
    keep the setup, assert `writeText` called with `"14"` and `hide` called.
  - New "double-click on a clipboard row copies and hides": `await type("@c")`, dispatch `dblclick`
    (bubbling) on the first `.result-item`, `await flush()`, assert `hide` called.
- [ ] **Step 2:** `npm run test:ui`. Expected: these tests FAIL.
- [ ] **Step 3: Implement**
  - `copyClipboardEntry`: on success `resetSearchUI()` then `await appWindow.hide()`; on `false`,
    `showToast(t("search.copyFailed", lang), "error")`. No `entryId`: do nothing.
  - `copyCalcResult`: same success and failure handling; keep its `console.error`.
  - `showToast`: add `kind`; error adds class `error` and uses a cross icon in the same inline SVG
    style.
  - `content.css`: `.app-toast.error` border `rgba(255, 120, 120, 0.4)`; its icon background
    `rgba(120, 10, 10, 0.22)`, colour `#ffc7c7` (the delete button's values).
  - `runSystemEntry`: the `system.failed` toast passes `"error"`.
- [ ] **Step 4:** `npm run test:ui`. Expected: PASS. `search.copySuccess` now has no user: remove the
  key from the type and both languages.
- [ ] **Step 5:** commit `fix(search): hide the launcher after a successful copy`.

### Task 2: A failed launch stays open

**Files:** `src/services/commands.ts`, `src/services/i18n.ts`, `src/views/searchView.ts`,
`src/tests/launcher.test.ts`.

**Consumes:** `showToast(message, "error")`.
**Produces:** `launchApp(path: string): Promise<void>` rejects on failure; message key
`search.launchFailed` (`"Could not open"` / `"Không mở được"`).

- [ ] **Step 1: Failing test**

```ts
test("a failed launch stays open, says so and records no usage", async () => {
  mockBackend({ ...backend, launch_app: new Error("path not found") });
  await type("a");
  await press("Enter");
  expect(hide).not.toHaveBeenCalled();
  expect(input().value).toBe("a");
  expect(toast()).toBe("Could not open");
  expect(localStorage.getItem(USAGE_KEY)).toBeNull();
  await press("Enter");
  expect(argsOf("launch_app")).toHaveLength(2);
});
```

- [ ] **Step 2:** `npm run test:ui`. Expected: FAIL (`hide` was called).
- [ ] **Step 3:** remove the `try/catch` from `launchApp` (comment it like `runSystemCommand`). In
  `openSelected`, catch, `console.error`, show the toast and return before `recordLaunch`.
- [ ] **Step 4:** `npm run test:ui`. Expected: PASS.
- [ ] **Step 5:** commit `fix(search): keep the launcher open when a launch fails`.

### Task 3: The backend reports a missing target

**Files:** `src-tauri/src/commands/app_cmd.rs`.

`explorer` starts even when the target is gone, so without this Task 2 almost never triggers.

- [ ] **Step 1: Failing test** in the existing `mod tests`

```rust
#[test]
fn launch_app_rejects_missing_paths() {
    let missing = std::env::temp_dir().join("focux-missing-launch-target");
    assert_eq!(
        launch_app(missing.to_string_lossy().into_owned()),
        Err("path not found".to_string())
    );
}
```

- [ ] **Step 2:** `cargo test --manifest-path src-tauri/Cargo.toml launch_app` (VS Developer shell).
  Expected: FAIL. No linker: say so and rely on CI.
- [ ] **Step 3:** after the absolute check, return `Err("path not found")` only when
  `Path::new(&path).try_exists()` is `Ok(false)`.
- [ ] **Step 4:** same command. Expected: both `launch_app` tests PASS.
- [ ] **Step 5:** commit `fix(launch): report a missing launch target`.

## Verification
- `npm run check` (exit 0, paste output) and `npm test` (Rust changed; needs the MSVC linker).
- `npm run tauri dev`: copy from `@c` and `=`, paste elsewhere; search a file with `@f`, delete it
  in Explorer, press `Enter`; open a normal app, folder and file.
