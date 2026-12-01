---
paths:
  - "crates/app/**"
  - "scripts/assemble_app.sh"
  - "scripts/bundle_app.sh"
  - "scripts/package_macos.sh"
---

# app

- The `Bifrost.app` binary: receives links through `PlatformLinkReceiver` and opens each with the same `OpenUrl` as `bifrost open`, no decisions of its own
- It has no terminal, so warnings and errors are appended to `~/Library/Logs/bifrost/app.log` instead of stderr, and a link that fails to open also shows a notification through `PlatformNotifier`
- The `public.html` document type in `Info.plist` stays a `Viewer` with rank `Alternate` only so LaunchServices flags the bundle as a web browser; with role `None` it drops the flag. The app handles no open-documents event, so HTML files opened with it are ignored
- `Info.plist` keeps the bundle id in sync with `OWN_BUNDLE_ID` in `crates/adapters/src/macos/mod.rs`; `scripts/assemble_app.sh` builds the bundle from a given binary: fills in the version, copies `crates/app/assets/AppIcon.icns` to `Contents/Resources` under the name `CFBundleIconFile` gives and signs ad hoc; `scripts/bundle_app.sh` calls it with a host build and registers the bundle with LaunchServices, `scripts/package_macos.sh` with a universal `lipo` build and zips it with the CLI for a release
