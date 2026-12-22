# Intent: Say when files are still being scanned
Author: ThuyNguyen. Status: accepted.

## Problem
The first `@f` or `@d` search starts a background scan and answers at once from a small starter list.
While the scan runs, a file that exists can be missing from that list, and Focux then says
"No results found". The list also does not update when the scan ends: the user has to type again.
Full scans (`!`) take longest, so they are affected most. Found by code reading.

## Proposed outcome
- While a scan runs and nothing matches yet, Focux says it is still scanning.
- Matches appear by themselves once the scan has found them.
- "No results found", with the phone, only appears when no scan is running.

## Affected areas
`system/index.rs`, `system/files.rs`, `system/folders.rs`, `commands.ts`, `searchView.ts`, `resultList.ts`, `i18n.ts`.

## Constraints
- Search still answers at once and never waits for a scan.
- English and Vietnamese.

## Out of scope
- Growing a list that already has matches: it would move the selection while the user works with it.
- Progress figures.
