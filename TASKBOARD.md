# TASKBOARD — ferrinode

Implementation work derived from `README.md` + `IMPLEMENTATION.md` + `joverse-layer-5-18.md`. Slice order is Core → Send-to → Parser API → joverse parser → smoke-test calibration. Each phase builds on the prior. The schema-blind core must be demonstrably useful against a non-joverse folder (e.g. `~/syncthing/flownotes/`) before the joverse parser lands.

## Slicing convention — the human smoke is the fourth column

Every slice table carries its human smoke **with the slice**, not only in the grouped gate table below. Columns are: **ID | what it is | how to build it | human smoke (what John should see / do)**. That fourth column is a planning agent's forward proposal — "here's how I'd split it, and this is what I think would actually be useful for you to see when it lands" — so intent survives the trip from jargon to felt result. It takes one of three shapes:

- **pause** — agent-verifiable, no human needed (types compile, parser cross-check).
- a quick machine check John can run to feel better (e.g. `nix develop -c cargo check`).
- a real gate — *"John confirms he can do / see / interact with X"* (even via a backend node script) — the stop point agents do not slice past until a `Human-Smoke-<date>.md` approves, redirects, or narrows.

Propose the column; John confirms or rewrites it. It is a back-check that what he hoped to see doesn't get lost in translation. Architectural home: `traverse/human-smoke-contract.md`.

## flownoter — trials as a first-class record (2026-11-20)

Contract: `~/syncthing/templates/trials.md`. Twin writer: `~/repos/mobilelinks` (`internal/harvest/trials.go`, `cmd/trials`, roll-up `~/syncthing/trials-index.json`).

| ID | What | Built | Human smoke |
|---|---|---|---|
| T1 | `src-tauri/src/trials.rs`: conflict-aware read (union of `.sync-conflict` copies by id), guarded append (`dateModified` + length, retry), validation; commands `read_trials`, `append_trial`; `src/lib/trials.ts` | done, 7 unit tests + ignored `live_read_trials` (reads a Go-written file: 8/8) | pause |
| T2 | Backfill 2026-11-17..23 runs, re-checked 11-24 against transcrust `handoff-11-23.md` and Fokus' 11-22 cleanup: 15 `input`, 2 `synced-theme`, 1 `dayshade`, 6 Cars (4 Armbat runs added 11-24 from the Cars ARM64 handoff), in `~/syncthing/trials-backfill-2026-11-18/`, all `predicted_after: true`, every pointer resolves | staged; the append was held for John's explicit go | John runs the one-paste append (2026-11-24 reply) |
| T3 | Cars node `personal-development/kiddo/cars-fast-as-lightning/node.md` | written 2026-11-24 (John: yes), hypothesis verbatim from the 11-17 handoff draft | John rewords if needed |
| T4 | Trials in the UI | built 11-24 with U1: the "to test" pill opens Trials (newest first) above the to-test files | John clicks "to test" on `input` |

## flownoter — DESIGN.md build (2026-11-24)

Source: the canvas boards (`Graph/Main/Half/Phone.dc.html` + `build-data.ts`, recovered from the 11-17 DayLight session scratchpad; the canvas artifact itself is unreadable from this account).

| ID | What | Built | Human smoke |
|---|---|---|---|
| U1 | `src/routes/+page.svelte` (old UI moved to `/legacy`); `src/lib/flow/{data.ts,theme.ts,Graph.svelte}`; scan carries `hypothesis`, `inbox_files`, `to_test_files`, `current` (## Current lines; fixes the empty green ring segment); `read_active_theme`; Plex bundled in `static/fonts` | cargo test 26 pass; svelte-check no new errors (43 = baseline); `bun run build` ok; `compact()` on the live scan: 69 nodes, 73 edges | John: `nix develop -c bun run tauri dev`, at full width, half width and phone width (narrow the window below 700px) |
| U3 | John's 11-24 answers: depth capped at 2 everywhere; half-height phone (<640px tall) keeps a 25.5% band and shows neighbors with satellite dots (one per further neighbor, max 8) instead of health; phone title 21px, 2 lines; pill labels 13px, 2 lines; verdicts as dots (supports ok, broke-usefully strained, undercuts pain, neutral hollow); `## Current` rows parsed: green/green = name + lights only, else + one clamped state line; theme read on launch with cached first paint (DayLight's way) | build ok; parser 13/13 live current lines | John resizes to half height; checks `input` and `compositor` currents |
| U2 | Known deviation: top lines = hypothesis and the panel's description = `## Current` lines (DESIGN.md §6), not the canvas's first body paragraph | — | John confirms |

## Status

```yaml
phase: A-core-slicing
updated_at: 2026-06-01
notes: |
  A1 Walker passed. A2 graph browsing passed (2026-05-28). A3 node detail
  surfaces + graph readability passed (2026-05-29). A4 viewer + editor path
  (A6/A7 + plain-text editing + layout) passed 2026-05-31 against
  /home/john/syncthing/flownotes, desktop and mobile.

  A4: MarkdownPane replaces the ghost viewer. Markdown gets Read (marked v17 +
  marked-extended-tables) / Edit (milkdown WYSIWYG) / Text; non-markdown files
  (nix/yaml/json/txt/shell) open Text-only, no highlighting. WYSIWYG is blocked
  on extended-table files so the UI can't corrupt the render. Pane shortcuts are
  Ctrl-R/E/T/S (Alt is reserved by the compositor). Rust read_file guards reject
  >4 MiB, binary (NUL in first 8 KiB), and non-UTF-8 with clean errors.

  Layout: center main layer swaps graph <-> document (Save/Esc returns to graph);
  side detail panel is always present (folders recenter graph, files open the
  document); Walker is summoned on Ctrl-W as an overlay, no longer a column.
  Clean across desktop and mobile (panes stack on mobile) — human-vouched.

  2026-06-01 follow-up session (dependency + cross-app parity, no new ferrinode
  feature): bumped marked ^15 -> ^17 and moved marked-extended-tables to the npm
  REGISTRY (^2.0.1) from a local clone path (reproducibility bug). Measured the
  extension PASS on marked 15/16/17 — the declared >=3 <16 peer range is a stated
  ceiling, not a real boundary. Removed a stray ferrinode-table-test dep from the
  version-testing. ferrinode Text-mode y-axis fill verified correct by headless
  probe (no change needed). The same markdown stack (render + content-routed edit
  surface + extended-table guard) was ported into DayLight, John's daily app, on
  its main branch; DayLight is the shared-lib version reference. No ferrinode code
  behavior changed beyond the dep bump. See Human-Smoke-2026-06-01.md.

  GraphView (A2/A3) unchanged: two deterministic layouts by orientation —
  breadthfirst tree in landscape, staggered radial in portrait. Label-fit + wrap
  (hyphen + 12-char hard-wrap), mobile labels ~5px to ~18px. Radial spacing from
  measured node sizes. Five-child cap + root +N more popover retained.
  See Human-Smoke-2026-05-31.md and status.yaml.
```

## Cross-project dependencies

Joverse-side data work (`/repo-route`, `/syncthing-sweep`, `/inbox-triage`) populates the surfaces the joverse parser reads. Phase D blocks on joverse-side compliance with `joverse-layer-5-18.md`. Phases A–C do not depend on joverse and can validate against any markdown tree.

## Human smoke gates

Agents may land runnable task slices in dependency order until the next human smoke gate. A gate is a stop point: hand off the smoke goal to John and do not start slices past that gate until a `Human-Smoke-<YYYY-MM-DD>.md` entry approves, redirects, or narrows the next work.

Ferrinode is a single-user app whose interaction model is discovered by using representative UI layers together. When a runnable slice establishes a UI primitive, shared-state contract, or interaction posture, prefer a small demonstrable smoke surface over an isolated implementation when that gives John useful feel for downstream surfaces before they contractually exist.

Smoke scaffolding may include ghost panels, placeholder files, provisional icons, selected-state echoes, and rough shell composition. Track it as temporary and remove temporary UI elements created solely for smoke tests when the gate closes unless John specifically asks to keep or promote them.

| Test group           | Features / implementation added | Rough human smoke shape |
|----------------------|----------------------|----------------------|
| A0 Shell / primitive | Early app shell,     | Open the app and     |
| posture              | design baseline,     | judge whether        |
|                      | provisional regions  | temporary shell      |
|                      | for navigation,      | context is           |
|                      | graph, panel, and    | sufficient to test   |
|                      | viewer               | the next UI          |
|                      |                      | primitive.           |
| A1 Walker + node     | `A1`–`A3`: Walker,   | Browse a real        |
| state                | lazy one-level       | markdown tree from a |
|                      | folder read,         | rough ferrinode      |
|                      | `currentNode`        | shell; make path     |
|                      | propagation          | edits, drill, and    |
|                      |                      | selection visibly    |
|                      |                      | echo into ghost      |
|                      |                      | panel/viewer         |
|                      |                      | surfaces.            |
| A2 Graph browsing    | `A4`, `A5`:          | Render a real folder |
| feel                 | deterministic graph  | tree; judge graph    |
|                      | and drillable-child  | spatial sense,       |
|                      | signal               | drill/recenter       |
|                      |                      | posture, and whether |
|                      |                      | `+` reads correctly  |
|                      |                      | before detail        |
|                      |                      | surfaces deepen.     |
| A3 Node detail       | `A12`, `A13`:        | Click/tap nodes into |
| surfaces             | desktop side panel   | one-level child and  |
|                      | and mobile bottom    | file views; test     |
|                      | sheet                | whether navigable    |
|                      |                      | detail surfaces      |
|                      |                      | reduce cognitive     |
|                      |                      | load across desktop  |
|                      |                      | and mobile.          |
| A4 Viewer + editor   | `A6`, `A7`: markdown | Move from browsing   |
| path                 | read/edit/save path  | into a real markdown |
|                      |                      | file, read it, edit  |
|                      |                      | it, save it, and     |
|                      |                      | judge the            |
|                      |                      | navigation-to-editing |
|                      |                      | handoff.             |
| A5 File mutation     | `A8`, `A11`: file    | Use throwaway        |
| workflow             | ops and visible      | files/folders        |
|                      | watcher refresh      | through the intended |
|                      |                      | affordances; inspect |
|                      |                      | delete confirmation, |
|                      |                      | place retention, and |
|                      |                      | visible              |
|                      |                      | external-refresh     |
|                      |                      | behavior.            |
| A6 Roots +           | `A9`, `A10`:         | Register multiple    |
| generic-core proof   | persisted roots and  | roots, restart, and  |
|                      | root metadata        | browse a non-joverse |
|                      |                      | tree to prove the    |
|                      |                      | core is useful       |
|                      |                      | without parser       |
|                      |                      | decoration.          |
| A7 Interaction +     | `A14`–`A16`:         | Exercise dense real  |
| viewport posture     | navigation keys,     | trees at desktop and |
|                      | viewport pagination, | mobile widths; try   |
|                      | cross-surface        | candidate keys,      |
|                      | interactions         | action discovery,    |
|                      |                      | paging, and bounded  |
|                      |                      | layout behavior.     |
| B1 Send-to workflow  | `B1`–`B7`: capture,  | Capture a file or    |
|                      | destination picker   | selection across     |
|                      | reuse, smart-match,  | roots and inspect    |
|                      | context, backlink    | destination          |
|                      | writes               | selection,           |
|                      |                      | create-vs-append     |
|                      |                      | output, and whether  |
|                      |                      | the workflow feels   |
|                      |                      | close at hand.       |
| C1 Visible parser    | `C1`–`C4` once       | Compare an ordinary  |
| seam                 | parser behavior is   | folder with a        |
|                      | visible              | parser-decorated     |
|                      |                      | folder; pure parser  |
|                      |                      | plumbing has no      |
|                      |                      | standalone human     |
|                      |                      | smoke.               |
| D1 Joverse read      | `D1`–`D4`, `D7`:     | Browse real          |
| surfaces             | detection, status    | joverse-shaped data  |
|                      | reads, lights,       | and judge whether    |
|                      | children matrix,     | parser signals add   |
|                      | archive rendering    | context without      |
|                      |                      | taking over generic  |
|                      |                      | traversal.           |
| D2 Joverse write     | `D5`, `D6`:          | Edit controlled      |
| surfaces             | structured status    | status data through  |
|                      | edits and walk-up    | the structured UI    |
|                      | writes               | and judge            |
|                      |                      | stamp/update         |
|                      |                      | trustworthiness and  |
|                      |                      | propagated parent    |
|                      |                      | context.             |
| D3 Joverse filtering | `D8`, `D9`: fade     | Scan a mixed-status  |
| / staleness          | threshold and filter | tree with filters    |
|                      | state                | and fresh/stale      |
|                      |                      | signals to decide    |
|                      |                      | whether signals      |
|                      |                      | lower scan burden or |
|                      |                      | hide needed context. |
| E Calibration passes | `E1`–`E10`: tunable  | Run directed tuning  |
|                      | dimensions, targets, | passes against       |
|                      | bindings, thresholds | already-visible      |
|                      |                      | surfaces; these      |
|                      |                      | calibrate felt       |
|                      |                      | budgets rather than  |
|                      |                      | close feature        |
|                      |                      | slices.              |

Use the test group names above as the task tables' human-smoke destination when slicing work. Internal slices may be agent-verified until the named group becomes visible; human gates judge user-visible behavior, context, and cognitive load rather than requiring unit or end-to-end test coverage.

## Phase A — Schema-blind core

The product without any parser. Validates against any folder tree.

| ID  | Task                 | Depends | Files                | Done criteria        |
|-----|----------------------|---------|----------------------|----------------------|
| A1  | Walker component     | —       | `src/lib/components/Walker.svelte` | Renders folder       |
|     | (path field +        |         |                      | contents at given    |
|     | dropdown + drill     |         |                      | path; drill          |
|     | arrow) as standalone |         |                      | advances; path-edit  |
|     | Svelte primitive     |         |                      | resets cleanly via   |
|     |                      |         |                      | rune                 |
| --- | ---                  | ---     | ---                  | ---                  |
| A2  | Schema-blind lazy    | A1      | `src/lib/traversal.ts` | Given a folder,      |
|     | folder traversal     |         |                      | lists immediate      |
|     |                      |         |                      | children + leaf      |
|     |                      |         |                      | files; no walk-ahead |
| A3  | `currentNode` rune + | —       | `src/lib/state/currentNode.svelte.ts` | All consumers read   |
|     | reactivity           |         |                      | the rune; updates    |
|     |                      |         |                      | propagate            |
| A4  | Graph view renders   | A2, A3  | `src/lib/components/GraphView.svelte` | Folders are nodes;   |
|     | any folder as        |         |                      | layout tree-derived; |
|     | deterministic        |         |                      | no physics drift     |
|     | tree-derived layout  |         |                      |                      |
| A5  | `+` glyph for        | A2      | `src/lib/components/FolderNode.svelte` | Folders with         |
|     | drillable children   |         |                      | children show `+`;   |
|     |                      |         |                      | terminals don't      |
| A6  | Markdown viewer pane | A3      | `src/lib/components/MdViewer.svelte` | Opens any MD by      |
|     |                      |         |                      | path; renders        |
|     |                      |         |                      | content              |
| A7  | Markdown editor      | A6      | `src/lib/components/MdEditor.svelte` | Edit + save          |
|     | integration          |         |                      | round-trips to disk; |
|     |                      |         |                      | uses egui editor lib |
|     |                      |         |                      | or web-equivalent    |
| A8  | File ops: copy,      | A2      | `src/lib/fileops.ts` | All five operations  |
|     | move, rename, mkdir, |         |                      | work; delete is      |
|     | delete               |         |                      | confirm-gated        |
| A9  | Multi-root           | A3      | `src/lib/state/roots.svelte.ts` | Roots persist across |
|     | registration         |         |                      | launches             |
|     | (drag-to-register,   |         |                      |                      |
|     | persist)             |         |                      |                      |
| A10 | `ferrinode.json`     | A9      | `src/lib/roots.ts`   | Reads optional       |
|     | schema and parser    |         |                      | send-to targets and  |
|     |                      |         |                      | schema hint per root |
| A11 | File watcher →       | A2      | `src/lib/watcher.ts` | Tauri plugin-fs      |
|     | affected-subtree     |         |                      | watches each root;   |
|     | refresh              |         |                      | changes trigger lazy |
|     |                      |         |                      | re-walk only of      |
|     |                      |         |                      | affected subtree     |
| A12 | Mobile bottom-sheet  | A4      | `src/lib/components/NodeSheet.svelte` | Tap node → sheet     |
|     | for selected node    |         |                      | shows children +     |
|     |                      |         |                      | files; sheet is      |
|     |                      |         |                      | navigable, not       |
|     |                      |         |                      | nested               |
| A13 | Desktop side-panel   | A4      | `src/lib/components/NodePanel.svelte` | Click node → panel   |
|     | for selected node    |         |                      | shows children +     |
|     |                      |         |                      | files; panel is      |
|     |                      |         |                      | navigable, not       |
|     |                      |         |                      | nested               |
| A14 | Navigation keys      | A3      | `src/lib/nav.ts`     | Bindings             |
|     | (back, up-to-parent) |         |                      | configurable;        |
|     |                      |         |                      | defaults TBD via     |
|     |                      |         |                      | smoke-test           |
| A15 | Viewport-bounded     | A4      | `src/lib/components/GraphView.svelte` | Children that don't  |
|     | graph with           |         |                      | fit paginate         |
|     | horizontal           |         |                      | horizontally; swipe  |
|     | pagination           |         |                      | mobile, arrows       |
|     |                      |         |                      | desktop              |
| A16 | Interaction wire-up  | A4–A13  | per-component        | Click/right-click/long-press/drag |
|     | per the contract     |         |                      | map per              |
|     | tables               |         |                      | `IMPLEMENTATION.md`  |

## Phase B — Send-to

Cross-tree capture. Reuses Walker (A1) as the destination picker.

| ID | Task                 | Depends | Files                | Done criteria        |
|----|----------------------|---------|----------------------|----------------------|
| B1 | Source capture       | A6      | `src/lib/sendto.ts`  | Both forms capture;  |
|    | (whole file or text  |         |                      | selection retains a  |
|    | selection)           |         |                      | section heading hint |
| B2 | Destination picker   | A1, A9  | `src/lib/components/SendToPicker.svelte` | Walks any registered |
|    | reuses Walker        |         |                      | root via the same    |
|    |                      |         |                      | component as the     |
|    |                      |         |                      | graph                |
| B3 | Per-root pre-walked  | A11     | `src/lib/rootIndex.ts` | Each root keeps a    |
|    | relPath index,       |         |                      | flat list of folder  |
|    | cached               |         |                      | relPaths;            |
|    |                      |         |                      | invalidated on       |
|    |                      |         |                      | file-watch           |
| B4 | Smart-match ranking  | B2, B3  | `src/lib/sendto.ts`  | On picker open,      |
|    | (longest-suffix      |         |                      | tail-matched         |
|    | wins)                |         |                      | destinations are     |
|    |                      |         |                      | surfaced as top      |
|    |                      |         |                      | results              |
| B5 | User context input   | B2      | `src/lib/components/SendToForm.svelte` | Always shown; may be |
|    | form                 |         |                      | empty                |
| B6 | Backlink frontmatter | B1      | `src/lib/sendto.ts`  | Emits                |
|    | generator            |         |                      | `captured-from`,     |
|    |                      |         |                      | `captured-section`,  |
|    |                      |         |                      | `captured-at`        |
| B7 | Write logic — create | B6      | `src/lib/sendto.ts`  | Folder selected →    |
|    | vs append            |         |                      | create               |
|    |                      |         |                      | `capture-<ISO>.md`;  |
|    |                      |         |                      | file selected →      |
|    |                      |         |                      | append with          |
|    |                      |         |                      | `\n\n---\n\n`        |
|    |                      |         |                      | separator            |

## Phase C — Parser API

The seam between the schema-blind core and any parser.

| ID | Task                 | Depends | Files                | Done criteria        |
|----|----------------------|---------|----------------------|----------------------|
| C1 | Parser interface     | —       | `src/lib/parsers/types.ts` | Types for detection, |
|    | definition           |         |                      | nodeDecoration,      |
|    |                      |         |                      | leafDecoration,      |
|    |                      |         |                      | writeHooks,          |
|    |                      |         |                      | actionAdditions      |
| C2 | Parser registration  | C1      | `src/lib/parsers/registry.ts` | Parsers register at  |
|    | mechanism            |         |                      | app init; registry   |
|    |                      |         |                      | queryable per folder |
| C3 | Detection invocation | A4, C2  | `src/lib/components/FolderNode.svelte` | When a folder        |
|    | on folder render     |         |                      | renders, registry    |
|    |                      |         |                      | runs detection;      |
|    |                      |         |                      | matching parsers'    |
|    |                      |         |                      | decorations apply    |
| C4 | Decoration layering  | C3      | per-component        | Multiple matches     |
|    | composition          |         |                      | stack predictably    |
|    |                      |         |                      | (decide explicit     |
|    |                      |         |                      | priority here)       |

## Phase D — joverse parser

First parser. Validates the API by being a real second renderer alongside the default.

| ID | Task                 | Depends      | Files                | Done criteria        |
|----|----------------------|--------------|----------------------|----------------------|
| D1 | Detection: folder    | C1           | `src/lib/parsers/joverse/detection.ts` | Returns true only    |
|    | has `status.yaml`    |              |                      | when both conditions |
|    | with `life-fit:`     |              |                      | match                |
|    | field                |              |                      |                      |
| D2 | `status.yaml`        | D1           | `src/lib/parsers/joverse/status.ts` | Reads four           |
|    | parsing              |              |                      | self-fields +        |
|    |                      |              |                      | optional children    |
|    |                      |              |                      | block + optional     |
|    |                      |              |                      | resources            |
| D3 | Two-light pip        | D2, C3       | `src/lib/parsers/joverse/NodeLights.svelte` | life-fit +           |
|    | rendering on node    |              |                      | active-state pips    |
|    |                      |              |                      | render with correct  |
|    |                      |              |                      | colors               |
| D4 | Children matrix in   | D2, A12, A13 | `src/lib/parsers/joverse/ChildrenMatrix.svelte` | Direct children's    |
|    | side panel/sheet     |              |                      | two lights +         |
|    |                      |              |                      | oldest-updated date  |
|    |                      |              |                      | shown                |
| D5 | Structured           | D2           | `src/lib/parsers/joverse/StatusEditor.svelte` | Dropdowns for        |
|    | `status.yaml` editor |              |                      | lights; dates        |
|    |                      |              |                      | auto-stamp on        |
|    |                      |              |                      | change; resources    |
|    |                      |              |                      | editable as line     |
|    |                      |              |                      | items                |
| D6 | Walk-up updater for  | D2, A8       | `src/lib/parsers/joverse/walkUp.ts` | On status.yaml save: |
|    | children block       |              |                      | rewrites parent      |
|    |                      |              |                      | children blocks;     |
|    |                      |              |                      | exits on no-op       |
|    |                      |              |                      | write; stops at      |
|    |                      |              |                      | symlinks             |
| D7 | Archive frontmatter  | D2           | `src/lib/parsers/joverse/Archive.svelte` | Shows                |
|    | rendering            |              |                      | `tried`/`outcome`/`captured-from` |
|    |                      |              |                      | when present         |
| D8 | Staleness fade on    | D3, E8       | `src/lib/parsers/joverse/NodeLights.svelte` | Pips fade when       |
|    | pips                 |              |                      | `*-updated` is past  |
|    |                      |              |                      | smoke-tested         |
|    |                      |              |                      | threshold            |
| D9 | Filter by light      | D3           | `src/lib/parsers/joverse/Filter.svelte` | Filter UI;           |
|    | state across graph   |              |                      | default-hide         |
|    | view                 |              |                      | both-green; other    |
|    |                      |              |                      | combinations         |
|    |                      |              |                      | toggleable;          |
|    |                      |              |                      | per-session, not     |
|    |                      |              |                      | persisted            |

## Phase E — Smoke-test calibration

Numbers intentionally absent from contract docs; set here via iteration.

| ID  | Tunable              | Validation method    |
|-----|----------------------|----------------------|
| E1  | Node-count budget    | Render a flow with   |
|     | per viewport-page    | 20+ children;        |
|     | (mobile, desktop)    | observe what fits    |
|     |                      | cleanly at 360px     |
|     |                      | wide and at 1280px   |
|     |                      | wide                 |
| E2  | Side panel max width | Render with full     |
|     | on desktop           | sheet content;       |
|     |                      | observe readability  |
|     |                      | vs graph space       |
| E3  | Bottom sheet max     | Render full child +  |
|     | height on mobile     | file lists; observe  |
|     |                      | scroll behavior      |
| E4  | Modal/dialog max     | Open send-to form on |
|     | dimensions           | both viewports       |
| E5  | Touch target sizes   | Mobile tap testing   |
|     |                      | on all interactive   |
|     |                      | surfaces             |
| E6  | Cold-open target for | Time first paint on  |
|     | 5–50 folder root     | desktop + mobile     |
| E7  | Click-to-readable    | Time click → MD      |
|     | target (cached)      | viewer ready         |
| E8  | Staleness fade       | Render with mix of   |
|     | threshold            | fresh + stale dates; |
|     |                      | pick threshold that  |
|     |                      | signals without      |
|     |                      | nagging              |
| E9  | Keyboard bindings    | Try candidates; pick |
|     | (back, up-to-parent) | what doesn't         |
|     |                      | conflict with        |
|     |                      | browser/OS shortcuts |
| E10 | Inbox saturation     | Joverse-side         |
|     | warning threshold    | concern; coordinate  |
|     |                      | with `/inbox-triage` |

## Active

- **2026-06-09 — producer-side session (flownote skill + data model); NodeCard UI slice counted as landed.** No new ferrinode code, but the slice the data serves is real and on disk: NodeCard renders `node.md` as the health card and the bones work (Walker shortcuts, node visual, panel, markdown trio, functional phone/desktop split). Tonight cleaned the first two categorically-clean floors (`compositor`, `bar`) + the branch `compositor-and-utilities` so the card has a real dataset to render; corrected the `flownote` skill (four contract fixes: branch/floor body shapes, file-is-spec-not-disk, happy-floors-stay-lean, archive-is-tag-addressable); pinned memory `ferrinode-one-engine-two-surfaces` (status.yaml IS a node; one engine over repos + life-flows; `node.md` presence is the opt-in; pain/repo are independent triage axes). This board + `Human-Smoke-4-14.md` are now **repo-local files**, not joverse symlinks (joverse root absent; survivors pulled from flownotes). See `Human-Smoke-2026-06-09.md`.
- **NodeCard — the "current card" — SMOKE-READY 2026-06-08 (not yet vouched).** The center main-view node representation is now a compact health card driven by `node.md`, per John's 2026-06-08 spec ("all life is a card"). When the focused folder carries a `node.md`, the center renders: title; a status line of **pain dot | repo dot | (i) | inbox tally? | to-test tally?** (four icon-scale slots, mobile-fit); an (i) disclosure for `last_touched` + `hypothesis`; subnode rows showing `name [pain dot][repo dot]` for any subnode **not** double-green, with double-green subnodes collapsed behind a "▸ N healthy" dropdown. Counts are **"beyond jsons"** — pending files in `inbox/` and `to-test/` excluding `*.json` index files (verified against the real tree: `compositor-and-utilities` → inbox 43, to-test hidden because its only content is `to-test.json`). New: `src/lib/node.ts` (tiny frontmatter + body-list parser, no YAML dep), `src/lib/components/NodeCard.svelte`, wired into `src/routes/+page.svelte` `.node-focus` slot. Degrades to the plain location header where no `node.md` exists, so the schema-blind core path is unchanged. **Contract flag:** this is joverse-shaped *decoration* (reads `repo_health`/`pain_health`/`subnodes`) landing ahead of the formal parser API (Phase C / C1 parser interface). It is hardcoded into the page, not routed through a registered parser — a deliberate, scoped deviation taken on John's direct steer that the card is the thing to get right first. Subnode health is read from the parent body list (a denormalized cache of each child's own `node.md`); keeping those in sync is the walk-up updater's job (D6), not the card's — drift is possible until then. `bun run build` clean; parser cross-checked against real `node.md`. See `Human-Smoke-2026-06-08.md`.
- **A5+ Node weight signal — SMOKE-READY 2026-06-03 (not yet vouched).** Folder nodes now show subtree weight, not just a `+`. Each folder carries a recursive `subtreeCount` (all visible files beneath it) and `inboxCount` (the subset under any `inbox/` dir — the cross-node triage trigger). Node label / `+more` dropdown / side panel / Walker all render `<subtree> · inbox <n>`, and folders are ordered **heaviest-first** so the on-canvas slice and the top of every list are the nodes to address. This extends the A5 `+` glyph (kept as the fallback for a drillable-but-fileless folder) and front-runs E10 (inbox saturation) as a schema-blind generic count, not joverse decoration. Backend: recursive `folder_stats` walk per listing in `src-tauri/src/lib.rs` — a deliberate, scoped break from IMPLEMENTATION.md's "no walk-ahead" rule, accepted because the verb (see heavy nodes from the top → address them) requires underlying-subtree info the declared-only model can't give. Cost is one full subtree walk per navigation (~700 files in flownotes, sub-second). `cargo check` + `bun run build` clean. See `Human-Smoke-2026-06-03.md`.
- A4 Viewer + editor path **passed human smoke 2026-05-31** (`Human-Smoke-2026-05-31.md`). Next human stop point is **A5 File mutation workflow** (file ops + visible watcher refresh).
- 2026-06-01 dependency/cross-app follow-up landed (no new ferrinode feature): marked ^17, registry extension dep, DayLight parity. See `Human-Smoke-2026-06-01.md` and the Status block.

### Next direction (lead, 2026-06-09 — slices TBD *with* John)

The surviving A5–A7 / B / C tasks are **demoted, not dead** — the real lead emerged once the node surface *and* the proof of available data both existed. New lead: **visualization-first** — design the sibling / child node views now that there's a categorically-clean dataset to render against (`compositor-and-utilities` is the first clean branch), then verify the already-functional phone/desktop split. The actual slices are **deliberately not pre-written**: visualization here is underspecified *by design* (no referent — see `CLAUDE.md`), so it gets sliced *with* John next session, each slice carrying its fourth-column human smoke as a proposal he confirms. Do not autocomplete a roadmap from priors.

### Next slice candidate — A4.1 formatting bar (requested)

- [ ] DayLight pull-up formatting bar over the editor. **Permanent on desktop widths; pull-up on mobile.** Requested by John 2026-05-31 after A4 smoke. Reference: `references/Daylight/src|lib|editor/EditorToolbar.svelte`. Not started. (Note: DayLight's own editor now has the extended-table render + content-routed edit surface as of 2026-06-01 — its `EditorToolbar.svelte` is the live reference.)

### A4 engine decisions (locked, human-vouched)

- **Viewer (A6)**: `marked@^17` + `marked-extended-tables@^2.0.1` (npm **registry**, not a local clone path — the earlier `../marked-extended-tables` was a reproducibility bug, fixed 2026-06-01). Extended-table grammar (colspan `|||`, rowspan `^|`, multi-row headers, percent widths) only survives a marked pipeline. The extension declares peer `marked >=3 <16`, but that is the maintainer's stated **test ceiling, not a real failure boundary** — measured PASS on marked 15/16/17. Don't pin on a declared range; re-run the four cases before assuming a future major breaks. Kept parity-close with DayLight (the version reference).
- **Editor (A7)**: milkdown WYSIWYG (`src/lib/editor/milkdown.ts`). milkdown reserializes via remark-gfm and would rewrite/drop extended-table grammar — so **WYSIWYG Edit is disabled outright** on files containing that grammar (`hasExtendedTables()` in `src/lib/markdown.ts`); Text is the edit path there.
- **Modes**: markdown = Read / Edit / **Text**; non-markdown text files = **Text-only**, no syntax highlighting (deliberate). Pane shortcuts **Ctrl-R/E/T/S** — Alt is reserved by the compositor.
- **Backend guards**: Rust `read_file`/`write_file`. read_file rejects >4 MiB, binary (NUL in first 8 KiB), and non-UTF-8 with clean errors so a bad pick can't crash the webview.
- **Layout**: center main layer swaps graph↔document; persistent side detail panel; Walker on Ctrl-W overlay. Clean desktop + mobile (panes stack).

Deferred follow-ups:
- **Lazy-load milkdown**: ~990 kB eager chunk; default mode is marked (tiny). Dynamic-import `MdEditor` so cold-open (E6) doesn't pay the WYSIWYG cost.
- Non-md files open from the side panel only, not as graph leaves (chosen scope).
- `_ferrinode-table-smoke.md` throwaway fixture in `~/syncthing/flownotes/` to delete.
- Desktop graph: add a basic (non-staggered) radial as the default desktop layout.
- Mobile node-body-vs-`+`-glyph tap split (A16); multi-root so parent nav can't climb above the root (A9).

## Blocked

- Phase D — blocked by joverse-side compliance with `joverse-layer-5-18.md`. Skills `/repo-route`, `/syncthing-sweep`, `/inbox-triage` must run; `status.yaml` population must be real before parser work meaningfully smoke-tests.
- Phase E — blocked per-row by the relevant A/B/D work landing first.

## Done (scaffold)

- [x] Implementation entry created in joverse
- [x] Repo scaffolded at `~/repos/ferrinode`
- [x] Nix flake created with WebKitGTK dependencies
- [x] Tauri + Svelte scaffold runs
- [x] Design system integrated (Flexoki theme, CSS variables)
- [x] Tauri webview rendering fixed (DayLight parity)
- [x] Theme toggle (light/dark) added to header with persistence
- [x] Skeleton v4 adopted (`@skeletonlabs/skeleton-svelte`); `app.css` rewired to import `src/styles/themes/*.css` (flexoki + ayu) instead of hand-rolled tokens; xyflow CSS overrides + health tokens removed; 4-way theme selector (flexoki/ayu × light/dark) on a throwaway shell page verifies the light-mode escape hatch. Build passes (`bun run build`). 2026-05-20.
- [x] A1/A2/A3 smoke passed: reusable `Walker.svelte`, one-level backend folder traversal, and `navigation.svelte.ts` rune/action state drive the smoke shell panes. Walker is a reusable picker component with generic callbacks for future graph/root/send-to use, not the app-state authority. `bun run build` and `nix develop -c cargo check` pass. GTK/WebKit native-control styling is deferred and documented in `Current-GTK-CSS-Headaches.md`. 2026-05-26.
- [x] A2 graph browsing smoke passed: Cytoscape GraphView, deterministic breadthfirst layout, five-child cap + `+N more` popover, locked pan/zoom, token-normalized colors. 2026-05-28. See `Human-Smoke-5-28.md`.
- [x] A3 node detail surfaces + graph readability smoke passed: A12 `NodeSheet` + A13 `NodePanel` over a shared `NodeDetail` (filename + root-relative dir path rows, Walker-style keyboard nav); active-pane switching (Ctrl-arrows), parent nav (button + Ctrl-Up); reworked node-focus location header; state-derived detail surfaces fix the stale-selection bug. Portrait **staggered radial** graph layout with label-fitted, name-wrapped nodes — mobile labels ~5px→~18px, validated by a headless-chromium cytoscape sizing sweep. `bun run build` clean. 2026-05-29. See `Human-Smoke-2026-05-29.md`.
- [x] A4 viewer + editor path smoke passed (A6/A7 + plain-text + layout): `MarkdownPane` replaces the ghost viewer. Markdown = Read (marked v15 + marked-extended-tables) / Edit (milkdown WYSIWYG) / Text; non-md text files (nix/yaml/json/txt/shell) = Text-only, no highlighting; WYSIWYG blocked on extended-table files. Pane shortcuts Ctrl-R/E/T/S. Rust `read_file`/`write_file` with >4 MiB + binary + non-UTF-8 guards. Center swaps graph↔document, persistent side panel, Walker on Ctrl-W; clean desktop + mobile. `bun run build` + `cargo check` clean. 2026-05-31. See `Human-Smoke-2026-05-31.md` and `status.yaml`.

## Pending swaps

- **Graph lib**: xyflow → Cytoscape.js — **executed**. GraphView runs on `cytoscape`; deterministic breadthfirst (landscape) + staggered radial (portrait). Residue: `package.json` still lists `@xyflow/svelte`; dead files `src/lib/joverse.ts`, `src/lib/components/FlowNode.svelte`, `ResizeHandler.svelte` still import it (unreferenced, inert) — remove in a cleanup pass. `cytoscape-popper` node cards not yet wired. References: `references/Cytoscape-Popover/`.

## Retired (prior F1–F17 IDs)

The old TASKBOARD's `F1`–`F17` are retired. Some underlying work survives and applies to Phase A/D — not credited as Done because the framing differs and the schema-blind reframing requires re-verification:

- Old F1 (parse `flow.md`) → reframe under D2 once A1/A2 lands
- Old F2 (flows as top-level nodes) → A4 (any folder as nodes) + D3 (joverse decoration)
- Old F3 (file watcher) → A11; existing implementation likely usable
- Old F4 (health/status coloring) → D3
- Old F5–F10 → split between A12/A13 (drill-down UI) and D3/D4/D5 (joverse decoration)
- Old F11–F17 (routing-aware Phase 4) → future joverse-parser extension; not in current slice

## Schema-blind core proof before Phase D

```sh
nix develop -c bun run tauri dev
```

Point ferrinode at `~/syncthing/flownotes/` (no joverse `status.yaml` present anywhere in this tree). Verify:

- Graph renders folder tree at viewport-fit
- Drill works: click (desktop) and tap (mobile)
- `+` glyphs appear on drillable folders only; terminals have none
- MD files open in viewer; edit + save round-trips to disk
- File ops work (copy, move, rename, mkdir, delete with confirm)
- Multi-root: drag a second folder in; both render independently
- Send-to (after Phase B): capture a fragment from one root; smart-match surfaces tail-matched destination in the other root as top result

If the above passes against a folder that has nothing to do with joverse, the schema-blind core is real. Only then does Phase D get to land.

## 2026-11-26 — Android APK (com.joverse.flownoter)

First phone build: `tauri android init`, flake gets the shared Nix Android SDK/NDK/JDK (DayLight's), all-files-access screen (StoragePermissionPlugin.kt from DayLight), phone root via `flownotes_root` (`~` = /storage/emulated/0 on Android), inset padding + theme-coloured bars in MainActivity, 48dp phone targets. APK `~/syncthing/flownoter-11-26.apk`; phone checks in `~/syncthing/flownoter-smoke-tests.md`. Status: built, unverified on the 9a.

## 2026-11-26 — phone follow-ups (11-26e smoke clear; F build)

| ID | What | Status | Human smoke |
|---|---|---|---|
| P1 | Launch without the loading screen: last focus + depth-2 neighborhood cached per device in localStorage (`flownoter-graph-cache`) after each scan, painted at mount, replaced by the full scan | built | John force-stops and relaunches: graph visible at once |
| P2 | "lists N · to-test has 0" note in In progress when the list has entries but to-test/ has no files and no trials | built | John looks at a node where it applies |
| P3 | In progress `repo X / pain Y` rendered as the two lights (na = hollow ring), card and note projection | built | same |
| P4 | Inbox / to test lists show the frontmatter `title:`, falling back to the filename | built | John opens the inbox pill |
| P5 | `scripts/android-apk.sh`: build + align + sign + copy in one command (README) | built, used for `flownoter-11-26f.apk` | pause |
