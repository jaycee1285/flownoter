---
id: navigation-state
kind: store
authority:
  - main-app-navigation
mutates:
  - navigation-current-node
  - navigation-current-listing
  - navigation-active-item
observes:
  - folder-listing
  - walker-picker-events
  - graph-view-events
persists_to: []
depends_on:
  - traversal-backend
staleness_risks:
  - smoke-shell-local-echo
  - last-activated-item-vs-current-folder
entrypoints:
  - src/lib/state/navigation.svelte.ts
---

# Navigation State

## Purpose
Owns the main app's current root, current node, current folder listing, and active item. This is the app-level navigation contract; surfaces read this state instead of reading Walker internals or parent-page props.

## Draft Status
Draft but intentional. The split between reusable picker UI, graph view, and main app navigation state is established through A1/A3 and A2 smoke work and should be preserved unless the interaction model changes.

## Scope of Touch
Safe to edit when changing:
- how graph, walker, and panels agree on current location
- current folder/listing update semantics
- active folder/file selection state

Risky to edit when changing:
- send-to picker semantics; send-to should adapt Walker events into separate send-to state, not use this as destination truth
- editor document state; active markdown document belongs in a future document state module

## Authority Notes
This node is authoritative for main app navigation state only. It is not authoritative for Walker focus, collapsed groups, typeahead text, or future send-to destination state.

The A2 smoke pass exposed one semantic gap: `activeItem` can represent the last activated row while `currentNode` represents the focused folder after a folder open. Detail panels should avoid treating those as interchangeable.

## Links
- [Walker Picker](walker-picker.md)
- [Graph View](graph-view.md)
- [Smoke Shell](smoke-shell.md)
- [Traversal Backend](traversal-backend.md)
