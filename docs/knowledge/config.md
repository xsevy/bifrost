# Config

## Context

Link rules live in a TOML file read and written through the `ConfigStore` port; `TomlConfigStore` in `crates/adapters/src/config_file/` is the only adapter and is the same on every platform. `bifrost config` edits it with `AddRule`, `RemoveRule`, `SetDefault`, `ShowConfig` and `MatchUrl` from core.

## Decision

- Path is always `~/.config/bifrost/config.toml`, also on macOS instead of `~/Library/Application Support`, by the user's choice. `XDG_CONFIG_HOME` was dropped: Bifrost.app started by LaunchServices does not get the shell's environment, so honouring it would let the app and the CLI read different files.
- The first rule in file order whose pattern matches wins, then `[default]`, then `[system] browser`, then the OS handler. Most-specific-pattern-wins was turned down by the user: order is explicit, and `add --at N` inserts before rule N so a narrower pattern can go above `github.com/*`. Patterns are unique ignoring case, also in a hand-edited file, so `remove` can take one.
- A pattern is a glob on `host/path`, lowercased together with the link, after turning `\` into `/` as browsers do and dropping scheme, userinfo, query and fragment; `*` matches anything including `/`; a pattern without `/` means `pattern/*`, the whole host. A pattern whose host has no port matches any port, one with a port (`localhost:3000/*`) only that port; a port is digits after the last `:` of the host, so `[::1]` is not one. Patterns with `://`, `?`, `#` or whitespace are refused since they could never match.
- `[default]` is optional and only overrides the system browser. `[system]` holds only `browser`, written by `bifrost register` or by hand, and a save adds it right after `[default]`. Profile and container are optional, a container needs a profile since container ids are per profile. Browser, profile and container are checked against the catalogs on `add` and `default`, not on load, so a hand edit naming an uninstalled browser still loads.
- Unknown keys are an error, so a typo like `profil` does not silently drop a field. Inline tables (`default = { ... }`, `rule = [{ ... }]`) load too, and a save rewrites them as normal tables.
- Saving re-reads the file into a `toml_edit::DocumentMut` and changes only what differs: a rule table is reused by its pattern, so its comments and inline comments move with it; an unparsable file is never overwritten, and a file changed since `load` gives `Error::ConfigChanged` instead of dropping the other edit. Writes go to a per-process tmp file next to the symlink's target with the target's permissions and are renamed over the target, so a dotfiles symlink stays a symlink.

## Gotcha

- toml_edit prints tables sorted by their stored `position`, so reused rule tables would come out in their old order; `update` gives every rule table the smallest old position, and the stable sort keeps array order.
- A comment above the first table belongs to that table's decor, so removing `[default]` or the first rule drops the file's header comment too. Accepted: moving it would also keep that table's own comment as an orphan.

## How to verify

- `cargo test -q -p bifrost-core usecase` and `cargo test -q -p bifrost-adapters config_file`, which cover symlinks, permissions and a file changed since load
- `HOME=$(mktemp -d) cargo run -q -p bifrost-cli -- config add 'github.com/*' com.apple.Safari` then `config match https://github.com/a` prints rule 1
- `grep -n "tables.sort_by_key" ~/.cargo/registry/src/*/toml_edit-0.25.21*/src/encode.rs` shows the position sort
