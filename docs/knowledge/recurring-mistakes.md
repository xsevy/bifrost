# Recurring mistakes

## Personal name in project files

- Symptom: the agent filled the `LICENSE` copyright holder with the git user's full name without asking.
- Rule: project files carry no personal names; the copyright holder is `Bifrost contributors`.
- Check: `sed -n 3p LICENSE` shows `Copyright (c) 2026 Bifrost contributors`, and `git log -1 -p` adds no name taken from `git config user.name`.
