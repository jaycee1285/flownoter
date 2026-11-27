# Human Smoke — 2026-06-08

## Slice: NodeCard — the "current card" (node.md-driven health card)

**What you specified:** "All life is a card." The center main view becomes a
compact, health-gated card read from `node.md`. The downstream skill/differentiation
machinery doesn't matter until the *view* gives you something — so this slice is
just the card, against real data.

**What landed (agent-verified, NOT yet human-vouched):**

When the focused folder has a `node.md`, the center renders it as a card:

- **Title** (from frontmatter `title`).
- **Status line** — four icon-scale slots, built to fit a mobile card:
  - pain dot · repo dot (display order is **pain | repo**, matching your mock —
    note the body list stores `repo / pain`, the card transposes it)
  - **(i)** button → toggles a disclosure with `last_touched` + `hypothesis`
  - **inbox tally** (tray glyph + count) — shown only if count > 0
  - **to-test tally** (flask glyph + count) — shown only if count > 0
- **Subnode rows** — `name [pain dot][repo dot]` for every subnode **not**
  double-green. Double-green subnodes collapse behind a **"▸ N healthy"** dropdown.
- Clicking a subnode row drills into that child folder.
- **No `node.md` → unchanged.** The center falls back to the plain location header,
  so every non-decorated folder behaves exactly as before.

**Counts are "beyond jsons"** — files in `inbox/` and `to-test/` excluding `*.json`
index files. This is your rule, and the real data defines it.

## What `compergonomics/compositor-and-utilities` should show now

Measured against the real `node.md` and tree:

| Card element | Should read |
| --- | --- |
| Title | `Compositor and Utilities` |
| --- | --- |
| Status line | 🟡 pain · 🟡 repo · (i) · 🗂 43 · (no flask) |
| --- | --- |
| (i) opens | `last touched 2026-06-06` + the DE-heaviness hypothesis |
| --- | --- |
| Subnode: compositor | 🟡 pain · 🟡 repo (surfaced) |
| --- | --- |
| Subnode: system-utilities | 🟡 pain · 🟢 repo (surfaced) |
| --- | --- |
| Dropdown | `▸ 2 healthy` → bar (🟢🟢), input (🟢🟢) |
| --- | --- |

The to-test tally is **absent** because `to-test/` holds only `to-test.json` —
nothing beyond the index. inbox shows **43** (the 43 `.md` files; `inbox.json` excluded).

## Run it

```sh
nix develop -c bun run tauri dev
```

Then navigate the graph/side panel into
`compergonomics → compositor-and-utilities`.

## What to click / judge

1. **The card itself.** Is `pain | repo | (i) | inbox 43` actually four-icons-tight,
   or does it crowd on a phone-width card? This is the whole point — minimal space.
2. **Pain/repo order and color.** Confirm system-utilities reads **pain yellow,
   repo green** (not flipped). The transposition from the body list's `repo / pain`
   is the one place a silent bug could hide.
3. **(i) disclosure.** Tap it — does `last_touched` + hypothesis read as the right
   "what is this / when did I last touch it" without taking up face space when closed?
4. **Double-green collapse.** bar + input should be *hidden* under "▸ 2 healthy",
   leaving only the two that carry pressure on the face. Is that the right call, or
   do you want all subnodes always visible?
5. **Drill.** Click `compositor` → does it recenter into that child (which has its
   own node.md → its own card)?
6. **Fallback.** Navigate to a folder with no `node.md` (e.g. up to `AI/`) — you
   should get the old location header, nothing broken.

## What might still be wrong / open calls for you

- **This is decoration ahead of the parser API.** The card hardcodes a read of
  joverse-shaped fields (`repo_health`/`pain_health`/`subnodes`) into the page,
  not through the Phase C parser interface. Deliberate, on your steer — but it's
  real architectural debt: when C1 lands, this should move behind the registry.
- **Subnode health = the parent body list, not the children's own node.md.** The
  body `## Subnodes` list is a cache. If `compositor/node.md` says yellow but the
  parent body still says green, the card shows green. Syncing them is the walk-up
  updater's job (D6), not built yet.
- **Inbox/to-test counts are one level deep.** `countBeyondJson` lists the
  immediate `inbox/` dir and counts non-`.json` files. A nested inbox
  (`inbox/sub/file.md`) wouldn't be counted. flownotes inboxes are flat today, so
  43 is right — but a recursive count would need the backend (mirror `folder_stats`,
  excluding `.json`). Flagged, not done.
- **Two extra `list_folder` calls per node** (inbox + to-test) on top of the
  node.md read. Sub-ms on flownotes; caching against the watcher is the fix if ever felt.
- **Glyphs are inline SVG placeholders.** The tray (inbox) and flask (to-test) are
  hand-rolled; swap for real icons if they read wrong at card scale.
- **Tight/neighbor density not built yet.** You floated "siblings and children views
  are just the base card done tighter." This slice builds the focus density only.
  The tight variant (name + 2 dots + (i) + conditional tally, for graph neighbors)
  is the obvious next slice once the focus card feels right.

## Verification done

- `nix develop -c bun run build` — clean (Svelte compiler type-checks the new
  component + page wiring).
- Parser cross-checked against the real `node.md`: title, node pain/repo, and all
  four subnode rows (incl. the `repo / pain` → `pain | repo` transposition and the
  double-green split) print correctly. Throwaway check script removed.
- **Not** run in the live app by me — your smoke is the gate.
