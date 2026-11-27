# ferrinode joverse parser — Data Layer Contract (2026-05-18)

The first parser against the ferrinode parser API (see `ferrinode-5-18.md`).

This file is also copied to `~/syncthing/joverse/joverse-layer-5-18.md` as the contract joverse data must satisfy. An agent loop can verify joverse-side compliance against this file directly.

## Detection

A folder matches the joverse parser when it contains `status.yaml` with at minimum a `life-fit:` field.

## Schema

```yaml
life-fit: yellow              # green | yellow | red | unknown
life-fit-updated: 2026-05-18  # ISO date
active-state: red             # green | yellow | red | unknown
active-state-updated: 2026-05-12

children:                     # computed by walk-up updater; do not hand-edit
  ferritor:
    life-fit: yellow
    active-state: red
    updated: 2026-01-04       # oldest of child's two dates

resources:                    # optional pointer list
  - kind: repo                # repo | skill | link
    path: ~/repos/ferritor
    role: primary             # primary | alternative | reference
  - kind: repo
    path: ~/repos/kyanite
    role: alternative
    state: in-testing
```

Self fields (`life-fit`, `active-state`, their `-updated` dates, `resources`) are operator-edited — from the ferrinode UI structured editor or directly in the file. The `children:` block is overwritten by the walk-up updater on every relevant save; never merged, never hand-edited.

### Semantics of the two lights

- **life-fit** — how the lived experience around this surface feels. Operator-declared. `red` is a legitimate stable state; the system does not nudge toward green.
- **active-state** — whether this surface is currently pulling weight. `green` = in active use, `yellow` = present but stalled, `red` = dust/dormant. Dust is allowed.

The 2x2 of the two lights is operator-read, not system-computed. ferrinode does not suggest verbs.

|                      | life green      | life red             |
|----------------------|-----------------|----------------------|
| **active-state       | leave alone     | architecture or      |
| green**              |                 | inherent-suck —      |
|                      |                 | rethink or accept    |
| **active-state red** | optional revive | response work        |
|                      |                 | plausibly helps — go |

The table is a reading aid for the operator, not a UI element. ferrinode does not render it.

## Folder convention

```
<node>/
  status.yaml
  scratchpad.md
  inbox/  to-test/  archive/
  <child-node>/    # zero or more, recursive
```

`considering/` is deliberately not part of the contract. Items either sit in `inbox/`, move to `to-test/`, or land in `archive/` with outcome frontmatter. Tree-walkers may warn on inbox saturation (≥7 items).

A folder without `status.yaml` is not a joverse node — it renders under ferrinode's default schema-blind contract. A joverse node missing one of the state folders is structurally incomplete; joverse-side validators may surface this. The parser itself does not require their presence to render.

### archive frontmatter (required for the durable index)

```yaml
---
tried: 2026-04                # YYYY-MM
outcome: rejected             # kept | rejected | inconclusive
captured-from: ~/syncthing/flownotes/.../source.md   # optional
---
[original content]
```

This makes the archive searchable as a "things already tried" registry rather than a dump.

## Node decoration

- Two traffic-light pips on the folder node: life-fit and active-state
- Older of the two `*-updated` dates shown on hover (desktop) or in the action sheet (mobile)
- Faded coloring when the relevant `*-updated` is older than 30 days
- When this node is the selected node, the side panel (desktop) or bottom sheet (mobile) renders a matrix of direct children's two lights + their oldest-updated dates
- A filter affordance over the graph view: toggle visibility by light state. Default-hide both-green so non-leave-alone nodes surface first. Filter state is per-session, not persisted.

The parent node renders only its own two lights. The children matrix is a separate panel surface — no rollup heuristic, no computed parent light from children state.

## Leaf decoration

- `status.yaml` opens in a structured editor: two dropdowns for the lights, dates auto-stamp on change, resources list editable as line items
- All other files (`scratchpad.md`, `inbox/*.md`, `archive/*.md`, etc.) use the default markdown viewer/editor

## Write hooks

- On `status.yaml` save: run walk-up updater
  - From the saved file, walk up the folder tree one level at a time
  - At each parent, rewrite its `children:` block from its direct children's yamls
  - Exit when a parent's computed block matches what's already on disk (no-op write short-circuits the walk)
  - Stop at symlinks; symlinked content lives in another root's authority
- All other writes: none

## Action additions

None. Light editing is the only schema-specific write surface, and it lives in the structured editor for `status.yaml`. No menu entries beyond the core file ops.

## What this parser does not do

- No inferred lights from git state, test state, or any other ambient signal
- No "intervention recommended" prompts or nudges
- No animations or attention-grabbing on stale data — staleness is shown via faded color only
- No cross-flow surfacing — that is an agent skill concern, not a parser concern
- No writes outside of `status.yaml` children-block propagation
- No special treatment of `implementations/` — that directory is not part of this contract; an implementation is a child node whose `resources:` points at a repo

## Compatibility note for joverse-side skills

`/repo-route`, `/syncthing-sweep`, and `/inbox-triage` are joverse-side concerns that produce the data this parser reads. They are not invoked by ferrinode. Their evolving contracts (e.g., `_routing/` files, scan reports) are renderable by future extensions of this parser but are not required for the two-light grid to work.
