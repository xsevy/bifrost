---
name: learn
description: Write what the work taught into the project knowledge in docs/knowledge/ - a new note or an extended one, the index updated, stale notes and AGENTS.md rules corrected or removed. Use after solving a non-obvious problem, settling a decision or rejecting an option, when the commit hook asks for it, or when the user says to remember something about the project.
---

# Learn

Project knowledge lives in `docs/knowledge/`: one note per topic and `index.md` with one line per note. Only the index is in the context at the start of a session, so its line must say the point on its own.

## 1. Decide where it goes

Read `AGENTS.md` and `docs/knowledge/index.md`.

- A rule for how code is written in this project (a convention, a pattern, a limit) goes to `AGENTS.md` when it applies to most changes, otherwise to the `.claude/rules/` file whose `paths:` cover the files it is about; never into a note.
- A preference of the user about how the agent works with them (language, answer length, commits) goes nowhere here: tell the user it belongs in their own `~/.claude/CLAUDE.md`.
- Anything the code, `AGENTS.md`, `README.md` or the git history already says is not written again.
- Everything else goes to a note: a decision with its reason, an option turned down (so nobody proposes it again), pending work, a gotcha with its symptoms.

If a note on the same topic exists, extend it instead of adding a new one.

A mistake of the agent that the user had to point out goes to `recurring-mistakes.md` with its symptom and the check that catches it, and its index line names it. When a tool can catch it (a test, a linter, a type checker, a commit hook), add that check instead and remove the entry.

## 2. Check before writing

Verify every fact in the note against the current code, the installed library sources (the project's virtualenv, `node_modules` or vendor directory) or the service's documentation. Nothing goes in from memory.

## 3. Write the note

`docs/knowledge/<kebab-case-topic>.md`, in English:

```markdown
# <Topic>

## Context
<what this is about, in two or three sentences>

## Decision (or ## Gotcha for a trap)
<what, why, and what was turned down and why; or the symptom and its cause>

## Still open
<what is not done yet; leave the section out when nothing is>

## How to verify
<a file, a grep or a command that shows whether the note still holds, with library versions where they matter>
```

Never write secrets, keys, tokens, passwords, email addresses, phone numbers, ids, raw tracebacks, fixture payloads or any real data into a note: it is plain text in git.

## 4. Update the index

One line per note in `index.md`, `- [<name>](<name>.md) - <one concrete sentence with the key point>`. A changed note gets its line rewritten.

## 5. Clean up

Run the "How to verify" of every note the work touched or relied on. A rule or a note the code contradicts, that the change made untrue or that is done (an item under "Still open") is corrected or removed now; a note with nothing true left is deleted with its line in `index.md`.

Then show the user the diff of `docs/knowledge/`, `AGENTS.md` and `.claude/rules/`.
