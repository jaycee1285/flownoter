<script lang="ts">
  // Read mode for a node.md: the note as a projection of the node, not raw markdown (John,
  // 2026-11-26: "the projection layer should respect what it's trying to represent"). The sections
  // that the graph and card give prominence to keep that prominence here, in the same marks:
  //   hypothesis   → the top lines, Serif (the one human gate)
  //   ## Current   → green section, rows with R/H lights; green/green collapses to the name
  //   ## In progress → purple section; repo = diamond, file = ring
  //   ## Subnodes  → rows with R/H lights
  // Everything else renders as ordinary markdown. Edit/Text modes are untouched (MarkdownPane).
  import { renderMarkdown, splitFrontmatter } from '$lib/markdown';
  import RepoLinks from './RepoLinks.svelte';

  // onOpen: a to-test capture path (relative to the node folder); onPick: a subnode id to focus.
  // showHypothesis: false on the phone (John, 11-26: the band carries repo/health; the hypothesis is a
  // tap away in the MD, and it is as much agent reference as a reminder for him).
  let { source, onOpen, onPick, onOpenFile, showHypothesis = true }: { source: string; onOpen?: (rel: string) => void; onPick?: (id: string) => void; onOpenFile?: (path: string, name: string) => void; showHypothesis?: boolean } = $props();

  type Light = 'ok' | 'strained' | 'pain' | null;
  const LIGHT: Record<string, Light> = { green: 'ok', good: 'ok', yellow: 'strained', strained: 'strained', red: 'pain', painful: 'pain' };
  const light = (v?: string): Light => (v ? LIGHT[v.trim().toLowerCase()] ?? null : null);

  function front(src: string): Record<string, string> {
    const m = src.match(/^---\r?\n([\s\S]*?)\r?\n---/);
    const out: Record<string, string> = {};
    if (!m) return out;
    for (const line of m[1].split(/\r?\n/)) {
      const kv = line.match(/^([a-z_]+):\s*(.*)$/);
      if (kv) out[kv[1]] = kv[2].trim().replace(/^["']|["']$/g, '');
    }
    return out;
  }

  type Row = { name: string; repo: Light; pain: Light; text: string; repoTarget?: boolean; where?: string; ipLights?: [Light | 'na', Light | 'na'] };
  type Section = { kind: 'current' | 'progress' | 'subnodes' | 'md'; title: string; rows: Row[]; html: string };

  const clean = (s: string) => s.replace(/\*\*/g, '').replace(/`/g, '').trim();

  function rowOf(line: string, kind: Section['kind']): Row {
    const t = clean(line.replace(/^\s*[-*]\s+/, ''));
    const lights = t.match(/^(.+?)\s+[—-]\s+(?:repo\s+)?(\w+)\s*\/\s*(?:pain\s+)?(\w+)\s*(?:[—-]\s+(.*))?$/i);
    if (kind !== 'progress' && lights && (light(lights[2]) || light(lights[3]))) {
      return { name: lights[1], repo: light(lights[2]), pain: light(lights[3]), text: lights[4] ?? '' };
    }
    const named = t.match(/^(.+?)\s+[—-]\s+(.*)$/);
    const where = t.match(/→\s*(\S+)\s*$/)?.[1] ?? '';
    let text = (named ? named[2] : t).replace(/\s*→\s*\S+\s*$/, '');
    // "repo X / pain Y" in an In progress line becomes the two lights (na/unknown: hollow ring).
    let ipLights: Row['ipLights'];
    const lm = text.match(/\brepo\s+(\w+)\s*\/\s*pain\s+(\w+)\b[\s—,;:.-]*/i);
    if (lm) {
      ipLights = [light(lm[1]) ?? 'na', light(lm[2]) ?? 'na'];
      text = (text.slice(0, lm.index) + text.slice((lm.index ?? 0) + lm[0].length)).replace(/^[\s—,;:.-]+|[\s—,;:.-]+$/g, '');
    }
    return {
      name: named ? named[1] : '', repo: null, pain: null, ipLights,
      text,
      repoTarget: /(^|\/)repos\//.test(where) || where.startsWith('~/repos'), where
    };
  }

  const fm = $derived(front(source));
  const hypothesis = $derived(fm.hypothesis || fm.summary || fm.purpose || '');
  const lights = $derived(fm.repo_health || fm.pain_health ? [light(fm.repo_health), light(fm.pain_health)] : fm.health ? [null, light(fm.health)] : []);

  const sections = $derived.by((): Section[] => {
    const body = splitFrontmatter(source).body;
    const parts = body.split(/^(?=##\s)/m);
    return parts.map((part) => {
      const head = part.match(/^##\s+(.*)$/m);
      const h = (head?.[1] ?? '').trim();
      const lower = h.toLowerCase();
      const kind: Section['kind'] = lower === 'current' ? 'current'
        : lower.startsWith('in progress') ? 'progress'
        : lower.startsWith('subnodes') ? 'subnodes' : 'md';
      if (kind === 'md') return { kind, title: '', rows: [], html: renderMarkdown(part.replace(/^#\s+.*$/m, '')) };
      const rest = part.slice(head ? part.indexOf('\n') + 1 : 0).replace(/<!--[\s\S]*?-->/g, '');
      const bullets = rest.split(/\r?\n/).filter((l) => /^\s*[-*]\s+/.test(l));
      const tail = rest.split(/\r?\n/).filter((l) => !/^\s*[-*]\s+/.test(l)).join('\n').trim();
      const title = kind === 'current' ? 'Current' : kind === 'progress' ? 'In progress' : 'Subnodes';
      return { kind, title, rows: bullets.map((b) => rowOf(b, kind)), html: tail ? renderMarkdown(tail) : '' };
    }).filter((s) => s.kind !== 'md' || s.html.trim());
  });

  const lightVar = (v: Light) => (v === 'pain' ? 'var(--bad)' : v === 'strained' ? 'var(--warn)' : v === 'ok' ? 'var(--ok)' : 'transparent');
</script>

<article class="proj">
  <!-- below the read-only band (hypothesis), right-aligned: the repo's Taskboard / Scratchpad -->
  {#if hypothesis && showHypothesis}
    <header class="proj-head">
      {#if lights.length}
        <span class="proj-lights" aria-label="repo {lights[0] ?? 'unset'}, health {lights[1] ?? 'unset'}">
          {#each lights as l}<span class="dot" style="background:{lightVar(l)}; {l ? '' : 'border:1.5px solid var(--muted)'}"></span>{/each}
        </span>
      {/if}
      <p class="proj-hyp">{hypothesis}</p>
    </header>
  {/if}

  {#if fm.repo}<RepoLinks repo={fm.repo} onOpen={onOpenFile} />{/if}

  {#each sections as s}
    {#if s.kind === 'md'}
      <div class="proj-md">{@html s.html}</div>
    {:else}
      <section class="proj-sec sec-{s.kind}">
        <h2><span class="sec-dot"></span>{s.title} <span class="mono">{s.rows.length}</span></h2>
        {#each s.rows as r}
          {@const calm = r.repo === 'ok' && r.pain === 'ok'}
          {@const act = s.kind === 'progress' && r.where && !r.repoTarget && onOpen ? () => onOpen(r.where!) : s.kind === 'subnodes' && r.name && onPick ? () => onPick(r.name) : null}
          <svelte:element this={act ? 'button' : 'div'} type={act ? 'button' : undefined} class="proj-row" class:tap={!!act} onclick={act ?? undefined} role={act ? undefined : 'listitem'}>
            {#if s.kind === 'progress'}
              <span class="mark" class:repo={r.repoTarget}></span>
            {:else}
              <span class="row-lights"><span class="dot" style="background:{lightVar(r.repo)}"></span><span class="dot" style="background:{lightVar(r.pain)}"></span></span>
            {/if}
            {#if r.name}<span class="name">{r.name}</span>{/if}
            {#if r.ipLights}<span class="row-lights" aria-label="repo {r.ipLights[0]}, pain {r.ipLights[1]}">{#each r.ipLights as v}<span class="dot" style={v === 'na' ? 'border:1.5px solid var(--muted)' : `background:${lightVar(v)}`}></span>{/each}</span>{/if}
            {#if r.text && !(s.kind !== 'progress' && calm)}<span class="text">{r.text}</span>{/if}
          </svelte:element>
        {/each}
        {#if s.html}<div class="proj-md">{@html s.html}</div>{/if}
      </section>
    {/if}
  {/each}
</article>

<style>
  .proj { display: flex; flex-direction: column; gap: 18px; font-family: 'IBM Plex Sans', system-ui, sans-serif; color: var(--fg); }
  .proj-head { display: flex; gap: 12px; align-items: flex-start; padding-bottom: 14px; border-bottom: 1px solid var(--line); }
  .proj-lights, .row-lights { display: inline-flex; gap: 3px; flex: 0 0 auto; }
  .proj-lights { margin-top: 8px; }
  .dot { width: 9px; height: 9px; border-radius: 50%; box-sizing: border-box; display: inline-block; }
  .proj-hyp { margin: 0; font-family: 'IBM Plex Serif', Georgia, serif; font-size: 17px; line-height: 1.5; text-align: justify; hyphens: auto; }
  .proj-sec { display: flex; flex-direction: column; gap: 6px; }
  .proj-sec h2 { margin: 0 0 4px; display: flex; align-items: center; gap: 8px; font-size: 11.5px; font-weight: 600; letter-spacing: 0.08em; text-transform: uppercase; color: var(--muted); }
  .sec-dot { width: 10px; height: 10px; border-radius: 50%; }
  .sec-current .sec-dot { background: var(--cur); }
  .sec-progress .sec-dot { background: var(--test); }
  .sec-subnodes .sec-dot { background: var(--muted); }
  .mono { font-family: 'IBM Plex Mono', ui-monospace, monospace; }
  .proj-row { display: flex; align-items: baseline; flex-wrap: wrap; gap: 4px 10px; padding: 6px 10px; border-radius: 8px; background: var(--surface); font-size: 14px; }
  .proj-row .row-lights, .proj-row .mark { align-self: center; }
  .name { font-weight: 600; }
  .proj-row.tap { appearance: none; border: 0; font: inherit; color: inherit; text-align: left; cursor: pointer; width: 100%; }
  .proj-row.tap:hover { filter: brightness(1.08); }
  .proj-row.tap:focus-visible { outline: 2px solid var(--accent); outline-offset: 2px; }
  .text { flex: 1 1 260px; min-width: 0; font-family: 'IBM Plex Serif', Georgia, serif; color: var(--muted); line-height: 1.5; }
  .mark { width: 9px; height: 9px; border-radius: 50%; border: 2px solid var(--test); box-sizing: border-box; flex: 0 0 auto; }
  .mark.repo { border-radius: 1.5px; transform: rotate(45deg) scale(0.9); }
  .proj-md { font-family: 'IBM Plex Serif', Georgia, serif; font-size: 15px; line-height: 1.6; }
  .proj-md :global(h1), .proj-md :global(h2), .proj-md :global(h3) { font-family: 'IBM Plex Sans', system-ui, sans-serif; font-weight: 600; }
  .proj-md :global(h2) { font-size: 13px; letter-spacing: 0.06em; text-transform: uppercase; color: var(--muted); }
  .proj-md :global(code) { font-family: 'IBM Plex Mono', ui-monospace, monospace; font-size: 0.9em; }
  .proj-md :global(a) { color: var(--accent); }
</style>
