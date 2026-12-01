# Bifrost

Bifrost becomes your default browser and sends each link to the right browser, profile or Firefox container, based on rules you write once.

- Work links in your work Chrome profile, everything else in your personal Firefox
- Each client's tools in its own Firefox container
- Video calls in the one browser where your camera and microphone already work

macOS only for now, Linux is planned. Tested so far with [Helium](https://helium.computer) and [Zen](https://zen-browser.app); other Chromium- and Firefox-based browsers should work the same way.

## Install

<!-- rumdl-disable-next-line MD057 -->
1. Download `bifrost-<version>-macos-universal.zip` from the [latest release](../../releases/latest) and unpack it.
2. Move `Bifrost.app` to `~/Applications` and `bifrost` to a directory on your `PATH`.
3. The app is signed ad hoc, not notarized, so clear the quarantine flag, launch it once so macOS registers it, then make it the default browser:

```sh
xattr -dr com.apple.quarantine ~/Applications/Bifrost.app /path/to/bifrost
open ~/Applications/Bifrost.app
bifrost register
```

`register` remembers the browser you used before and keeps opening links no rule matches there.

## Quick start

```sh
bifrost browsers --containers
bifrost config add 'github.com/acme/*' com.google.Chrome --profile 'Profile 1'
bifrost config match https://github.com/acme/api
```

`browsers` prints the browser ids, profiles and containers to use in rules, `config add` adds a rule and `config match` shows which rule a link hits. `bifrost --help` lists the rest.

## Config

Rules live in `~/.config/bifrost/config.toml`. Edit the file by hand or with `bifrost config`, which keeps your comments.

```toml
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

The first matching rule wins, then `[default]`, then the browser you had before `register`. Pattern syntax, profiles and containers are in [docs/config.md](docs/config.md).

## Limitations

- Firefox-based browsers cannot open a link in a container from the command line, so containers need the [Open external links in a container](https://addons.mozilla.org/firefox/addon/open-url-in-container/) extension enabled in that profile; without it the link is not opened rather than opened outside the container.
- The app is not notarized, hence the `xattr` step above.

## Support

If Bifrost saves you some clicks, you can sponsor its development with the Sponsor button at the top of this repository.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for setup and releases, [CHANGELOG.md](CHANGELOG.md) for what changed, and [SECURITY.md](SECURITY.md) to report a vulnerability. Licensed under [MIT](LICENSE).
