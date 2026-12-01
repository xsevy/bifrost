# Release

## Context

Pushing a `vx.y.z` tag runs `.github/workflows/release.yml`, which builds the platform packages and publishes a GitHub release. Only macOS is packaged for now; the steps for a maintainer are in `CONTRIBUTING.md`.

## Decision

- Three jobs: `verify` checks once that the tag is on `master` (`git merge-base --is-ancestor`, so its checkout has `fetch-depth: 0`), equals `v` plus the version and has a changelog section; `package` builds per platform; `publish` alone gets `contents: write` and runs `gh release create --verify-tag` with that section as notes, not `--generate-notes`.
- `package` is a matrix of `include` entries with `platform`, `os` and `script`, so Linux is one more entry with its own `scripts/package_linux.sh`; each script takes the output directory and writes its archive plus a `.sha256` file there, and `publish` merges all artifacts.
- `scripts/version.sh` is the single source of the version, the `version` under `[workspace.package]` in the root `Cargo.toml`; `scripts/release_notes.sh <version>` prints the `CHANGELOG.md` section whose heading starts with `## [<version>]`, so a Keep a Changelog date after it still matches, and fails when it is missing or empty.
- macOS ships one universal zip, `bifrost-<version>-macos-universal.zip` with `Bifrost.app` and the `bifrost` CLI: one `cargo build` with both `--target`s, `lipo -create`, the bundle from `scripts/assemble_app.sh` (shared with `bundle_app.sh`), `ditto -c -k --keepParent`. Turned down: a zip per architecture.
- Signed ad hoc only, by the user's choice for now: no Developer ID or notarization, so users clear `com.apple.quarantine` with `xattr` as the README says.
- The macOS targets are added by `rustup target add` in the script, not in `rust-toolchain.toml`, which would make every checkout download them; `rustup toolchain install` runs first because a fresh runner may not have the pinned toolchain yet.

## Gotcha

- A bundle that was only moved into `~/Applications` is not known to LaunchServices, so `bifrost register` fails with -10814 until the app has been launched once; the README install steps run `open` before `register`.

## Still open

- Developer ID signing and notarization, which need an Apple developer account and signing secrets in the repo
- The Linux matrix entry

## How to verify

- `scripts/version.sh` prints the workspace version and `scripts/release_notes.sh "$(scripts/version.sh)"` prints its changelog section
- `scripts/package_macos.sh <dir>` leaves a zip whose `bifrost` and `Bifrost.app/Contents/MacOS/bifrost-app` show `x86_64 arm64` in `lipo -archs`, and `shasum -a 256 -c` passes on the `.sha256`
- `grep -n 'contents: write' .github/workflows/release.yml` shows it only in `publish`
