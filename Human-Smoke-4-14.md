# Human Smoke 4/14

Date: 2026-04-14
Repo: ferrinode

## Session Scope

- Fix Tauri webview rendering (was blank/collapsed)
- Wire up real joverse flow data parsing
- Implement health/status visualization
- Address viewport responsiveness

## Human Sign-Offs Captured

- Tauri rendering is signed off:
  - "The nodes render properly"
  - Confirmed: 6 top nodes visible and draggable

- Flow data loading is signed off:
  - Flows load from `~/syncthing/joverse/flows/*/flow.md`
  - Health indicators display correctly (1, 3, 4 all pass)
  - Status labels appear under titles

- Viewport responsiveness NOT signed off:
  - "Graph doesn't stay locked to window size"
  - ResizeHandler component with `useSvelteFlow().fitView()` did not resolve
  - "No dice" after second attempt

## Technical Fixes Applied

- **Tauri webview fix** (DayLight comparison):
  - Added comprehensive WebKitGTK dependencies to flake.nix (pango, harfbuzz, atk, cairo, wayland, etc.)
  - Added environment variables: `LD_LIBRARY_PATH`, `WEBKIT_DISABLE_COMPOSITING_MODE=1`, `GIO_MODULE_DIR`
  - Added `custom-protocol` feature to tauri in Cargo.toml
  - Switched from `@tailwindcss/vite` to `@tailwindcss/postcss` via postcss.config.js

- **Flow parsing** (`src/lib/joverse.ts`):
  - Uses `readDir` and `readTextFile` with `BaseDirectory.Home`
  - Parses YAML frontmatter from flow.md files
  - Builds edges from `related_flows` field

- **FlowNode component** (`src/lib/components/FlowNode.svelte`):
  - Health indicator bar on left edge (colored by health)
  - Status label below title
  - Uses CSS variables from Flexoki theme

## Known Issues

- Viewport resize not working — needs further investigation
- No file watching yet (F3)
- No drill-down to child nodes (F5)

## Follow-up

- Investigate SvelteFlow viewport resize behavior
- Consider alternative approaches: container resize observer, SvelteFlow `onResize` callback
- Once viewport fixed, proceed to F3 (file watcher)
