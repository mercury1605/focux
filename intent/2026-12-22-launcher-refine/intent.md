# Intent: Launcher refine (broken behaviour and readability)
Author: ThuyNguyen. Status: accepted.

## Problem
A design critique of the whole UI scored it 21/40, mostly on behaviour. For keyboard users:

- Enter on a clipboard entry or a calculator result copies but leaves the window open.
- A failed app launch is silent: the window hides as if it had worked.
- Restart and Shut down stay armed for 3 s, but the only warning is a toast that goes after 1.6 s
  and carries a success checkmark.
- "Import config" cannot be reached by keyboard. Kind labels and file inputs stay in English in the
  Vietnamese UI.
- Muted text is hard to read over a bright window (computed 1.8–3.2:1 in the default theme).
  Sky and aurora keep the default selection fill and path colour.

## Proposed outcome
- A successful copy hides the window. A failed copy keeps it open and says so.
- A failed launch keeps the window open and says so.
- An armed command is visible on screen for exactly as long as it is armed.
- Every Settings control is reachable by keyboard; no English labels in the Vietnamese UI.
- All text, hints included (footer, placeholder), reaches 4.5:1 over a white and a black desktop in
  all three themes.

## Affected areas
`views/searchView.ts`, `views/settingsView.ts`, `components/resultList.ts`, `services/commands.ts`,
`services/i18n.ts`, `services/config.ts` (theme variables), `styles/`, `commands/app_cmd.rs`.

## Constraints
- Refine the current Glass Console design (`DESIGN.md`), not a redesign.
- Themes, custom text colour, font and background image keep working.
- Small PRs, one concern each.

## Out of scope
- Settings save model (silent revert, language change saving everything).
- Preview pane layout, new shortcuts (quick-select, copy path, open folder).

## Open questions
None.
