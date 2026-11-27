# Path — 2026-05-11

## What This Is

Three skills that turn the joverse contract from a partially-enforced convention into a living system. They reconcile repos against flow/node routing, route loose syncthing material into the right inboxes, and triage inbox contents against history and current stack. Together they make ferrinode's graph trustworthy because the data underneath it is actively maintained instead of snapshotted.

## The Three Skills

### `/repo-route` — repo ↔ joverse reconciler

Reads `~/syncthing/joverse/routing-map.yaml` (the canonical replacement for the markdown routing map) and diffs it against `~/repos/*`. For every entry with `routed: false`, it scaffolds the joverse implementation folder from `templates/implementation/`, populates `status.yaml` and `TASKBOARD.md` from the repo if those exist (otherwise stubs them), and creates symlinks **out of joverse into the repo** per `sync-links.yaml` so the canonical files live in joverse and the repo gets a working view. An `--ongoing` mode walks `~/repos/` for directories absent from the YAML and asks per-repo whether to track, mark reference, or ignore. A `--validate` mode is read-only: it confirms symlinks resolve and `status.yaml` parses, appending broken or stale entries to `flows/<flow>/_routing/pending-impls.md` so drift surfaces inside the flow it belongs to rather than in a global ledger.

### `/syncthing-sweep` — loose-file router

Walks `~/syncthing/` (excluding `joverse/`, `TaskNotes/`, `Not-Traverse/`, `trash_bin/`, `flownotes/`) and classifies every file or folder by filename plus the first ~40 lines of content, matched against the known flow/node taxonomy. Three outcomes per item: route to a specific node's `inbox/` as a markdown stub with frontmatter pointing back at the original; mark as `Not-Traverse` and propose moving it under `~/syncthing/Not-Traverse/`; or, if ambiguous, log to the best-guess flow's `_routing/syncthing-bound.md` with candidate destinations for John to pick. Conversational chunking is the rule — 5–10 items per turn, no batch moves without confirmation, modeled on `/bookmarktriage`. Scan reports live under `joverse/syncthing-sweep-scans/` with a resumable cursor, so a 400-item folder can be processed across many sessions without losing state, and a `--path` flag lets the same skill be pointed at any folder on the machine once flow coverage is solid.

### `/inbox-triage` — accumulation triage

Operates at any scope — `--flow <id>`, `--node <flow>/<node>`, `--impl <id>`, or `--all` — and for each target loads `inbox/`, `considering/`, `to-test/`, and `archive/`. It cross-checks every inbox item against the corresponding `archive/` for title and content similarity (flagging "you already tried this — here's what happened"), and against `implementations/*/stack.md` for tool/library overlap (flagging "you already use Y for this — here's the comparison axis"). If an inbox holds ≥7 items, it prepends a circling-signal warning to the node's `scratchpad.md` so accumulation becomes a first-class operational signal instead of invisible drift. Output is a per-item proposal to move to `to-test/`, `considering/`, `archive/`, or delete; reports live under `joverse/inbox-triage-scans/` with the same resumable format `/syncthing-sweep` uses.

## Background — What This Is Trying to Fix

### What's Solid

- The flow/node/implementation shape already exists on disk in `~/syncthing/joverse/flows/` — 6 flows, ~30 nodes, ~25 implementation folders.
- The template contract is concrete: each implementation needs `implementation.md`, `status.yaml`, `sync-links.yaml`, `TASKBOARD.md`, `Human-Smoke-latest.md`, and the four state folders (`inbox/`, `to-test/`, `considering/`, `archive/`).
- The routing map (now `routing-map.yaml`) is John-corrected truth for which repo belongs to which flow node.
- `inbox-paths.txt` is a complete enumeration of the 58 capture surfaces.

### Where the Rot Lives

| # | Gap                  | Symptom              |
|---|----------------------|----------------------|
| 1 | Repo ↔ joverse drift | Many repos in the    |
|   |                      | routing map have no  |
|   |                      | matching             |
|   |                      | `implementations/<id>/` |
|   |                      | folder; several      |
|   |                      | existing impl        |
|   |                      | folders lack a full  |
|   |                      | template (missing or |
|   |                      | stale                |
|   |                      | `status.yaml`).      |
| 2 | Symlink contract     | `sync-links.yaml`    |
|   | unenforced           | exists in template   |
|   |                      | form but is not      |
|   |                      | wired up for any     |
|   |                      | repo — canonical and |
|   |                      | repo-side files      |
|   |                      | diverge silently.    |
| 3 | Syncthing root is a  | ~25 loose `.md`      |
|   | swamp                | files plus `AI/`,    |
|   |                      | `Marketing/`,        |
|   |                      | `themes/`, `walls/`, |
|   |                      | `Projects/`,         |
|   |                      | `Job_Career/`,       |
|   |                      | `Linux-NixOS/`, etc. |
|   |                      | Most is either       |
|   |                      | inbox-bound,         |
|   |                      | Not-Traverse, or     |
|   |                      | trash.               |
| 4 | Inbox saturation     | No mechanism detects |
|   | invisible            | circling (12         |
|   |                      | captures on one      |
|   |                      | idea), nor that an   |
|   |                      | inbox item           |
|   |                      | duplicates an        |
|   |                      | archived attempt.    |
|   |                      | The browser          |
|   |                      | extension drops      |
|   |                      | captures; nothing    |
|   |                      | closes the loop.     |
| 5 | Untracked new repos  | `outspoke`, `croft`, |
|   |                      | `kyanite`, `clack`,  |
|   |                      | `serverbar`,         |
|   |                      | `tryage-tui`,        |
|   |                      | `OpenPostings`, plus |
|   |                      | several with joverse |
|   |                      | folders but no       |
|   |                      | routing-map entry    |
|   |                      | (`echocheck`,        |
|   |                      | `transcrust`,        |
|   |                      | `dotagent`).         |

The problem isn't "we need more skills." The contract is half-enforced and the routing map is a snapshot rather than a living validator.

## Why This Shape Matches the Data

- **Locality preserved.** Drift surfaces inside the flow it affects (`flows/<flow>/_routing/`) rather than in a global TASKBOARD. When John is reviewing a flow in ferrinode, the relevant routing health is already in spatial scope.
- **4–9 rule respected.** Each flow has at most one `_routing/` folder with at most three short files. Nothing in this system asks the operator to scan a long flat list.
- **Self-validating.** Because routing state is YAML, ferrinode can render `routed: false` counts as a flow-level health signal directly — no separate dashboard layer.
- **No second-brain meta-layer.** The second brain *is* the flow tree. The skills only write into surfaces that already belong there (impl folders, `_routing/` files, scan reports under `joverse/*-scans/`). Nothing accretes a parallel ontology.
- **Resumable by design.** Scan reports carry a cursor, so large one-time cleanups (the syncthing root, a backlog of inboxes) can be done in small sessions without losing place — the same ergonomic that makes `/bookmarktriage` actually usable.
- **Agent-legible.** Every surface a skill writes to is plain markdown or YAML with a documented schema. An agent dropped into a future session can read `routing-map.yaml` and the per-flow `_routing/` files and reconstruct current state without re-running anything.

## Build Order

1. ✅ `routing-map.yaml` written at `~/syncthing/joverse/routing-map.yaml` (replaces the .md as canonical).
2. ✅ Skill contracts scaffolded under `~/.claude/skills/`:
   - `~/.claude/skills/repo-route/SKILL.md`
   - `~/.claude/skills/syncthing-sweep/SKILL.md`
   - `~/.claude/skills/inbox-triage/SKILL.md`
3. Run `/repo-route --init`; let symlinks settle; verify ferrinode reads cleanly.
4. `/syncthing-sweep` — biggest one-time cleanup; stabilizes the syncthing root and populates inboxes.
5. `/inbox-triage` — only valuable once inboxes carry real signal from `/syncthing-sweep` and bookmark routing.
6. Ferrinode Phase 4 (F11–F17 in TASKBOARD): surface routing-map/_routing/scan-report state in the graph.
