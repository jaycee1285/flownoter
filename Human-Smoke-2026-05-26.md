# Human-Smoke — 2026-05-26

**Slice:** A1 Walker + node state. **Status: passed with deferred GTK/WebKit styling debt.**

Run:

```sh
nix develop -c bun run tauri dev
```

## Smoke result

- App opens to a rough ferrinode shell, not the old theme-only card demo.
- Left walker starts at `/home/john/syncthing/flownotes`.
- Typing a folder path and pressing Enter reloads the walker.
- Selecting folders/files updates the center focus area and right `Current Node` echo.
- Selecting a folder and pressing `Drill ->` advances one level.
- `Ctrl-H` opens the central keyboard shortcut list; `Esc` closes it.
- In the walker, `Enter` selects the active item; `Ctrl-O` opens the selected folder or markdown file.
- `ArrowUp` / `ArrowDown` move the active walker selection.
- Walker groups are collapsible and show counts: folders, markdown, files.
- The walker list is bounded and scrolls internally when a folder has many entries.
- Folders with visible children show `+`; terminal folders do not.
- Selecting a markdown file updates the ghost viewer handoff.
- Theme selector still works and persists.

## Architecture result

- Walker is reusable picker UI, not app-state authority.
- Main app location/listing state lives in `src/lib/state/navigation.svelte.ts`.
- Smoke shell panes read navigation state directly.
- GTK/WebKit native-control styling is deferred and tracked in `Current-GTK-CSS-Headaches.md`.

## Known temporary UI

- Center graph is a smoke placeholder, not Cytoscape.
- Right panel and viewer are ghost surfaces; markdown reading/editing lands later.
- Root registration is not implemented yet; the current root is hard-coded to flownotes for this smoke.
