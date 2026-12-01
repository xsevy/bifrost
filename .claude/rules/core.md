---
paths:
  - "crates/core/**"
---

# core

- Depends on no other bifrost crate and does no I/O: no filesystem, process, network, env or clap; `crates/core/clippy.toml` bans the std I/O calls, extend it when a new one shows up
- `domain/` holds plain types; `ports.rs` holds the traits adapters implement
- One use case per file in `usecase/`: a struct built with `new(ports...)`, generic over its ports, with one `execute` returning `Result<_, Error>`
- Each use case is tested in its own file against fake ports
