---
id: mutation-index
kind: index
authority: []
mutates: []
observes:
  - navigation-state
  - walker-picker
  - smoke-shell
  - graph-view
  - runtime-flake
  - human-smoke-contract
persists_to: []
depends_on:
  - navigation-state
  - walker-picker
  - smoke-shell
  - graph-view
  - runtime-flake
  - human-smoke-contract
staleness_risks: []
entrypoints:
  - traverse/navigation-state.md
  - traverse/walker-picker.md
  - traverse/smoke-shell.md
  - traverse/graph-view.md
  - traverse/runtime-flake.md
  - traverse/human-smoke-contract.md
---

# Mutation Index

## Purpose
Shows which current nodes drive state changes and where writes land.

## Mutation Chains

### Walker event -> main app navigation state
[Walker Picker](walker-picker.md) emits `pathchange` / `activechange` / `open`
[Smoke Shell](smoke-shell.md) adapts those events
[Navigation State](navigation-state.md) mutates `currentNode`, `currentListing`, and `activeItem`

### Graph event -> main app navigation state
[Graph View](graph-view.md) emits activate/open callbacks for visible nodes and hidden-folder popover entries
[Smoke Shell](smoke-shell.md) adapts those events
[Navigation State](navigation-state.md) mutates `currentNode`, `currentListing`, and `activeItem`

### Folder path -> derived listing
[Navigation State](navigation-state.md) calls [Traversal Backend](traversal-backend.md)
The backend observes filesystem folders and returns derived listings. No durable write occurs.

### Theme selector -> local storage
[Smoke Shell](smoke-shell.md) writes `localStorage(ferrinode-theme)` and document theme attributes.

### Runtime flake -> lockfile
[Runtime Flake](runtime-flake.md) observes `github:jaycee1285/config` and mutates `flake.lock` when the input graph is refreshed.

### Smoke gate notes
[Human Smoke Contract](human-smoke-contract.md) mutates `TASKBOARD.md` and `Human-Smoke-*.md` when a gate is prepared or closed.

## Primarily Observational
[Traversal Backend](traversal-backend.md) observes the filesystem and returns listings.
[Graph View](graph-view.md) observes navigation listing state and mutates only local Cytoscape/popover state unless the user activates a node.

## Links
- [Authority Index](authority-index.md)
- [Feature Index](feature-index.md)
