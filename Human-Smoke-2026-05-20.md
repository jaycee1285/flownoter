# Human-Smoke — 2026-05-20

**Slice:** Skeleton v4 theme adoption + theme switcher. **Status: approved (success-as-spec).**

John ran `nix develop -c bun run tauri dev` and switched through all four themes. The behavior below is what the slice is expected to produce going forward.

## Confirmed working

- **Skeleton v4 theming is live.** `app.css` imports Tailwind + the DayLight-derived token files (`flexoki-skeleton.css`, `ayu-skeleton.css`); no hand-rolled tokens, no xyflow CSS.
- **Four themes switch cleanly** from the header selector: Flexoki Light/Dark, Ayu Light/Dark. Selection persists across restarts (`localStorage`), defaults from `prefers-color-scheme`.
- **Light-mode escape hatch works** — light themes are bright and one selection away. This is the gating requirement for John to test on the brightness-limited laptop.
- **Contrast is readable in all four themes**, including both darks. Chrome (header, cards, select, subtitle) uses theme-aware semantic tokens (`--color-hover-bg`, `--body-text-color`, `--color-on-primary`), never raw `surface-N`.
- **Select is CSS-controlled** — `appearance: none`, theme-aware chevron, `accent-color` pinned to the theme primary.

## Known / accepted limitation

- **Native `<select>` hover tint is painted by the active GTK theme**, not ferrinode CSS — on WebKitGTK the OS theme bleeds into native form controls. John switched GTK themes and confirmed this is a GTK-level behavior. **Accepted as-is.** If it ever needs to go away, the lever is GTK-color detection (`references/Daylight/.../gtk-theme.ts` + `theme.rs`) or a non-native dropdown.

## Not in this slice (next)

- xyflow → Cytoscape dependency swap + remove dead xyflow files (lands with A4).
- A1–A3 on Skeleton: Walker, `currentNode` rune, schema-blind traversal.
