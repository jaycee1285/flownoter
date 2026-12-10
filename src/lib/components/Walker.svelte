<script lang="ts">
  import { createEventDispatcher, onMount, tick } from 'svelte';
  import type { FolderEntry, FolderListing } from '$lib/traversal';

  type WalkerPathEvent = { path: string; listing: FolderListing };
  type WalkerEntryEvent = { entry: FolderEntry; listing: FolderListing | null };
  type GroupId = 'group:folders' | 'group:markdown' | 'group:files';
  type WalkerRow =
    | { id: GroupId; kind: 'group'; group: 'folders' | 'markdown' | 'files' }
    | { id: string; kind: 'entry'; entry: FolderEntry };

  let {
    initialPath,
    listing: externalListing = null,
    loadOnMount = true,
    rootName = 'local',
    tapOpens = false,
    onOpenPath,
    onPathChange,
    onActiveChange,
    onOpen,
    onError
  }: {
    initialPath: string;
    listing?: FolderListing | null;
    loadOnMount?: boolean;
    rootName?: string;
    /** Touch (flownoter Ctrl W): a click or Enter opens the row; arrow keys still only move. */
    tapOpens?: boolean;
    onOpenPath?: (path: string) => Promise<FolderListing>;
    onPathChange?: (event: WalkerPathEvent) => void;
    onActiveChange?: (event: WalkerEntryEvent) => void;
    onOpen?: (event: WalkerEntryEvent) => void;
    onError?: (event: { path: string; message: string }) => void;
  } = $props();

  const dispatch = createEventDispatcher<{
    pathchange: WalkerPathEvent;
    activechange: WalkerEntryEvent;
    open: WalkerEntryEvent;
    error: { path: string; message: string };
  }>();

  let pathText = $state('');
  let listing = $state<FolderListing | null>(null);
  let activeId = $state('');
  let loading = $state(false);
  let error = $state('');
  let foldersOpen = $state(true);
  let markdownOpen = $state(true);
  let filesOpen = $state(false);
  let loadToken = 0;
  let pathInput: HTMLInputElement;

  const folders = $derived(listing?.entries.filter((entry) => entry.kind === 'folder') ?? []);
  const markdownFiles = $derived(listing?.entries.filter((entry) => entry.kind === 'markdown') ?? []);
  const otherFiles = $derived(listing?.entries.filter((entry) => entry.kind === 'file') ?? []);
  const rows = $derived(buildRows());

  onMount(() => {
    pathText = initialPath;
    if (externalListing) {
      syncListing(externalListing, true);
    } else if (loadOnMount) {
      void loadPath(pathText);
    }
  });

  $effect(() => {
    if (externalListing) {
      syncListing(externalListing);
    }
  });

  async function loadPath(nextPath: string): Promise<void> {
    const trimmed = nextPath.trim();
    if (!trimmed) return;

    const token = ++loadToken;
    loading = true;
    error = '';

    try {
      if (!onOpenPath) {
        throw new Error('Walker has no folder loader');
      }
      const nextListing = await withTimeout(
        onOpenPath(trimmed),
        5000,
        `Folder read timed out for ${trimmed}`
      );
      if (token !== loadToken) return;

      syncListing(nextListing, true);
      emitPathChange({ path: nextListing.path, listing: nextListing });
      await focusActiveRow();
    } catch (err) {
      if (token !== loadToken) return;
      const message = err instanceof Error ? err.message : String(err);
      error = message;
      emitError({ path: trimmed, message });
    } finally {
      if (token === loadToken) {
        loading = false;
      }
    }
  }

  function withTimeout<T>(promise: Promise<T>, ms: number, message: string): Promise<T> {
    return new Promise((resolve, reject) => {
      const timeout = window.setTimeout(() => reject(new Error(message)), ms);

      promise
        .then(resolve)
        .catch(reject)
        .finally(() => window.clearTimeout(timeout));
    });
  }

  // Subtree weight + inbox subset for a folder row, falling back to the "+"
  // drill glyph for a drillable-but-fileless folder. Mirrors GraphView/NodeDetail.
  function countLabel(entry: FolderEntry): string {
    if (entry.subtreeCount > 0) {
      return entry.inboxCount > 0
        ? `${entry.subtreeCount} · inbox ${entry.inboxCount}`
        : `${entry.subtreeCount}`;
    }
    return entry.hasChildren ? '+' : '';
  }

  function selectEntry(entry: FolderEntry): void {
    activeId = entry.absPath;
    emitActiveChange({ entry, listing });
    if (tapOpens) emitOpen({ entry, listing });
  }

  function openSelected(): void {
    const entry = listing?.entries.find((candidate) => candidate.absPath === activeId);
    if (entry) {
      openEntry(entry);
    }
  }

  function openEntry(entry: FolderEntry): void {
    emitOpen({ entry, listing });
  }

  function goParent(): void {
    if (listing?.parent) {
      void loadPath(listing.parent);
    }
  }

  async function moveSelection(direction: 1 | -1): Promise<void> {
    if (!rows.length) return;

    const currentIndex = rows.findIndex((row) => row.id === activeId);
    const nextIndex =
      currentIndex === -1
        ? 0
        : Math.max(0, Math.min(rows.length - 1, currentIndex + direction));
    await activateRow(rows[nextIndex]);
  }

  function handleKeydown(event: KeyboardEvent): void {
    const target = event.target as HTMLElement | null;
    const isPathControl =
      target?.classList.contains('path-input') || target?.classList.contains('icon-button');

    if (event.ctrlKey && event.key.toLowerCase() === 'j') {
      event.preventDefault();
      pathInput?.focus();
      pathInput?.select();
      return;
    }

    if (event.ctrlKey && event.key === 'ArrowUp') {
      event.preventDefault();
      goParent();
      return;
    }

    if (event.ctrlKey && event.key.toLowerCase() === 'o') {
      event.preventDefault();
      openSelected();
      return;
    }

    if (isPathControl) {
      return;
    }

    if (event.ctrlKey && event.key === '1') {
      event.preventDefault();
      foldersOpen = !foldersOpen;
      return;
    }

    if (event.ctrlKey && event.key === '2') {
      event.preventDefault();
      markdownOpen = !markdownOpen;
      return;
    }

    if (event.ctrlKey && event.key === '3') {
      event.preventDefault();
      filesOpen = !filesOpen;
      return;
    }

    if (event.key === 'ArrowDown') {
      event.preventDefault();
      void moveSelection(1);
      return;
    }

    if (event.key === 'ArrowUp') {
      event.preventDefault();
      void moveSelection(-1);
      return;
    }

    if (event.key === 'ArrowRight' && activeId.startsWith('group:')) {
      event.preventDefault();
      setGroupOpen(activeId as GroupId, true);
      return;
    }

    if (event.key === 'ArrowLeft' && activeId.startsWith('group:')) {
      event.preventDefault();
      setGroupOpen(activeId as GroupId, false);
      return;
    }

    if (event.key === 'Enter') {
      event.preventDefault();
      const entry = listing?.entries.find((candidate) => candidate.absPath === activeId);
      if (entry) {
        selectEntry(entry);
      }
    }
  }

  function buildRows(): WalkerRow[] {
    const nextRows: WalkerRow[] = [];

    if (folders.length) {
      nextRows.push({ id: 'group:folders', kind: 'group', group: 'folders' });
      if (foldersOpen) nextRows.push(...folders.map((entry) => ({ id: entry.absPath, kind: 'entry' as const, entry })));
    }

    if (markdownFiles.length) {
      nextRows.push({ id: 'group:markdown', kind: 'group', group: 'markdown' });
      if (markdownOpen) {
        nextRows.push(...markdownFiles.map((entry) => ({ id: entry.absPath, kind: 'entry' as const, entry })));
      }
    }

    if (otherFiles.length) {
      nextRows.push({ id: 'group:files', kind: 'group', group: 'files' });
      if (filesOpen) nextRows.push(...otherFiles.map((entry) => ({ id: entry.absPath, kind: 'entry' as const, entry })));
    }

    return nextRows;
  }

  function firstRowId(nextListing: FolderListing): string {
    if (nextListing.entries.some((entry) => entry.kind === 'folder')) return 'group:folders';
    if (nextListing.entries.some((entry) => entry.kind === 'markdown')) return 'group:markdown';
    if (nextListing.entries.length) return 'group:files';
    return nextListing.path;
  }

  async function activateRow(row: WalkerRow): Promise<void> {
    activeId = row.id;

    if (row.kind === 'entry') {
      emitActiveChange({ entry: row.entry, listing });
    }

    await focusActiveRow();
  }

  function setGroupOpen(groupId: GroupId, open: boolean): void {
    if (groupId === 'group:folders') foldersOpen = open;
    if (groupId === 'group:markdown') markdownOpen = open;
    if (groupId === 'group:files') filesOpen = open;
  }

  function syncListing(nextListing: FolderListing, resetActive = false): void {
    listing = nextListing;
    pathText = nextListing.path;

    if (resetActive || !nextListing.entries.some((entry) => entry.absPath === activeId)) {
      activeId = firstRowId(nextListing);
    }
  }

  function toggleGroup(groupId: GroupId): void {
    activeId = groupId;

    if (groupId === 'group:folders') foldersOpen = !foldersOpen;
    if (groupId === 'group:markdown') markdownOpen = !markdownOpen;
    if (groupId === 'group:files') filesOpen = !filesOpen;
  }

  async function focusActiveRow(): Promise<void> {
    await tick();
    const escapedId = window.CSS?.escape ? CSS.escape(activeId) : activeId.replace(/"/g, '\\"');
    const row = document.querySelector<HTMLElement>(`[data-walker-row="${escapedId}"]`);
    row?.focus();
  }

  function keyboardScope(node: HTMLElement): { destroy: () => void } {
    node.addEventListener('keydown', handleKeydown);

    return {
      destroy() {
        node.removeEventListener('keydown', handleKeydown);
      }
    };
  }

  function emitPathChange(event: WalkerPathEvent): void {
    onPathChange?.(event);
    dispatch('pathchange', event);
  }

  function emitActiveChange(event: WalkerEntryEvent): void {
    onActiveChange?.(event);
    dispatch('activechange', event);
  }

  function emitOpen(event: WalkerEntryEvent): void {
    onOpen?.(event);
    dispatch('open', event);
  }

  function emitError(event: { path: string; message: string }): void {
    onError?.(event);
    dispatch('error', event);
  }
</script>

<section class="walker" aria-label={`${rootName} folder walker`} use:keyboardScope>
  <form
    class="path-row"
    onsubmit={(event) => {
      event.preventDefault();
      void loadPath(pathText);
    }}
  >
    <input
      bind:this={pathInput}
      class="path-input"
      bind:value={pathText}
      aria-label="Folder path"
      spellcheck="false"
      autocomplete="off"
    />
    <button class="icon-button" type="button" aria-label="Open parent folder" onclick={goParent} disabled={!listing?.parent}>
      ↑
    </button>
    <button class="icon-button" type="submit" aria-label="Open typed path" disabled={loading}>
      ↵
    </button>
  </form>

  {#if error}
    <p class="status error">{error}</p>
  {:else if loading}
    <p class="status">Reading folder...</p>
  {:else if listing}
    <div class="entry-list" aria-label="Folder contents">
      {#if folders.length}
        <button
          class:active={activeId === 'group:folders'}
          class="group-label"
          type="button"
          tabindex={activeId === 'group:folders' ? 0 : -1}
          data-walker-row="group:folders"
          onclick={() => toggleGroup('group:folders')}
          aria-expanded={foldersOpen}
        >
          <span>{foldersOpen ? '▾' : '▸'} Folders</span>
          <strong>{folders.length}</strong>
        </button>
      {/if}
      {#if folders.length && foldersOpen}
        {#each folders as entry (entry.absPath)}
          <button
            class:selected={activeId === entry.absPath}
            class="entry"
            type="button"
            tabindex={activeId === entry.absPath ? 0 : -1}
            data-walker-row={entry.absPath}
            onclick={() => selectEntry(entry)}
            ondblclick={() => openEntry(entry)}
          >
            <span class="entry-name">{entry.name}</span>
            {#if countLabel(entry)}
              <span class="child-glyph" aria-label="Subtree weight">{countLabel(entry)}</span>
            {/if}
          </button>
        {/each}
      {/if}

      {#if markdownFiles.length}
        <button
          class:active={activeId === 'group:markdown'}
          class="group-label"
          type="button"
          tabindex={activeId === 'group:markdown' ? 0 : -1}
          data-walker-row="group:markdown"
          onclick={() => toggleGroup('group:markdown')}
          aria-expanded={markdownOpen}
        >
          <span>{markdownOpen ? '▾' : '▸'} Markdown</span>
          <strong>{markdownFiles.length}</strong>
        </button>
      {/if}
      {#if markdownFiles.length && markdownOpen}
        {#each markdownFiles as entry (entry.absPath)}
          <button
            class:selected={activeId === entry.absPath}
            class="entry file"
            type="button"
            tabindex={activeId === entry.absPath ? 0 : -1}
            data-walker-row={entry.absPath}
            onclick={() => selectEntry(entry)}
          >
            <span class="entry-name">{entry.name}</span>
          </button>
        {/each}
      {/if}

      {#if otherFiles.length}
        <button
          class:active={activeId === 'group:files'}
          class="group-label"
          type="button"
          tabindex={activeId === 'group:files' ? 0 : -1}
          data-walker-row="group:files"
          onclick={() => toggleGroup('group:files')}
          aria-expanded={filesOpen}
        >
          <span>{filesOpen ? '▾' : '▸'} Files</span>
          <strong>{otherFiles.length}</strong>
        </button>
      {/if}
      {#if otherFiles.length && filesOpen}
        {#each otherFiles as entry (entry.absPath)}
          <button
            class:selected={activeId === entry.absPath}
            class="entry file muted"
            type="button"
            tabindex={activeId === entry.absPath ? 0 : -1}
            data-walker-row={entry.absPath}
            onclick={() => selectEntry(entry)}
          >
            <span class="entry-name">{entry.name}</span>
          </button>
        {/each}
      {/if}

      {#if !listing.entries.length}
        <p class="status">Empty folder.</p>
      {/if}
    </div>
  {/if}
</section>

<style>
  .walker {
    display: grid;
    grid-template-rows: auto auto minmax(0, 1fr);
    gap: 10px;
    min-height: 0;
    height: 100%;
  }

  .path-row {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 36px 36px;
    gap: 8px;
  }

  .path-input,
  .icon-button,
  .entry {
    border: 1px solid rgb(var(--color-hover-bg-strong));
    background: rgb(var(--color-hover-bg));
    color: rgb(var(--body-text-color));
    font: inherit;
  }

  .path-input {
    min-width: 0;
    border-radius: 6px;
    padding: 8px 10px;
    font-family: ui-monospace, 'Cascadia Code', monospace;
    font-size: 13px;
  }

  .icon-button {
    border-radius: 6px;
    font-weight: 700;
    cursor: pointer;
  }

  .icon-button:disabled {
    cursor: not-allowed;
    opacity: 0.45;
  }

  .entry-list {
    min-height: 0;
    overflow: auto;
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding-right: 2px;
  }

  .group-label {
    margin-top: 6px;
    border: 0;
    border-radius: 6px;
    padding: 6px 8px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    background: rgb(var(--color-hover-bg));
    color: rgb(var(--body-text-color));
    font-family: ui-monospace, 'Cascadia Code', monospace;
    font-size: 11px;
    font-weight: 700;
    text-transform: uppercase;
    cursor: pointer;
  }

  .group-label strong {
    color: rgb(var(--body-text-color));
    font-size: 11px;
  }

  .group-label:hover,
  .group-label:focus-visible,
  .group-label.active {
    background: rgb(var(--theme-selection-bg));
    color: rgb(var(--body-text-color));
    outline: 1px solid rgb(var(--color-primary-400));
    outline-offset: 0;
  }

  .entry {
    width: 100%;
    min-height: 36px;
    border-radius: 6px;
    padding: 7px 8px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    text-align: left;
    cursor: pointer;
  }

  .entry:hover,
  .entry:focus-visible,
  .entry.selected {
    background: rgb(var(--theme-selection-bg));
    border-color: rgb(var(--color-primary-400));
    outline: none;
  }

  .entry.file {
    background: rgb(var(--color-hover-bg));
  }

  .entry.file:hover,
  .entry.file:focus-visible,
  .entry.file.selected {
    background: rgb(var(--theme-selection-bg));
    border-color: rgb(var(--color-primary-400));
  }

  .entry.muted {
    color: rgb(var(--body-text-color));
  }

  .entry-name {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .child-glyph {
    flex: 0 0 auto;
    display: inline-grid;
    place-items: center;
    min-width: 20px;
    height: 20px;
    padding: 0 7px;
    border-radius: 999px;
    background: rgb(var(--color-primary-500));
    color: rgb(var(--color-on-primary));
    font-family: ui-monospace, 'Cascadia Code', monospace;
    font-size: 12px;
    font-weight: 700;
    white-space: nowrap;
  }

  .status {
    margin: 0;
    color: rgb(var(--body-text-color));
    font-size: 13px;
  }

  .error {
    color: rgb(var(--color-primary-600));
  }
</style>
