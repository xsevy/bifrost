# CI workflows

## Context

`.github/workflows/` runs the `prek.toml` tools on every pull request, one workflow per file type, so a change only triggers the checks for the files it touches.

## Decision

- One workflow per file type with `on.pull_request.paths` (`rust.yml`, `shell.yml`, `markdown.yml`), and `text.yml` without paths for checks on every file; a single workflow with a `dorny/paths-filter` changes job was turned down as an extra job for what `paths` already does.
- Several tools for one file type run as a matrix in that workflow.
- Tools run natively (`cargo`, `uvx` of the PyPI package, the `shfmt` release binary), not through `prek run`; prek runs only its builtin checks and the local `max-lines` hook, which have no standalone tool, and copying the `max-lines` awk into CI broke on BSD `grep -Z` and the `.claude/skills` symlink.
- `rust.yml` runs `clippy` and `test` on ubuntu and macos, because `crates/adapters` compiles its LaunchServices code only on macOS.
- `no-personal-name` is not in CI: the runner has no `git config user.name`, so the script always passes.
- A workflow skipped by `paths` leaves a required status check pending, so these checks must not be required in branch protection as they are.

## How to verify

- `grep -rln 'paths:' .github/workflows/` lists every workflow but `text.yml`
- `grep -rhoE '(@|==|/v)[0-9][0-9.]+' .github/workflows/` matches the `rev` values in `prek.toml`
