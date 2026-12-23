# Focux 0.4.0

## New look

Focux now looks like a small phone from around 2000: icy blue, pixel lettering and original pixel icons.

- The selected item appears as an incoming call, and clipboard entries as text messages.
- When nothing is found, a sad flip phone tells you.
- Only the search bar shows until you type.

## Removed

**Themes, text colour, background image, blur, opacity and font settings are gone.** Focux has one fixed look. Your other settings are kept, and old config files still import. Images and fonts you uploaded are not used any more, but stay on disk.

## Better

- Focux hides when you click outside it or switch to another window. Settings stays open.
- Copying a clipboard entry or a calculator result closes the launcher.
- If an app cannot be opened or a copy fails, Focux says so and stays open.
- `@f` and `@d` say when files are still being scanned, and matches appear by themselves.
- Windows high-contrast mode is supported.

## Fixed

- The search bar has focus again after you leave Settings.
- App icons that loaded late could be missing.
- A slow network path can no longer freeze the window when you open something.

## Good to know

- The list of most-used apps no longer shows when you open Focux. They still rank higher when you type.
- A scan covers up to 25,000 files by default. If a file is missing, raise "File scan limit" in Settings.
- The installers are not signed, so Windows may show a warning.
