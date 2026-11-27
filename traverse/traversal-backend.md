---
id: traversal-backend
kind: boundary
authority:
  - filesystem
mutates: []
observes:
  - filesystem-folder
persists_to: []
depends_on:
  - tauri-command-boundary
staleness_risks:
  - stale-folder-listing
  - skipped-unreadable-entry
entrypoints:
  - src/lib/traversal.ts
  - src-tauri/src/lib.rs
---

# Traversal Backend

## Purpose
Provides schema-blind, one-level folder listing for the Walker and future graph browsing surfaces. It returns folders, markdown files, other files, parent path, and child-presence flags.

## Draft Status
Draft but functional for A1/A3 and A2. It returns one visible folder level and a child-presence flag for folders; it does not perform parser decoration or root persistence.

## Scope of Touch
Safe to edit when changing:
- immediate folder listing shape
- child-presence detection
- frontend invoke payloads

Risky to edit when changing:
- watcher invalidation semantics
- parser decoration
- file mutation workflows
- graph dense-folder ordering

## Authority Notes
The filesystem is authoritative. Frontend listings are derived and may become stale until a future watcher refresh path lands.

## Links
- [Walker Picker](walker-picker.md)
- [Navigation State](navigation-state.md)
- [Graph View](graph-view.md)
