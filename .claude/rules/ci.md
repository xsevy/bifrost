---
paths:
  - ".github/workflows/**"
  - "prek.toml"
---

# ci

- Every tool pinned in `prek.toml` runs in CI at the same version, written in the workflow; bumping a `rev` in `prek.toml` bumps it in `.github/workflows/` in the same change
