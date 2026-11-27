# Human Smoke 4/25

Date: 2026-04-25
Repo: ferrinode

## Session Scope

- Complete viewport responsiveness with real container-driven behavior
- Constrain graph panning to meaningful graph bounds
- Enable live flow updates after disk edits (no app restart)
- Replace theme hacks with a real light/dark toggle and persistence

## Human Sign-Offs Captured

- Live data edits are signed off:
  - "The editing of the nodes from MD worked."
  - Confirmed: updating `flow.md` reflects in graph state without full app reload.

- Viewport behavior is signed off:
  - "Okay, that looks much better."
  - Confirmed: graph is responsive to window size and constrained.

- Theme behavior is signed off:
  - Confirmed: proper toggle-based theme switching is implemented and usable.

## Technical Fixes Applied

- **Responsive + constrained viewport**
  - Removed hardcoded node-size extent estimates
  - Added container-driven extent updates from actual node bounds and viewport size
  - Kept fit behavior tied to resize and node-tree changes

- **Live flow updates**
  - Added `@tauri-apps/plugin-fs` watch integration on flows tree
  - Added polling fallback for platforms/editors with inconsistent fs events
  - Added capability permission for `fs:allow-watch`

- **Theme system**
  - Introduced light/dark token maps in `app.css`
  - Added header toggle button with sun/moon icon and persistent selection via localStorage
  - Removed dev-only forced theme hacks

## Known Issues / Follow-Up

- F5 remains next: flow drill-down route (`src/routes/flow/[id]/+page.svelte`)
- F6-F7 remain open
- F8-F10 still blocked by joverse `subnodes.yaml` availability
