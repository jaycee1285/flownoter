---
id: smoke-shell
kind: ui-surface
authority:
  - smoke-test-surface
mutates:
  - theme-local-storage
  - navigation-state
observes:
  - navigation-state
  - walker-picker-events
  - graph-view-events
persists_to:
  - localStorage:ferrinode-theme
depends_on:
  - walker-picker
  - graph-view
  - navigation-state
staleness_risks:
  - ghost-viewer-placeholder
  - right-panel-selection-echo
entrypoints:
  - src/routes/+page.svelte
  - src/lib/components/ShortcutHelp.svelte
  - src/lib/shortcuts.ts
---

# Smoke Shell

## Purpose
Temporary shell that makes Walker, navigation state, Cytoscape graph browsing, current-node panel, and ghost viewer visible for human smoke testing.

## Draft Status
Draft smoke UI. The center graph is now a real Cytoscape A2 surface; the right viewer/panel remain ghost surfaces to expose state handoff before A3/A4 detail and markdown surfaces land.

## Scope of Touch
Safe to edit when changing:
- A1/A2 smoke layout
- shortcut help visibility
- theme selector behavior
- local adaptation of Walker events into navigation actions
- local adaptation of GraphView events into navigation actions

Risky to edit when changing:
- reusable Walker semantics
- GraphView authority or Cytoscape lifecycle
- markdown viewer/editor contracts

## Authority Notes
This page is not authoritative for navigation truth. It consumes [Navigation State](navigation-state.md) and adapts [Walker Picker](walker-picker.md) and [Graph View](graph-view.md) callbacks into navigation actions.

## Links
- [Walker Picker](walker-picker.md)
- [Graph View](graph-view.md)
- [Navigation State](navigation-state.md)
- [Human Smoke Contract](human-smoke-contract.md)
