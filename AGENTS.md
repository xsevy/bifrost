# bifrost

- Layer rules live in `.claude/rules/`, each with the paths it covers in its `paths:` front matter; a new rule that applies only to some files goes there, not here
- Knowledge neither the code nor the rules record lives in `docs/knowledge/`, one note per topic listed in `index.md`, written only through the `learn` skill; a rule or note the code contradicts is corrected or removed in the same change
- Skills live in `.agents/skills/` and are created and edited there; `.claude/skills` is only a symlink to `../.agents/skills`, never the other way round
- Cargo workspace in `crates/`: `core` holds domain and use cases, `adapters` implements its ports, `cli` is the `bifrost` binary; a future UI is a new crate next to `cli`, calling the same use cases
