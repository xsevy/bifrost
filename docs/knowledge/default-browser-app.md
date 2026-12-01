# Default browser app

## Context

Bifrost becomes the default browser as `Bifrost.app` (`crates/app`), assembled by `scripts/assemble_app.sh` for both `scripts/bundle_app.sh` (local install) and the release package, which receives clicked links through the GetURL Apple Event and opens each with `OpenUrl`. `bifrost register` runs `RegisterAsDefault` from core to make it the http/https handler.

## Decision

- Bundle id `dev.bifrost.Bifrost`, kept in `crates/app/Info.plist` and `OWN_BUNDLE_ID` in `crates/adapters/src/macos/mod.rs`; the browser catalog excludes it.
- `register` saves the handler that was default before as `[system] browser`: the https handler first, then http, only one the browser catalog knows, never bifrost itself, and never over a value already there, by the user's choice. A picker like Junction or a non-browser is skipped, since the fallback could not open it.
- `LSSetDefaultHandlerForURLScheme` sets http and https; macOS asks the user to confirm. It fails with -10814 until LaunchServices knows the bundle, so the script runs `lsregister -f`.
- The GetURL handler is set on `NSAppleEventManager` before `NSApplication::run`, as `LSUIElement` keeps the app out of the Dock and it stays running between links.
- A link the app cannot open goes to `~/Library/Logs/bifrost/app.log` and a notification through `osascript display notification`, with the message passed as an argument, not spliced into the script. Turned down: falling back to a hard-coded browser.
- `public.html` stays a `Viewer` document type with rank `Alternate`: with role `None` LaunchServices drops the `web-browser` flag and the `public.html` claim. No open-documents handler: `NSApplication` installs its own `odoc` handler at launch, so it would need an app delegate.
- With two binaries in the workspace `cargo run` needs `-p bifrost-cli`.
- The icon source is `crates/app/assets/icon.svg`; `AppIcon.icns` next to it is committed, not built, because rendering the SVG needs a browser engine: ImageMagick's renderer drops the gradient opacity, masks and filters. Rebuild it by hand: render the SVG at 1024x1024 with headless Chrome (`--default-background-color=00000000` for transparency), scale it with `sips -z` to 16, 32, 128, 256 and 512 plus their @2x into `AppIcon.iconset`, then `iconutil -c icns`.

## Gotcha

- A changed icon may keep showing the old one from the macOS icon cache; `killall Dock` refreshes it.
- A bundle under `/tmp` is registered with `launch-disabled in-temp-dir`, so `open -b dev.bifrost.Bifrost` cannot find it; test with `open -a <path>` or install to `~/Applications`.

## How to verify

- `cargo test -q -p bifrost-core register_as_default`
- `scripts/bundle_app.sh` then `lsregister -dump | grep -A40 'Bifrost.app'` shows `more flags: web-browser` and `claimed schemes: http:, https:`
- `grep -n CFBundleIconFile crates/app/Info.plist` names `AppIcon`, and `ls crates/app/assets` shows `AppIcon.icns` next to `icon.svg`
- `grep -n "OWN_BUNDLE_ID\|dev.bifrost.Bifrost" crates/adapters/src/macos/mod.rs crates/app/Info.plist`
