# Intent: Launcher refine (broken behaviour)
Author: ThuyNguyen. Status: accepted.

## Problem
A design critique of the whole UI scored it 21/40, mostly on behaviour. For keyboard users:

- Enter on a clipboard entry or a calculator result copies but leaves the window open.
- A failed app launch is silent: the window hides as if it had worked.
- Restart and Shut down stay armed for 3 s, but the only warning is a toast that goes after 1.6 s
  and carries a success checkmark.
- "Import config" cannot be reached by keyboard. Kind labels and file inputs stay in English in the
  Vietnamese UI.

## Proposed outcome
- A successful copy hides the window. A failed copy keeps it open and says so.
- A failed launch keeps the window open and says so.
- An armed command is visible on screen for exactly as long as it is armed.
- Every Settings control is reachable by keyboard; no English labels in the Vietnamese UI.

## Affected areas
`views/searchView.ts`, `views/settingsView.ts`, `components/resultList.ts`, `services/commands.ts`,
`services/i18n.ts`, `styles/`, `commands/app_cmd.rs`.

## Constraints
- Behaviour only; the look is replaced by the redesign that follows.
- Small PRs, one concern each.

## Out of scope
- Colours, contrast and themes (redesign).
- Settings save model (silent revert, language change saving everything).
- Preview pane layout, new shortcuts (quick-select, copy path, open folder).

## Open questions
None.
