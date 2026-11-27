# Human-Smoke — 2026-05-29

**Slice:** A3 Node detail surfaces + graph readability (radial) + interaction polish.
**Status: PASSED.**

Run:

```sh
nix develop -c bun run tauri dev
```

Smoked against `/home/john/syncthing/flownotes` on both desktop and mobile widths.

## John sign-off (exact statements)

- "I think we're good to go."
- "graphview is done on both scales and is usable, with some minor UI tweaks later."
- On mobile radial readability: landed at **~18.2px** effective label size (from ~5px).
- "by deciding on the bottom sheet popping on node tap, the flow is right there even as we made the graph the main deal."
- "This was an extremely solid session."

## What landed and was signed off

### Graph (done on both scales)

- Two deterministic layouts by orientation: **breadthfirst tree** in landscape (desktop), **staggered radial spray** in portrait (mobile) — parent centered, children fanned above/below in alternating left/right slots.
- **Readability fix (the session's main win):** nodes are now label-fitted (the bubble hugs the text + padding) and long names are wrapped — break on hyphens, hard-wrap any segment > 12 chars. cytoscape's `text-wrap` only breaks on whitespace, so long names like `compositor-and-utilities` were blowing out node width and rescaling the whole graph down. This was found by an empirical headless-chromium sizing sweep, not guessed: font size alone couldn't move density; the long unbroken name was the binding constraint.
- Radial spacing derives from measured node sizes (no overlap, no magic numbers). Five-visible-child cap + root `+N more` popover retained; pan/zoom locked.

### Node detail surfaces (A12 / A13)

- Desktop **NodePanel** + mobile **NodeSheet** (bottom sheet, opens on a graph node tap), both wrapping a shared **NodeDetail** one-level navigable list.
- File rows: **filename left**, **root-relative directory path right** on the same line. Markdown/Files group headers dropped (extension is self-evident); Folders header kept.
- **Stale right-panel selection bug fixed** — all detail surfaces derive from navigation state, not a page-local copy.

### Interaction

- **Keyboard nav** in the detail surfaces mirrors the Walker (arrows / Enter, roving focus).
- **Active-pane model:** Ctrl-← / Ctrl-→ switch graph ↔ detail panes (accent ring). In the graph pane, ← / → move the folder highlight and Enter recenters.
- **Parent navigation:** "Return to parent" button in the node-focus location header + Ctrl-↑, plus the panel/sheet up button.

### node-focus header

- Reworked into a location line (current folder name left, parent directory root-relative right) above the action button row. The `FOLDER` chip and duplicate absolute path are gone.

### Mobile posture

- Under 860px the app is graph-only (header + Walker hidden); detail rides the bottom sheet via "Show contents". John confirmed this reads well with the graph as the main surface.

## Deferred / out of purview (John's call)

- Desktop graph: a basic (non-staggered) radial as the default desktop layout — minor follow-up John may do himself.
- A4 markdown viewer/editor replaces the ghost viewer echo.
- font-debug chip + mobile graph-only strip are smoke instrumentation/posture to garden later.
- Mobile node-body-vs-`+`-glyph tap split deferred to A16; parent can climb above the flownotes root until multi-root (A9).

## Verification

- `nix develop -c bun run build` — clean, no a11y warnings.
- No Rust changes this session; backend `list_folder` untouched.
