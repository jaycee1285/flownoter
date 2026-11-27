<script lang="ts">
  import { onDestroy, onMount } from 'svelte';
  import cytoscape, { type Core, type ElementDefinition, type NodeSingular } from 'cytoscape';
  import type { FolderEntry, FolderListing } from '$lib/traversal';

  let {
    listing,
    activePath = '',
    onActivate,
    onOpen
  }: {
    listing: FolderListing | null;
    activePath?: string;
    onActivate?: (entry: FolderEntry) => void;
    onOpen?: (entry: FolderEntry) => void;
  } = $props();

  let graphEl = $state<HTMLDivElement>();
  let cy: Core | null = null;
  let resizeObserver: ResizeObserver | null = null;
  let moreOpen = $state(false);
  let moreLeft = $state(12);
  let moreTop = $state(12);
  let zoomLevel = $state(1);
  let viewW = $state(0);
  let viewH = $state(0);

  const BASE_FONT_PX = 22;
  // Cytoscape scales label text with zoom, so on-screen size is base * zoom.
  const effectiveFontPx = $derived(BASE_FONT_PX * zoomLevel);
  let radial = $state(false);

  const VISIBLE_FOLDER_LIMIT = 5;
  // Heaviest-first so the on-canvas slice (and the top of the +more list) is the
  // nodes John needs to address; ties fall back to name for a stable layout.
  const folders = $derived(
    (listing?.entries.filter((entry) => entry.kind === 'folder') ?? [])
      .slice()
      .sort((a, b) => b.subtreeCount - a.subtreeCount || a.name.localeCompare(b.name))
  );
  const visibleFolders = $derived(folders.slice(0, VISIBLE_FOLDER_LIMIT));
  const hiddenFolders = $derived(folders.slice(VISIBLE_FOLDER_LIMIT));
  const folderByPath = $derived(new Map(folders.map((entry) => [entry.absPath, entry])));

  onMount(() => {
    renderGraph();
    if (graphEl) {
      resizeObserver = new ResizeObserver(() => handleResize());
      resizeObserver.observe(graphEl);
    }
  });

  onDestroy(() => {
    resizeObserver?.disconnect();
    cy?.destroy();
  });

  $effect(() => {
    listing;
    activePath;
    if (graphEl && !resizeObserver) {
      resizeObserver = new ResizeObserver(() => handleResize());
      resizeObserver.observe(graphEl);
    }
    renderGraph();
  });

  function renderGraph(): void {
    if (!graphEl || !listing) return;

    const width = graphEl.clientWidth || 640;
    const height = graphEl.clientHeight || 480;
    // Portrait viewports get the staggered-radial spray (spends vertical space
    // so labels stay readable); landscape keeps the top-down breadthfirst tree.
    radial = height > width;

    const style = window.getComputedStyle(document.documentElement);
    const bodyText = token(style, '--body-text-color');
    const hoverBg = token(style, '--color-hover-bg');
    const hoverStrong = token(style, '--color-hover-bg-strong');
    const primary = token(style, '--color-primary-500');

    cy?.destroy();
    cy = cytoscape({
      container: graphEl,
      elements: buildElements(listing, visibleFolders, hiddenFolders.length),
      minZoom: 0.2,
      maxZoom: 3,
      wheelSensitivity: 0.18,
      userPanningEnabled: false,
      userZoomingEnabled: false,
      boxSelectionEnabled: false,
      autoungrabify: true,
      style: [
        {
          selector: 'node',
          style: {
            label: 'data(label)',
            shape: 'round-rectangle',
            // Reverse idiom: the bubble hugs the (pre-wrapped) label + padding,
            // instead of fixed-size bubbles with tiny text floating inside.
            width: 'label',
            height: 'label',
            padding: 10,
            'background-color': hoverBg,
            'border-width': 1,
            'border-color': hoverStrong,
            color: bodyText,
            'font-family': 'ui-monospace, Cascadia Code, monospace',
            'font-size': BASE_FONT_PX,
            'font-weight': 700,
            'text-wrap': 'wrap',
            'text-max-width': 320,
            'text-valign': 'center',
            'text-halign': 'center',
            'overlay-opacity': 0
          }
        },
        {
          selector: 'node.root',
          style: {
            'background-color': hoverBg,
            'border-color': hoverStrong
          }
        },
        {
          selector: 'node.terminal',
          style: {
            'border-style': 'dashed'
          }
        },
        {
          selector: 'node.active',
          style: {
            'border-width': 3,
            'border-color': primary
          }
        },
        {
          selector: 'node.hover',
          style: {
            'border-width': 3,
            'border-color': primary
          }
        },
        {
          selector: 'node.drillable',
          style: {
            'text-outline-width': 0
          }
        },
        {
          selector: 'edge',
          style: {
            width: 1.5,
            'line-color': hoverStrong,
            'curve-style': radial ? 'straight' : 'taxi',
            'taxi-direction': 'downward',
            'target-arrow-shape': 'none'
          }
        },
        {
          selector: 'node:active',
          style: {
            'border-width': 3,
            'border-color': primary
          }
        }
      ],
      layout: { name: 'preset' }
    });

    runDeterministicLayout();
    registerEvents();
    fitGraph();
  }

  // Staggered-radial layout: parent centered, children fanned above/below in
  // alternating left/right slots. Run AFTER node creation so spacing is derived
  // from the measured label-fitted node sizes (no overlap, no guessed numbers).
  // Coordinates are virtual — cy.fit() rescales — so it stays deterministic.
  function applyRadialPositions(): void {
    if (!cy) return;

    let maxW = 0;
    let maxH = 0;
    cy.nodes().forEach((node) => {
      maxW = Math.max(maxW, node.outerWidth());
      maxH = Math.max(maxH, node.outerHeight());
    });

    const row = maxH * 1.35; // vertical pitch with breathing room
    const rx = maxW * 0.32; // gentle left/right stagger (free once height-bound)
    const count = visibleFolders.length;
    const aboveCount = Math.floor(count / 2);

    // Reading order top -> bottom: highest above-slot first, then below-slots.
    const slots: number[] = [];
    for (let k = aboveCount; k >= 1; k--) slots.push(-k);
    for (let k = 1; k <= count - aboveCount; k++) slots.push(k);

    cy.$id('current-folder').position({ x: 0, y: 0 });
    slots.forEach((slot, index) => {
      const side = index % 2 === 0 ? 1 : -1;
      cy.$id(visibleFolders[index].absPath).position({ x: side * rx, y: slot * row });
    });
  }

  function buildElements(
    currentListing: FolderListing,
    folderEntries: FolderEntry[],
    hiddenCount: number
  ): ElementDefinition[] {
    const rootId = 'current-folder';
    const rootName = currentListing.path.split('/').filter(Boolean).at(-1) ?? currentListing.path;
    const rootLabel = wrapLabel(rootName || '/');
    const elements: ElementDefinition[] = [
      {
        data: {
          id: rootId,
          label: hiddenCount ? `${rootLabel}\n+${hiddenCount} more` : rootLabel
        },
        classes: 'root'
      }
    ];

    for (const entry of folderEntries) {
      const label = wrapLabel(entry.name);
      const count = countLabel(entry);
      elements.push({
        data: {
          id: entry.absPath,
          label: count ? `${label}\n${count}` : label
        },
        classes: [
          entry.hasChildren ? 'drillable' : 'terminal',
          activePath === entry.absPath ? 'active' : ''
        ].join(' ')
      });
      elements.push({
        data: {
          id: `${rootId}->${entry.absPath}`,
          source: rootId,
          target: entry.absPath
        }
      });
    }

    return elements;
  }

  // Cytoscape's text-wrap only breaks on whitespace, so long folder names like
  // "compositor-and-utilities" never wrap and blow out the node width (which
  // rescales the whole graph down). Break on hyphens, then hard-wrap any segment
  // still longer than the cap. Measured: this ~doubles on-screen label size.
  // Node weight line: subtree total, with the inbox subset called out as the
  // triage trigger. Falls back to the "+" drill glyph for a drillable folder
  // that holds only (empty) subfolders, and to nothing for a true terminus.
  function countLabel(entry: FolderEntry): string {
    if (entry.subtreeCount > 0) {
      return entry.inboxCount > 0
        ? `${entry.subtreeCount} · inbox ${entry.inboxCount}`
        : `${entry.subtreeCount}`;
    }
    return entry.hasChildren ? '+' : '';
  }

  const WRAP_AT = 12;
  function wrapLabel(name: string): string {
    return name
      .replace(/-/g, '-\n')
      .split('\n')
      .map((segment) => hardWrap(segment, WRAP_AT))
      .join('\n');
  }

  function hardWrap(token: string, max: number): string {
    if (token.length <= max) return token;
    const parts: string[] = [];
    for (let i = 0; i < token.length; i += max) parts.push(token.slice(i, i + max));
    return parts.join('\n');
  }

  function runDeterministicLayout(): void {
    if (!cy) return;

    if (radial) {
      applyRadialPositions();
      cy.layout({ name: 'preset', animate: false, fit: false }).run();
      updateMorePosition();
      return;
    }

    cy.layout({
      name: 'breadthfirst',
      roots: '#current-folder',
      directed: true,
      avoidOverlap: true,
      nodeDimensionsIncludeLabels: true,
      spacingFactor: folders.length > 8 ? 1.05 : 1.25,
      animate: false
    }).run();
    updateMorePosition();
  }

  function registerEvents(): void {
    if (!cy) return;

    cy.on('tap', 'node', (event) => {
      const node = event.target as NodeSingular;
      if (node.id() === 'current-folder' && hiddenFolders.length) {
        moreOpen = !moreOpen;
        return;
      }

      const entry = folderByPath.get(node.id());
      if (!entry) return;

      moreOpen = false;
      onActivate?.(entry);
      onOpen?.(entry);
    });

    cy.on('mouseover', 'node', (event) => {
      (event.target as NodeSingular).addClass('hover');
      graphEl.style.cursor = 'pointer';
    });
    cy.on('mouseout', 'node', (event) => {
      (event.target as NodeSingular).removeClass('hover');
      graphEl.style.cursor = 'default';
    });
  }

  function openHiddenFolder(entry: FolderEntry): void {
    moreOpen = false;
    onActivate?.(entry);
    onOpen?.(entry);
  }

  function handleResize(): void {
    if (!graphEl) return;
    // Orientation flip changes the layout mode, so re-render; otherwise refit.
    const portraitNow = graphEl.clientHeight > graphEl.clientWidth;
    if (portraitNow !== radial) renderGraph();
    else fitGraph();
  }

  function fitGraph(): void {
    window.requestAnimationFrame(() => {
      if (!cy || !graphEl.clientWidth || !graphEl.clientHeight) return;
      cy.resize();
      cy.fit(cy.elements(), 28);
      zoomLevel = cy.zoom();
      viewW = graphEl.clientWidth;
      viewH = graphEl.clientHeight;
      updateMorePosition();
    });
  }

  function updateMorePosition(): void {
    if (!cy || !graphEl || !hiddenFolders.length) return;

    const root = cy.$id('current-folder');
    if (!root.length) return;

    const position = root.renderedPosition();
    moreLeft = Math.min(graphEl.clientWidth - 112, Math.max(12, position.x + root.renderedWidth() / 2 - 12));
    moreTop = Math.min(graphEl.clientHeight - 44, Math.max(12, position.y - root.renderedHeight() / 2 + 6));
  }

  function token(style: CSSStyleDeclaration, name: string): string {
    return resolveTokenValue(style, style.getPropertyValue(name).trim());
  }

  function resolveTokenValue(style: CSSStyleDeclaration, value: string): string {
    const rgbVar = value.match(/^rgb\(var\((--[^)]+)\)\)$/);
    if (rgbVar?.[1]) {
      return token(style, rgbVar[1]);
    }

    const alias = value.match(/^var\((--[^),]+)\)$/);
    if (alias?.[1]) {
      return token(style, alias[1]);
    }

    if (value.startsWith('rgb(')) {
      return normalizeRgb(value);
    }

    return normalizeRgb(`rgb(${value})`);
  }

  function normalizeRgb(value: string): string {
    const match = value.match(/^rgb\(([^)]+)\)$/);
    if (!match?.[1]) return value;

    const channels = match[1].trim().split(/[\s,]+/).filter(Boolean);
    if (channels.length < 3) return value;

    return `rgb(${channels.slice(0, 3).join(', ')})`;
  }

</script>

<div class="graph-view" aria-label="Current folder graph">
  {#if listing}
    <div class="cy-target" bind:this={graphEl}></div>
    {#if folders.length}
      <!-- TEMP smoke debug: layout mode, viewport size, and effective on-screen
           label size = base font * zoom. -->
      <div class="font-debug" aria-hidden="true">
        {radial ? 'radial' : 'tree'} · {viewW}×{viewH} · {BASE_FONT_PX}px × z{zoomLevel.toFixed(2)} → {effectiveFontPx.toFixed(1)}px
      </div>
    {/if}
    {#if hiddenFolders.length}
      <div class="more-control" style={`--more-left: ${moreLeft}px; --more-top: ${moreTop}px;`}>
        <button
          class="more-button"
          type="button"
          aria-expanded={moreOpen}
          onclick={() => (moreOpen = !moreOpen)}
        >
          +{hiddenFolders.length} more
        </button>
        {#if moreOpen}
          <div class="more-menu" aria-label="Hidden folder nodes">
            {#each hiddenFolders as entry (entry.absPath)}
              <button type="button" onclick={() => openHiddenFolder(entry)}>
                <span>{entry.name}</span>
                {#if countLabel(entry)}
                  <strong>{countLabel(entry)}</strong>
                {/if}
              </button>
            {/each}
          </div>
        {/if}
      </div>
    {/if}
    {#if !folders.length}
      <p class="empty">No child folders at this level.</p>
    {/if}
  {:else}
    <p class="empty">Load a folder to render its graph.</p>
  {/if}
</div>

<style>
  .graph-view {
    position: relative;
    min-height: 0;
    height: 100%;
    overflow: hidden;
    border: 1px solid rgb(var(--color-hover-bg-strong));
    border-radius: 8px;
    background: var(--body-background-color);
  }

  .cy-target {
    width: 100%;
    height: 100%;
    min-height: 260px;
  }

  .empty {
    position: absolute;
    inset: 16px auto auto 16px;
    margin: 0;
    color: rgb(var(--body-text-color));
    font-size: 14px;
  }

  .font-debug {
    position: absolute;
    bottom: 8px;
    left: 8px;
    z-index: 3;
    pointer-events: none;
    border: 1px solid rgb(var(--color-hover-bg-strong));
    border-radius: 6px;
    background: rgb(var(--color-hover-bg));
    color: rgb(var(--body-text-color));
    padding: 4px 8px;
    font-family: ui-monospace, 'Cascadia Code', monospace;
    font-size: 11px;
    font-weight: 700;
  }

  .more-control {
    position: absolute;
    top: var(--more-top);
    left: var(--more-left);
    z-index: 2;
    display: grid;
    justify-items: start;
    gap: 6px;
  }

  .more-button {
    border: 1px solid rgb(var(--color-hover-bg-strong));
    border-radius: 6px;
    background: rgb(var(--color-hover-bg));
    color: rgb(var(--body-text-color));
    padding: 6px 10px;
    font: inherit;
    font-family: ui-monospace, 'Cascadia Code', monospace;
    font-size: 12px;
    font-weight: 700;
    cursor: pointer;
  }

  .more-button:hover,
  .more-button:focus-visible {
    border-color: rgb(var(--color-primary-500));
    box-shadow: 0 0 0 2px rgb(var(--color-primary-500));
    outline: none;
  }

  .more-menu {
    width: min(260px, calc(100vw - 40px));
    max-height: min(320px, 60dvh);
    overflow: auto;
    border: 1px solid rgb(var(--color-hover-bg-strong));
    border-radius: 8px;
    background: var(--body-background-color);
    box-shadow: 0 12px 28px rgb(0 0 0 / 0.22);
    padding: 6px;
    display: grid;
    gap: 4px;
  }

  .more-menu button {
    min-width: 0;
    min-height: 34px;
    border: 1px solid transparent;
    border-radius: 6px;
    background: rgb(var(--color-hover-bg));
    color: rgb(var(--body-text-color));
    padding: 7px 8px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    font: inherit;
    font-size: 13px;
    text-align: left;
    cursor: pointer;
  }

  .more-menu button:hover,
  .more-menu button:focus-visible {
    border-color: rgb(var(--color-primary-500));
    box-shadow: 0 0 0 2px rgb(var(--color-primary-500));
    outline: none;
  }

  .more-menu span {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .more-menu strong {
    flex: 0 0 auto;
    font-family: ui-monospace, 'Cascadia Code', monospace;
  }
</style>
