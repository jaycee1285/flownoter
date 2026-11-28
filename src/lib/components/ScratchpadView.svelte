<script lang="ts">
  // Read mode for scratchpad*.md (John, 2026-11-27 repos format): each `[Heading]` line starts a
  // collapsible group that runs to the next `[...]` line. Closed by default; the heading wears the
  // same marks as the UI's section headings (Plex Sans, uppercase, muted) plus a count of links in
  // the group. Everything else (the preamble, `## ` subheadings, notes) is ordinary markdown.
  // Edit/Text modes are untouched (MarkdownPane).
  import MdViewer from './MdViewer.svelte';
  import { splitScratchpad } from '$lib/markdown';

  // board: TASKBOARD.md / WORKGRAPH.md. Groups are the `## ` sections instead of `[Heading]` lines;
  // the first (the live section, per ~/AGENTS.md) opens, the rest stay closed.
  let { markdown = '', board = false }: { markdown?: string; board?: boolean } = $props();
  function splitBoard(md: string) {
    const chunks = md.split(/^(?=## )/m);
    const pre = chunks[0].startsWith('## ') ? '' : chunks.shift() ?? '';
    return { pre, groups: chunks.map((c) => { const nl = c.indexOf('\n'); const body = nl < 0 ? '' : c.slice(nl + 1); return { title: c.slice(3, nl < 0 ? undefined : nl).trim(), body, links: (body.match(/https?:\/\/|\]\(/g) ?? []).length }; }) };
  }
  const parts = $derived(board ? splitBoard(markdown) : splitScratchpad(markdown));
</script>

<article class="scratch">
  {#if parts.pre.trim()}<MdViewer markdown={parts.pre} />{/if}
  {#each parts.groups as g, i}
    <details class="grp" open={board && i === 0}>
      <summary>
        <span class="chev" aria-hidden="true">›</span>
        <span class="ttl">{g.title}</span>
        <span class="cnt">{g.links}</span>
      </summary>
      <div class="grp-body"><MdViewer markdown={g.body} /></div>
    </details>
  {/each}
</article>

<style>
  .scratch { display: flex; flex-direction: column; gap: 8px; font-family: 'IBM Plex Sans', system-ui, sans-serif; color: var(--fg); }
  .grp { border-radius: 8px; background: var(--surface); }
  summary { display: flex; align-items: center; gap: 8px; min-height: 48px; padding: 6px 12px; cursor: pointer; list-style: none; font-size: 11.5px; font-weight: 600; letter-spacing: 0.08em; text-transform: uppercase; color: var(--muted); }
  summary::-webkit-details-marker { display: none; }
  summary:hover { filter: brightness(1.15); }
  summary:focus-visible { outline: 2px solid var(--accent); outline-offset: 2px; }
  .chev { display: inline-block; transition: transform 0.12s; }
  details[open] > summary .chev { transform: rotate(90deg); }
  .ttl { flex: 1 1 auto; min-width: 0; }
  .cnt { font-family: 'IBM Plex Mono', ui-monospace, monospace; }
  .grp-body { padding: 2px 14px 12px; border-top: 1px solid var(--line); }
</style>
