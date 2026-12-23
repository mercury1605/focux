# Plan: updates from inside Focux
Intent: `intent.md`. No separate spec: the design is the list below. One PR into `develop`. Tests are written first.

## Steps only the maintainer can do
- **Signing key.** Create it with `npm run tauri signer generate -- -w <path outside the repo>` and a password, keep
  a backup of both, and store them as the repository secrets `TAURI_SIGNING_PRIVATE_KEY` and
  `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`. Only the public key goes into the repository. If the private key is lost,
  installed copies cannot be updated any more; if it leaks, someone else could sign an update.
- **Make the repository public**, at the latest before 0.5.0 is published. Until then every check gets a 404.

## Work
1. **`system/updates.rs`** with `tauri-plugin-updater`, called from Rust only (no new webview permission).
   - `check_update_cmd() -> Option<String>`: looks for a newer version, downloads it, and keeps it in memory. The
     plugin refuses a file with a wrong signature. Returns the version that is ready. A version already
     downloaded is not downloaded again; a newer one replaces it, and a withdrawn one is dropped (since 0.5.1). The
     page runs one check at a time.
   - `install_update_cmd()`: starts the installer, which closes Focux, updates and starts it again.
   - If the installer cannot be started, Focux keeps running with its window and tray icon, and says so.
   - Address: `https://github.com/mercury1605/focux/releases/latest/download/latest.json`. "Latest" skips drafts, so
     publishing a release is still what makes it reach anyone.
   - `requireSignedVersion`: an old release cannot be passed off as a newer one. It needs a Tauri CLI that writes the
     version into the signature, so the CLI goes from 2.10 to 2.13.
   - Debug builds never check, so development and E2E stay offline.

2. **Setting.** `advanced.autoUpdate`, default `true`; old config files get the default. A row "Updates" with a select
   (Automatic, Manual) and a button: "Check for updates", then "Restart to update" once one is ready. Answers as
   toasts: "Focux is up to date", "Could not check for updates".

3. **`services/updates.ts`.** Checks after startup, and when the window gets the focus if the last check is more than
   a day old: a timer would stand still while the PC sleeps. Skipped in Manual. After
   a failed check the next one waits an hour. The "is ready" toast shows once per
   version, only while the window is open, for 5 seconds instead of 1.6.

4. **Tray.** "Restart to update" is added above Exit when an update is ready.

5. **Release.** `createUpdaterArtifacts` goes in a separate `tauri.release.conf.json` used only by `release.yml`, so a
   local `tauri build` does not need the key. The workflow signs the installers and uploads `latest.json`; its
   text is the same `en.md`. It stops early if the key is missing.

6. **Docs.** `PRODUCT.md`: principle "Local only" becomes "No user data leaves the machine; the only network
   request is the update check on GitHub, and Manual turns it off". `README.md`, `AGENTS.md`.

New dependency: `tauri-plugin-updater` (official Tauri plugin).

## Risks
- **0.4.0 cannot update itself.** 0.5.0 is installed by hand once more; the first automatic update is the one after.
- **The update is kept in memory.** Exiting without "Restart to update" means downloading it again (about 3 MB).
- **Installed with the MSI:** Windows may ask for permission, because an MSI installs for all users.
- A broken updater in 0.5.0 cannot repair itself, so the rehearsal below comes before the release.

## Proof
- UI tests: automatic, manual and once-a-day checks; no check in Manual; toast once per version and only while the
  window is open; button states; failures silent or shown as described; both languages; old config files.
- **Rehearsal on this PC** with separate test key, name and data folder, so the installed Focux is not touched: install
  a lower test version, serve a higher one locally, update from Settings and from the tray, and check that
  settings are kept, the new version runs and only one tray icon is left. Also: wrong signature refused, server
  not reachable, download cut off. Then uninstall the test version.
- `npm run check`, `npm test`, `npm run test:e2e`, the `verifier` agent.
- After 0.5.0 is published: `latest.json` can be downloaded without a login.
