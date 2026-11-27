---
id: graph-view
kind: ui-component
authority:
  - navigation-current-listing
mutates:
  - navigation-state
observes:
  - navigation-current-listing
  - navigation-active-item
  - theme-css-tokens
persists_to: []
depends_on:
  - navigation-state
  - traversal-backend
  - cytoscape
staleness_risks:
  - cytoscape-style-token-parsing
  - stale-current-listing
  - hidden-folder-ordering
entrypoints:
  - src/lib/components/GraphView.svelte
---

# Graph View

## Purpose
Renders the current folder as a Cytoscape graph: one root node for the focused folder and up to five immediate child-folder nodes. Dense folders expose remaining children through a root-adjacent `+N more` popover that opens folders through the same navigation callbacks as visible graph nodes.

## Scope of Touch
Safe to edit when changing:
- graph layout and node styling
- dense-folder cap and `+N more` popover behavior
- Cytoscape fit, label wrap, and pan/zoom posture
- graph-node activation/opening handoff to navigation callbacks

Risky to edit when changing:
- main navigation authority; this component should not own current location
- filesystem traversal or child-presence truth
- future side-panel/bottom-sheet detail contracts

## Authority Notes
GraphView is a derived view of `navigation.currentListing`; it is not authoritative for folder truth or app location. It can request navigation changes through `onActivate` and `onOpen`, but `navigation-state` remains the owner of current node/listing state.

Cytoscape does not accept all CSS color syntaxes that normal DOM CSS accepts. Theme aliases are resolved to concrete comma-separated `rgb(r, g, b)` strings before being passed to Cytoscape.

## Links
- [Navigation State](navigation-state.md)
- [Traversal Backend](traversal-backend.md)
- [Smoke Shell](smoke-shell.md)
