---
paths:
  - "crates/adapters/**"
---

# adapters

- Of the bifrost crates depends only on `bifrost-core` and implements its ports; no use case logic here
- Platform bindings are target-specific dependencies with default features off, enabling only the modules in use
- Platform code lives in a private module named after the platform, like `macos/`, behind `cfg(target_os)`
- `lib.rs` picks the platform: each platform-specific port has one `Platform*` re-export (`PlatformBrowserCatalog`), with an `unsupported` fallback returning `Error::UnsupportedPlatform`
- An adapter that works the same on every platform, like `config_file/` (`TomlConfigStore`), lives outside the platform modules and is re-exported under its own name, without a `Platform*` alias or `unsupported` fallback
