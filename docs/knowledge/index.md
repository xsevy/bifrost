# Project knowledge

- [recurring-mistakes](recurring-mistakes.md) - agent mistakes the user had to point out, each with its symptom and the check that catches it
- [prek-hooks](prek-hooks.md) - shell hooks are pinned upstream (shellcheck-py, not the Docker-based koalaman one), cargo hooks, the 300-line max-lines and no-personal-name (no names in project files) stay local; zizmor is an upstream hook, gitleaks only in CI
- [ci-workflows](ci-workflows.md) - one GitHub workflow per file type gated by `pull_request.paths`, tools run natively at the `prek.toml` versions, prek only for builtin checks and `max-lines`, clippy and tests on ubuntu and macos, not required checks because skipped ones stay pending; cargo-deny, gitleaks and zizmor in CI, actions pinned by SHA and release binaries by sha256, no schedule since Dependabot alerts cover new advisories
- [macos-browser-discovery](macos-browser-discovery.md) - browsers are LaunchServices http/https handlers that declare HTML in CFBundleDocumentTypes, minus picker ids kept per platform in the adapter and stale Trash/DMG copies; deprecated LS API is deliberate
