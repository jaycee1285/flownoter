# flownoter — design contract

The approved design lives on a canvas: **https://claude.ai/artifact/DCmwqhQNdbtEzBrUsZaoSC**.
It has three boards (Pixel 9a, half screen, full screen) and one shared graph component, all driven
by a real scan of `~/syncthing/flownotes`. This file records **what** the design is and **why** John
asked for each piece, so later changes keep the reasoning and not only the pixels.

**This is the target, not a description of the current code.** As of 2026-11-17, `src/` is still
the ferrinode-era UI (a cytoscape folder tree; README and CLAUDE.md still say ferrinode). The Rust
link layer (`src-tauri/src/graph.rs`, `scan_graph`) already exists; the UI described here doesn't
yet. flownoter is AGPL and started as a copy of ferrinode. ferrinode stays untouched, and code
flows into flownoter only.

This is John's most personal app. Read the "Why" lines before changing anything. Every rule below
was asked for explicitly. None of them are defaults to tidy away.

---

## 0. The ergonomics contract (applies to every app of John's, not just flownoter)

> The version that applies across all apps, including his son's (swiftype, transcrust), is the skill
> `~/.claude/skills/reverse-j-ui/SKILL.md`. It also covers the rule "don't fill empty space to look
> normal", the two-handed small-hands corollary, and the theming and font baseline. If this section
> and the skill disagree, the skill wins.

This section comes first because it outranks everything else. Gutters, button widths and pixel
values can be tuned later. **Where things go, and why, is the core principle**, and it isn't in
standard GUI conventions or model training.

### The reverse J

**Interaction arrives from the right side, at middle height.**
- **Phone:** one-handed and right-thumbed. The thumb's natural sweep is a **reverse J**: down through
  the middle of the screen and hooking toward the bottom right. A regular J feels unnatural. Even
  the usual mobile convention of one big button at the bottom right doesn't capture this.
- **Desktop:** the trackpad, the ThinkPad red dot and the mouse all follow the same thumb motion, and
  the pointer rests off to the right so it stays out of the way. It also comes in from the right at
  middle height.

**So the most useful controls live at right-middle, even when that looks unconventional.** Don't
"fix" them back into a top toolbar or a left sidebar.

### The touch line

- **On the phone, the top ~25.5% of the viewport is read-only:** the header plus the five body
  lines: 234 of 916px. The top of the first tappable target (the first graph pill) defines the line.
- **Desktop (half and full screen) uses half the phone fraction: 153px of 1200, about 12.75%.** A desktop-width band holds the same information in fewer rows. John tuned this by eye on the canvas, starting from 25.5% everywhere.

- **Nothing clickable goes above the line.** The title, the path, the health line, the theme name and
  the body text all live there as text.
- Anything that would naturally sit "up top" (a menu, Export to PDF, the breadcrumb) **gets a
  keyboard shortcut**, and its visible form either moves below the line or stays as non-clickable
  text. Example: a future Export to PDF goes into a menu and also gets Ctrl P.
- Below the line, controls are **right-aligned** (desktop) or sit on the **thumb's arc** (phone):
  the Note|Search bar, the Up/Search/Open row, the dropdown tabs.

### How it lands in flownoter

| Size | Read-only band (above the line) | Below the line |
|---|---|---|
| Pixel 9a | path (text), title, R/H, five body lines | stagger graph, then the Note\|Search bar, description and pills |
| Half (960×1200) | 153px: path, title, R/H, 3 body lines (720px, centered, justified) | graph 523px, then the bottom component 524px: right-aligned Up · Search · Open, description, right-aligned tabs |
| Full (1920×1200) | 153px three-column band: path and theme, title with body, counts with legend and keys | rail, graph, then a panel whose right-aligned controls sit at its top |

- On the phone, **Up is the parent's "↑" pill**, and the parent always gets a graph slot. The old
  back chevron sat above the line, so it became plain text.
- On desktop, Up is Ctrl ↑ or the Up button below the line.

**Before adding any control to any app, ask two questions.** Is it below the line? Is it on the
reverse-J path (right-middle)? If it can't be, it needs a keyboard shortcut.

---

## 1. The first principle: one vocabulary, read at a glance

The old UI was rejected as "legitimately ugly". The colors weren't the problem. Every surface had
been bolted on separately, with its own panel style, its own count format, and mono and sans fonts
mixed at random. The fix is a single visual vocabulary that means the same thing everywhere it
appears: graph, flows rail, connection rows, panels, phone pills.

| Mark | Meaning |
|---|---|
| **Disc** | A node. Outlined, larger disc = flow. Plain disc = node or subnode. Small hollow diamond = implementation. **Accent-filled disc = the focus.** |
| **Ring** around a disc | Stage counts as one segmented ring: **inbox** (theme blue, base0D), **to-test** (purple, base0E), **current** (green, base0B). No ring means nothing pending. |
| **Traffic lights** on top of the disc | **Top-left: `R` + circle = `repo_health`.** **Top-right: `H` + circle = `pain_health`** (or the single older `health:`). Green ok, orange strained, red pain. |
| **Edge line style** | Relation kind: solid accent = Edges (authored `touches`), faint solid = Parent/Children (folder containment), dashed = implementation, dotted = md-link. |

### Traffic lights, in detail

- **R is left and H is right.** John chose RH over HR on purpose: an R on the right side would invite
  reading it as "right". It must be at a glance, with no guessing. Never swap them.
- Each light is **1/3 of its disc's diameter**. On the Pixel 9a, both the light and its letter are
  1–1.5px smaller, because 1/3 reads heavy at phone size. Desktop may scale them up slightly; the
  focus disc gets +1px.
- The `R`/`H` letters use the **UI font (IBM Plex Sans) in the theme foreground** ("theme white"). They get no
  halo, outline or separate icon treatment. They always sit away from other text, so they act as a
  central icon that follows the same design theme as everything else. Tiny components follow the theme
  too. They never become a separate visual system.
- Lights are **always shown, green included**, wherever they can be computed. An older-schema node
  with only `health:` shows **H alone** on the right. A node with neither shows nothing.
- Where a glyph is too small for letters (phone pills, the 20px glyphs in list rows), keep **both
  dots on top in the same left/right order** and drop the letters.
- Panel text reads repo first: `repo ok · health strained`.
- If the graph renderer can't draw letters in Plex Sans (a canvas or cytoscape limitation), get as close
  as the renderer allows and move on. Don't block on it.

### Type and color

- **IBM Plex, three roles:**
  - **UI: IBM Plex Sans.** Labels, titles, buttons, the R/H letters.
  - **Body: IBM Plex Serif.** Any running prose longer than about 30 characters, and **all untagged
    markdown** (the rendered note body, hypotheses and descriptions).
  - **Code, numbers and anything that needs fixed width: IBM Plex Mono.** Counts, shortcuts, code.
  - The fonts live in `~/syncthing/fonts/`: `IBM Plex Sans Var-Roman.ttf` and
    `IBM Plex Sans Var-Italic.ttf` (from the `@ibm/plex-sans-variable@0.2.0` release),
    `IBM Plex Serif Var-Roman.ttf` and `IBMPlexMono-Regular.ttf`. Bundle them in the app; don't load
    them from a CDN. The canvas uses Google Fonts only because it can't load local files.
- Labels are set at a fixed pixel size and **never scale with zoom**. They never break mid-word;
  truncate with an ellipsis.
- **Colors come from `~/syncthing/themes/active.json`.** The app follows the synced theme. The header
  shows the theme's name ("nord · following active.json") instead of a picker.
- `accent` is the theme's accent: explicit `accent:`, otherwise base0D. The accent marks the focus,
  hover and Edges.
- **Strained uses base09 (orange)** and not yellow, because in nord the accent is yellow; a strained
  light must never be mistaken for the focus. Pain uses base08 (red).
- No debug readouts and no stale identity text (no "ferrinode", no "A3 smoke").

## 2. Graph behaviour (all sizes)

- The graph shows **the focused node's neighborhood, not the folder tree**. Edges come from the Rust
  link layer (`scan_graph`). Containment (Parent/Children) is derived from the folder tree, because
  authored links are sparse and most nodes would otherwise float alone.
- The layout is **held in place, not left to wander.** Neighbors sit on rings drawn as ellipses that
  fit the viewport. Depth-2 nodes fan out behind their parent. A short collision pass separates
  labels, but nothing leaves its ring. The same focus always produces the same picture. Notabase's
  `ForceGraph.tsx` and Noteriv's `GraphView.tsx` are the reference for look and constraint (canvas
  d3-force, degree-sized nodes, hover dimming).
- **Ranking of neighbors** (which ones show first): Edges, then implementation, then
  Parent/Children, then md-link. Ties go to the higher-degree node, then to id.
- **Hover** dims everything that isn't a neighbor of the hovered node to about 15% and lights its
  edges in the accent color. **Clicking refocuses**, and the nodes slide to their new positions.

## 3. Pixel 9a (412×916 CSS px), right-handed

**Why:** John's thumb works the midline of the screen. Actions are tied to the right side and the
vertical center. Reading material goes below the actions, because he reads it after acting, not
before. A ring of nodes wastes a 6-inch screen's height, and the notes don't need that much
vertical space.

**Vertical budget.** This is the baseline to build up from as the screen widens. It is John's
360×800 frame (the Pixel 9a seen at 95% zoom) scaled by ×1.144 to the 412×916 board:

| Section | 360×800 baseline | 412×916 board | Pixel 9a physical px |
|---|---|---|---|
| header + status line | 105 | 120 | 315 |
| five body lines | 100 | 114 | 300 |
| graph | 295 | 338 | 885 |
| bottom component | 295 | 338 | 885 |
| bottom margin | 5 | 6 | 15 |

**The graph and the bottom component are equal halves** of the height left after the header and the
five lines. Android system bars aren't counted yet; take them out of those two halves equally.

Top to bottom:
1. The path as plain text (not tappable; it is above the touch line), then the title, then the kind and the R/H line. **Up is the parent's "↑" pill** in the graph, which always gets a slot.
2. **Five hypothesis lines:** the node's `hypothesis`, in Plex Serif at 15/22, clamped to 5 lines.
   The canvas still shows the body's first paragraph here; that was superseded on 2026-11-17 (see
   section 8). Node bodies carry no prose paragraph.
3. **Staggered graph.** The top 5 neighbors become **pill-shaped buttons**, wider than a disc for
   touch, alternating **right, left, right…** with the first at the top right (thumb side). Pill
   centers are evenly spaced: `y = margin + i × (H − 2·margin) / (slots − 1)`. Here
   `slots = visible + 1` when a **"+n more ▾" pill** holds the undisplayed nodes as a dropdown, and
   that pill takes the last slot. **H is whatever height remains after the bottom section has been
   measured**, so the graph absorbs the leftover space. The focus disc sits at the center, between
   the two columns. Pills show the glyph without letters.
4. **Bottom component**, from here to the end of the list. **Action bar, placed above the description:** **Note** (a paper icon) takes 1/3 of the width, then
   a **2px vertical line in the theme foreground, as tall as the bar**, then **Search** taking 2/3.
   It's one rounded component.
5. **The `## Current` lines** from node.md (what John runs now). Decided 2026-11-17; the canvas
   still shows the hypothesis here.
6. Stage pills (inbox / to test / current).

There is no bottom button row. It was removed on purpose.

### Phone changes from use (John, 2026-11-24)

- **No hypothesis on the phone.** The band is the crumb, title and health line, sized to its
  content; the hypothesis lives in the node's note. The fixed 25.5% band left a blank gap above the
  graph whenever the hypothesis was short (compositor).
- **Where the nodes land is what matters, not where the band ends.** John touches only the nodes and
  reaches the top of five from the bottom of the screen, so the graph starts right under the title.
- **The graph takes the note's space while no note is open.** The bottom panel shrinks to its
  content (max half the space below the band) and the graph fills the rest, so nodes sit nearer the
  center. Opening a note splits the space in half again; at 768px and under the note opens in the
  bottom panel (at full width, a side panel of at most 440px).
- **Half height (split screen, under 640px tall):** neighbors show breadth as satellites, one per
  further neighbor (max 8), in the edge vocabulary: accent dot = Edges, faint dot =
  Parent/Children, muted dot = md-link, hollow diamond = implementation. Depth is at most 2 on
  every screen.

## 4. Half screen (960×1200, vertical split)

- Rows: a read-only band (153px: path, title, R/H, 3 body lines), the graph (523px), then the bottom component (524px). See section 0.
- **Relation names are written so a future agent can read them without John's vocabulary.** John
  says "part of" and "touches"; the UI says **Parent** and **Edges**. "Contains" became **Children**,
  to pair with Parent.
- **Up · Search · Open note are right-aligned at the top of the bottom component, at 75–80% of normal button size** (34px). They used to sit under R/H, but the touch line moved them below it.
  Each shows its shortcut on the button. Shortcuts must not clash with keys the app already uses:
  - **Ctrl O** opens the note. It is new and was unused.
  - **Ctrl ↑** goes up to the parent. It already existed.
  - **Ctrl W** jumps to a node. It already existed.
  - Other keys already in use: Ctrl H (help), Ctrl R/E/T/S (document modes and save), and the
    arrow keys and Enter in the graph. Update `ShortcutHelp.svelte` whenever a key is added.
- **The inbox / to test / current pills sit at the bottom right of that same button row**, not on a
  row of their own. That frees vertical space.
- **The description is 75% of the screen width (720px), centered and justified, with 12.5%
  gutters.**
- **Parent, Edges, Children… are pill dropdowns, and only one is open at a time.** Opening one
  closes the other. Each shows its count. The open list uses two columns.

## 5. Full screen (1920×1200)

- Three columns:
  - **Flows rail (300px):** each flow, with the focused node's path expanded.
  - **Graph (1180px):** depth 2, with a legend at the bottom left.
  - **Node panel (440px).**
- The panel follows the half-screen order: buttons under R/H, with the stage pills on the right (just
  the numbers at this width; the legend explains the colors), then the justified description.
- **Each relation section (Parent, Edges, …) collapses independently.** Counts stay visible whether
  a section is open or closed. An open section shows 5 rows, then a **"+n more" overhang row** that
  expands the rest.

## 6. Data mapping (what the UI reads)

| UI | Source |
|---|---|
| nodes and edges | `scan_graph` (`src-tauri/src/graph.rs`). Ledger edges become stage counts; wikilinks are dangling clipping junk and are dropped. |
| R light | `repo_health` |
| H light | `pain_health`, otherwise the older `health:` word. `good`→ok, `strained`→strained, `painful`→pain. |
| computed health | `GraphNode.health` = the node's `health:`, otherwise the worse of repo/pain |
| inbox / to test | count of files in `inbox/` and `to-test/` beyond the `*.json` indexes, otherwise the ledger counts |
| trials | `trials.jsonl` beside node.md (`read_trials`). **They open under the to test pill** (John, 2026-11-24), with the to-test captures: to test was the node's `## In progress (to-test)` md list, and a trial is a run of what's being tested. Newest first: date, verdict word, outcome. The pill's count stays the capture count. |
| current | the `## Current` list in node.md. **Currents have no ledger** (2026-11-17). |
| top lines (hypothesis) | `hypothesis`, otherwise `summary`, otherwise `purpose` |
| bottom section | the `## Current` lines |

The mockup's data is not made up. It is a real scan (68 nodes), produced with
`FLOWNOTER_GRAPH_DUMP=… cargo test live_scan -- --ignored`. The only derived parts are the containment
edges and the cleaned-up titles of implementations.

## 7. How John reviews (for whoever iterates next)

- His feedback is precise and spatial: fractions, pixels, which side, which hand. Apply it literally.
  When a number looks odd, the reason is usually at-a-glance reading or thumb reach. Ask before
  "fixing" it.
- Don't add views or buttons without checking with him first. Proposals go on the canvas; the app
  changes after he approves.
- Questions go last, numbered, each with a recommendation.
- Commits and pushes happen only when he asks. A push request means he has signed off.
- Show the change before describing it. He judges from screenshots and the canvas.

## 8. Open items

- About 22 older-schema nodes have only `health:`, so they show H alone. Adding `repo_health` and
  `pain_health` needs John's own values; draft them for his approval and never infer pain.
- The real build should replace the cytoscape folder tree with a constrained d3-force renderer that
  produces the layouts above.
- The theme should read `active.json` through a Rust command and respect the device capability file
  (`~/.config/theme-device.toml`).
- **Top lines show the hypothesis** (John, 2026-11-17): the hypothesis layer is what's being
  surfaced. The phone's five lines and the desktop's three should read `hypothesis`, not a body
  paragraph; node bodies carry no prose. The bottom component then needs something other than the
  hypothesis as its description. **Decided (John, 2026-11-17): the bottom section shows the `## Current` lines** (what John runs now), the one thing the phone shows nowhere else.
- **Currents have no ledger.** The ring's green "current" segment either counts the `## Current`
  lines or goes away.
