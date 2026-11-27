---
id: runtime-flake
kind: build-boundary
authority:
  - jaycee1285-config-runtime-libs
mutates:
  - flake-lock
observes:
  - config-lib-runtime-libs
persists_to:
  - flake.lock
depends_on:
  - github:jaycee1285/config
staleness_risks:
  - pinned-config-rev
  - dirty-worktree-lock-diff
entrypoints:
  - flake.nix
  - flake.lock
---

# Runtime Flake

## Purpose
Wires ferrinode's Nix development environment to the shared `github:jaycee1285/config` runtime library sets, especially the Tauri/WebKitGTK libraries.

## Draft Status
Stable enough for current dev shell checks. Package/build derivation shape is still minimal; this node currently covers the dev-shell/runtime-lib boundary touched in this session.

## Scope of Touch
Safe to edit when changing:
- dev shell runtime libraries
- config input following
- local Tauri build extras

Risky to edit when changing:
- production packaging
- cross-platform/mobile build targets

## Authority Notes
`config.lib.runtimeLibs` is authoritative for shared runtime categories. ferrinode owns only app-specific extras and local dev shell composition.

## Links
- [Feature Index](feature-index.md)
- [Mutation Index](mutation-index.md)
