# Prek hooks

## Context

`prek.toml` runs prek's builtin file checks, pinned upstream hooks for shell and text, and local hooks only where no upstream one fits.

## Decision

- Shell hooks are upstream and pinned so everyone runs the same version without installing anything: `scop/pre-commit-shfmt` and `shellcheck-py/shellcheck-py`; `koalaman/shellcheck-precommit` was turned down because it runs through Docker.
- `cargo fmt` and `cargo clippy` stay local: `doublify/pre-commit-rust` was turned down because its hooks are only `language: system` calls of the same `cargo` commands, so it adds a remote repo for nothing, and its last commit is from September 2020.
- `max-lines` is local because no upstream hook limits the line count of a file; it covers every text file except `*.lock`.
- `no-personal-name` is local: project files carry no personal names (the `LICENSE` holder is `Bifrost contributors`), and `scripts/check_no_personal_name.sh` fails when a tracked file contains `git config user.name`; it replaced a recurring-mistakes entry after the agent wrote the user's name into `LICENSE`.

## How to verify

- `grep -n 'repo = ' prek.toml` lists `builtin`, the pinned upstream repos and `local`, with `no-personal-name`, `max-lines`, `cargo-fmt` and `cargo-clippy` among the local hooks
- `gh api repos/doublify/pre-commit-rust/contents/.pre-commit-hooks.yaml --jq .content | base64 -d` still shows only `language: system` cargo calls
