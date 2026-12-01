# Prek hooks

## Context

`prek.toml` runs prek's builtin file checks, pinned upstream hooks for shell and text, and local hooks only where no upstream one fits.

## Decision

- Shell hooks are upstream and pinned so everyone runs the same version without installing anything: `scop/pre-commit-shfmt` and `shellcheck-py/shellcheck-py`; `koalaman/shellcheck-precommit` was turned down because it runs through Docker.
- `cargo fmt` and `cargo clippy` stay local: they must use the project's toolchain, and the upstream wrappers such as `doublify/pre-commit-rust` are abandoned.
- `max-lines` is local because no upstream hook limits the line count of a file; it covers every text file except `*.lock`.

## How to verify

- `prek run --all-files`
- `grep -n 'repo = ' prek.toml`
