# Human Smoke 5/28

Date: 2026-05-28
Repo: ferrinode

## Session Scope

- Replace the placeholder graph row with a Cytoscape-backed graph browsing surface for the A2 smoke gate
- Keep graph navigation wired through central navigation state rather than a graph-local filesystem path
- Debug and fix startup state failure where the app stayed at empty `local` navigation state
- Add temporary state visibility for global navigation, Walker local state, GraphView state, right-panel state, and event log
- Bound dense folders by rendering only five child folder nodes and moving hidden folders into a `+N more` surface
- Lock Cytoscape pan/zoom for the current smoke pass
- Make Cytoscape node labels wrap within calculated node bounds
- Normalize theme tokens into Cytoscape-compatible color strings

## User-Confirmed Working Results (Exact Statements)

- "Heeeeeeyyyyyyyyyyy, that fixed all of it. Well, the rendering."
- "looks good."
- "No, I mean, I can visually verify that it works."

## Working Areas Covered By This Session

Based on the smoke interaction and follow-up fixes, the working scope included:

- App starts against `/home/john/syncthing/flownotes` through `navigation.openFolder`
- `GLOBAL.root` changes from local/empty state to the hard-coded flownotes smoke root
- Walker receives and reflects `navigation.currentListing`
- GraphView renders the current folder as a Cytoscape root node
- GraphView renders immediate child folders as deterministic breadthfirst children
- Folder clicks in the graph route through the same `onActivate` / `onOpen` path as Walker selection
- `+` drillability labels appear on folders with visible children
- Dense folder handling now shows at most five child folder nodes
- Parent/root node shows `+N more` when hidden child folders exist
- Hidden folders are available through a root-adjacent `+N more` popover
- Selecting a hidden folder from the popover opens/recenters to that folder
- Cytoscape pan/zoom/drag are locked for the current graph smoke
- Node labels wrap against calculated node width instead of overflowing the node body
- Cytoscape node backgrounds, borders, and text now use app tokens after resolving CSS variable aliases and normalizing RGB syntax

## Verification

- `bun run build` clean after graph/state/debug changes
- `nix develop -c cargo check` clean after Tauri devtools/debug setup changes
- Live smoke against `/home/john/syncthing/flownotes`:
  - initial state debug showed global navigation stuck at `{ name: "local", path: "" }`
  - fixed GraphView mount crash caused by observing an undefined Cytoscape target before `listing` existed
  - startup navigation then proceeded and rendered the graph
  - smoke of flownotes root with 15 subfolders showed the five-node cap and `+10 more` path
  - console inspection showed Cytoscape initially rejected `rgb(222 222 222)` and fell back to `rgb(153,153,153)` / black borders
  - color normalization to comma-separated `rgb(222, 222, 222)` fixed visual node color mismatch

## Notes

- Root rendering `/flownotes/design` after opening `design` is correct: global current node is the focused folder. Right-panel `selectedEntry` can still echo the last activated folder, which should be made explicit or cleared after folder open.
- The first failed diagnosis blamed backend walk-ahead traversal. That was wrong for this symptom; the backend child-presence behavior was restored.
- The actual startup blocker was GraphView lifecycle: `listing` was initially null, so no `.cy-target` existed, but `ResizeObserver.observe(graphEl)` ran anyway and prevented route `onMount` from completing.
- The debug strip was intentionally ugly and useful during smoke, then removed after the pass.
- Temporary globals `window.__ferrinodeCy` and `window.__ferrinodeGraphTokens` were added to inspect Cytoscape style state from devtools, then removed after the color fix.
- Tauri devtools were temporarily auto-opened in debug builds to support WebKitGTK inspection, then removed after the color fix.
- The dense-folder ordering is currently backend sort order, not usage/frecency. Future folder ranking can replace the first-five strategy without changing the bounded graph contract.
- Radial layout remains an option to prototype later, but the accepted near-term strategy is five visible nodes plus `+N more`.
