# Human Smoke Test — 2026-06-01

Tester: John. Theme of session: **dependency hardening + cross-app parity**, not a
new ferrinode feature slice. Most work landed in **DayLight** (John's daily
task/planner app, separate repo, no closure contract of its own); the ferrinode
side was a dependency bump plus a measured confirmation that nothing else needed
to change.

## marked / extension dependency (ferrinode + DayLight)

| Item | Outcome | Verdict |
| --- | --- | --- |
| Extension works on current marked (not just authored version) | Measured PASS on marked 15, 16, 17 — colspan/rowspan/multi-row/percent. The `>=3 <16` peer range is a stated test ceiling, not a real boundary. | Confirmed by harness |
| --- | --- | --- |
| ferrinode marked bumped ^15 -> ^17 | Build clean; parity with DayLight (the version reference) | Pass |
| --- | --- | --- |
| marked-extended-tables moved local-path -> npm registry `^2.0.1` (both apps) | John caught the `../marked-extended-tables` path as a reproducibility bug; switched to registry. Both build clean. | Pass — John-flagged, fixed |
| --- | --- | --- |
| Stray `ferrinode-table-test` dep removed | Left over from version testing; gone from package.json + bun.lock | Pass |
| --- | --- | --- |
| ferrinode Text-mode y-axis fill | Verified by headless probe against the real pane chain: textarea fills (501px desktop / 481px mobile). Flex resolves because `.shell` is `height:100dvh`. No change needed. | Pass — no fix |

## DayLight changes (vouched by John on device this session)

| Action | Verdict |
| --- | --- |
| Extended tables render in preview (marked + extension) | Pass |
| --- | --- |
| Content-routed edit surface: extended-table files open as raw textarea, others milkdown WYSIWYG — silent, no toggle/warning | Pass |
| --- | --- |
| Editor broke (treeview/buttons dead) — undeclared `rawEdit` state | Fixed (was a missed declaration from a cancelled edit batch) |
| --- | --- |
| Raw textarea didn't fill (clipped) | Fixed via auto-grow action (height = scrollHeight on input/open), matching how milkdown's contenteditable fills; min-height:50vh floor. DayLight's chain is `min-h-screen`/indefinite, so this differs from ferrinode's flex fix — same symptom, different correct solution. |
| --- | --- |
| Preview rendered below text instead of replacing it | Fixed: `.raw-editor.hidden` specificity (display:block was beating shared `.hidden`) |
| --- | --- |
| Ctrl-E toggles preview <-> edit (handles WYSIWYG and raw-table modes) | Pass |

## What John observed / drove

- Caught the local-path dependency as non-reproducible ("why are you referencing
  an inline folder on my computer?"). Fixed to registry in both apps.
- Rejected version-pinning to the library's authored marked version as a lazy
  graft; insisted on measuring the real boundary. Measurement vindicated him.
- Drove the y-axis fix away from arbitrary numbers (50vh, 80vh, dvh-calc) toward
  matching the existing editor's own behavior; the screenshot of the element tree
  is what surfaced that milkdown fills by content auto-growth, not a height value.
- Confirmed the apps should be parity-close on shared libs (clean Nix builds;
  divergent build libs are painful on Nix), with **DayLight as the version
  reference / laggard**.

## ferrinode-side verification

- `nix develop -c bun run build` — clean on marked ^17 + registry extension.
- Text-mode fill confirmed by headless-chromium probe (not guessed).
- No ferrinode UI/behavior change beyond the dependency bump; the editor parity
  audit concluded nothing from DayLight needed porting back (ferrinode already had
  Ctrl-S/E/T/R + Esc, the WYSIWYG guard, and a correct flex fill).

## Cross-app principles recorded (memory)

- `a4-editor-decisions` — updated: registry dep, marked ^17, "don't pin to authored
  version" lesson.
- `daylight-extended-tables` — DayLight got the stack; content-routed edit surface;
  "don't depend on a local clone path"; DayLight = version reference.

## Still open / next

- A4.1 DayLight-style pull-up formatting bar in ferrinode (future slice; DayLight's
  live `EditorToolbar.svelte` is now the reference).
- Lazy-load milkdown (~990 kB eager chunk).
- `_ferrinode-table-smoke.md` throwaway fixture in `~/syncthing/flownotes/` — still
  used for DayLight smoke too; delete when both are done with it.
- Next ferrinode human gate remains **A5 file mutation workflow**.
