---
id: human-smoke-contract
kind: contract
authority:
  - taskboard-human-smoke-gates
mutates:
  - taskboard-active-gate
  - human-smoke-notes
  - status-yaml
observes:
  - README.md
  - IMPLEMENTATION.md
  - TASKBOARD.md
persists_to:
  - TASKBOARD.md
  - Human-Smoke-2026-05-26.md
  - Human-Smoke-5-28.md
  - status.yaml
depends_on:
  - smoke-shell
staleness_risks:
  - draft-smoke-ui-promoted-accidentally
entrypoints:
  - TASKBOARD.md
  - Human-Smoke-2026-05-26.md
  - Human-Smoke-5-28.md
  - status.yaml
---

# Human Smoke Contract

## Purpose
Records human smoke gates and the concrete observations John confirmed before later Phase A work proceeds.

## Draft Status
Draft gate process. The smoke target is intentionally about feel and state handoff, not final graph/editor UI.

## Scope of Touch
Safe to edit when changing:
- what the current smoke gate asks John to judge
- known temporary UI notes
- taskboard active/done slice status
- status summary after a smoke pass

Risky to edit when changing:
- phase order without updating TASKBOARD
- claims that a draft smoke surface is product-final

## Authority Notes
`TASKBOARD.md` is authoritative for gate status. `Human-Smoke-*.md` records what was asked or observed for a human run. `status.yaml` carries the compact resume state after a pass.

## The fourth column (per-slice human smoke)
The human smoke is planned *with each slice* as a fourth column — **ID | what it is | how to build it | human smoke (what John should see / do)** — not only as an end-of-session note. It is a planning agent's forward proposal of what would be useful for John to actually see when a slice lands, in one of three shapes: **pause** (agent-verifiable), a quick machine check John can run, or a real *"John confirms he can do / see / interact with X"* gate. Propose it; John confirms or rewrites it — the back-check against intent getting lost in translation. Full convention lives in `TASKBOARD.md` → "Slicing convention — the human smoke is the fourth column".

## Storage (2026-06-09)
`TASKBOARD.md`, `status.yaml`, and `Human-Smoke-*.md` live **repo-local** in `~/repos/ferrinode` (canonical-source is a separate, deferred question). The earlier joverse symlinks dangled when that root went absent; survivors were pulled back in as real files.

## Links
- [Smoke Shell](smoke-shell.md)
- [Feature Index](feature-index.md)
