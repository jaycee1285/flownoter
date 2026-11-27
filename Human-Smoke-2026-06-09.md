# Human Smoke — 2026-06-09

## Session: the NodeCard UI slice + the data model that proves it — both count

Two halves of one slice, and **both matter**. The **UI node** — NodeCard, plus the
working bones (Walker, graph, panel, markdown trio) — is the core of the good idea
made visible: "all life is a card," branch out from there. The **producer** half
tonight ran the `flownote` skill against real data and cleaned two floors to
categorically-clean exemplars, so the card finally has a clean dataset to render.
No new app code changed *tonight*, but the UI slice this serves is real and on disk —
it gets **counted, not deferred**. "You can't test sibling-node visualization without
a clean data set; we have to create the data set." Tonight created the first of it.

## What John drove (human-in-the-loop smoke of the *skill* — this half IS vouched)

- Made every editorial call: health is a manual judgment for now; archived items
  shed `repo`/`pain`; collapse `archived-rejected`/`archived-replaced` → `archived`;
  archive is "considered, didn't adopt," not only "tried and dropped."
- Caught two agent errors live:
  1. keyd's url (`rvaiser` → **`rvaiya`**) — confirms url-as-KV must never be guessed.
  2. a misfiled implementation note — ferritebar is **current**, not archive; the
     loose stub folds into the live ledger entry, not the closet. (This was the
     deliberate "is there anything you see" check; it held.)
- Verdict: the skill's shape now matches John's model.

## What landed on disk (flownotes data — human-vouched)

- **`compositor/`** — clean floor: `node.md` (current = **labwc only**; sartwc +
  intentile → archive), `inbox/inbox.json` (keyd, kanata, nightshade — canonical
  urls), `archive/archive.json` (niri, sartwc, intentile). Loose `implementation-*.md`
  stubs distilled into entries and deleted.
- **`bar/`** — clean: ferritebar's note enriched with the real why-it's-green/green
  (50 MB-at-rest GTK bar, GTK coloring without the headaches, custom modules, we
  built it); `implementation-ferritebar.md` deleted; `vibepanel-assessment.md`
  distilled into the branch archive (HOLD + the D-Bus notification salvage path)
  and deleted.
- **branch `compositor-and-utilities/`** — `links.json` + `archive/archive.json`
  + `node.md` roster normalized to the archived shape; floor health cascade applied
  (compositor repo yellow→green, branch repo yellow→green).

## What landed in the skill contract (`~/.claude/skills/flownote/SKILL.md`)

Four corrections, each preventing a real agent failure mode:
1. **Branch vs floor body shapes** — `## Subnodes (repo / pain)` roster vs
   `## Current` + `## In progress`; floor must name its currents, branch must not.
2. **The file is the spec, not the disk** — don't reverse-engineer structure by
   ls/grep; the live tree is mid-migration.
3. **A happy floor is allowed to be lean** — demand-driven scaffolding; never
   drench a green/green converged node in backfilled research.
4. **Archive is tag-addressable, not folder-gated** — an entry with a `subnode`
   tag + url is complete; per-floor `archive/` folders are convenience the rollup
   materializes later.

## Memory pinned

`ferrinode-one-engine-two-surfaces` — `status.yaml` IS a node; ferrinode parses
repos and life-flows with one markdown engine; `node.md` presence is the opt-in;
pain/repo are independent triage axes.

## The UI slice (landed — counts) + its open vouch

The UI node slice is real, on disk, and the half this whole effort serves:
- **NodeCard** renders a `node.md` as the compact health card — title, four-slot
  status line (pain | repo | (i) | inbox? | to-test?), (i) disclosure, subnode rows
  with double-green collapse. The core of the good idea, made visible.
- **The bones work** (John's own read): Walker has keyboard shortcuts that start and
  stop from everywhere; the node looks fine; the panel is useful; the markdown
  viewer/previewer/editor all work (carried in from a prior app). A functional
  phone/desktop split already exists.

What's *not* yet done is the final human vouch: NodeCard is `smoke-ready /
human_verified: null` since 2026-06-08, and it now has clean exemplars to render
against. Next UI smoke, when John boots the app:

```sh
nix develop -c bun run tauri dev
```

- `compergonomics → compositor-and-utilities → compositor` → current = **labwc only**,
  archive invisible, inbox tally **3** (3 md beyond `inbox.json`).
- `→ bar` → ferritebar's enriched current line, pain/repo both green, no loose files.
- Branch roster dot for `compositor` → **repo-green / pain-yellow** after the cascade.

## Infra finding — needs John's call (NOT touched)

- `~/syncthing/joverse` is **entirely absent** on this machine. The repo's
  `TASKBOARD.md` and `Human-Smoke-4-14.md` symlinks point into it and **dangle**.
- A real (non-symlink) `TASKBOARD.md` (40 KB, 2026-06-08) survives at
  `~/syncthing/flownotes/personal-development/mindframe/implementations/ferrinode/`,
  with a `status.yaml` and Human-Smoke alongside. The board didn't fully die —
  only the joverse copy did.
- **Decision needed:** is joverse expected to re-sync (leave the symlinks, wait),
  or do we repoint them at the surviving flownotes copy? Repointing risks a
  divergent fork if joverse returns. Left untouched pending your call.
- `/traverse` (10-file architecture map) is fully intact in-repo, current, and
  itself node-shaped — the resilient backup held.

## The reset ("start from scratch")

The surviving board's remaining tasks (polish traversal, get UI right) are stale —
the real direction only emerged tonight from the data-model work. Next session
starts from: **visualization ideas now that the node surface + the proof of
available data both exist**, then verify the existing (functional) phone/desktop
split. Not yet written to a board, pending the joverse/symlink decision above.

## Verification done

- All JSON re-parsed valid; every inbox `file` ref resolves on disk.
- No ferrinode code ran; no UI observed by me — John's boot is the gate for the
  UI half. The skill half was driven by John in real time.
