---
paths:
  - "crates/cli/**"
---

# cli

- Only parses arguments, wires adapters into use cases and prints results; any decision belongs in a `bifrost-core` use case so a future UI crate reuses it
- One subcommand per file in `commands/`, each exposing `run`
- Uses only the `Platform*` re-exports of `bifrost-adapters`, never a platform module or `cfg(target_os)`
- Help text goes in `#[command(about = ...)]`, not doc comments
- Help text stays browser-generic, never naming a specific browser or engine
