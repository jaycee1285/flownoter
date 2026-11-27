# Human-Smoke — 5-26

**Slice:** A1 Walker + node state. **Status: passed, with deferred GTK/WebKit styling debt.**

John ran the current smoke shell via:

```sh
nix develop -c bun run tauri dev
```

## Result

UI: passed.

The Walker can browse a real flownotes tree, path edits work, keyboard navigation works, and center/right panes update from shared navigation state. The smoke shell is still draft UI, but the core interaction target for this gate is met.

## Architecture Outcome

Walker architecture was converted to a more flexible component/state split:

- `Walker.svelte` is a reusable picker surface.
- It owns picker-local UI state: path text, loaded listing, active row, collapsed groups, and focus.
- It emits generic callbacks: path loaded, active target changed, open target.
- `navigation.svelte.ts` owns main-app navigation truth: current root, current node, current listing, active item.
- The smoke shell panes consume navigation state directly instead of treating Walker or the parent page as the state contract.

This is the intended shape for future graph navigation, root picking, and send-to destination picking.

## Passed Smoke Points

- App opens to the rough ferrinode shell.
- Walker starts at the flownotes root.
- Typing a folder path reloads the walker.
- Arrow movement and mouse selection update the active target.
- `Ctrl-O` opens the selected folder/file.
- `Ctrl-Up` opens the parent folder.
- `Ctrl-J` focuses the path input.
- Groups are collapsible and count folders/markdown/files.
- Walker list scrolls internally for unknown entry counts.
- `+` glyph marks drillable folders.
- Center and right panes update from navigation state.
- Theme selector still works and persists.

## Deferred Debt

GTK/WebKit native-control styling remains a real framework headache, not a blocker for this gate.

Known issue class:

- native input/select focus and selection paint can leak GTK/user-agent colors
- theme dropdown still uses native select behavior
- path input internals may still be affected by WebKitGTK

Mitigations and notes are tracked in:

- `Current-GTK-CSS-Headaches.md`
- `IMPLEMENTATION.md` theme-token constraints

The current Ayu/Flexoki smoke shell is theme-component complete enough for this gate. Future UI work must keep the token constraints: no alpha body-text colors for emphasis, no casual ramp picks without all-theme checking, and app-owned state styling for interaction-critical surfaces.

## Still Draft

- Center graph is a placeholder, not Cytoscape.
- Right panel and ghost viewer are smoke scaffolding.
- Markdown viewer/editor is not implemented.
- Root registration is not implemented; flownotes is hard-coded for this smoke.

## Next Gate

Proceed to A4/A5 for **A2 Graph browsing feel**: deterministic graph rendering for any folder and graph-level `+` drillable-child signal.
