<script lang="ts">
  // A6 — read-only markdown viewer. Renders with marked + marked-extended-tables
  // so John's extended-table grammar (colspan/rowspan/multi-row headers/percent
  // widths) shows the way he reads it. Content is local, operator-owned markdown.
  import { renderMarkdown } from '$lib/markdown';
  import { linkState } from '$lib/linkstates.svelte';

  let { markdown = '' }: { markdown?: string } = $props();

  const html = $derived(renderMarkdown(markdown));

  // A link already in a ledger gets a chip after it: its state and owning node (John, 2026-12-11:
  // "so I don't re-open them"). Re-runs when the html or the ledger index changes.
  let box: HTMLDivElement | undefined = $state();
  $effect(() => {
    void html;
    if (!box) return;
    for (const old of box.querySelectorAll('.lstate')) old.remove();
    for (const a of box.querySelectorAll<HTMLAnchorElement>('a[href^="http"]')) {
      const ls = linkState(a.getAttribute('href') ?? '');
      if (!ls) continue;
      const chip = document.createElement('span');
      chip.className = 'lstate';
      chip.dataset.state = ls.state;
      chip.textContent = `${ls.state} · ${ls.node}`;
      chip.title = ls.all.map((l) => `${l.state} in ${l.node} (${l.ledger}.json)${l.note ? ': ' + l.note : ''}`).join('\n');
      a.after(chip);
    }
  });
</script>

<!-- eslint-disable-next-line svelte/no-at-html-tags -->
<div class="md-body" bind:this={box}>{@html html}</div>

<style>
  .md-body :global(.lstate) { display: inline-block; margin-left: 6px; padding: 0 6px; border-radius: 4px; font: 600 11px/1.6 'IBM Plex Mono', ui-monospace, monospace; vertical-align: 1px; border: 1px solid var(--faint, #8888); color: var(--muted, inherit); white-space: nowrap; }
  .md-body :global(.lstate[data-state='archived']) { text-decoration: line-through; }
  .md-body :global(.lstate[data-state='current']) { border-color: var(--cur); color: var(--cur); }
  .md-body :global(.lstate[data-state='to-test']) { border-color: var(--test); color: var(--test); }
  .md-body :global(.lstate[data-state='scratchpad']) { border-color: var(--accent); color: var(--accent); }
  .md-body :global(.lstate[data-state='inbox']) { border-color: var(--inbox); color: var(--inbox); }
  .md-body {
    font-size: 16px;
    line-height: 1.55;
    color: rgb(var(--body-text-color));
    overflow-wrap: anywhere;
  }

  .md-body :global(h1),
  .md-body :global(h2),
  .md-body :global(h3),
  .md-body :global(h4) {
    font-family: ui-monospace, 'Cascadia Code', monospace;
    font-weight: 700;
    line-height: 1.25;
    margin: 1.2em 0 0.5em;
  }

  .md-body :global(h1) { font-size: 22px; }
  .md-body :global(h2) { font-size: 19px; }
  .md-body :global(h3) { font-size: 17px; }
  .md-body :global(h4) { font-size: 16px; }

  .md-body :global(p) { margin: 0 0 0.8em; }

  .md-body :global(a) {
    color: rgb(var(--color-primary-600));
    text-decoration: underline;
  }

  .md-body :global(ul),
  .md-body :global(ol) { margin: 0 0 0.8em; padding-left: 1.5em; }

  .md-body :global(li) { margin: 0.2em 0; }

  .md-body :global(blockquote) {
    margin: 0 0 0.8em;
    padding: 0.2em 0.9em;
    border-left: 3px solid rgb(var(--color-primary-400));
    color: rgb(var(--body-text-color));
  }

  .md-body :global(code) {
    font-family: ui-monospace, 'Cascadia Code', monospace;
    font-size: 0.9em;
    background: rgb(var(--color-hover-bg));
    padding: 0.1em 0.35em;
    border-radius: 4px;
  }

  .md-body :global(pre) {
    background: rgb(var(--color-hover-bg));
    border: 1px solid rgb(var(--color-hover-bg-strong));
    border-radius: 8px;
    padding: 12px 14px;
    overflow-x: auto;
    margin: 0 0 0.8em;
  }

  .md-body :global(pre code) {
    background: none;
    padding: 0;
  }

  .md-body :global(hr) {
    border: 0;
    border-top: 1px solid rgb(var(--color-hover-bg-strong));
    margin: 1.4em 0;
  }

  /* Tables — the surface marked-extended-tables decorates. Borders are explicit
     so colspan/rowspan merges read clearly; no reliance on native paint. */
  .md-body :global(table) {
    border-collapse: collapse;
    width: 100%;
    margin: 0 0 1em;
    font-size: 15px;
  }

  .md-body :global(th),
  .md-body :global(td) {
    border: 1px solid rgb(var(--color-hover-bg-strong));
    padding: 6px 10px;
    text-align: left;
    vertical-align: top;
  }

  .md-body :global(thead th),
  .md-body :global(th) {
    background: rgb(var(--color-hover-bg));
    font-weight: 700;
  }

  .md-body :global(img) { max-width: 100%; height: auto; }
</style>
