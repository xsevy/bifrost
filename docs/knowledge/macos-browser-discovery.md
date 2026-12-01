# macOS browser discovery

## Context

`MacosBrowserCatalog` lists browsers by asking LaunchServices for every http/https handler, opening each app's bundle and reading its Info.plist. The raw handler list is noisy, so the adapter filters it before it reaches core.

## Decision

- Handlers come from `LSCopyAllHandlersForURLScheme`, app paths from `LSCopyApplicationURLsForBundleIdentifier`. Both are deprecated; the user chose them on purpose over NSWorkspace, so `#[allow(deprecated)]` sits on those two functions only.
- Both LS calls return NULL for "no handlers" and for failure alike, so there is no catalog error variant: an empty list is the result either way.
- Any app that declares http/https in `CFBundleURLTypes` is a handler, including non-browsers like ChatGPT. An app counts as a browser only if one of its `CFBundleDocumentTypes` declares HTML: content type `public.html`, extension `html`/`htm` or MIME `text/html`. Safari, Zen and Tor Browser declare HTML only through extensions, so content types alone are not enough.
- Browser pickers such as Junction declare HTML like a browser, so the adapter also drops the bundle ids in `EXCLUDED_IDS`. The list stays in the macOS adapter, not in core: picker ids differ per platform, so each future platform adapter keeps its own list.
- LaunchServices keeps stale registrations, such as a copy in the Trash or on a mounted or ejected DMG under `/Volumes`. `application_bundle` walks all URLs of a bundle id and uses the first existing one outside the Trash and `/Volumes`.
- Names come from `CFBundleGetValueForInfoDictionaryKey`, which already returns the localized value when one exists, falling back to the `.app` file name.
- Turned down for now: logical cross-platform browser names (like `junction` mapped to a per-platform id). For exclusions alone this saves nothing, since every id is still written once per platform. Revisit when a config shared between platforms needs to name browsers.

## How to verify

- `cargo run -q -p bifrost-cli -- browsers` lists real browsers only, without ChatGPT or Junction.
- `grep -n "Returns NULL if no handlers" ~/.cargo/registry/src/*/objc2-core-services-0.3.2/src/generated/LaunchServices/LSInfo.rs`
- `grep -n "localized value" "$(xcrun --show-sdk-path)/System/Library/Frameworks/CoreFoundation.framework/Headers/CFBundle.h"`
- `plutil -extract CFBundleDocumentTypes json -o - /Applications/Safari.app/Contents/Info.plist | grep -c public.html` prints 0.
