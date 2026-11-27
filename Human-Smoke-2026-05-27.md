# Human-Smoke — 2026-05-27

**Slice:** A2 Graph browsing feel. **Status: awaiting John smoke response.**

Run:

```sh
nix develop -c bun run tauri dev
```

## Smoke goal

- Open the app against `/home/john/syncthing/flownotes`.
- Use the walker to browse a real folder tree.
- Judge whether the center Cytoscape graph gives a useful one-level spatial view.
- Tap child folder nodes and confirm the graph recenters on that folder.
- Check whether `+` in a folder node reads clearly as "has drillable children".

## John response

Pending. This file is not a pass/fail record until John records the human smoke result.

## Implementation result

- `src/lib/components/GraphView.svelte` now owns a Cytoscape.js graph instance.
- The graph renders the current folder as the root and immediate child folders as deterministic breadthfirst children.
- Folder taps route through the existing navigation actions instead of bypassing shared state.
- The old inline placeholder graph row is removed from the route.

## Known temporary UI

- The right panel and ghost viewer are still smoke scaffolding.
- Graph pagination for dense folders is not implemented yet.
- Root registration is not implemented yet; the current root is hard-coded to flownotes for this smoke.
