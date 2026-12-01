---
paths:
  - "crates/adapters/**"
---

# adapters

- Depends only on `bifrost-core` and implements its ports; no use case logic here
- Platform code lives in a private module named after the platform, like `macos/`, behind `cfg(target_os)`
- `lib.rs` picks the platform: each port has one `Platform*` re-export (`PlatformBrowserCatalog`), with an `unsupported` fallback returning `Error::UnsupportedPlatform`
