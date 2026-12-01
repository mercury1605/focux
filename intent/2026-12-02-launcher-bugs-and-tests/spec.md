# Spec

- Backend command `copy_clipboard_item_cmd(entryId)` writes the original payload to the system
  clipboard. Previews stay truncated/thumbnailed; the frontend no longer copies from them.
- Full images are kept PNG-encoded, at most 64 MiB in total. Over budget, the oldest image entries
  are dropped, never the newest. Deleting or ageing out an entry frees its image.
- Character count reflects the full text.
- `Enter` in `@c` behaves like `Ctrl+C`: copy, toast, launcher stays open.
- `Esc` in Settings equals the Back button (unsaved edits are discarded).
- `normalizeConfig` validates every enum, number, boolean, string and the resolution format.

Concerns: PNG encoding runs on the watcher thread under the clipboard lock, once per new image.

The clipboard lock is also held while copying: the watcher polling from another thread closes the
clipboard mid-write otherwise (os error 1418, found in a live run). A large image therefore blocks
clipboard searches while it is encoded (about 0.4 s at 1200x700 in a debug build).
