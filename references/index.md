# references — prior art index

Code and notes carried in from other projects as starting points for ferrinode. These are **reference material, not contract**. The contract docs (`README.md`, `IMPLEMENTATION.md`, `TASKBOARD.md`, `joverse-layer-5-18.md`, `CLAUDE.md`) win. Use these to avoid re-deriving solved problems; adapt, don't paste.

## What's here

| Reference            | What it gives        | Maps to              | Notes                |                      |                      |                      |                      |                      |
|----------------------|----------------------|----------------------|----------------------|----------------------|----------------------|----------------------|----------------------|----------------------|
| `Cytoscape-Popover/agent-convo-5-19.md` | Svelte rune          | A3 (`currentNode`    | Design discussion,   |                      |                      |                      |                      |                      |
|                      | contract; node       | rune), A12/A13       | not finished code    |                      |                      |                      |                      |                      |
|                      | description card     | (sheet/panel cards)  |                      |                      |                      |                      |                      |                      |
|                      | design               |                      |                      |                      |                      |                      |                      |                      |
| ---                  | ---                  | ---                  | ---                  |                      |                      |                      |                      |                      |
| `Cytoscape-Popover/cytoscape-popper-readme.md` | `cytoscape-popper`   | A4 node cards,       | On-stack: Cytoscape  |                      |                      |                      |                      |                      |
|                      | API for anchoring    | A12/A13              | is the chosen graph  |                      |                      |                      |                      |                      |
|                      | popovers to nodes    |                      | lib                  |                      |                      |                      |                      |                      |
| ---                  | ---                  | ---                  | ---                  |                      |                      |                      |                      |                      |
| `GraphRenderer/GraphRenderer.ts` | Deterministic,       | A4 (layout must not  | Concept may need     |                      |                      |                      |                      |                      |
|                      | tree-derived layout  | be force-directed)   | viewport-fit rework; |                      |                      |                      |                      |                      |
|                      | engine               |                      | the determinism      |                      |                      |                      |                      |                      |
|                      |                      |                      | approach is the      |                      |                      |                      |                      |                      |
|                      |                      |                      | takeaway             |                      |                      |                      |                      |                      |
| ---                  | ---                  | ---                  | ---                  |                      |                      |                      |                      |                      |
| `Daylight/src\       | lib\                 | editor/*`            | Embeddable markdown  | A6 (viewer), A7      | Closest existing     |                      |                      |                      |
|                      |                      | (milkdown-adapter,   | editor + file        | (editor integration) | analog to            |                      |                      |                      |
|                      |                      | EditorToolbar,       | browser + search     |                      | ferrinode's edit     |                      |                      |                      |
|                      |                      | FileBrowser,         |                      |                      | surface              |                      |                      |                      |
|                      |                      | SearchDialog,        |                      |                      |                      |                      |                      |                      |
|                      |                      | search-index)        |                      |                      |                      |                      |                      |                      |
| ---                  | ---                  | ---                  | ---                  |                      |                      |                      |                      |                      |
| `Daylight/src\       | lib\                 | stores/*` (index,    | Indexing/parsing     | A2 (traversal), A11  | Known gotchas        |                      |                      |                      |
|                      |                      | storage,             | large folders of     | (watcher), B3 (root  | already solved here  |                      |                      |                      |
|                      |                      | markdown-storage)    | many small markdown  | index)               |                      |                      |                      |                      |
|                      |                      |                      | files                |                      |                      |                      |                      |                      |
| ---                  | ---                  | ---                  | ---                  |                      |                      |                      |                      |                      |
| `Daylight/src\       | app.css`             | Mobile layout        | Viewport posture,    | Mobile-first targets |                      |                      |                      |                      |
|                      |                      | guidance             | design system        |                      |                      |                      |                      |                      |
| ---                  | ---                  | ---                  | ---                  |                      |                      |                      |                      |                      |
| `Daylight/src\       | lib\                 | services\            | gtk-theme.ts` +      | src\                 | theme.rs`            | Pull GTK theme       | Design system /      | Desktop color        |
|                      |                      |                      | `Daylight/src-tauri\ |                      |                      | colors on desktop    | theming              | sourcing for         |
|                      |                      |                      |                      |                      |                      |                      |                      | Skeleton tokens      |

## Graph library note

ferrinode commits to **Cytoscape.js** (`cytoscape` + `cytoscape-popper`). The initial scaffold used `@xyflow/svelte`; that is being replaced. The `Cytoscape-Popover/` references are on-stack and primary for A4 + node cards.
