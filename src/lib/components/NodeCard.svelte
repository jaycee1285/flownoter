<script lang="ts">
  import { type NodeDoc, type Health, type SubnodeHealth, isHealthy } from '$lib/node';

  let {
    node,
    inboxCount = 0,
    toTestCount = 0,
    onOpenSubnode
  }: {
    node: NodeDoc;
    inboxCount?: number;
    toTestCount?: number;
    onOpenSubnode?: (name: string) => void;
  } = $props();

  let infoOpen = $state(false);
  let healthyOpen = $state(false);

  // Subnodes split: anything not fully green surfaces; double-green collapses
  // behind the dropdown so the card shows only what carries pressure.
  const surfaced = $derived(node.subnodes.filter((sub) => !isHealthy(sub)));
  const healthy = $derived(node.subnodes.filter(isHealthy));

  // Health words → human label for the dot's accessible name / tooltip.
  function healthLabel(h: Health): string {
    return h ?? 'unset';
  }
</script>

<!-- A health dot: colored by success/warning/error token, hollow when unset. -->
{#snippet dot(h: Health, axis: string)}
  <span
    class="dot"
    class:green={h === 'green'}
    class:yellow={h === 'yellow'}
    class:red={h === 'red'}
    class:unset={h === null}
    title="{axis}: {healthLabel(h)}"
    aria-label="{axis} {healthLabel(h)}"
  ></span>
{/snippet}

<article class="card" aria-label="Node card: {node.title}">
  {#if node.title}
    <h2 class="title">{node.title}</h2>
  {/if}

  <!-- Status line: pain | repo | info | inbox? | to-test? — four icon-scale slots. -->
  <div class="status-line">
    {@render dot(node.painHealth, 'pain')}
    {@render dot(node.repoHealth, 'repo')}

    <button
      class="info-btn"
      class:open={infoOpen}
      type="button"
      aria-expanded={infoOpen}
      aria-label="Hypothesis and last touched"
      onclick={() => (infoOpen = !infoOpen)}
    >
      i
    </button>

    {#if inboxCount > 0}
      <span class="tally inbox" title="inbox items beyond index ({inboxCount})">
        <svg viewBox="0 0 16 16" aria-hidden="true" class="glyph">
          <path d="M2 9.5V3.5h12v6M2 9.5l1.6-.0h2.4l1 1.6h2l1-1.6h2.4L14 9.5M2 9.5v3h12v-3" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linejoin="round" />
        </svg>
        <span class="tally-n">{inboxCount}</span>
      </span>
    {/if}

    {#if toTestCount > 0}
      <span class="tally totest" title="to-test items beyond index ({toTestCount})">
        <svg viewBox="0 0 16 16" aria-hidden="true" class="glyph">
          <path d="M6.5 2h3M7 2v4.2L3.6 12a1.4 1.4 0 0 0 1.2 2.1h6.4A1.4 1.4 0 0 0 12.4 12L9 6.2V2" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linejoin="round" />
        </svg>
        <span class="tally-n">{toTestCount}</span>
      </span>
    {/if}
  </div>

  {#if infoOpen}
    <div class="info-panel">
      {#if node.lastTouched}
        <div class="touched">last touched <strong>{node.lastTouched}</strong></div>
      {/if}
      {#if node.hypothesis}
        <p class="hypothesis">{node.hypothesis}</p>
      {/if}
      {#if !node.lastTouched && !node.hypothesis}
        <p class="hypothesis muted">No hypothesis recorded.</p>
      {/if}
    </div>
  {/if}

  {#if surfaced.length}
    <ul class="subnodes" aria-label="Subnodes needing attention">
      {#each surfaced as sub (sub.name)}
        <li>
          <button class="sub-row" type="button" onclick={() => onOpenSubnode?.(sub.name)}>
            <span class="sub-name">{sub.name}</span>
            <span class="sub-dots">
              {@render dot(sub.pain, 'pain')}
              {@render dot(sub.repo, 'repo')}
            </span>
          </button>
        </li>
      {/each}
    </ul>
  {/if}

  {#if healthy.length}
    <button
      class="healthy-toggle"
      type="button"
      aria-expanded={healthyOpen}
      onclick={() => (healthyOpen = !healthyOpen)}
    >
      <span class="chev" class:open={healthyOpen}>▸</span>
      {healthy.length} healthy
    </button>
    {#if healthyOpen}
      <ul class="subnodes healthy-list">
        {#each healthy as sub (sub.name)}
          <li>
            <button class="sub-row" type="button" onclick={() => onOpenSubnode?.(sub.name)}>
              <span class="sub-name">{sub.name}</span>
              <span class="sub-dots">
                {@render dot(sub.pain, 'pain')}
                {@render dot(sub.repo, 'repo')}
              </span>
            </button>
          </li>
        {/each}
      </ul>
    {/if}
  {/if}
</article>

<style>
  .card {
    display: flex;
    flex-direction: column;
    gap: 10px;
    min-width: 0;
  }

  .title {
    margin: 0;
    font-family: ui-monospace, 'Cascadia Code', monospace;
    font-size: 20px;
    font-weight: 700;
    line-height: 1.2;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .status-line {
    display: flex;
    align-items: center;
    gap: 10px;
    min-width: 0;
  }

  .dot {
    flex: 0 0 auto;
    width: 13px;
    height: 13px;
    border-radius: 999px;
    box-shadow: inset 0 0 0 1px rgb(0 0 0 / 0.25);
  }
  .dot.green {
    background: rgb(var(--color-success-500));
  }
  .dot.yellow {
    background: rgb(var(--color-warning-500));
  }
  .dot.red {
    background: rgb(var(--color-error-500));
  }
  .dot.unset {
    background: transparent;
    box-shadow: inset 0 0 0 1.5px rgb(var(--color-hover-bg-strong));
  }

  .info-btn {
    flex: 0 0 auto;
    width: 18px;
    height: 18px;
    display: inline-grid;
    place-items: center;
    border-radius: 999px;
    border: 1.5px solid rgb(var(--color-primary-500));
    background: transparent;
    color: rgb(var(--color-primary-600));
    font-family: ui-monospace, 'Cascadia Code', monospace;
    font-size: 11px;
    font-weight: 700;
    font-style: italic;
    line-height: 1;
    cursor: pointer;
    padding: 0;
  }
  .info-btn:hover,
  .info-btn:focus-visible,
  .info-btn.open {
    background: rgb(var(--color-primary-500));
    color: rgb(var(--color-on-primary));
    outline: none;
  }

  .tally {
    flex: 0 0 auto;
    display: inline-flex;
    align-items: center;
    gap: 3px;
    color: rgb(var(--body-text-color));
    font-family: ui-monospace, 'Cascadia Code', monospace;
    font-size: 13px;
    font-weight: 700;
  }
  .glyph {
    width: 16px;
    height: 16px;
  }
  .tally-n {
    line-height: 1;
  }

  .info-panel {
    border-left: 2px solid rgb(var(--color-primary-400));
    padding: 2px 0 2px 10px;
    display: flex;
    flex-direction: column;
    gap: 5px;
  }
  .touched {
    font-size: 12px;
    color: rgb(var(--body-text-color));
  }
  .hypothesis {
    margin: 0;
    font-size: 13px;
    line-height: 1.45;
    color: rgb(var(--body-text-color));
  }
  .hypothesis.muted {
    opacity: 0.6;
    font-style: italic;
  }

  .subnodes {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 4px;
    min-width: 0;
  }

  .sub-row {
    width: 100%;
    min-height: 34px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    padding: 6px 10px;
    border: 1px solid rgb(var(--color-hover-bg-strong));
    border-radius: 6px;
    background: rgb(var(--color-hover-bg));
    color: rgb(var(--body-text-color));
    font-size: 14px;
    text-align: left;
    cursor: pointer;
  }
  .sub-row:hover,
  .sub-row:focus-visible {
    background: rgb(var(--theme-selection-bg));
    border-color: rgb(var(--color-primary-400));
    outline: none;
  }
  .sub-name {
    min-width: 0;
    flex: 1 1 auto;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-family: ui-monospace, 'Cascadia Code', monospace;
    font-weight: 600;
  }
  .sub-dots {
    flex: 0 0 auto;
    display: inline-flex;
    align-items: center;
    gap: 7px;
  }

  .healthy-toggle {
    align-self: flex-start;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    border: 0;
    background: transparent;
    color: rgb(var(--color-primary-600));
    font-family: ui-monospace, 'Cascadia Code', monospace;
    font-size: 12px;
    font-weight: 700;
    cursor: pointer;
    padding: 2px 0;
  }
  .healthy-toggle:hover,
  .healthy-toggle:focus-visible {
    text-decoration: underline;
    outline: none;
  }
  .chev {
    display: inline-block;
    transition: transform 0.12s ease;
  }
  .chev.open {
    transform: rotate(90deg);
  }
  .healthy-list .sub-row {
    opacity: 0.85;
  }
</style>
