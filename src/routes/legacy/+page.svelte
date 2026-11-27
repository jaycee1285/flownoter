<script lang="ts">
  import { onMount, tick } from 'svelte';
  import GraphView from '$lib/components/GraphView.svelte';
  import MarkdownPane from '$lib/components/MarkdownPane.svelte';
  import NodeCard from '$lib/components/NodeCard.svelte';
  import NodePanel from '$lib/components/NodePanel.svelte';
  import ShortcutHelp from '$lib/components/ShortcutHelp.svelte';
  import Walker from '$lib/components/Walker.svelte';
  import { activateEntry, configureRoot, goParent, navigation, openEntry, openFolder, type NavigationRoot } from '$lib/state/navigation.svelte';
  import { listFolder, type FolderEntry, type FolderListing } from '$lib/traversal';
  import { loadNodeDoc, type NodeDoc } from '$lib/node';
  import { listen } from '@tauri-apps/api/event';
  import { invoke } from '@tauri-apps/api/core';

  type Theme = 'flexoki-light' | 'flexoki-dark' | 'ayu-light' | 'ayu-dark';
  const THEMES: { value: Theme; label: string }[] = [
    { value: 'flexoki-light', label: 'Flexoki Light' },
    { value: 'flexoki-dark', label: 'Flexoki Dark' },
    { value: 'ayu-light', label: 'Ayu Light' },
    { value: 'ayu-dark', label: 'Ayu Dark' }
  ];
  const STORAGE_KEY = 'ferrinode-theme';
  const DEFAULT_ROOT = '/home/john/syncthing/flownotes';
  const ROOT: NavigationRoot = { name: 'flownotes', path: DEFAULT_ROOT };

  let theme = $state<Theme>('flexoki-light');
  let shortcutsOpen = $state(false);
  let graphPaneEl = $state<HTMLElement>();
  // The "main" center layer swaps between the graph and an open markdown file —
  // identically at any screen size. The side panel is the always-present node
  // detail surface; the graph returns on save/exit. Walker is a helper,
  // summoned over the center on Ctrl-W.
  let centerView = $state<'graph' | 'markdown'>('graph');
  let walkerOpen = $state(false);

  // Mirror the file-row format for the location header: leaf name left,
  // its parent directory (root-relative) right.
  const currentName = $derived.by(() => {
    const rel = navigation.currentNode.relPath;
    if (!rel) return navigation.root.name || ROOT.name;
    return rel.split('/').filter(Boolean).at(-1) ?? rel;
  });
  const currentParentRel = $derived.by(() => {
    const rel = navigation.currentNode.relPath;
    if (!rel) return '';
    const parts = rel.split('/').filter(Boolean);
    parts.pop();
    return parts.join('/');
  });
  const activePath = $derived(navigation.activeItem?.entry.absPath ?? '');
  const folderList = $derived(
    navigation.currentListing?.entries.filter((entry) => entry.kind === 'folder') ?? []
  );
  // Any opened file (markdown or plain text) feeds the document pane; the pane
  // shows the full trio for markdown and Text-only for everything else.
  const activeFile = $derived(
    navigation.activeItem && navigation.activeItem.entry.kind !== 'folder'
      ? navigation.activeItem.entry
      : null
  );
  const canGoUp = $derived(Boolean(navigation.currentListing?.parent));

  // The "current card": when the focused folder carries a node.md, its declared
  // health/hypothesis/subnodes decorate the center. No node.md → null, and the
  // center falls back to the plain location header. Counts are "beyond jsons":
  // pending items in inbox/ and to-test/, excluding the *.json index files.
  let nodeDoc = $state<NodeDoc | null>(null);
  let nodeInbox = $state(0);
  let nodeToTest = $state(0);

  async function countBeyondJson(dir: string): Promise<number> {
    try {
      const listing = await listFolder(dir);
      return listing.entries.filter(
        (entry) => entry.kind !== 'folder' && !entry.name.endsWith('.json')
      ).length;
    } catch {
      return 0; // dir absent → no tally
    }
  }

  $effect(() => {
    const path = navigation.currentListing?.path;
    if (!path) {
      nodeDoc = null;
      nodeInbox = 0;
      nodeToTest = 0;
      return;
    }
    let cancelled = false;
    void (async () => {
      try {
        const doc = await loadNodeDoc(`${path}/node.md`);
        if (!cancelled) nodeDoc = doc;
      } catch {
        if (!cancelled) nodeDoc = null;
      }
      const [inbox, toTest] = await Promise.all([
        countBeyondJson(`${path}/inbox`),
        countBeyondJson(`${path}/to-test`)
      ]);
      if (!cancelled) {
        nodeInbox = inbox;
        nodeToTest = toTest;
      }
    })();
    return () => {
      cancelled = true;
    };
  });

  // A subnode row drills into the matching child folder (subnodes are children).
  function openSubnodeByName(name: string): void {
    const entry = folderList.find((candidate) => candidate.name === name);
    if (entry) recenterToFolder(entry);
  }

  function applyTheme(next: Theme): void {
    theme = next;
    document.documentElement.setAttribute('data-theme', next);
    localStorage.setItem(STORAGE_KEY, next);
  }

  function handlePathChange(_event: { path: string; listing: FolderListing }): void {
    // Walker drove a listing load; nothing else to do here.
  }

  function handleActiveChange(event: { entry: FolderEntry; listing: FolderListing | null }): void {
    activateEntry(event.entry, ROOT);
  }

  // Recenter the graph onto a folder; the side panel tracks the new listing.
  function recenterToFolder(entry: FolderEntry): void {
    void openEntry(entry, ROOT);
    walkerOpen = false;
    centerView = 'graph';
  }

  // Selecting a file activates it and swaps the center to the markdown surface.
  function selectFile(entry: FolderEntry): void {
    activateEntry(entry, ROOT);
    centerView = 'markdown';
    walkerOpen = false;
  }

  // Save/exit from the document returns the center to the graph.
  function exitToGraph(): void {
    centerView = 'graph';
    void tick().then(() => graphPaneEl?.focus());
  }

  // Folders recenter the graph; files open the document. Same from the graph or
  // the side panel.
  function handleGraphOpen(entry: FolderEntry): void {
    if (entry.kind === 'folder') recenterToFolder(entry);
    else selectFile(entry);
  }

  function handleDetailOpen(entry: FolderEntry): void {
    if (entry.kind === 'folder') recenterToFolder(entry);
    else selectFile(entry);
  }

  function goUp(): void {
    void goParent(ROOT);
  }

  // Graph-pane keyboard nav: ←/→ move the highlighted folder, Enter recenters.
  function moveGraphSelection(direction: 1 | -1): void {
    if (!folderList.length) return;
    const index = folderList.findIndex((entry) => entry.absPath === activePath);
    const nextIndex =
      index === -1
        ? direction > 0
          ? 0
          : folderList.length - 1
        : Math.max(0, Math.min(folderList.length - 1, index + direction));
    activateEntry(folderList[nextIndex], ROOT);
  }

  function openActiveGraphFolder(): void {
    const entry = folderList.find((candidate) => candidate.absPath === activePath);
    if (entry) recenterToFolder(entry);
  }

  function isEditableTarget(target: EventTarget | null): boolean {
    const el = target as HTMLElement | null;
    if (!el) return false;
    return (
      el.tagName === 'INPUT' ||
      el.tagName === 'TEXTAREA' ||
      el.tagName === 'SELECT' ||
      el.isContentEditable
    );
  }

  onMount(() => {
    const stored = localStorage.getItem(STORAGE_KEY) as Theme | null;
    if (stored && THEMES.some((t) => t.value === stored)) {
      applyTheme(stored);
    } else {
      const prefersDark = window.matchMedia('(prefers-color-scheme: dark)').matches;
      applyTheme(prefersDark ? 'flexoki-dark' : 'flexoki-light');
    }
    configureRoot(ROOT);
    void openFolder(ROOT.path, ROOT);

    // Live refresh: the Rust watcher emits coalesced `fs-changed` batches. Re-list only the
    // visible folder (its node.md / counts re-derive from the listing via the effect above).
    let unlisten: (() => void) | undefined;
    let disposed = false;
    void (async () => {
      try {
        const un = await listen<{ root: string; paths: string[] }>('fs-changed', (event) => {
          const current = navigation.currentListing?.path;
          if (!current) return;
          const prefix = current.replace(/\/+$/, '') + '/';
          if (!event.payload.paths.some((p) => p === current || p.startsWith(prefix))) return;
          void listFolder(current)
            .then((listing) => {
              if (navigation.currentListing?.path === listing.path) navigation.currentListing = listing;
            })
            .catch(() => {});
        });
        if (disposed) un(); else unlisten = un;
        await invoke('watch_root', { root: ROOT.path });
      } catch {
        // not running under Tauri (plain vite) — no live refresh
      }
    })();

    const handleKeydown = (event: KeyboardEvent) => {
      if (event.ctrlKey && event.key.toLowerCase() === 'h') {
        event.preventDefault();
        shortcutsOpen = !shortcutsOpen;
        return;
      }

      // Ctrl-W summons/dismisses the Walker helper pane over the graph.
      if (event.ctrlKey && event.key.toLowerCase() === 'w') {
        event.preventDefault();
        walkerOpen = !walkerOpen;
        return;
      }

      // Escape unwinds the most-foreground surface first.
      if (event.key === 'Escape') {
        if (walkerOpen) {
          walkerOpen = false;
        } else if (shortcutsOpen) {
          shortcutsOpen = false;
        } else if (centerView !== 'graph') {
          exitToGraph();
        }
        return;
      }

      // Ctrl-Up walks to the parent folder.
      if (event.ctrlKey && event.key === 'ArrowUp') {
        event.preventDefault();
        goUp();
        return;
      }

      // Plain arrows/Enter drive the graph, and only while the graph is the
      // current main-layer view. The Walker/NodePanel own their key scopes.
      if (event.ctrlKey || event.metaKey || event.altKey) return;
      if (isEditableTarget(event.target)) return;
      if (centerView !== 'graph') return;

      if (event.key === 'ArrowRight') {
        event.preventDefault();
        moveGraphSelection(1);
      } else if (event.key === 'ArrowLeft') {
        event.preventDefault();
        moveGraphSelection(-1);
      } else if (event.key === 'Enter') {
        event.preventDefault();
        openActiveGraphFolder();
      }
    };

    window.addEventListener('keydown', handleKeydown);
    return () => {
      disposed = true;
      unlisten?.();
      void invoke('unwatch_root').catch(() => {});
      window.removeEventListener('keydown', handleKeydown);
    };
  });
</script>

<div class="shell">
  <header class="header">
    <div class="title-group">
      <h1>ferrinode</h1>
      <span class="subtitle">A3 node detail smoke</span>
    </div>
    <label class="theme-picker">
      <span>Theme</span>
      <select value={theme} onchange={(e) => applyTheme(e.currentTarget.value as Theme)}>
        {#each THEMES as t}
          <option value={t.value}>{t.label}</option>
        {/each}
      </select>
    </label>
    <button class="help-button" type="button" onclick={() => (shortcutsOpen = true)} aria-label="Show keyboard shortcuts">
      Ctrl-H
    </button>
  </header>

  <main class="workspace">
    <section
      class="graph-pane"
      class:doc-mode={centerView === 'markdown'}
      aria-label="Main surface — graph or open document"
      tabindex="-1"
      bind:this={graphPaneEl}
    >
      {#if centerView === 'markdown'}
        <MarkdownPane
          path={activeFile?.absPath ?? ''}
          name={activeFile?.name ?? ''}
          kind={activeFile?.kind === 'markdown' ? 'markdown' : 'file'}
          onExit={exitToGraph}
        />
      {:else}
        <div class="node-focus">
          {#if nodeDoc}
            <div class="focus-crumb">{currentParentRel || navigation.root.name || ROOT.name}</div>
            <NodeCard
              node={nodeDoc}
              inboxCount={nodeInbox}
              toTestCount={nodeToTest}
              onOpenSubnode={openSubnodeByName}
            />
          {:else}
            <div class="focus-location">
              <span class="loc-name">{currentName || 'No folder loaded'}</span>
              {#if currentParentRel}
                <span class="loc-path">{currentParentRel}</span>
              {/if}
            </div>
          {/if}
          <div class="focus-actions">
            <button class="parent-button" type="button" onclick={goUp} disabled={!canGoUp}>
              ↑ Return to parent
            </button>
            <button class="walker-button" type="button" onclick={() => (walkerOpen = true)}>
              Jump (Ctrl-W)
            </button>
          </div>
        </div>

        <GraphView
          listing={navigation.currentListing}
          activePath={navigation.activeItem?.entry.absPath}
          onActivate={(entry) => handleActiveChange({ entry, listing: navigation.currentListing })}
          onOpen={(entry) => handleGraphOpen(entry)}
        />
      {/if}
    </section>

    <aside class="detail-pane" aria-label="Node detail">
      <NodePanel
        listing={navigation.currentListing}
        {activePath}
        {canGoUp}
        active={true}
        rootPath={ROOT.path}
        onUp={goUp}
        onOpenFolder={handleDetailOpen}
        onOpenFile={handleDetailOpen}
      />
    </aside>
  </main>

  {#if walkerOpen}
    <div
      class="walker-overlay"
      role="dialog"
      aria-modal="true"
      aria-label="Jump to folder"
    >
      <button class="walker-scrim" type="button" aria-label="Close" onclick={() => (walkerOpen = false)}></button>
      <div class="walker-card">
        <Walker
          initialPath={ROOT.path}
          listing={navigation.currentListing}
          loadOnMount={false}
          rootName={ROOT.name}
          onOpenPath={(path) => openFolder(path, ROOT)}
          onPathChange={handlePathChange}
          onActiveChange={handleActiveChange}
          onOpen={(event) => handleDetailOpen(event.entry)}
        />
      </div>
    </div>
  {/if}

  <ShortcutHelp open={shortcutsOpen} onClose={() => (shortcutsOpen = false)} />
</div>

<style>
  .shell {
    display: flex;
    flex-direction: column;
    height: 100dvh;
    min-height: 0;
    background: var(--body-background-color);
  }

  .header {
    flex-shrink: 0;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    padding: 14px 20px;
    background: rgb(var(--color-hover-bg));
    border-bottom: 1px solid rgb(var(--color-hover-bg-strong));
  }

  .title-group {
    display: flex;
    align-items: baseline;
    gap: 12px;
    min-width: 0;
  }

  h1 {
    margin: 0;
    font-family: ui-monospace, 'Cascadia Code', monospace;
    letter-spacing: 0;
  }

  h1 {
    font-size: 20px;
    font-weight: 700;
  }

  .subtitle {
    font-size: 13px;
    color: rgb(var(--body-text-color));
  }

  .theme-picker {
    position: relative;
    display: inline-flex;
    align-items: center;
    gap: 8px;
    font-size: 13px;
    font-weight: 600;
  }

  .help-button {
    border: 1px solid rgb(var(--color-hover-bg-strong));
    border-radius: 6px;
    padding: 6px 10px;
    background: rgb(var(--color-hover-bg));
    color: rgb(var(--body-text-color));
    font: inherit;
    font-family: ui-monospace, 'Cascadia Code', monospace;
    font-size: 12px;
    font-weight: 700;
    cursor: pointer;
  }

  .help-button:hover,
  .help-button:focus-visible {
    background: rgb(var(--theme-selection-bg));
    border-color: rgb(var(--color-primary-400));
    outline: none;
  }

  .theme-picker::after {
    content: '';
    position: absolute;
    right: 12px;
    top: 50%;
    width: 7px;
    height: 7px;
    border-right: 2px solid rgb(var(--body-text-color));
    border-bottom: 2px solid rgb(var(--body-text-color));
    transform: translateY(-70%) rotate(45deg);
    pointer-events: none;
  }

  .theme-picker select {
    appearance: none;
    -webkit-appearance: none;
    accent-color: rgb(var(--color-primary-500));
    background-color: rgb(var(--color-hover-bg));
    color: rgb(var(--body-text-color));
    border: 1px solid rgb(var(--color-hover-bg-strong));
    border-radius: 6px;
    padding: 6px 30px 6px 10px;
    font: inherit;
    cursor: pointer;
    box-shadow: none;
  }

  /* Center main layer (graph ↔ document) + always-present detail side panel. */
  .workspace {
    flex: 1;
    min-height: 0;
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(280px, 360px);
  }

  .detail-pane {
    min-height: 0;
    overflow: hidden;
    padding: 16px;
    background: var(--body-background-color);
    border-left: 1px solid rgb(var(--color-hover-bg-strong));
    display: flex;
    flex-direction: column;
  }

  .graph-pane {
    min-width: 0;
    min-height: 0;
    padding: 20px;
    display: grid;
    grid-template-rows: auto minmax(0, 1fr);
    gap: 18px;
    overflow: hidden;
  }

  /* When a document is open the center is a single full-height pane. */
  .graph-pane.doc-mode {
    grid-template-rows: minmax(0, 1fr);
  }

  .graph-pane:focus {
    outline: none;
  }

  .node-focus {
    border: 1px solid rgb(var(--color-hover-bg-strong));
    border-radius: 8px;
    background: rgb(var(--color-hover-bg));
    color: rgb(var(--body-text-color));
  }

  .node-focus {
    padding: 18px;
  }

  .focus-actions {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    margin-top: 10px;
  }

  .parent-button {
    flex: 0 0 auto;
    border: 1px solid rgb(var(--color-hover-bg-strong));
    border-radius: 6px;
    background: rgb(var(--color-hover-bg));
    color: rgb(var(--body-text-color));
    padding: 6px 12px;
    font-family: ui-monospace, 'Cascadia Code', monospace;
    font-size: 13px;
    font-weight: 700;
    cursor: pointer;
  }

  .parent-button:hover:not(:disabled),
  .parent-button:focus-visible:not(:disabled) {
    background: rgb(var(--theme-selection-bg));
    border-color: rgb(var(--color-primary-400));
    outline: none;
  }

  .parent-button:disabled {
    cursor: not-allowed;
    opacity: 0.45;
  }

  .walker-button {
    flex: 0 0 auto;
    border: 1px solid rgb(var(--color-hover-bg-strong));
    border-radius: 6px;
    background: rgb(var(--color-hover-bg));
    color: rgb(var(--body-text-color));
    padding: 6px 12px;
    font-family: ui-monospace, 'Cascadia Code', monospace;
    font-size: 13px;
    font-weight: 700;
    cursor: pointer;
  }

  .walker-button:hover,
  .walker-button:focus-visible {
    background: rgb(var(--theme-selection-bg));
    border-color: rgb(var(--color-primary-400));
    outline: none;
  }

  /* Walker helper — summoned over the graph (Ctrl-W), not a permanent column. */
  .walker-overlay {
    position: fixed;
    inset: 0;
    z-index: 40;
    display: grid;
    place-items: start center;
    padding: 8dvh 16px 16px;
  }

  .walker-scrim {
    position: absolute;
    inset: 0;
    border: 0;
    background: rgb(0 0 0 / 0.35);
    cursor: pointer;
  }

  .walker-card {
    position: relative;
    width: min(560px, 100%);
    max-height: 84dvh;
    overflow: auto;
    padding: 16px;
    background: rgb(var(--color-hover-bg));
    border: 1px solid rgb(var(--color-hover-bg-strong));
    border-radius: 10px;
    box-shadow: 0 18px 48px rgb(0 0 0 / 0.32);
  }

  .focus-crumb {
    font-family: ui-monospace, 'Cascadia Code', monospace;
    font-size: 12px;
    font-weight: 600;
    color: rgb(var(--color-primary-600));
    margin-bottom: 10px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .focus-location {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 12px;
    min-width: 0;
  }

  .loc-name {
    min-width: 0;
    flex: 1 1 auto;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-family: ui-monospace, 'Cascadia Code', monospace;
    font-size: 20px;
    font-weight: 700;
  }

  .loc-path {
    flex: 0 1 auto;
    min-width: 0;
    max-width: 55%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    text-align: right;
    font-family: ui-monospace, 'Cascadia Code', monospace;
    font-size: 13px;
    font-weight: 600;
    color: rgb(var(--color-primary-600));
  }

  @media (max-width: 860px) {
    .header {
      align-items: flex-start;
      flex-direction: column;
      padding: 12px;
    }

    /* Stack the center and detail panel so neither is crushed at phone width. */
    .workspace {
      grid-template-columns: 1fr;
      grid-template-rows: minmax(0, 1.4fr) minmax(0, 1fr);
    }

    .detail-pane {
      border-left: 0;
      border-top: 1px solid rgb(var(--color-hover-bg-strong));
      padding: 12px;
    }

    .graph-pane {
      padding: 12px;
      gap: 12px;
    }

    .loc-name {
      font-size: 18px;
    }
  }
</style>
