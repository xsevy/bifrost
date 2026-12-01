# Contributing

## Setup

- Install [rustup](https://rustup.rs); the toolchain pinned in `rust-toolchain.toml` installs on the first `cargo` command
- Install [prek](https://github.com/j178/prek) and run `prek install` to get the git hooks that CI also runs

## Develop

- `cargo test` runs the tests and `cargo clippy --all-targets -- -D warnings` the lints
- `cargo run -p bifrost-cli -- <command>` runs the CLI
- `scripts/bundle_app.sh` builds `Bifrost.app` into `~/Applications` and registers it with LaunchServices

## Pull requests

- One change per pull request, with tests for new behavior
- Note user-facing changes in `CHANGELOG.md`

## Release

1. Set the new `version` in the root `Cargo.toml` and run `cargo check` to update `Cargo.lock`
2. Add a `## [x.y.z]` section for it to `CHANGELOG.md`
3. Merge, then tag the merge commit `vx.y.z` and push the tag

The `release` workflow checks that the tag matches the version and the changelog, builds the packages, and publishes a GitHub release with that changelog section as its notes.
