---
paths:
  - "crates/adapters/**"
---

# adapters

- Depends only on `bifrost-core` and implements its ports; no use case logic here
- Platform code lives in a module named after the platform, like `macos/`
