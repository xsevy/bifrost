# Opening links

## Context

`bifrost open <url>` runs `OpenUrl` from core: the target comes from `--browser/--profile/--container` or from the config through `match_url::resolve`, shared with `MatchUrl`. `check_target` turns it into a `ResolvedTarget` and the `BrowserLauncher` port opens it; `MacosBrowserLauncher` in `macos/launcher.rs` runs `/usr/bin/open`.

## Decision

- Only `http` and `https` links are accepted (`Error::InvalidUrl`): `open` treats anything else as a file path, and a link starting with `-` would reach the browser as a switch after `--args`.
- A config target naming a browser, profile or container that is gone falls back to the system browser, by the user's choice; a bad target given as flags stays an error. The system browser is `[system] browser` from the config, checked against the catalog, else `BrowserLauncher::open_system`. `execute` returns every skipped target as `Ok(warnings)`, printed as one stderr line each.
- `open_system` runs `open <url>`, but refuses with `Error::LaunchFailed` when the OS handler for the scheme is bifrost itself (`OWN_BUNDLE_ID`), since that would loop.
- `ResolvedTarget.profile` is `Option<(Profile, Option<Container>)>`, so a container without a profile cannot reach a launcher.
- Without a profile the launcher runs `open -b <id> <url>`. With one it adds `-n` and `--args`, because `open` drops `--args` when the app is already running: Chromium gets `--profile-directory=<id>`, Firefox-based browsers `--profile <dir>`. Tested by hand on Zen: with the same profile already running, the new process hands the link to it instead of showing "already running".
- Firefox has no command-line switch for containers. The link goes as `ext+container:id=firefox-container-<id>&url=<percent-encoded url>` to the "Open external links in a container" extension (`CONTAINER_EXTENSION_ID`). It is chosen by `id`, which the extension looks up first with `contextualIdentities.get`; `name` was turned down because default containers carry an English label from `DEFAULT_NAMES` and an unknown name makes the extension create a new container.
- Before launching a container the launcher checks that the extension is active in the profile's `extensions.json`, and fails with `Error::LaunchFailed` instead of opening the link outside the container. The user chose to check at `open`, not at `config add`.

## Still open

- The container link has not been opened end to end. The extension's `parser.js` runs `decodeURIComponent` on the whole link and then `URLSearchParams`; links without its HMAC `signature` go through a confirmation prompt in `opener.js`.

## How to verify

- `cargo test -q -p bifrost-core open_url` and `cargo test -q -p bifrost-adapters launcher`
- `cargo run -q -p bifrost-cli -- open https://a.com --browser <firefox-based id> --profile <profile without the extension> --container <n>` fails naming the extension
- `grep -n "CONTAINER_EXTENSION_ID\|ext+container" crates/adapters/src/macos/launcher.rs`
