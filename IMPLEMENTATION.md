# ferrinode — Implementation Architecture

What an agent needs to know to build correctly against `README.md`. This file covers the non-obvious architectural commitments: shared state, the walker primitive, the parser API, the interaction contract, and viewport posture. Specific numbers (node-count budgets, viewport percentages, performance targets) are TASKBOARD items, tuned via smoke-test; they are intentionally not encoded here.

## Shared state — navigation runes

Main app navigation state lives in a shared Svelte rune/action module. Every consumer (graph, side panel, bottom sheet, viewer, editor shell) reads from this module instead of discovering location through the walker or parent page props.

```ts
// $lib/state/navigation.svelte.ts
navigation = $state({
  root: { name: string, path: string },
  currentNode: {
    absPath: string,  // full filesystem path
    rootName: string, // which registered root in ferrinode.json
    relPath: string,  // path within that root — the matching key for smart-match
    kind: 'folder' | 'markdown' | 'file',
  },
  currentListing: FolderListing | null,
  activeItem: { entry: FolderEntry, relPath: string } | null,
})
```

Navigation actions (`setCurrentListing`, `activateEntry`, `openEntry`, `openFolder`, `goParent`) are the mutation boundary for the main app. Updates propagate via reactivity. This module is the substrate that lets panels and editors stay simple, and lets send-to read the current relPath without scanning the filesystem.

## The walker — most-reused UI primitive

The same component renders four surfaces:

1. The graph view (folders as nodes, drill-arrow advances)
2. The registered-root picker (when adding a root)
3. The send-to destination picker
4. Any future parser's navigation surfaces

Walker structure:

- Path text field (editable, Svelte rune-captured; tapping resets cleanly)
- Item dropdown (scrollable list of files and folders at current path)
- Drill arrow (right-arrow key on desktop, tap arrow icon on mobile)

Build the walker as a first-class reusable picker component. It owns UI-local state: path input text, loaded listing, active row, collapsed groups, focus management, and later typeahead. It does not own main app navigation state.

Walker emits generic picker events:

- `pathchange` — a folder listing was loaded
- `activechange` — a folder/file row became active
- `open` — the active target was opened/confirmed

The main graph shell adapts those events into `navigation.svelte.ts` actions. A future send-to dialog can adapt the same events into `sendto.svelte.ts` destination state. The editor, panel, and graph must not call or read Walker internals.

## Multi-root and `ferrinode.json`

A registered root is a folder ferrinode knows about. Roots are added at runtime (drag-to-register) and persisted to a small config. Each root may carry a `ferrinode.json` declaring send-to targets and an optional schema hint.

## Interaction contract

### WebKitGTK styling posture

Tauri/WebKitGTK can let GTK theme CSS override native-looking app controls, including hover text, selected text, input outlines, buttons, badges, chips, cards, dividers, placeholders, and tables. App interaction state must not depend on native control paint being the visible source of truth.

For interaction-critical surfaces, ferrinode uses app-owned classes/data attributes for active, selected, focused, dirty, and disabled states. Native inputs are allowed where real text editing is needed, but their wrapper should carry the visible app focus/selection state. Buttons/list rows should use explicit reset styling and state classes rather than relying on GTK/WebKit defaults.

### Theme token constraints

Ferrinode's current themes are WCAG-tight in dark mode. Do not use alpha-modified body text colors such as `rgb(var(--body-text-color) / 0.68)` for emphasis; light mode may tolerate it, but dark mode can lose contrast quickly. Use full semantic text tokens and create hierarchy through typography, weight, spacing, and stable semantic tokens.

Avoid ad hoc ramp picks such as `--color-primary-100` for local state unless all shipped themes have been checked. Prefer app semantic tokens such as `--theme-selection-bg`, `--color-hover-bg`, `--color-hover-bg-strong`, `--body-background-color`, and `--body-text-color`. Draft UI must follow the same token discipline because smoke surfaces tend to become future component templates.

Use regular text sizes by default. Prefer `16px`; use `14px` only for compact secondary metadata that remains readable, often with stronger weight. Avoid smaller text in app UI unless a later mobile smoke test approves it. Keep font stacks to system defaults for now; do not add DejaVu Sans to component font families.

### Child-presence indicator

A `+` glyph on any folder node or list item indicates drillable children. No glyph = terminus. Detection reads the folder index; no walk-ahead required.

### Desktop

| Surface              | Click              | Right-click          | Drag               |
|----------------------|--------------------|----------------------|--------------------|
| Folder node in graph | Recenter; expand   | Context menu         | Initiate send-to   |
|                      | children in graph; | (rename, move, copy, |                    |
|                      | side panel shows   | mkdir, send-to,      |                    |
|                      | children + files   | delete)              |                    |
| `+` on folder node   | Recenter to that   | —                    | —                  |
|                      | child              |                      |                    |
| Side panel child     | Recenter to that   | Context menu         | —                  |
| item                 | child              |                      |                    |
| Side panel file item | Open in viewer     | Context menu         | Initiate send-to   |
| MD leaf in graph     | Open in viewer     | Context menu         | Initiate send-to   |
| Viewer (text         | passive            | —                    | Send-to affordance |
| selected)            |                    |                      | available          |

### Mobile

| Surface              | Tap                | Long-press          | Swipe back     |
|----------------------|--------------------|---------------------|----------------|
| Folder node in graph | Open bottom sheet: | Action sheet (file  | —              |
|                      | children + files   | ops)                |                |
| `+` on folder node   | Recenter to that   | —                   | —              |
|                      | child (push state) |                     |                |
| Sheet child item     | Recenter to that   | Action sheet        | —              |
|                      | child (push state) |                     |                |
| Sheet file item      | Open full-screen   | Action sheet        | —              |
|                      | viewer             | (includes send-to   |                |
|                      |                    | file-link)          |                |
| Viewer (text         | passive            | Action sheet → Send | Dismiss viewer |
| selected)            |                    | to                  |                |

### Panels are navigable, not readouts

Side panel and bottom sheet show one level at a time: this node's children (with `+` if they have grandchildren) and this node's editable files. Tapping a child pushes a new view. No nested trees inside the panel.

### Navigation keys

Back-to-last-opened and up-to-parent keyboard shortcuts exist on desktop. Exact bindings TBD via smoke-test.

## Send-to contract

Three user choices and one auto-stamped block. UI exposes all every time, mobile included.

1. **Source**: whole file (file-link only) OR selected text within a file.
2. **Destination**: the unified walker picker. Selection type implies write mode — folder selected = create new file at that folder; file selected = append to that file.
3. **User context**: free-text notes input. Always shown; may be empty.
4. **Backlink** — always stamped:
   - **Create**: standard frontmatter (`captured-from`, `captured-section`, `captured-at`), then user context, then captured content. Default filename `capture-<ISO>.md`, editable before commit.
   - **Append**: thematic break (`\n\n---\n\n`), then the same backlink block inline as a section preamble, then user context and captured content.

A switch statement on selection type handles the two writes.

### Smart-match ranking

When the send-to picker opens, compare `currentNode.relPath` against pre-walked indexes of other registered roots. Surface folders whose relPath shares a tail with the current (longest suffix wins) as the top results in the destination picker.

Pre-walked indexes are cached per-root and invalidated on file-watch event. Send-to open does a string compare against cache, not a filesystem walk.

The ergonomic payoff: send from `flownotes/compergonomics/compositor-and-utilities/...` and `flows/compergonomics/compositor-and-utilities/` is the top result, one tap away.

## Viewport posture

Mobile-first. Every surface is bounded by viewport.

**What "usable mobile" means here:** one-handed, in outdoor sunlight, with divided attention, answerable in a ~30-second glance — and showing the same truth desktop shows. "Renders at 360px" is necessary but not the bar. DayLight (same stack, shipped mobile-first) is the real-world legibility benchmark; match its felt readability, not just its breakpoints.

- Graph view always fits viewport. When a node has more children than fit, paginate horizontally into viewport-width pages (swipe mobile, arrows desktop).
- Side panels and bottom sheets are size-bounded; content scrolls internally.
- Modals and dialogs are bounded — never fullscreen on desktop; mobile may be full-sheet with explicit dismiss.
- Every layout decision answers "does this fit on the smallest target viewport first?"

## Performance posture

Targets are validated via smoke-test, not asserted.

- Cold-open to first paint is bounded; desktop is faster than mobile.
- Click-to-readable is sub-second on cached subtrees.
- File-watch propagation is fast after Syncthing settles.
- Lazy traversal: never walk more than current node + one level deep per user action.

## Parser API

A parser declares:

- **Detection** — predicate on a folder; does this parser apply
- **Node decoration** — extra visuals layered on the folder's graph node
- **Leaf decoration** — structured renderers for specific files (overrides default markdown view)
- **Write hooks** — side effects when matched files are saved
- **Action additions** — extra context-menu entries on matched surfaces

When no parser matches, the default render and interaction contract apply unchanged. A complete, useful product exists at the schema-blind layer.

The joverse parser is the first implementation. See `joverse-layer-5-18.md`.

## Editing posture

ferrinode edits markdown files. It does not run git, does not auto-commit, does not infer anything from filesystem state outside what is declared in files. Saves write to disk; downstream tooling (Syncthing, agents) handles the rest.

The walker exposes a single open-MD-at-a-time edit surface from any registered root — not a special `scratchpad.md` restriction. Schema parsers may add structured editors for specific files (e.g., joverse's `status.yaml` editor) without affecting default behavior.

## Trials (`trials.jsonl`)

A node folder may hold an append-only `trials.jsonl` (contract: `~/syncthing/templates/trials.md`).
`src-tauri/src/trials.rs` owns it: reads merge `.sync-conflict` copies by trial id and never
validate; `append_trial` validates, refuses duplicate ids, and writes one line under the
`dateModified` + length guard. The graph scan ignores trials. The Go twin in
`~/repos/mobilelinks/internal/harvest/trials.go` must keep the same rules.

## Read order for new agent sessions

1. `README.md`
2. This file
3. `TASKBOARD.md` (for current slice work)
4. `joverse-layer-5-18.md` (only if touching the joverse parser)
5. `CLAUDE.md` (stack, design system, build commands)

If anything in `CLAUDE.md` or implementation conflicts with this file, this file wins until John says otherwise.
