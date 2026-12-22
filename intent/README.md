# intent/

Home for the artifact chain of every non-trivial change. One folder per change:

```
intent/2026-11-30-file-search-ranking/
  intent.md   # Plan:   what is wanted, why, constraints   (write with the `intent` skill)
  spec.md     # Design: requirements + design, flagged concerns
  plan.md     # Build:  files that change, order of work, risks, proof (from plan mode)
```

Each file is committed before the next stage starts; the commit history is the audit trail.
Small fixes (typos, one-line bugs) skip this and go straight to a PR.

## intent.md template

```markdown
# Intent: <short title>
Author: <name>. Status: draft | accepted | rejected.

## Problem
What the user cannot do today, and who is affected.

## Proposed outcome
What better looks like, in observable terms.

## Affected areas
Views, services, Rust system modules, config.

## Constraints
Platform (Windows), performance, privacy, keyboard-first UX.

## Out of scope

## Open questions
```

## spec.md prompt

> Read intent/<folder>/intent.md and produce a requirements and design spec for integrating it
> into this codebase. Follow AGENTS.md conventions. Write it as spec.md in the same folder.
> List areas of concern clearly, especially conflicting constraints.

## plan.md

Start Claude Code in plan mode, point it at `intent.md` + `spec.md`, ask for files that change,
order of work, risks and proof (which checks pass). Save the approved plan as `plan.md`.
If implementation departs from the plan, update `plan.md` in the same commit.
