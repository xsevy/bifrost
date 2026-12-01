---
paths:
  - "crates/app/**"
  - "scripts/bundle_app.sh"
---

# app

- The `Bifrost.app` binary: receives links through `PlatformLinkReceiver` and opens each with the same `OpenUrl` as `bifrost open`, no decisions of its own
- It has no terminal, so warnings and errors are appended to `~/Library/Logs/bifrost/app.log` instead of stderr
- `Info.plist` keeps the bundle id in sync with `OWN_BUNDLE_ID` in `crates/adapters/src/macos/mod.rs`; `scripts/bundle_app.sh` fills in the version, signs ad hoc and registers the bundle with LaunchServices
