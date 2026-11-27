# NOTICE — provenance and licensing

**flownoter** is licensed under the **GNU Affero General Public License v3.0 or later** (see `LICENSE`).

## Origins

1. **ferrinode** — John's own app (`~/repos/ferrinode`, commit `01fdb1b` plus its uncommitted working tree
   as of 2026-11-17). Copied, not forked, as this repository's first commit (`7e51821`). ferrinode itself
   is kept unchanged and contains no third-party AGPL code.

2. **HelixNotes** — © ArkHost and contributors, AGPL-3.0-or-later.
   Source: https://gitlab.com/ArkHost/HelixNotes, commit `3de414e` (2026-11-16).
   Portions are copied or adapted into flownoter, which is why flownoter is AGPL-3.0-or-later.

## Files from HelixNotes

Each entry: flownoter path ← HelixNotes path, and whether it was copied or adapted. Adapted files also
carry a header comment naming the source file and commit. One git commit per import names its source.

| flownoter file | HelixNotes source (`3de414e`) | how |
|---|---|---|
| `src-tauri/src/vault/frontmatter.rs` | `src-tauri/src/vault/frontmatter.rs` | adapted (BoundedYaml kept; NoteMeta/tags/dates dropped; whole-YAML→JSON and byte-preserving merge added) |
| `src-tauri/src/vault/operations.rs` | `src-tauri/src/vault/operations.rs` | adapted (exclusive rename, atomic replace, link-rewrite engine copied; vault/notebook/note types dropped; root-scoped rename/move/mkdir/trash added) |
| `src-tauri/src/watcher.rs` | `src-tauri/src/vault/watcher.rs` | adapted (notify Recommended/Poll backends, hidden-path filtering and batching loop kept; search indexing, note enrichment, portal/flatpak watcher, vault validation dropped; debounce, ignore rules and `fs-changed` payload added) |
| `src-tauri/gen/android/app/src/main/java/com/joverse/flownoter/StoragePermissionPlugin.kt` | not HelixNotes: copied from John's DayLight (`src-tauri/gen/android/.../StoragePermissionPlugin.kt`), listed here with the other Android plumbing | copied (package renamed, header added) |
| `src-tauri/src/graph.rs` | `src-tauri/src/commands.rs` (`extract_wiki_links`, `scan_graph_data`) | adapted (inline wikilink scanner and walk/skip rules kept; `[[Image:..]]`/`[[!..]]`/empty ignored; title-matching graph replaced by id-based node edges, relative md-link resolution, stage-ledger edges, dangling flags; backlinks added; vault/rayon/GraphData types dropped) |

Android plumbing note: the HelixNotes clone was not on this machine (checked ~/repos, ~/repos/dz), so
"part 3" (vault picker, isMobile helpers) was not imported. The Android shell is a fresh `tauri android init`
plus the DayLight pieces named above and in the flake; no HelixNotes code went into it.

## Other influences (ideas only, no code copied)

- Noteriv (MIT, github.com/thejacedev/Noteriv): link-resolution rules and fixtures, graph model, bases
  query engine, related-notes scoring.
- apex-notes (MIT, github.com/boriemannetje/apex-notes): large-graph edge thinning, label culling.
- DayLight (`~/repos/DayLight/src/lib/base16-theme.ts`, John's): base16 → Skeleton theme generation.

## Rule

Code flows **into** flownoter only. Nothing from here is copied back into ferrinode.

## Bundled fonts

`static/fonts/`: IBM Plex Sans (variable, roman and italic), IBM Plex Serif (variable) and IBM Plex Mono,
unmodified, under the SIL Open Font License 1.1 (`static/fonts/OFL.txt`). Copyright © 2017 IBM Corp.,
Reserved Font Name "Plex".
