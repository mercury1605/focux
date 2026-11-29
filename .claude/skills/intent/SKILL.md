---
name: intent
description: Capture a feature idea, bug report or change request as intent/<date>-<slug>/intent.md. Use when the user describes something they want Focux to do, says "new feature", "idea", "write an intent", or before starting any non-trivial change that has no intent.md yet.
---

# Capture intent

1. Let the user describe the problem in their own words. Ask only what is missing, one question at a time:
   who is affected, what they cannot do today, what better looks like, what is out of scope.
2. Stop asking once problem, outcome and constraints are concrete. Do not design the solution here.
3. Create `intent/<YYYY-MM-DD>-<kebab-slug>/intent.md` using the template in `intent/README.md`.
   Status: draft. Author: the user's git `user.name`.
4. Show the file and ask the user to correct anything misunderstood.
5. Do not commit unless asked. When asked, commit only that file with `docs(intent): <title>`.

Next stage: spec.md (see `intent/README.md`).
