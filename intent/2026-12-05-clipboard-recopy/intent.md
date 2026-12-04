# Intent: Copying an older clipboard entry moves it to the top
Author: ThuyNguyen. Status: accepted.

## Problem
In `@c`, copying an older entry puts its content back on the system clipboard. The watcher then
sees new content that differs from the newest entry, so it records it again as a new entry at the
top. The old entry stays where it was. Each reuse adds a duplicate, and the history (100 entries)
fills with copies of the same text or image.

The same happens when the user copies, in another app, content that is already somewhere in the
history: only the newest entry is checked for duplicates.

Affected: anyone who uses `@c`, most of all people who paste the same few snippets repeatedly.

## Proposed outcome
- When the clipboard gets content equal to any entry in the history, that entry moves to the top
  with an updated time, keeping its id and, for images, its full-size image. No new entry is added.
- This applies whether the content came from Focux (copying an entry) or from another app.
  Same as Windows' own history (Win+V).
- Everything else stays as it is: new content is added at the top, a deleted entry stays deleted
  until the next clipboard write, marked secrets are never recorded.

## Affected areas
- `src-tauri/src/system/clipboard.rs`: duplicate check when recording (`push_history`,
  `push_image`).

## Constraints
- History stays in memory only.
- Repeated images are not re-encoded (today's `is_latest` shortcut in `push_image`).

## Out of scope
- Event-based clipboard listening (`AddClipboardFormatListener`). Decided 2026-12-05: not worth it.
  Polling only reads a counter every 0.45 s and reads the content only when it changed. The gain
  (no delay up to 0.45 s, no missed write when two copies happen within 0.45 s) does not justify a
  message-only window and message loop in unsafe Win32 code.
- Moving an entry by any action other than a clipboard write (e.g. pinning).

## Decisions
Decided 2026-12-05:
- Match against the whole history, not only entries copied from Focux.
- Skip the event-based listener.

## Open questions
None.

## Process
A change of about 15 lines in one function pair with no design choices left: proposed to go
straight from this intent to code and PR, without `spec.md` and `plan.md` (as for
`2026-12-03-startup-resize`).
