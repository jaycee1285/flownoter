---
id: authority-index
kind: index
authority: []
mutates: []
observes:
  - navigation-state
  - walker-picker
  - smoke-shell
  - graph-view
  - traversal-backend
  - runtime-flake
  - human-smoke-contract
persists_to: []
depends_on:
  - navigation-state
  - walker-picker
  - smoke-shell
  - graph-view
  - traversal-backend
  - runtime-flake
  - human-smoke-contract
staleness_risks: []
entrypoints:
  - traverse/navigation-state.md
  - traverse/walker-picker.md
  - traverse/smoke-shell.md
  - traverse/graph-view.md
  - traverse/traversal-backend.md
  - traverse/runtime-flake.md
  - traverse/human-smoke-contract.md
---

# Authority Index

## Purpose
Groups ferrinode nodes by source of truth so later agents start from authority, not file order.

## Authority Groups

### Main app navigation
**Authority**: [Navigation State](navigation-state.md)
Owns current root, current node, current listing, and active item for the main graph shell.

### Picker-local interaction state
**Authority**: [Walker Picker](walker-picker.md)
Owns path input text, active row, collapsed groups, and focus for one picker instance.

### Graph rendering state
**Authority**: [Graph View](graph-view.md)
Owns Cytoscape instance lifecycle, visible child-node cap, graph fit, and `+N more` popover open/position state. It is derived from navigation state and is not authoritative for current location.

### Filesystem folder truth
**Authority**: [Traversal Backend](traversal-backend.md)
The filesystem is authoritative; frontend folder listings are derived.

### Smoke gate truth
**Authority**: [Human Smoke Contract](human-smoke-contract.md)
`TASKBOARD.md` owns gate status; `Human-Smoke-*.md` records the run target/observations.

### Runtime library truth
**Authority**: [Runtime Flake](runtime-flake.md)
Shared runtime library categories come from `github:jaycee1285/config`.

## Draft Notes
The A1/A2 UI surfaces are draft. Treat [Smoke Shell](smoke-shell.md) as a demonstrator, not the final app shell.

## Links
- [Feature Index](feature-index.md)
- [Mutation Index](mutation-index.md)
