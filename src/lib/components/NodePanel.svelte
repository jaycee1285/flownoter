<script lang="ts">
  import NodeDetail from '$lib/components/NodeDetail.svelte';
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
</script>

<aside class="node-panel" aria-label="Node detail panel">
  <NodeDetail {listing} {activePath} {canGoUp} {active} {rootPath} {onUp} {onOpenFolder} {onOpenFile} />
</aside>

<style>
  .node-panel {
    min-height: 0;
    height: 100%;
    overflow: auto;
    padding: 4px;
  }
</style>
