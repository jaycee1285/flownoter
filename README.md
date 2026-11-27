# flownoter

> **Provenance.** flownoter started as a plain copy of John's **ferrinode** (2026-11-17; ferrinode is kept
> unchanged as a separate, licensable checkpoint) and incorporates portions of **HelixNotes**
> (© ArkHost and contributors, https://gitlab.com/ArkHost/HelixNotes, AGPL-3.0-or-later, commit `3de414e`).
> flownoter is therefore licensed **AGPL-3.0-or-later** — see `LICENSE`. Exactly which files came from where:
> `NOTICE.md`. Plan and decisions: `~/repos/flownotes-scanner/HANDOFF-2026-11-17-seams-and-theme.md`.
>
> The text below is ferrinode's original README and describes the inherited baseline.

Schema-aware graph traversal for markdown trees.

ferrinode is a Rust-backed Tauri app that turns any folder of folders into a navigable graph: folders are nodes, markdown files are leaves. Point it at any tree — research clippings, repo documentation, project notes, the joverse flow tree, anything — and it gives you a graph view, drill-down navigation, basic markdown editing, file operations, and cross-tree send-to with backlinks.

When a folder happens to follow a known schema (joverse first; others later), a parser layers structured decoration on top — traffic lights, structured editors for specific files, write hooks. The core is useful before any parser applies.

## What ferrinode does

- Renders any folder tree as a graph with deterministic, tree-derived layout
- Drills down through nodes; distinguishes drillable folders from terminal ones
- Opens markdown files in a viewer and basic editor
- Performs file operations on disk: copy, move, rename, mkdir, delete
- Sends content (whole files or selected fragments) across registered roots with stamped backlink metadata
- Watches for file changes (Syncthing-driven) and refreshes affected subtrees
- Adapts to mobile and desktop viewports — both are first-class targets

## What ferrinode does not do

- No inferred state. Every signal shown is declared on disk somewhere.
- No nudges, notifications, or recommendations.
- No ambient computation against git, tests, or anything outside its registered roots.
- No writes the operator did not initiate.

## Schema layer

Schema parsers detect specific data layouts (e.g., joverse `status.yaml`) and add per-folder decoration (lights, badges) and per-file decoration (structured editors instead of raw markdown). Without a matching parser, the core experience above is the whole product.

The first parser is the **joverse parser**, which renders a two-light operational locality graph used for life-process tracking. See [`joverse-layer-5-18.md`](joverse-layer-5-18.md) for that contract.

## Why this exists

ferrinode is the visual surface for a distributed markdown/YAML knowledge layer — joverse flows, flownotes research, repo documentation. The bet is that a graph-traversal view with minimal editing affordances and cross-tree send-to does more for daily cognitive load than any heavier tool would. Parsers extend it for specific data shapes without compromising the schema-blind base.

## Files in this contract

- `README.md` — this file; goal state and scope
- `IMPLEMENTATION.md` — architecture, shared state, parser API, interaction contract
- `joverse-layer-5-18.md` — joverse parser's data contract
- `TASKBOARD.md` — implementation work items, derived from README + IMPLEMENTATION
- `CLAUDE.md` — repo stack, build commands, design system pointers

## Phone APK

`scripts/android-apk.sh [name]` builds the arm64 APK, zipaligns and signs it with `~/.android/flownoter.keystore`, and copies it to `~/syncthing/<name>.apk` (default `flownoter-<MM-DD>.apk`). It does not install; use `adb install -r`.
