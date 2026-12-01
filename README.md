# Bifrost

A browser picker for macOS, with Linux support planned. Set Bifrost as your default browser and choose which browser, profile or container opens each link.

## Config

Rules live in `$XDG_CONFIG_HOME/bifrost/config.toml`, or `~/.config/bifrost/config.toml` when that is unset. The first rule whose pattern matches a link wins, then `[default]`, then the system default browser. A pattern is a `host/path` glob where `*` matches anything, a pattern without `/` covers the whole host, and one without a port matches any port. Profile and container are optional; `bifrost browsers --containers` prints the ids to use.

```toml
[default]
browser = "org.mozilla.firefox"

[[rules]]
pattern = "github.com/acme/*"
browser = "org.mozilla.firefox"
profile = "Profiles/abcd1234.default"
container = 2

[[rules]]
pattern = "github.com/*"
browser = "com.google.Chrome"
```

Edit the file by hand or with `bifrost config add`, `remove`, `default` and `show`, which keep your comments; `bifrost config match <url>` shows which rule opens a link.

## Open

`bifrost open <url>` opens the link with the target the config picks, or with `--browser`, `--profile` and `--container` given on the command line. A rule naming a browser, profile or container that no longer exists opens the link in the system default browser with a warning.

Firefox-based browsers cannot open a link in a container from the command line, so containers need the [Open external links in a container](https://addons.mozilla.org/firefox/addon/open-url-in-container/) extension enabled in that profile; without it `bifrost open` fails instead of opening the link outside the container.
