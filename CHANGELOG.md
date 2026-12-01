# Changelog

All notable changes to this project are documented in this file. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses [Semantic Versioning](https://semver.org/).

## [0.1.0]

### Added

- `bifrost browsers` lists installed browsers with their profiles, and `--containers` adds Firefox containers
- Rules in `~/.config/bifrost/config.toml` pick the browser, profile and container for each link, managed with `bifrost config add`, `remove`, `default`, `show` and `match`
- `bifrost open <url>` opens a link with the target the config picks, or the one given by `--browser`, `--profile` and `--container`
- `Bifrost.app` receives clicked links once `bifrost register` makes it the default browser
