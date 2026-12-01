# Opening links

## Context

`bifrost open <url>` runs `OpenUrl` from core: the target comes from `--browser/--profile/--container` or from the config through `match_url::resolve`, shared with `MatchUrl`. `check_target` turns it into a `ResolvedTarget` and the `BrowserLauncher` port opens it; `MacosBrowserLauncher` in `macos/launcher.rs` runs `/usr/bin/open`.

## Decision

- Only `http` and `https` links are accepted (`Error::InvalidUrl`): `open` treats anything else as a file path, and a link starting with `-` would reach the browser as a switch after `--args`.
- A config target naming a browser, profile or container that is gone opens the link in the system default browser, and `execute` returns the error as `Ok(Some(error))` for a stderr warning, by the user's choice; a bad target given as flags stays an error.
- `ResolvedTarget.profile` is `Option<(Profile, Option<Container>)>`, so a container without a profile cannot reach a launcher.
- Without a profile the launcher runs `open -b <id> <url>`. With one it adds `-n` and `--args`, because `open` drops `--args` when the app is already running: Chromium gets `--profile-directory=<id>`, Firefox-based browsers `--profile <dir>`.
- Firefox has no command-line switch for containers. The link goes as `ext+container:id=firefox-container-<id>&url=<percent-encoded url>` to the "Open external links in a container" extension (`CONTAINER_EXTENSION_ID`). It is chosen by `id`, which the extension looks up first with `contextualIdentities.get`; `name` was turned down because default containers carry an English label from `DEFAULT_NAMES` and an unknown name makes the extension create a new container.
- Before launching a container the launcher checks that the extension is active in the profile's `extensions.json`, and fails with `Error::LaunchFailed` instead of opening the link outside the container. The user chose to check at `open`, not at `config add`.

## Still open

- `open -n` against a Firefox-based browser already running the same profile is not tested yet: it should hand the link to the running instance and not show "already running".
- The container link has not been opened end to end. The extension's `parser.js` runs `decodeURIComponent` on the whole link and then `URLSearchParams`; links without its HMAC `signature` go through a confirmation prompt in `opener.js`.
- `open_system` runs `open <url>`, which loops once bifrost is itself the default browser; the registration work has to open the system handler while skipping bifrost's own bundle id.

## How to verify

- `cargo test -q -p bifrost-core open_url` and `cargo test -q -p bifrost-adapters launcher`
- `cargo run -q -- open https://a.com --browser <firefox-based id> --profile <profile without the extension> --container <n>` fails naming the extension
- `grep -n "CONTAINER_EXTENSION_ID\|ext+container" crates/adapters/src/macos/launcher.rs`
