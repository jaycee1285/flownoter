---
id: walker-picker
kind: ui-component
authority:
  - walker-local-ui-state
mutates:
  - walker-path-text
  - walker-active-row
  - walker-collapsed-groups
  - walker-focus
observes:
  - folder-listing
  - navigation-current-listing
  - keyboard-events
persists_to: []
depends_on:
  - navigation-state
staleness_risks:
  - gtk-webkit-native-control-paint
entrypoints:
  - src/lib/components/Walker.svelte
---

# Walker Picker

## Purpose
Reusable path/folder/file picker. It renders one folder level, collapsible folder/markdown/file groups with counts, owns roving focus, and emits generic picker events for consumers.

## Draft Status
Draft and actively smoke-tested. The component is currently used as the main navigation walker, but the contract is intentionally picker-shaped for later send-to/typeahead use. In the app shell it receives `navigation.currentListing` and requests folder opens through an injected callback rather than owning main navigation truth.

## Scope of Touch
Safe to edit when changing:
- keyboard movement inside the walker
- group collapse/expand behavior
- folder listing presentation and counts
- callback event names and payloads, if all consumers are updated

Risky to edit when changing:
- main app navigation truth; use [Navigation State](navigation-state.md)
- viewer/editor document authority
- send-to write semantics

## Authority Notes
Walker is authoritative for UI-local picker state: input text, active row, collapsed groups, and focus. It is not authoritative for main app current node. Consumers adapt `pathchange`, `activechange`, and `open` into their own state modules.

When used in the main app shell, the default folder load belongs to [Navigation State](navigation-state.md). Walker may still be used as a standalone picker by providing `loadOnMount` and an `onOpenPath` loader.

## Links
- [Navigation State](navigation-state.md)
- [Smoke Shell](smoke-shell.md)
- [Traversal Backend](traversal-backend.md)
