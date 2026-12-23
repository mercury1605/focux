# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

(Tauri 2 webview on Windows. Windows-only by decision; the UI is HTML/CSS/TS, not native Windows controls.)

## Users

Developers and keyboard-heavy power users on Windows. They press `Alt + Space` many times a day in the middle of other work: to open an app, jump to a folder or file, or paste something they copied earlier. Every second the launcher takes, or every reach for the mouse, is a cost.

## Product Purpose

Focux is a keyboard-first launcher: one hotkey, one input, results immediately. Success means the user summons it, finds the thing and is back in their work without leaving the keyboard.

## Positioning

Against PowerToys Run, Flow Launcher and Windows Search, Focux competes on:

- **Faster to summon:** the window appears and answers before the user finishes typing.
- **Built-in clipboard history:** clipboard history (text and images), plus file preview, live in the same launcher, with no plugins.
- **First-class Vietnamese UI:** English and Vietnamese are equal, complete languages.

## Operating Context

- Summoned with `Alt + Space`, hidden with `Esc` or after launching something. A frameless, transparent, fixed-size window (800×650) over whatever the user was doing.
- Single input with prefix modes: none = apps, `@d` folders, `@f` files (`!` after `@d` or `@f` for a full drive scan), `@c` clipboard, `>` system commands, `=` calculator.
- Two-pane result view: list on the left, preview on the right. Settings is a second screen (`Ctrl + S` by default).

## Capabilities and Constraints

- Fuzzy app search over Start Menu and Desktop entries (with `.lnk` resolution and extracted icons); background-indexed folder and file search; Windows clipboard history with text/image preview, copy and delete.
- Apps are ranked by launch frequency and recency. System commands (lock, sleep, restart, shut down, sign out, empty recycle bin), with a second Enter for destructive ones. Inline calculator.
- One fixed look: no theme, text colour, background image or font settings, by decision.
- Config lives in the Tauri app data directory; config can be exported and imported as JSON, and reset to defaults. Settings apply as soon as they change.
- Runs in the background with a notification area icon (Open, Exit, and Restart to update when one is ready); only one copy runs at a time.
- The release notes of the installed version are part of the app and work offline.
- Optional launch with Windows; configurable index depth and limit.
- Windows-only: no macOS or Linux targets planned.
- Updates: checked and downloaded in the background by default, or only on request; installed only when the user restarts into them. Every update is signed with the project's own key.
- Distribution: GitHub Releases. CI builds NSIS and MSI installers without a Windows certificate on version tags (`v*`) into a draft release that the maintainer publishes by hand. Installed copies see a version only once it is published.

## Brand Commitments

- Name: Focux. Footer credit "made by mercury".
- Language: every user-facing string exists in English and Vietnamese (`src/services/i18n.ts`).

## Evidence on Hand

None. No users, metrics, reviews or benchmarks exist yet; do not claim speed numbers or adoption.

## Product Principles

1. **Keyboard first, mouse second.** Every action has a key; the mouse works but is never required.
2. **Speed is the feature.** Nothing may delay showing the window or the first results: hydrate icons and previews afterwards.
3. **One input, many modes.** New capabilities arrive as prefix modes in the same search bar, not as new screens.
4. **Two languages, both complete.** A feature isn't done until its strings exist in English and Vietnamese.
5. **Local only.** User data (clipboard, files, config) never leaves the machine. The only network request is the update check on GitHub, which sends none of it; with updates set to Manual it happens only on request.

## Accessibility & Inclusion

Full keyboard operability with visible focus is a product requirement (see Principle 1). Respect the system's reduced-motion setting.
