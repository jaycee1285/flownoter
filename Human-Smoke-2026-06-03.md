# Human Smoke — 2026-06-03

## Slice: folder-node weight signal (subtree total + inbox load)

**Problem (John's words):** at the top of a tree, heavy nodes look empty. A
folder whose entire load lives in a child `inbox/` (or deeper) showed only a name
and a `+`. "I can't see heavy nodes from the top and address them when nodes
don't give me underlying sub-folder information." `/inbox` is the recurring
trigger across nodes and needs to be visible fast.

**What landed (agent-verified, NOT yet human-vouched):**

- Each folder entry now carries two recursive numbers from the Rust backend:
  - `subtreeCount` — every visible file anywhere beneath the folder.
  - `inboxCount` — the subset living under any directory named `inbox` (the
    cross-node triage trigger).
- Rendered as `<subtree> · inbox <n>` (e.g. `210 · inbox 140`) on **all four**
  surfaces: the graph node label, the `+N more` dropdown, the side panel folder
  rows, and the Walker rows. A drillable folder with no files beneath it falls
  back to the old `+` glyph; a true terminus shows nothing.
- Folders are ordered **heaviest-first** everywhere — so the 5 on-canvas nodes
  and the top of every list are the ones worth addressing, not an alphabetical
  slice that buries the heavy ones behind `+N more`.

**Decision you made first (count semantics):** subtree total + inbox subset, as
the headline. Direct-files-only was rejected because it prints `(0)` on the
heaviest nodes.

## What the flownotes root should look like now

Measured against `~/syncthing/flownotes` (your default root). Top folders, in the
new heaviest-first order, with the label each node should show:

| Node | Node label should read |
| --- | --- |
| AI | `210 · inbox 140` |
| --- | --- |
| compergonomics | `121 · inbox 105` |
| --- | --- |
| RandomToyProjects | `105 · inbox 91` |
| --- | --- |
| agentic-coding | `85 · inbox 72` |
| --- | --- |
| personal-development | `62 · inbox 48` |
| --- | --- |

…and the lighter tail (`job-hunting 53 · inbox 39`, `other 39 · inbox 10`,
`devstack 30 · inbox 26`, `writing 10 · inbox 10`, `design 2 · inbox 2`, etc.)
follows in the `+N more` dropdown, still heaviest-first.

Drill into `AI` and you should see `models 46 · inbox 46`, `skillshooks 32 ·
inbox 32`, `inbox 28 · inbox 28`, `RAG 21`, `serving 14 · inbox 14`, etc. — i.e.
`AI/models` finally announces its 46-file inbox from one level up instead of
reading as empty.

## Run it

```sh
nix develop -c bun run tauri dev
```

## What to click / judge

1. **Root view, graph.** Do the heavy nodes (AI, compergonomics,
   RandomToyProjects) sit on-canvas, heaviest-first, each showing its count? Does
   the inbox number read as the trigger you actually scan for?
2. **Label density.** `210 · inbox 140` is a second line under the wrapped name.
   On the staggered-radial portrait layout and the landscape tree — is it
   readable, or too busy? Mobile especially.
3. **`+N more` dropdown** (click the root `+N more`): light tail, counts present,
   heaviest-first.
4. **Side panel** (right): child folder rows carry the same count pill. The pill
   was a fixed 20px circle (built for a single `+`); now it's a flexible pill —
   confirm `210 · inbox 140` fits cleanly and doesn't crowd the name.
5. **Walker** (Ctrl-W): folder rows show the same count.

## What might still be wrong / open calls for you

- **Count = all files, not md-only.** `subtreeCount` counts every non-dotfile
  (md + `node.md` + `status.yaml` + stray `.txt`…). If you want md-only weight,
  say so — it's a one-line backend change.
- **Ordering is now weight, not name.** This makes heavy nodes pop but breaks
  alphabetical muscle memory and means a node's on-canvas position shifts as its
  load changes. If spatial stability matters more than weight-first, I can revert
  ordering and keep only the counts.
- **Label format.** `210 · inbox 140` vs something terser (`210 ▸ 140`, or inbox
  as a colored badge instead of text). Pure feel — your call after seeing it.
- **Walk-ahead cost.** Backend now does one full recursive subtree walk per
  folder listing (sub-second on flownotes' ~700 files). On a much larger root it
  could be felt; if so, the fix is caching counts against the file-watcher
  (A11/B3) rather than recomputing per navigation. Not done yet.
- **Contract note:** this deliberately breaks IMPLEMENTATION.md's "detection
  reads the folder index; no walk-ahead required" rule. Flagged, not hidden — if
  you'd rather keep the core strictly declared-only and push counts behind a
  parser or an opt-in, that's a real alternative.

## Verification done

- `nix develop -c cargo check` — clean.
- `nix develop -c bun run build` — clean.
- Counts above cross-checked against `rg` measurements of the real flownotes tree
  (the Rust walk mirrors `rg --files` + an `inbox/` glob).
- **Not** run in the live app by me — your smoke is the gate.
