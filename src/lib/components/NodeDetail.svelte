<script lang="ts">
  import { tick } from 'svelte';
  import type { FolderEntry, FolderListing } from '$lib/traversal';

  let {
    listing,
    activePath = '',
    canGoUp = false,
    active = false,
    rootPath = '',
    onUp,
    onOpenFolder,
    onOpenFile
  }: {
    listing: FolderListing | null;
    activePath?: string;
    canGoUp?: boolean;
    active?: boolean;
    rootPath?: string;
    onUp?: () => void;
    onOpenFolder?: (entry: FolderEntry) => void;
    onOpenFile?: (entry: FolderEntry) => void;
  } = $props();

  // Root-relative directory of a file, so a leaf in AI/Pi/inbox reads as
  // "AI/Pi/inbox" — the same frame of reference as the filename itself.
  function dirRelFor(entry: FolderEntry): string {
    const slash = entry.absPath.lastIndexOf('/');
    const dir = slash >= 0 ? entry.absPath.slice(0, slash) : entry.absPath;
    const root = rootPath.replace(/\/+$/, '');
    return dir.startsWith(root) ? dir.slice(root.length).replace(/^\/+/, '') : dir;
  }

  // Heaviest child folder first — same "address the load from the top" ordering
  // as the graph, so the panel and the canvas agree on what matters.
  const folders = $derived(
    (listing?.entries.filter((entry) => entry.kind === 'folder') ?? [])
      .slice()
      .sort((a, b) => b.subtreeCount - a.subtreeCount || a.name.localeCompare(b.name))
  );

  // Weight line for a child folder: subtree total + inbox subset, falling back
  // to the "+" drill glyph for a drillable-but-fileless folder.
  function countLabel(entry: FolderEntry): string {
    if (entry.subtreeCount > 0) {
      return entry.inboxCount > 0
        ? `${entry.subtreeCount} · inbox ${entry.inboxCount}`
        : `${entry.subtreeCount}`;
    }
    return entry.hasChildren ? '+' : '';
  }
  const markdownFiles = $derived(listing?.entries.filter((entry) => entry.kind === 'markdown') ?? []);
  const otherFiles = $derived(listing?.entries.filter((entry) => entry.kind === 'file') ?? []);
  const folderName = $derived(listing ? listing.path.split('/').filter(Boolean).at(-1) || '/' : '');
  // Flat keyboard order matches render order: folders, markdown, then files.
  const navEntries = $derived([...folders, ...markdownFiles, ...otherFiles]);

  let rootEl = $state<HTMLDivElement>();
  let activeRowId = $state('');

  // Keep the keyboard cursor seeded from external selection and always valid.
  $effect(() => {
    if (activePath && navEntries.some((entry) => entry.absPath === activePath)) {
      activeRowId = activePath;
    }
  });

  $effect(() => {
    if (!navEntries.some((entry) => entry.absPath === activeRowId)) {
      activeRowId = navEntries[0]?.absPath ?? '';
    }
  });

  $effect(() => {
    if (active) void focusActiveRow();
  });

  function openEntry(entry: FolderEntry): void {
    if (entry.kind === 'folder') onOpenFolder?.(entry);
    else onOpenFile?.(entry);
  }

  async function moveSelection(direction: 1 | -1): Promise<void> {
    if (!navEntries.length) return;
    const index = navEntries.findIndex((entry) => entry.absPath === activeRowId);
    const nextIndex =
      index === -1
        ? direction > 0
          ? 0
          : navEntries.length - 1
        : Math.max(0, Math.min(navEntries.length - 1, index + direction));
    activeRowId = navEntries[nextIndex].absPath;
    await focusActiveRow();
  }

  function openActiveRow(): void {
    const entry = navEntries.find((candidate) => candidate.absPath === activeRowId);
    if (entry) openEntry(entry);
  }

  async function focusActiveRow(): Promise<void> {
    await tick();
    if (!rootEl || !activeRowId) return;
    const escaped = window.CSS?.escape ? CSS.escape(activeRowId) : activeRowId.replace(/"/g, '\\"');
    rootEl.querySelector<HTMLElement>(`[data-detail-row="${escaped}"]`)?.focus();
  }

  function handleKeydown(event: KeyboardEvent): void {
    if (event.ctrlKey || event.metaKey || event.altKey) return; // page owns Ctrl-combos

    if (event.key === 'ArrowDown') {
      event.preventDefault();
      void moveSelection(1);
    } else if (event.key === 'ArrowUp') {
      event.preventDefault();
      void moveSelection(-1);
    } else if (event.key === 'Enter' || event.key === 'ArrowRight') {
      event.preventDefault();
      openActiveRow();
    }
  }

  function keyboardScope(node: HTMLElement): { destroy: () => void } {
    node.addEventListener('keydown', handleKeydown);
    return {
      destroy() {
        node.removeEventListener('keydown', handleKeydown);
      }
    };
  }
</script>

<div class="node-detail" aria-label="Current node detail" bind:this={rootEl} use:keyboardScope>
  {#if !listing}
    <p class="empty">No folder loaded.</p>
  {:else}
    <header class="detail-head">
      <button
        class="up-button"
        type="button"
        aria-label="Go to parent folder"
        onclick={() => onUp?.()}
        disabled={!canGoUp}
      >
        ↑
      </button>
      <span class="folder-name">{folderName}</span>
    </header>

    {#if folders.length}
      <section class="group" aria-label="Child folders">
        <h3>Folders <span class="count">{folders.length}</span></h3>
        <div class="rows">
          {#each folders as entry (entry.absPath)}
            <button
              class="row folder"
              class:active={activeRowId === entry.absPath}
              type="button"
              tabindex={activeRowId === entry.absPath ? 0 : -1}
              data-detail-row={entry.absPath}
              onclick={() => onOpenFolder?.(entry)}
            >
              <span class="row-name">{entry.name}</span>
              {#if countLabel(entry)}
                <span class="child-glyph" aria-label="Subtree weight">{countLabel(entry)}</span>
              {/if}
            </button>
          {/each}
        </div>
      </section>
    {/if}

    {#if markdownFiles.length || otherFiles.length}
      <section class="group" aria-label="Files">
        <div class="rows">
          {#each markdownFiles as entry (entry.absPath)}
            <button
              class="row file"
              class:active={activeRowId === entry.absPath}
              type="button"
              tabindex={activeRowId === entry.absPath ? 0 : -1}
              data-detail-row={entry.absPath}
              onclick={() => onOpenFile?.(entry)}
            >
              <span class="row-name">{entry.name}</span>
              <span class="row-path">{dirRelFor(entry)}</span>
            </button>
          {/each}
          {#each otherFiles as entry (entry.absPath)}
            <button
              class="row file muted"
              class:active={activeRowId === entry.absPath}
              type="button"
              tabindex={activeRowId === entry.absPath ? 0 : -1}
              data-detail-row={entry.absPath}
              onclick={() => onOpenFile?.(entry)}
            >
              <span class="row-name">{entry.name}</span>
              <span class="row-path">{dirRelFor(entry)}</span>
            </button>
          {/each}
        </div>
      </section>
    {/if}

    {#if !listing.entries.length}
      <p class="empty">Empty folder.</p>
    {/if}
  {/if}
</div>

<style>
  .node-detail {
    display: flex;
    flex-direction: column;
    gap: 14px;
    min-height: 0;
  }

  .detail-head {
    display: flex;
    align-items: center;
    gap: 10px;
    min-width: 0;
  }

  .up-button {
    flex: 0 0 auto;
    width: 34px;
    height: 34px;
    border: 1px solid rgb(var(--color-hover-bg-strong));
    border-radius: 6px;
    background: rgb(var(--color-hover-bg));
    color: rgb(var(--body-text-color));
    font-weight: 700;
    cursor: pointer;
  }

  .up-button:hover:not(:disabled),
  .up-button:focus-visible:not(:disabled) {
    background: rgb(var(--theme-selection-bg));
    border-color: rgb(var(--color-primary-400));
    outline: none;
  }

  .up-button:disabled {
    cursor: not-allowed;
    opacity: 0.45;
  }

  .folder-name {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-family: ui-monospace, 'Cascadia Code', monospace;
    font-size: 16px;
    font-weight: 700;
  }

  .group {
    display: flex;
    flex-direction: column;
    gap: 6px;
    min-width: 0;
  }

  h3 {
    margin: 0;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    font-family: ui-monospace, 'Cascadia Code', monospace;
    font-size: 11px;
    font-weight: 700;
    text-transform: uppercase;
    color: rgb(var(--body-text-color));
  }

  .count {
    font-size: 11px;
    font-weight: 700;
  }

  .rows {
    display: flex;
    flex-direction: column;
    gap: 4px;
    min-width: 0;
  }

  .row {
    width: 100%;
    min-height: 40px;
    border: 1px solid rgb(var(--color-hover-bg-strong));
    border-radius: 6px;
    padding: 8px 10px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    background: rgb(var(--color-hover-bg));
    color: rgb(var(--body-text-color));
    font-size: 14px;
    text-align: left;
    cursor: pointer;
  }

  .row:hover,
  .row:focus-visible,
  .row.active {
    background: rgb(var(--theme-selection-bg));
    border-color: rgb(var(--color-primary-400));
    outline: none;
  }

  .row:focus-visible {
    box-shadow: 0 0 0 2px rgb(var(--color-primary-500));
  }

  .row-name {
    min-width: 0;
    flex: 1 1 auto;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .row-path {
    flex: 0 1 auto;
    min-width: 0;
    max-width: 55%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    text-align: right;
    font-family: ui-monospace, 'Cascadia Code', monospace;
    font-size: 12px;
    font-weight: 600;
    color: rgb(var(--color-primary-600));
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

  .empty {
    margin: 0;
    color: rgb(var(--body-text-color));
    font-size: 14px;
  }
</style>
