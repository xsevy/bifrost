# Browser profiles

## Context

`bifrost browsers --profiles` lists each browser with its profiles. Chromium browsers keep them in `Local State` under `profile.info_cache`, Firefox-based ones in `profiles.ini` sections `[Profile<N>]`. The macOS adapter maps a bundle id to its directory under `~/Library/Application Support` in `CHROMIUM_DIRS` and `FIREFOX_DIRS` in `macos/app_dirs.rs`; `Engine::of` picks the table and is shared by the profile and container catalogs and the launcher.

## Decision

- `Profile.id` is an opaque adapter token: the profile directory name for Chromium (`--profile-directory`), the `Path` value for Firefox, relative or absolute as written. `IsRelative` is not resolved; the launcher turns the id back into `--profile-directory` or a Firefox profile directory through `firefox_profile_dir`.
- Firefox release, Developer Edition and Nightly share `Firefox/profiles.ini`, so each of them lists all its profiles, and a broken shared file warns once per channel. The user chose this over scoping profiles per install through `[Install<hash>]`, whose hash of the install path is undocumented.
- Browsers missing from both tables, like Safari and Tor Browser (one profile by design), have no profiles.
- A missing profile file means no profiles. Any other read or parse error becomes `Error::Unreadable { what, path, reason }`, shared with containers; `ListBrowserProfiles` keeps the browser with no profiles and the error, and the CLI prints a warning on stderr and still exits 0, so one broken file does not hide the rest.
- The `profile_files` parsers do not depend on the platform but compile only on macOS: under `cfg(test)` on Linux their re-exports have no user and `clippy -D warnings` fails on `unused_imports`. Widen the `cfg` in `lib.rs` when a second platform adapter reads profiles.
- Turned down for now: a browser engine mapping shared between platforms, since only macOS exists, and typed serde deserialization of `Local State`, which adds a proc-macro dependency to save milliseconds.

## How to verify

- `cargo run -q -p bifrost-cli -- browsers --profiles` lists profiles under Chromium-based browsers and Zen.
- `grep -n "Unreadable" crates/core/src/error.rs crates/adapters/src/macos/profile_catalog.rs`
