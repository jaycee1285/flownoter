---
id: feature-index
kind: index
authority: []
mutates: []
observes:
  - walker-picker
  - navigation-state
  - smoke-shell
  - graph-view
  - traversal-backend
  - runtime-flake
  - human-smoke-contract
persists_to: []
depends_on:
  - walker-picker
  - navigation-state
  - smoke-shell
  - graph-view
  - traversal-backend
  - runtime-flake
  - human-smoke-contract
staleness_risks: []
entrypoints:
  - traverse/walker-picker.md
  - traverse/navigation-state.md
  - traverse/smoke-shell.md
  - traverse/graph-view.md
  - traverse/traversal-backend.md
---

# Feature Index

## Purpose
Groups current ferrinode traverse nodes by workflow neighborhood.

## Workflow Neighborhoods

### Browse a folder tree in the A1/A2 shell
[Traversal Backend](traversal-backend.md) -> [Navigation State](navigation-state.md) -> [Walker Picker](walker-picker.md) / [Graph View](graph-view.md) -> [Smoke Shell](smoke-shell.md)
Navigation opens one folder level through the traversal backend. Walker and GraphView render derived listings and emit UI events that the page adapts back into navigation state.

### Graph browsing feel
[Graph View](graph-view.md) -> [Navigation State](navigation-state.md)
GraphView renders the current folder plus up to five visible child folders, uses a root-adjacent `+N more` popover for hidden folders, and requests navigation changes through callbacks.

### Keyboard-first picker interaction
[Walker Picker](walker-picker.md)
Roving active row, `Ctrl-O`, `Ctrl-Up`, `Ctrl-J`, arrow movement, and group collapse/expand are local picker concerns.

### Human smoke gate
[Human Smoke Contract](human-smoke-contract.md) -> [Smoke Shell](smoke-shell.md)
The smoke shell is allowed to contain ghost panels/placeholders while the gate is open.

### Shared runtime library setup
[Runtime Flake](runtime-flake.md)
The flake follows `github:jaycee1285/config` and uses shared runtime library categories.

## Draft Notes
Markdown viewer/editor, file operations, roots persistence, and send-to are not documented here yet because this session did not implement them.

## Links
- [Authority Index](authority-index.md)
- [Mutation Index](mutation-index.md)
