# Containers

## Context

`bifrost browsers --containers` lists each profile's containers under it and implies `--profiles`. Only Firefox-based browsers have them: `containers.json` in the profile directory, the one in `FIREFOX_DIRS` joined with `Profile.id`, or `Profile.id` itself when it is absolute.

## Decision

- A container is an identity from `identities` with `public: true`; the non-public ones are Firefox internals like the thumbnail and webext storage contexts. `Container.id` is its `userContextId`; the launcher passes it on as `firefox-container-<id>`, see [opening-links](opening-links.md).
- The name is `name`, or for the default containers the `l10nId` (older files `l10nID`) mapped to an English label in `DEFAULT_NAMES`; an unknown l10n id is shown as is.
- `ListBrowserProfiles::execute(with_containers)` walks browser, profile and containers in core so a future UI reuses it; the CLI only picks the use case by flag and prints.
- `IsRelative` is not resolved: the container path is `Profile.id` joined onto the browser directory, which keeps an absolute id as is.
- A missing `containers.json` means no containers, also for a stale `profiles.ini` entry whose profile directory is gone, by the user's choice; it is not worth a warning. Any other read or parse error is `Error::Unreadable` on that profile entry and a stderr warning, like profile errors, so one broken file does not hide the rest. Firefox channels sharing one `profiles.ini` repeat that warning once per channel, the accepted cost of sharing it.
- Help text and the package description stay browser-generic ("profile or container"), never naming Zen or Firefox, since the set of browsers with containers is an adapter detail.

## How to verify

- `cargo run -q -p bifrost-cli -- browsers --containers` lists numbered containers under Zen or Firefox profiles.
- `cargo test -q -p bifrost-adapters containers`
- `grep -n "with_containers" crates/core/src/usecase/list_browser_profiles.rs`
