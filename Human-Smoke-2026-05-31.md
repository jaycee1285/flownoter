# Human Smoke Test — 2026-05-31

Tester: John. Surface: A4 viewer + editor path (A6/A7) — markdown viewer,
milkdown editor, plain-text editing across file types, center-swap layout,
desktop + mobile.

## What was run

```sh
nix develop -c bun run tauri dev
```

## What John vouched for (verified by use, not just shipped)

| Action | Surface | Verdict |
| --- | --- | --- |
| Open a markdown file → renders | MdViewer (marked + marked-extended-tables) | Pass |
| --- | --- | --- |
| Extended tables render (colspan `\|\|\|`, rowspan `^\|`, multi-row header, percent widths) | MdViewer, via `_ferrinode-table-smoke.md` fixture | Pass — smoke fixture confirmed |
| --- | --- | --- |
| WYSIWYG edit of prose, dirty dot, save, reopen persists | MdEditor (milkdown) | Pass |
| --- | --- | --- |
| Edit blocked on extended-table files (button disabled, routes to Text) | MarkdownPane guard | Pass — UI cannot break the render |
| --- | --- | --- |
| Text mode = raw markdown, full-height + scrollable | MarkdownPane Text mode | Pass (after y-axis fix) |
| --- | --- | --- |
| Pane shortcuts Ctrl-R / Ctrl-E / Ctrl-T / Ctrl-S | MarkdownPane | Pass — Alt failed (compositor reserves Alt); Ctrl works |
| --- | --- | --- |
| Open non-markdown files (nix/yaml/json/txt/shell) in Text-only, no highlighting | MarkdownPane `kind='file'`, side-panel file rows | Pass |
| --- | --- | --- |
| Edit + save a plain file round-trips to disk | fileio + Rust write_file | Pass |
| --- | --- | --- |
| Oversized (>4 MiB) and binary files refuse to open with a clean error | Rust read_file guard | Pass — no crash |
| --- | --- | --- |
| Center swaps graph ↔ document; Save/Esc returns to graph | +page main layer | Pass |
| --- | --- | --- |
| Side detail panel always present; folders recenter graph, files open document | NodePanel | Pass |
| --- | --- | --- |
| Walker summoned on Ctrl-W as overlay, not a permanent column | Walker overlay | Pass |
| --- | --- | --- |
| Ctrl-H help lists the document/global shortcut set | ShortcutHelp | Pass |
| --- | --- | --- |
| Whole loop on mobile width (graph + detail stacked) | +page responsive | Pass — "really clean on mobile as well" |

## What John observed

Slice passed end to end, desktop and mobile. The traverse → read → edit → save
loop is clean across both surfaces, which John called out as a notably nice
touch. Plain-text editing across file types works as the quick-fix surface
intended; crash guards hold against big/binary files.

## Decisions locked this slice

| Decision | Outcome |
| --- | --- |
| Viewer engine | marked v15 + local marked-extended-tables (peer range `>=3 <16`; do not bump marked past 15) |
| --- | --- |
| Editor engine | milkdown WYSIWYG, with extended-table grammar blocked from WYSIWYG to prevent corruption |
| --- | --- |
| Plain files | Text-only editor, no syntax highlighting (deliberate) |
| --- | --- |
| Pane shortcuts | Ctrl-, not Alt (compositor reserves Alt) |
| --- | --- |
| Layout | center swaps graph↔document; persistent side detail panel; Walker on Ctrl-W |

## Still open / next slices

- Pull-up formatting bar from DayLight: requested as a future slice — permanent
  on desktop widths, pull-up on mobile. Not in this slice.
- Lazy-load milkdown (~990 kB eager chunk; default view is marked, tiny).
- Non-md files open only from the side panel, not as graph leaves (chosen scope).
- `_ferrinode-table-smoke.md` is a throwaway fixture in `~/syncthing/flownotes/`
  — delete when no longer needed.

## Human-Smoke format note (per-row table delimiters)

(see CLAUDE.md) — every data row separated by a delimiter row.
