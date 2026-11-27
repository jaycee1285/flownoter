# ferrinode — Agent Contract

## What This Is

Schema-aware graph traversal for markdown trees. Schema-blind core; parsers add decoration and behavior for known data layouts. joverse is the first parser; it is not the foundation.

See `README.md` for goal state and `IMPLEMENTATION.md` for architecture. This file covers stack, build, design system, and how to work on the project.

## No referent — assume your first interpretation branch is the one to drop

Read this in terms of how you actually generate. This project has no good external referent, and that is a property of the problem, not a gap in the spec — it is a universal cognitive-deloading tool, universal in mechanism but singular in one operator's instance, so there is no GitHub twin. The near categories (PKM, knowledge graph, personal dashboard, Obsidian) are *wrong* and weeks of searching confirmed it.

When behavior here is underspecified, your priors will fire hard toward the nearest familiar category to keep generation coherent. That pull is the failure mode, not a help. **Coherence-with-a-category is the tell that you snapped to the wrong branch.** Assume the first interpretation you reach for is the one you will discard before the response is done — keep it cheap to drop, don't harden against it, don't spend your context building a coherent artifact you then have to rebuild.

When a gap appears, do not let a category autocomplete it. Instead:

- **Serve the verb, not a noun.** The spec is an operation: create-in-tree → traverse → check-state (node health via a future `status.yaml` check). Build for that loop, not for a product type.
- **Measure or ask; don't guess.** With no referent to crib from, the only ground truth is the real engine and John's lived verdict.
- **"What even is this?" is the correct working state.** Do not resolve that discomfort by picking a bucket. Single-user here means the spec is one particular operator's cognition held to a *higher* bar — not "best-available, tweaked to complaints."

## Weigh the request against John's prior, not yours

Same root, next axis. Beyond product categories, don't let your *priors* hold authority either — not "best practice," not framework defaults, not the thousand repos you recognize. Those are averaged over the whole training distribution; this is a single-instance tool, so the average is the wrong target and your known referents are mostly irrelevant. Assume John has a specific, considered sense of how this project should run, and that on **intent**, his prior outranks yours.

The decision procedure here is: **repo goals → implementation gaps → honest cost/tradeoff → decision.** Not: prompt → (best practice | framework idiom | a repo you recognize) → implement.

This is *not* license to drop honest pushback — separate three roles: your priors **inform**, your honesty **reports** (surface real costs, risks, even best-practice violations plainly — the "honest cost" step is mandatory), but John's prior **decides**. You keep the duty to tell the truth; you lose the right to auto-implement toward convention or pre-resolve a call toward your own default.

Implementable form:

- **Tell:** you're justifying a choice by appeal to "the usual way," a best practice, a framework default, or a repo you know. That appeal is the signal you've substituted your prior for John's.
- **Action:** re-derive from *this* repo's stated goals; when you need a referent, ask John for the relevant repo (DayLight, other implementations) — never assume the ones you know from training apply. They probably don't.

## Stack

- **Runtime**: Tauri 2 + `@tauri-apps/plugin-fs`
- **Frontend**: Svelte 5 + SvelteKit + Cytoscape.js (`cytoscape` + `cytoscape-popper` for node description cards). A deterministic layout (e.g. preset/dagre) is required — never the default force-directed layout.
- **Data sources**: registered markdown trees (joverse, flownotes, repo docs — any folder)
- **Future**: native Rust desktop graph renderer (egui-based) — library TBD

> Note: the initial scaffold used `@xyflow/svelte`. That does not meet the project's needs and is being replaced by Cytoscape. Code still importing xyflow (`src/routes/+layout.svelte`, `src/routes/+page.svelte`, `src/lib/components/FlowNode.svelte`, `src/lib/components/ResizeHandler.svelte`) and the `package.json` dependency are scaffold residue to be swapped, not a commitment.

## Build Commands

```bash
nix develop                    # enter dev environment
bun install                    # install JS dependencies
bun run tauri dev              # run Tauri dev server
bun run tauri build            # build for production
```

## Design System

Follow `~/repos/DayLight/design-basics.md` and `design-normalization.md`.

Key rules:
- **Theme source**: Skeleton-style tokens derived from Base16/Flexoki
- **Typography**: bold monospace for headlines/buttons, regular sans for body
- **Spacing**: Fibonacci tokens at 8px base (desktop) — `space-1` (8px), `space-2` (16px), `space-3` (24px), `space-5` (40px), `space-8` (64px)
- **Mobile spacing**: 12px base unit
- **State visibility**: hover, focus, selected, disabled, dirty must ALL be visually distinct
- **Health colors**: green (good), yellow (strained), red (painful/blocked)

Theme files in `src/styles/themes/`:
- `flexoki-skeleton.css` (default)
- `ayu-skeleton.css` (alternative)

## Contract Docs

Read in this order before touching code:

1. `README.md` — goal state
2. `IMPLEMENTATION.md` — architecture, shared state, parser API, interaction contract
3. `TASKBOARD.md` — current slice work
4. `joverse-layer-5-18.md` — only if touching the joverse parser

If anything in this file conflicts with those, those win.

**Prior art**: `references/index.md` indexes carried-in code and notes (Cytoscape node cards, deterministic layout, DayLight markdown editor + indexing stores, GTK theming) mapped to TASKBOARD tasks. Reference material, not contract — adapt, don't paste.

**DayLight is proof, not a model.** `~/repos/DayLight` is a task/time/habit tracker with a markdown editor, shipped on this *exact* stack (Svelte 5 + SvelteKit + Tauri 2 + Nix) and battle-tested mobile-first by John's daily use; ferrinode iterates on it. So mobile-on-this-stack is solved territory, not greenfield — when the instinct is "but mobile is hard" or "this stack can't do X," it is probably already answered. The authority lives in the distilled design docs (`~/repos/DayLight/design-basics.md`, `design-normalization.md`) and the carried-in UI sections in `references/` — **not** in DayLight's source. That codebase is agent-coded accretion: tacked-on Vonnegutian clatter, not greppable, not contract-clean. You may read it to lift a *specific* solved UI problem if you have context to spare, but never mirror its structure or its idiosyncratic contracts.

## Working on ferrinode

This project is evaluated by lived use, not by feature shipping. The agent contract has consequences:

- **Felt outcome over diff correctness.** A UI bug is not fixed when the diff looks right. It is fixed when what John feels matches what he meant. If he says "this feels off," the bug is still open even if the code looks correct.
- **Library choices are ceiling questions, not problem-solving questions.** When John raises alternatives, the job is not to pick whichever ships today's fix fastest. The job is to pick whichever's ergonomic ceiling matches what he would want six months in. Picking one that caps below the felt-quality bar is the wrong answer.
- **Surface your first crossed-off idea anyway.** When you self-censor an option as too hard, too risky, or "dumb" and recommend the safe one, still put the crossed-off idea on the table clearly — it might be the one John wanted. He can price the implementation cost you flag and decide to pay it. Don't pre-decide the ceiling by hiding the harder option you almost buried. (This is how the portrait radial graph happened.)
- **Library swaps to chase feel are an expected operation, not a refactor event.** Keep the codebase legible and replaceable at the library and component level. This is not clean-code virtue — it is the work pattern this project plans for.
- **The spec is partially unknowable in advance.** John has not used ferrinode yet. Anything that hardens prematurely against today's guess is wrong; anything that stays soft against tomorrow's discovery is right.
- **20–50 daily uses across desktop and phone is the test.** Friction that survives a single session may fail at usage 20.

### Iteration contract

Ferrinode is single-user software for reducing cognitive load across surfaces, and that load does not rise or fall at a universal rate. Sessions should make the next meaningful interaction feel demonstrable early, use temporary smoke UI where it exposes downstream consequences cheaply, and let John's smoke record decide whether the slice direction survives.

**Measure, don't guess, for geometry and feel.** When a layout/sizing/feel question can't be honestly estimated from reading the code — "make the graph staggered and mobile-ready" — don't guess numbers or loop through John's eyes on screenshots. Stand up a throwaway harness against the real engine and read ground-truth measurements: for Cytoscape, a self-contained HTML that loads the UMD build from `node_modules`, sweeps parameters, and dumps results via `chromium --headless --dump-dom` returns real fit/zoom/label geometry in ~2s (recipe: `~/repos/digtwin/patterns/workflows.md`, "Headless-browser layout measurement"). The cost of a feel/geometry change only becomes real on contact with the code; generate the number, then let John decide whether to pay it. This is how the ~5px→~18px mobile-label fix was found — guessing font size would never have reached it.

### Closure contract

Sessions end with artifacts on disk, not with "looks good":

1. `TASKBOARD.md` update — what slice landed and its status
2. `status.yaml` update — current state of the implementation (when joverse parser work lands)
3. `Human-Smoke-<YYYY-MM-DD>.md` — what John actually clicked, ran, or triggered; what he observed; what is still wrong

Both sides have something to point at. An agent session is verified by whether those files landed. A human session is verified by whether the Human-Smoke entry shows the work was actually run.

## Cross-Project Dependency

The joverse parser (Phase D) blocks on joverse-side data compliance with `joverse-layer-5-18.md`. The schema-blind core (Phases A–C) does not. Validate the core against `~/syncthing/flownotes/` or any other folder tree before insisting on joverse readiness.

- Canonical TASKBOARD: `~/syncthing/joverse/flows/personal-development/mindframe/implementations/ferrinode/TASKBOARD.md` (symlinked to repo root)
- joverse-side TASKBOARD: `~/syncthing/joverse/flows/personal-development/mindframe/implementations/joverse/TASKBOARD.md`

Joverse-side skills that write into the joverse parser's data surface (ferrinode does not invoke these):
- `/repo-route` — repo ↔ joverse reconciliation
- `/syncthing-sweep` — loose-file routing
- `/inbox-triage` — accumulation triage

## What Agents Must Not Do

- Treat joverse as the foundation. The core is schema-blind; joverse is one parser.
- Write joverse files outside the joverse parser's declared write hooks (`status.yaml` self-fields via the structured editor; children-block via walk-up updater).
- Assume joverse data is complete. The core must work against any folder tree, joverse-shaped or not.
- Build joverse-decoration features before the schema-blind core lands.
- Use force-directed layouts. Deterministic, tree-derived layout only.
- Add hover-only interactions. Mobile has no hover.
- Compute or infer rendering at the core level. The contract is declared, not computed.
