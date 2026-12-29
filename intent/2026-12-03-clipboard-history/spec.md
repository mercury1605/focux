# Spec: Reliable clipboard history

Status: accepted.

## Requirements

R1. Polling starts in Tauri `setup`, before any `@c` search.
R2. A clipboard write is recorded at most once. Deleting an entry never brings it back unless the
    clipboard is written again, even with the same content.
R3. A new clipboard write whose content equals the newest entry still in history adds nothing (as today).
R4. Content is skipped if the clipboard holds the format `ExcludeClipboardContentFromMonitorProcessing`,
    or `CanIncludeInClipboardHistory` with the DWORD value 0.
R5. If the clipboard cannot be read or checked (held by another process), or is written while it is
    being read, nothing is recorded and it is tried again on the next poll.
R6. Unchanged: 450 ms interval, 100 entries, 64 MB image budget, text before image, the three
    `@c` commands, memory only.

## Design

**Change detection.** Windows' `GetClipboardSequenceNumber` increases on every clipboard write.
`ClipboardState` gains `last_sequence: Option<u32>`. A poll reads the number first, without opening
the clipboard. Equal to `last_sequence`: nothing to do. Different: check markers, read content,
record, then store the number. On failure (R5) the number is not stored.

Today the poller compares content with the newest entry, so a deleted newest entry looks new
again (bug 2). With the sequence number, a delete does not change it, so nothing is re-read.

**Testable core.** The decision moves into a pure function:

    fn observe(state: &mut ClipboardState, sequence: u32, read: impl FnOnce() -> Read)
    enum Read { Busy, Excluded, Empty, Text(String), Image { raw, width, height } }

`observe` returns early on an unchanged sequence, calls `read` otherwise, stores the sequence
unless `Busy`, and records `Text`/`Image` through the existing `push_history`/`push_image`.
`refresh_from_system_clipboard` calls it with `GetClipboardSequenceNumber()` and `read_system`. The
number is compared again after the read; if it changed, the result is `Busy`, because the markers
checked may belong to other content than what was read.

**Markers.** `read_system` checks markers before reading content:
- `RegisterClipboardFormatW` for both names (cached once).
- `IsClipboardFormatAvailable(exclude)`: skip, no clipboard open needed.
- If `CanIncludeInClipboardHistory` is available: `OpenClipboard`, `GetClipboardData`,
  `GlobalLock`, read 4 bytes when `GlobalSize >= 4`, unlock, `CloseClipboard`.
  Value 0: skip. Open fails: `Busy`.
- Then text and image are read with `arboard` as today.

New `windows` features: `Win32_System_DataExchange`, `Win32_System_Memory`. No new crates.

**Start.** `ensure_clipboard_watcher` becomes `pub fn start_clipboard_watcher`, called once from
`setup` in `lib.rs`. `search_clipboard` no longer starts it but still polls once, so a write made
just before `@c` shows immediately. It waits at most 200 ms for that poll: content its owner delivers
later is recorded when it arrives and shown by the next search.

**Locking.** All system clipboard calls run under a mutex of their own, so Focux's own threads never
open the clipboard at the same time (the cause of os error 1418 fixed in PR #5). The history has a
second mutex that is never held while reading, writing or waiting for the clipboard: a program that
delivers its content late would otherwise block `@c` (issue #64). Order: clipboard, then history.

## Tests

Unit tests on `observe`, no real clipboard:

1. Delete the newest entry, poll again with the same sequence: it stays deleted, `read` not called (R2).
2. Delete it, poll with a new sequence and the same text: recorded again (R2).
3. New sequence, content equal to the newest entry: one entry (R3).
4. `Excluded`: nothing recorded; same sequence again does not call `read` (R4).
5. `Busy`: nothing recorded; same sequence again calls `read` (R5).
6. `Text` then `Image` with new sequences: both recorded, newest first (R6).

Tests 1 and 4 are first run against an `observe` that ignores the sequence, as today, and must fail.
Test 5 guards the retry and cannot fail there; it is checked by mutation (storing the sequence on `Busy`).

Live, debug build, user's clipboard restored afterwards:
- Copy text right after launch, open `@c` later: shown (R1).
- Delete the current entry, wait 2 s: still gone; copy the same text again: shown (R2).
- PowerShell `DataObject` with text plus each marker: not shown; a plain copy right after: shown (R4).

## Concerns

- **Polling at launch.** The poller now runs for every session, not only after `@c`. It wakes every
  450 ms but only opens the clipboard when the sequence changed, so idle cost drops compared with
  today's polling after `@c`.
- **Secrets only skipped if marked.** Apps that do not set the markers are still recorded.
- **Sequence number and sessions.** The number is per window station; Focux runs in the user's
  session, so it sees all writes it could read anyway.
- **Win32 untested in CI.** Marker reading touches the real clipboard, which CI tests must not.
  It is covered by the live check only.
- **First poll.** At launch `last_sequence` is `None`, so whatever is on the clipboard at start is
  recorded, as today on first `@c`.
