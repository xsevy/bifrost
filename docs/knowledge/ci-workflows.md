# CI workflows

## Context

`.github/workflows/` runs the `prek.toml` tools on every pull request, one workflow per file type, so a change only triggers the checks for the files it touches.

## Decision

- One workflow per file type with `on.pull_request.paths` (`rust.yml`, `shell.yml`, `markdown.yml`, `actions.yml`, `deny.yml`), and `text.yml` and `secrets.yml` without paths for checks on every file; `release.yml` runs on tags instead, see `release.md`; a single workflow with a `dorny/paths-filter` changes job was turned down as an extra job for what `paths` already does.
- Several tools for one file type run as a matrix in that workflow.
- Tools run natively (`cargo`, `uvx` of the PyPI package, the `shfmt` release binary), not through `prek run`; prek runs only its builtin checks and the local `max-lines` hook, which have no standalone tool, and copying the `max-lines` awk into CI broke on BSD `grep -Z` and the `.claude/skills` symlink.
- `rust.yml` runs `clippy` and `test` on ubuntu and macos, because `crates/adapters` compiles its LaunchServices code only on macOS.
- `no-personal-name` is not in CI: the runner has no `git config user.name`, so the script always passes.
- A workflow skipped by `paths` leaves a required status check pending, so these checks must not be required in branch protection as they are.
- Security checks: `cargo-deny` in `deny.yml`, gated on `Cargo.toml`, `Cargo.lock` and `deny.toml` because its result depends on nothing else, with `RUSTUP_TOOLCHAIN: stable` so it does not install the pinned toolchain just for `cargo metadata`; `gitleaks` in `secrets.yml` on pull requests and pushes to `master`, over the commits since the base or the previous push, with `fetch-depth: 0` since a push has no commit count; `zizmor` in `actions.yml` with `GH_TOKEN`, so the online audits check that each pinned SHA is upstream and matches its version comment; `cargo-audit` was turned down as a subset of `cargo-deny` advisories, `trufflehog` as a second secret scanner, `cargo-vet` and `cargo-geiger` as too much manual audit for this project.
- The workspace sets `publish = false`, because `cargo-deny` treats `.workspace = true` path dependencies as wildcards unless the crate is unpublished, and these crates are an app, not crates.io libraries.
- No `schedule` trigger for `cargo-deny`: an advisory published without a `Cargo.lock` change is reported by Dependabot security alerts, enabled in the repo settings, not by a file in the repo.
- Every `uses:` is pinned to a commit SHA with the version as a trailing comment, each workflow sets `permissions: contents: read` and checkout sets `persist-credentials: false`, so `zizmor` reports nothing; `uses:` takes no expressions and a local action cannot wrap `actions/checkout`, so a repeated step is a YAML anchor within one file (`&checkout` in `rust.yml`), and `.github/dependabot.yml` bumps the SHAs and their version comments weekly in one grouped pull request, after a 7-day cooldown. Release binaries downloaded with `curl` are checked with `sha256sum -c` against a hash written next to the version. `astral-sh/setup-uv` publishes no moving major tag, so `@v10` failed to resolve.

## How to verify

- `grep -rLn 'paths:' .github/workflows/` lists only `release.yml`, `text.yml` and `secrets.yml`
- `grep -rhoE '(@|==|/v)[0-9][0-9.]+' .github/workflows/` matches the `rev` values in `prek.toml`
- `GH_TOKEN=$(gh auth token) uvx zizmor@1.33.1 .github/dependabot.yml .github/workflows` reports no findings
- `grep -c 'sha256sum -c' .github/workflows/*.yml` counts one per `curl` download
- `cargo deny --locked check` passes
- `gh api repos/{owner}/{repo}/vulnerability-alerts -i` returns `204` while Dependabot alerts are on
