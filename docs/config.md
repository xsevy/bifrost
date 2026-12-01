# Config

Rules live in `~/.config/bifrost/config.toml`; `bifrost config path` prints it. Edit the file by hand or with `bifrost config`, which keeps your comments.

```toml
[system]
browser = "com.apple.Safari"

[default]
browser = "org.mozilla.firefox"

[[rule]]
pattern = "github.com/acme/*"
browser = "org.mozilla.firefox"
profile = "Profiles/abcd1234.default"
container = 2

[[rule]]
pattern = "github.com/*"
browser = "com.google.Chrome"
```

## Which rule wins

A link opens with:

1. the first `[[rule]]` whose pattern matches, in file order; `bifrost config add --at N` inserts a rule before rule N
2. otherwise `[default]`
3. otherwise the `[system]` browser, which `bifrost register` fills in with the browser that was default before

`bifrost config match <url>` shows which one a link hits.

## Patterns

A pattern is a `host/path` glob matched against the link without its scheme.

| Pattern | Matches |
| --- | --- |
| `github.com` | every link on that host, any path and port |
| `github.com/acme/*` | paths under `/acme/`, `*` matches anything including `/` |
| `localhost:3000/*` | only that port |

## Targets

- `browser` is a bundle id from `bifrost browsers`
- `profile` is optional, a profile id from `bifrost browsers`
- `container` is optional, a container id from `bifrost browsers --containers`, and needs a `profile`

A rule naming a browser, profile or container that no longer exists opens the link in the `[system]` browser with a warning. Unknown keys in the file are an error.
