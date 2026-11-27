<script lang="ts">
  import NodeDetail from '$lib/components/NodeDetail.svelte';
  import type { FolderEntry, FolderListing } from '$lib/traversal';

  let {
    open = false,
    listing,
    activePath = '',
    canGoUp = false,
    rootPath = '',
    onUp,
    onOpenFolder,
    onOpenFile,
    onClose
  }: {
    open?: boolean;
    listing: FolderListing | null;
    activePath?: string;
    canGoUp?: boolean;
    rootPath?: string;
    onUp?: () => void;
    onOpenFolder?: (entry: FolderEntry) => void;
    onOpenFile?: (entry: FolderEntry) => void;
    onClose?: () => void;
  } = $props();

  function handleKeydown(event: KeyboardEvent): void {
    if (event.key === 'Escape') onClose?.();
  }
</script>

<svelte:window onkeydown={open ? handleKeydown : undefined} />

{#if open}
  <div class="sheet-layer" role="presentation">
    <button class="backdrop" type="button" aria-label="Dismiss detail sheet" onclick={() => onClose?.()}></button>
    <div class="sheet" role="dialog" aria-modal="true" aria-label="Node detail">
      <div class="grabber" aria-hidden="true"></div>
      <div class="sheet-body">
        <NodeDetail {listing} {activePath} {canGoUp} active={open} {rootPath} {onUp} {onOpenFolder} {onOpenFile} />
      </div>
    </div>
  </div>
{/if}

<style>
  .sheet-layer {
    position: fixed;
    inset: 0;
    z-index: 30;
    display: flex;
    flex-direction: column;
    justify-content: flex-end;
  }

  .backdrop {
    position: absolute;
    inset: 0;
    border: 0;
    padding: 0;
    background: rgb(0 0 0 / 0.42);
    cursor: pointer;
  }

  .sheet {
    position: relative;
    z-index: 1;
    max-height: 78dvh;
    display: flex;
    flex-direction: column;
    border-top-left-radius: 16px;
    border-top-right-radius: 16px;
    border: 1px solid rgb(var(--color-hover-bg-strong));
    border-bottom: 0;
    background: var(--body-background-color);
    box-shadow: 0 -12px 28px rgb(0 0 0 / 0.28);
    padding: 8px 16px calc(16px + var(--safe-area-bottom));
  }

  .grabber {
    flex: 0 0 auto;
    width: 44px;
    height: 4px;
    margin: 4px auto 12px;
    border-radius: 999px;
    background: rgb(var(--color-hover-bg-strong));
  }

  .sheet-body {
    min-height: 0;
    overflow: auto;
  }
</style>
