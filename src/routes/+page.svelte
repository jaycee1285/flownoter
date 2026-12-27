<script lang="ts">
  // flownoter: the approved design (DESIGN.md, canvas boards Phone / Half / Main) on the real
  // Tauri seams: scan_graph, read_active_theme, read_trials, list_folder, the fs-changed watcher
  // and MarkdownPane. The ferrinode-era UI lives on at /legacy.
  //
  // Placement (reverse-j-ui skill, DESIGN.md §0): the top band is read-only text (phone 234px,
  // desktop 153px). Every control sits below it, right-aligned or on the thumb's arc, and has a
  // key: Ctrl ↑ up, Ctrl W search, Ctrl O open note, Ctrl H help, Esc back.
  import { onMount } from 'svelte';
  import Graph from '$lib/flow/Graph.svelte';
  import MarkdownPane from '$lib/components/MarkdownPane.svelte';
  import RepoLinks from '$lib/components/RepoLinks.svelte';
  import Walker from '$lib/components/Walker.svelte';
  import { compact, indexGraph, neighborhood, type FData, chain, groupsFor, healthList, isPain, KIND_LABEL, type Graph as G, type Scan, type RelKey } from '$lib/flow/data';
  import { FALLBACK, themeFromActive, hexA, hColor, glyph, type Theme } from '$lib/flow/theme';
  import { loadTrials, type Trial } from '$lib/trials';
  import { listFolder, type FolderEntry, type FolderListing } from '$lib/traversal';
  import type { NodeRef } from '$lib/flow/data';
  import { setLedgerLinks, linkState } from '$lib/linkstates.svelte';

  // The flownotes tree is platform-dependent (laptop ~/syncthing/flownotes, phone
  // /storage/emulated/0/syncthing/flownotes); Rust owns the answer (`flownotes_root`).
  let ROOT = '';
  const rootPath = async () => {
    if (!ROOT) { const { invoke } = await import('@tauri-apps/api/core'); ROOT = await invoke<string>('flownotes_root'); }
    return ROOT;
  };
  const FOCUS_KEY = 'flownoter-focus';
  const OVERHANG = 5;

  let W = $state(1200), H = $state(900);
  // Launch cache (John, 11-26: no loading screen): the last focus and its depth-2 neighborhood, in
  // localStorage on purpose (per device; a synced file would be written by laptop and phone and conflict).
  // Painted at once, then replaced by the full scan.
  const GRAPH_KEY = 'flownoter-graph-cache';
  let fdata: FData | null = null;
  const cachedGraph = (): { data: FData; g: G; focus: string } | null => {
    try {
      const c = JSON.parse(localStorage.getItem(GRAPH_KEY) ?? 'null');
      if (!c?.data?.nodes?.length) return null;
      const gg = indexGraph(c.data);
      return gg.byId[c.focus] ? { data: c.data as FData, g: gg, focus: c.focus } : null;
    } catch { return null; }
  };
  const boot = typeof localStorage === 'undefined' ? null : cachedGraph();
  let g = $state<G | null>(boot?.g ?? null);
  // Follow DayLight: read active.json on launch only, cache it so the next launch paints right away.
  const THEME_KEY = 'flownoter-theme';
  const cachedTheme = (): Theme => { try { return JSON.parse(localStorage.getItem(THEME_KEY) ?? '') as Theme; } catch { return FALLBACK; } };
  let th = $state<Theme>(typeof localStorage === 'undefined' ? FALLBACK : cachedTheme());
  let focus = $state(boot?.focus ?? '');
  let error = $state('');
  let opened = $state<{ path: string; name: string } | null>(null);
  let searching = $state(false), query = $state(''), helpOpen = $state(false);
  let openGroup = $state<string | null>(null); // half + phone: one dropdown at a time
  let closed = $state<Record<string, boolean>>({}), full = $state<Record<string, boolean>>({}); // full screen sections
  let stagePanel = $state<'inbox' | 'test' | 'refs' | null>(null);
  // Ctrl W has two modes: Nodes (name search) and Folders (the Walker, the old path-picker primitive,
  // starting in the focused node's folder so its inbox/, to-test/, archive/ are one tap away).
  let walkMode = $state(false), walkListing = $state<FolderListing | null>(null), walkErr = $state('');
  // Inbox triage deck (John, 2026-12-12): one capture at a time → to test / archive (reason) /
  // a repo scratchpad / skip. Rust `triage_capture` moves the file and its ledger entry together.
  type Card = { path: string; name: string; title: string; url: string; about: string; note: string };
  let deck = $state<Card[] | null>(null), deckAt = $state(0), deckMode = $state<'' | 'archive' | 'scratch'>(''), deckReason = $state(''), deckRepo = $state(''), deckRepos = $state<string[]>([]), deckMsg = $state(''), deckBusy = $state(false);
  const deckCard = $derived(deck && deck[deckAt] ? deck[deckAt] : null);
  let trials = $state<Trial[]>([]), stageFiles = $state<FolderEntry[]>([]);
  // Captions for inbox / to-test captures: the frontmatter `title:`, else the filename without .md.
  let stageTitles = $state<Record<string, string>>({});

  const size = $derived(W < 700 ? 'phone' : W < 1500 ? 'half' : 'full');
  // Half-height phone (split screen, ~484px on a Pixel 9a): the read-only band keeps the 25.5%
  // fraction, neighbors show breadth as satellite dots instead of health (John, 11-24).
  const halfHeight = $derived(size === 'phone' && H < 640);
  // Phone band = crumb, title, health line, sized to its content (John, 11-24: no hypothesis on the
  // phone, no fixed gap). Measured, so the graph and bottom panel split whatever is left.
  let bandPx = $state(120);
  // Phone graph mode (John, 11-24): with no note open the bottom panel shrinks to its content
  // (max half), and the graph takes the space the note would use, so nodes sit nearer the middle.
  let navPx = $state(64), sheetPx = $state(120);
  const band = $derived(bandPx);
  // "## Current" bullets: **name** — repo X / pain Y — state. Green/green shows the name and lights only.
  const LIGHT: Record<string, string> = { green: 'ok', yellow: 'strained', red: 'pain' };
  const parseLine = (line: string) => {
    const m = line.match(/^(.+?)\s+[—-]\s+repo\s+(\w+)\s*\/\s*pain\s+(\w+)\s*(?:[—-]\s+(.*))?$/i);
    if (!m) return { name: '', repo: null, pain: null, state: line, calm: false };
    const repo = LIGHT[m[2].toLowerCase()] ?? null, pain = LIGHT[m[3].toLowerCase()] ?? null;
    return { name: m[1], repo, pain, state: m[4] ?? '', calm: repo === 'ok' && pain === 'ok' };
  };
  const currents = $derived((node?.current ?? []).map(parseLine));
  // '## In progress': **name** — why → `to-test/file.md`. Its own state: the to-test colour.
  const inProgress = $derived((node?.inProgress ?? []).map((line) => {
    const m = line.match(/^(.+?)\s+[—-]\s+(.*?)(?:\s*→\s*`?([^`]+)`?)?$/);
    const where = m?.[3] ?? '';
    const repo = /(^|\/)repos\//.test(where) || where.startsWith('~/repos');
    const base = m ? { name: m[1], why: m[2], where, repo } : { name: '', why: line, where: '', repo: false };
    // "repo X / pain Y" in the description becomes the two lights (na/unknown: hollow ring), then the rest.
    const lm = base.why.match(/\brepo\s+(\w+)\s*\/\s*pain\s+(\w+)\b[\s—,;:.-]*/i);
    if (!lm) return { ...base, lights: null as null | [string | null, string | null] };
    const why = (base.why.slice(0, lm.index) + base.why.slice((lm.index ?? 0) + lm[0].length)).replace(/^[\s—,;:.-]+|[\s—,;:.-]+$/g, '');
    return { ...base, why, lights: [LIGHT[lm[1].toLowerCase()] ?? null, LIGHT[lm[2].toLowerCase()] ?? null] as [string | null, string | null] };
  }));
  // The ring counts to-test files + trials + repo lines; when the list says more than to-test/ holds, say so.
  // A bullet starting "none" / "(none)" means an empty list: shown as a row, never counted.
  const ipReal = $derived((node?.inProgress ?? []).filter((l) => !/^\s*\(?none\b/i.test(l)).length);
  const ipMismatch = $derived(node && node.tf === 0 && ipReal ? `lists ${ipReal} · to-test has 0` : '');
  const VERDICT_DOT: Record<string, string> = { supports: 'ok', 'broke-usefully': 'strained', undercuts: 'pain' };
  const node = $derived(g && focus ? g.byId[focus] : null);
  const crumb = $derived(g && node ? chain(g, focus).slice(0, -1).map((id) => g!.byId[id].t).join('  ›  ') || 'flownotes' : '');
  const parent = $derived(g && focus ? g.parentOf[focus] ?? null : null);
  const groups = $derived(g && focus ? groupsFor(g, focus) : []);
  const health = $derived.by(() => {
    if (!node) return [];
    const l = healthList(node).filter((x) => x.v).map((x) => ({ text: `${x.axis} ${x.v}`, dot: `background: ${hColor(th, x.v)};` }));
    return l.length ? l : [{ text: 'health not set', dot: `border: 1.5px solid ${th.muted};` }];
  });
  const kindLine = $derived(node && g ? KIND_LABEL[node.k] + (chain(g, focus)[0] !== focus ? ' · ' + g.byId[chain(g, focus)[0]].t : '') : '');
  const stats = $derived(node ? ([['inbox', node.c.inbox, th.inbox, 'inbox'], ['to test', node.c.test, th.test, 'test'], ['current', node.c.cur, th.cur, null], ...(node.refs?.length ? [['refs', node.refs.length, th.muted, 'refs']] : [])] as [string, number, string, 'inbox' | 'test' | 'refs' | null][]) : []);
  // References (footers, then links.json entries). links.json state colours the dot like the stage
  // pills; archived sorts last and hollow. Footers carry no state.
  const STATE_ORDER: Record<string, number> = { current: 0, 'to-test': 1, inbox: 2, archived: 4 };
  // A footer htmlRef has no state of its own; it takes the ledger's when the URL is there.
  const refRows = $derived((node?.refs ?? []).map((r) => (r.kind !== 'link' && !r.state && linkState(r.target) ? { ...r, state: linkState(r.target)!.state } : r)).map((r, i) => ({ r, i })).sort((a, b) =>
    ((a.r.kind === 'link' ? 1 + (STATE_ORDER[a.r.state ?? ''] ?? 3) : 0) - (b.r.kind === 'link' ? 1 + (STATE_ORDER[b.r.state ?? ''] ?? 3) : 0)) || a.i - b.i).map((x) => x.r));
  const stateColor = (st?: string) => st === 'current' ? th.cur : st === 'to-test' ? th.test : st === 'inbox' ? th.inbox : '';
  const cssVars = $derived(`--bg:${th.bg};--panel:${th.panel};--surface:${th.surface};--raised:${th.raised};--fg:${th.fg};--muted:${th.muted};--accent:${th.accent};--on-accent:${th.onAccent};--line:${hexA(th.fg, 0.1)};--faint:${hexA(th.fg, 0.25)};--mid:${hexA(th.fg, 0.45)};--accent-soft:${hexA(th.accent, 0.16)};--ok:${th.ok};--warn:${th.warn};--bad:${th.bad};--cur:${th.cur};--test:${th.test};--inbox:${th.inbox};color-scheme:${th.mode};`);
  const hits = $derived(g && query.trim() ? g.nodes.filter((n) => (n.t + ' ' + n.id).toLowerCase().includes(query.trim().toLowerCase())).slice(0, 30) : []);
  const flows = $derived(g ? g.nodes.filter((n) => n.k === 'flow').sort((a, b) => (a.t < b.t ? -1 : 1)) : []);
  const onPath = $derived(new Set(g && focus ? chain(g, focus) : []));
  // Rail (John, 11-24: a bit long at 88 nodes): flows with nothing pending anywhere inside them fold
  // into one "+n quiet flows" row, unless the focus is inside one. Pending = inbox + to test.
  const pendingIn = $derived.by(() => { const m: Record<string, number> = {}; for (const n of g?.nodes ?? []) m[n.f] = (m[n.f] ?? 0) + n.c.inbox + n.c.test; return m; });
  // Red pain anywhere inside a flow keeps it out of the quiet fold and sorts it to the top, with a count.
  const painIn = $derived.by(() => { const m: Record<string, number> = {}; for (const n of g?.nodes ?? []) if (isPain(n)) m[n.f] = (m[n.f] ?? 0) + 1; return m; });
  const busy = (f: { id: string; f: string }) => (pendingIn[f.f] ?? 0) > 0 || (painIn[f.f] ?? 0) > 0 || onPath.has(f.id);
  const busyFlows = $derived(flows.filter(busy).sort((a, b) => (painIn[b.f] ?? 0) - (painIn[a.f] ?? 0)));
  const quietFlows = $derived(flows.filter((f) => !busy(f)));
  // Children in the rail: red pain first, then as listed.
  const kidsOf = (id: string) => g!.adj[id].filter((e) => e.k === 'contains' && e.out).sort((a, b) => +isPain(g!.byId[b.id]) - +isPain(g!.byId[a.id]));
  let quietOpen = $state(false);

  function pick(id: string) {
    if (!g?.byId[id]) return;
    focus = id; full = {}; openGroup = null; stagePanel = null; searching = false;
    // An open note follows the focus (John, 11-24); a flow has no note, so it closes.
    if (opened) { const n = g.byId[id]; opened = n.k === 'flow' ? null : { path: n.path, name: n.t }; }
    try { localStorage.setItem(FOCUS_KEY, id); } catch {}
    saveCache();
  }
  const up = () => parent && pick(parent);
  // An In progress target: a to-test capture opens in the note pane; a repo opens the node's note.
  function openTarget(p: { where: string; repo: boolean; name: string }) {
    if (!node) return;
    if (p.where && !p.repo) { const path = p.where.startsWith('/') ? p.where : node.dir + '/' + p.where.replace(/^\.\//, ''); opened = { path, name: p.name || p.where }; }
    else openNote();
  }
  const openAbs = (path: string, name: string) => (opened = { path, name });
  function openNote() { if (node && node.k !== 'flow') opened = { path: node.path, name: node.t }; else if (node) opened = null; }

  // Only after a successful full scan (fdata is the whole tree, never the cached slice).
  function saveCache() {
    if (!fdata || !focus) return;
    try { localStorage.setItem(GRAPH_KEY, JSON.stringify({ focus, ts: Date.now(), data: neighborhood(fdata, focus, 2) })); } catch {}
  }
  async function rescan() {
    try {
      const { invoke } = await import('@tauri-apps/api/core');
      const root = await rootPath();
      const scan = await invoke<Scan>('scan_graph', { root });
      setLedgerLinks(scan.links);
      fdata = compact(scan, root);
      g = indexGraph(fdata);
      if (!g.byId[focus]) {
        let saved = ''; try { saved = localStorage.getItem(FOCUS_KEY) ?? ''; } catch {}
        focus = g.byId[saved] ? saved : g.byId['input'] ? 'input' : g.nodes[0]?.id ?? '';
      }
      error = '';
      saveCache();
    } catch (e) { error = String(e); }
  }
  // Android shell (MainActivity.kt): all-files access for /storage/emulated/0/syncthing, and bar colours.
  // Absent on desktop; every call is optional-chained.
  const droid = (typeof window === 'undefined' ? {} : window) as any;
  let needsStorage = $state(false);
  async function androidChrome() {
    if (!droid.AndroidStoragePermission) return;
    needsStorage = !droid.AndroidStoragePermission.hasAllFilesAccess();
  }
  function grantStorage() { droid.AndroidStoragePermission?.requestAllFilesAccess(); }
  // Returning from the system settings page: re-check, then rescan.
  // Phone (John, 11-26): no file watcher; rescan on app load and whenever the app comes back.
  const onAndroid = typeof navigator !== 'undefined' && /Android/i.test(navigator.userAgent);
  function onVisible() {
    if (document.visibilityState !== 'visible') return;
    if (needsStorage) { void androidChrome().then(() => { if (!needsStorage) void rescan(); }); }
    else if (onAndroid) void rescan();
  }
  // Status bar and gesture bar take the theme's background; icon contrast follows its mode.
  $effect(() => { droid.AndroidChrome?.setBars(th.bg, th.mode === 'light'); });
  async function loadTheme() {
    try { const { invoke } = await import('@tauri-apps/api/core'); th = themeFromActive(await invoke('read_active_theme')); try { localStorage.setItem(THEME_KEY, JSON.stringify(th)); } catch {} } catch { /* keep the cached theme */ }
  }
  // [MM-DD-YYYY], zero-padded (John, 2026-12-26); triage.rs matches same-day headings padding-blind.
  const today = () => { const d = new Date(), p = (n: number) => String(n).padStart(2, '0'); return `[${p(d.getMonth() + 1)}-${p(d.getDate())}-${d.getFullYear()}]`; };
  async function openDeck() {
    if (!node) return;
    const { invoke } = await import('@tauri-apps/api/core');
    const files = stageFiles.filter((f) => f.name.endsWith('.md'));
    deck = await Promise.all(files.map(async (f) => {
      let fm: Record<string, unknown> | null = null;
      try { fm = await invoke<Record<string, unknown> | null>('read_frontmatter', { path: f.absPath }); } catch {}
      const g = (k: string) => (typeof fm?.[k] === 'string' ? (fm![k] as string).trim() : '');
      return { path: f.absPath, name: f.name, title: g('title') || f.name.replace(/\.md$/, ''), url: g('url'), about: g('about') || g('description'), note: g('note') };
    }));
    deckAt = 0; deckMode = ''; deckMsg = '';
    // Scratchpad targets: every ~/syncthing/repos folder, this node's repo first.
    try { deckRepos = (await listFolder('~/syncthing/repos')).entries.filter((e) => e.kind === 'folder' && !e.name.startsWith('.') && e.name !== 'archive').map((e) => e.name).sort((a, b) => a.toLowerCase().localeCompare(b.toLowerCase())); } catch { deckRepos = []; }
    const own = node.repo ? node.repo.replace(/^~\/repos\//, '').replace(/\/+$/, '') : '';
    deckRepo = own && deckRepos.includes(own) ? own : '';
  }
  async function deckAct(action: 'to-test' | 'archive' | 'scratchpad' | 'skip') {
    if (!deckCard || deckBusy) return;
    if (action === 'skip') { deckAt++; deckMode = ''; return; }
    deckBusy = true; deckMsg = '';
    try {
      const { invoke } = await import('@tauri-apps/api/core');
      const o = await invoke<{ state: string }>('triage_capture', {
        path: deckCard.path, action, today: today(),
        scratchpad: action === 'scratchpad' ? `~/syncthing/repos/${deckRepo}/scratchpad.md` : null,
        note: action === 'archive' ? deckReason : null
      });
      deckMsg = `${deckCard.title} → ${o.state}${action === 'scratchpad' ? ' (' + deckRepo + ')' : ''}`;
      deck = deck!.filter((_, i) => i !== deckAt); deckMode = ''; deckReason = '';
      void rescan();
    } catch (e) { deckMsg = String(e); }
    deckBusy = false;
  }
  // Proposed node (John, 2026-12-26): an agent's placement, applied or declined with one tap.
  let propBusy = $state(false), propMsg = $state('');
  async function decideProposal(apply: boolean) {
    if (!node || propBusy) return;
    propBusy = true; propMsg = '';
    try {
      const { invoke } = await import('@tauri-apps/api/core');
      const st = await invoke<string>('decide_proposal', { path: node.path, apply, today: today() });
      propMsg = st === 'active' ? 'Applied.' : 'Declined; kept in the parent archive.';
      await rescan();
    } catch (e) { propMsg = String(e); }
    propBusy = false;
  }
  function closeDeck() { deck = null; if (stagePanel === 'inbox') { stagePanel = null; void toggleStage('inbox'); } }

  async function toggleStage(which: 'inbox' | 'test' | 'refs') {
    if (stagePanel === which) { stagePanel = null; return; }
    stagePanel = which; openGroup = null; trials = []; stageFiles = []; stageTitles = {};
    if (!node || which === 'refs') return;
    const dir = node.dir;
    try { stageFiles = (await listFolder(dir + '/' + (which === 'inbox' ? 'inbox' : 'to-test'))).entries.filter((e) => e.kind !== 'folder' && !e.name.endsWith('.json')); } catch {}
    const shown = stageFiles.filter((f) => f.name.endsWith('.md'));
    if (shown.length) {
      const { invoke } = await import('@tauri-apps/api/core');
      await Promise.all(shown.map(async (f) => {
        try {
          const fm = await invoke<Record<string, unknown> | null>('read_frontmatter', { path: f.absPath });
          const t = typeof fm?.title === 'string' ? fm.title.trim() : '';
          if (t && stagePanel === which) stageTitles = { ...stageTitles, [f.absPath]: t };
        } catch {}
      }));
    }
    if (which === 'test') {
      try { trials = (await loadTrials(dir)).trials.slice().sort((a, b) => (a.date < b.date ? 1 : a.date > b.date ? -1 : 0)); } catch {}
    }
  }

  // A reference opens where it lives: a node is focused, a web link goes to the browser, a .md file
  // opens in the note pane, a folder (or other file's folder) opens in the Walker.
  async function openUrl(url: string) {
    if (droid.AndroidChrome?.openUrl) { droid.AndroidChrome.openUrl(url); return; }
    try { const { invoke } = await import('@tauri-apps/api/core'); await invoke('open_url', { url }); } catch (e) { error = String(e); }
  }
  function openRef(r: NodeRef) {
    if (r.node && g?.byId[r.node]) { pick(r.node); return; }
    if (/^https?:\/\//.test(r.target)) { void openUrl(r.target); return; }
    if (!r.target) return;
    if (/\.md$/i.test(r.target)) { opened = { path: r.target, name: r.label }; return; }
    void openWalker(r.target);
  }
  async function walkTo(path: string) {
    walkErr = '';
    try { walkListing = await listFolder(path); }
    catch { try { walkListing = await listFolder(path.replace(/\/[^/]*\/?$/, '')); } catch (e) { walkErr = String(e); } }
  }
  async function openWalker(path?: string) {
    searching = true; walkMode = true; query = '';
    await walkTo(path ?? node?.dir ?? (await rootPath()));
  }
  function walkOpen(e: FolderEntry) {
    if (e.kind === 'folder') { void walkTo(e.absPath); return; }
    opened = { path: e.absPath, name: e.name }; searching = false;
  }
  // The folder on screen in the Walker, when it is a node's folder: one tap focuses that node.
  const walkNode = $derived(g && walkListing ? g.nodes.find((n) => n.dir === walkListing!.path && n.k !== 'flow') ?? g.nodes.find((n) => n.dir === walkListing!.path) ?? null : null);

  onMount(() => {
    void androidChrome(); void loadTheme(); void rescan();
    let unlisten: (() => void) | null = null, disposed = false;
    (async () => {
      try {
        const { listen } = await import('@tauri-apps/api/event');
        const { invoke } = await import('@tauri-apps/api/core');
        const un = await listen('fs-changed', () => void rescan());
        if (disposed) un(); else unlisten = un;
        if (!onAndroid) await invoke('watch_root', { root: await rootPath() });
      } catch {}
    })();
    const onKey = (e: KeyboardEvent) => {
      const k = e.key.toLowerCase();
      if (e.key === 'Escape' && deck) { closeDeck(); return; }
      if (e.key === 'Escape') { if (opened) opened = null; else if (searching) searching = false; else if (helpOpen) helpOpen = false; else { openGroup = null; stagePanel = null; } return; }
      if (!e.ctrlKey || opened) return;
      // Inside Ctrl W the Walker owns Ctrl ↑ / Ctrl O; only Ctrl W (close) passes through.
      if (searching && k !== 'w') return;
      if (e.key === 'ArrowUp') { e.preventDefault(); up(); }
      else if (k === 'w') { e.preventDefault(); searching = !searching; query = ''; walkMode = false; }
      else if (k === 'o') { e.preventDefault(); openNote(); }
      else if (k === 'h') { e.preventDefault(); helpOpen = !helpOpen; }
    };
    window.addEventListener('keydown', onKey);
    return () => { disposed = true; unlisten?.(); window.removeEventListener('keydown', onKey); };
  });

  const rowsOf = (ids: string[]) => ids.map((id) => g!.byId[id]);
  const toggleSection = (k: RelKey) => (closed = { ...closed, [k]: !closed[k] });
  const toggleFull = (k: RelKey) => (full = { ...full, [k]: !full[k] });
</script>

<svelte:window bind:innerWidth={W} bind:innerHeight={H} />
<svelte:document onvisibilitychange={onVisible} />

{#snippet glyphBox(n: any, px = 22)}
  {@const gl = glyph(n, th, th.bg)}
  <span aria-hidden="true" class="glyph" style="width:{px}px;height:{px}px">
    <span class="abs" style={gl.ring}></span><span class="abs" style={gl.disc}></span>
    {#each gl.pips as p}<span class="abs" style={p.style}></span>{/each}
  </span>
{/snippet}

{#snippet row(n: any, extra = '')}
  <button type="button" class="row" onclick={() => pick(n.id)}>
    {@render glyphBox(n)}<span class="ell grow">{n.t}</span><span class="muted small">{extra || KIND_LABEL[n.k as keyof typeof KIND_LABEL].toLowerCase()}</span>
  </button>
{/snippet}

{#snippet healthLine()}
  <span>{size === 'phone' ? (node ? KIND_LABEL[node.k] : '') : kindLine}</span>
  {#each health as x}<span class="hl"><span class="hdot" style={x.dot}></span>{x.text}</span>{/each}
{/snippet}

<!-- Top lines are the hypothesis (John's words). Without one, the summary shows, marked as a summary,
     so it never passes for a hypothesis. -->
{#snippet topLines(cls: string)}
  {#if node?.s}<p class={cls}>{node.s}</p>
  {:else if node?.sum}<p class="{cls} is-summary"><span class="sum-tag mono">Summary</span>{node.sum}</p>
  {:else}<p class="{cls} muted">No hypothesis yet.</p>{/if}
{/snippet}

{#snippet proposalBand()}
  {#if node?.proposed}
    <section class="proposal" aria-label="Proposed node">
      <p class="small"><span class="sum-tag mono">Proposed</span>An agent placed this here; it isn't part of the tree until you apply it.</p>
      <div class="deck-row"><button type="button" class="btn" disabled={propBusy} onclick={() => decideProposal(false)}>Decline</button><button type="button" class="btn primary" disabled={propBusy} onclick={() => decideProposal(true)}>Apply</button></div>
    </section>
  {/if}
  {#if propMsg}<p class="small muted">{propMsg}</p>{/if}
{/snippet}

{#snippet statPills()}
  <!-- John 2026-12-26: "if:Inbox|if:To Test | Refs"; "Currents automatically have the available space
       to live and therefore don't have to be accounted for above." Zero counts and Current are hidden. -->
  {#each stats.filter(([, n, , k]) => k !== null && (k === 'refs' || n > 0)) as [label, n, color, key]}
    {#if key}
      <button type="button" class="stat" class:on={stagePanel === key} aria-expanded={stagePanel === key} aria-label="{n} {label}" title="{n} {label}" onclick={() => toggleStage(key)} style={n ? '' : 'color: var(--muted)'}>
        <span class="sdot" style="background:{color}"></span><span class="mono strong">{n}</span><span class="slabel">{label}</span>
      </button>
    {:else}
      <span class="stat" style={n ? '' : 'color: var(--muted)'}><span class="sdot" style="background:{color}"></span><span class="mono strong">{n}</span>{label}</span>
    {/if}
  {/each}
{/snippet}

{#snippet pencil()}
  {#if node && node.k !== 'flow'}<button type="button" class="pencil" aria-label="Edit note" title="Edit note" onclick={openNote}><svg width="15" height="15" viewBox="0 0 16 16" aria-hidden="true"><path d="M11.5 1.8l2.7 2.7-8.6 8.6-3.4.7.7-3.4z" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linejoin="round"/></svg></button>{/if}
{/snippet}

{#snippet currentList()}
  <!-- John 2026-12-26: "The note is the card. Right aligned pencil icon clears it out." / "right aligned
       icon on the 'current' row, that is, as the action button in that row". Falls back to In progress,
       then to a bare row, so the pencil is always there. -->
  {#if !currents.length && !(ipReal > 0)}<div class="sec-head pencil-only">{@render pencil()}</div>{/if}
  {#if currents.length}
    <section class="currents" aria-label="Current">
      <h2 class="sec-head" style="--sec:{th.cur}">Current <span class="mono">{currents.length}</span>{@render pencil()}</h2>
      {#each currents as c}
        <button type="button" class="cur-row" title={c.calm ? c.state : undefined} onclick={openNote}>
          {#if c.name}
            <span class="cur-lights" aria-label="repo {c.repo ?? 'unset'}, health {c.pain ?? 'unset'}"><span class="hdot" style="background:{hColor(th, c.repo as any)}"></span><span class="hdot" style="background:{hColor(th, c.pain as any)}"></span></span>
            <span class="strong cur-name">{c.name}</span>
          {/if}
          {#if !c.calm && c.state}<span class="cur-state clamp1">{c.state}</span>{/if}
        </button>
      {/each}
    </section>
  {/if}
  {#if ipReal > 0}
    <section class="currents ip-box" aria-label="In progress">
      <h2 class="sec-head" style="--sec:{th.test}">In progress <span class="mono">{ipReal}</span>{#if ipMismatch}<span class="ip-note small muted">{ipMismatch}</span>{/if}{#if !currents.length}{@render pencil()}{/if}</h2>
      {#each inProgress as p}
        <button type="button" class="cur-row" title={p.where || undefined} onclick={() => openTarget(p)}>
          <span class="ip-mark" class:repo={p.repo} style="border:2px solid {th.test}"></span>
          {#if p.name}<span class="strong cur-name">{p.name}</span>{/if}
          {#if p.lights}<span class="cur-lights ip-lights" aria-label="repo {p.lights[0] ?? 'unset'}, pain {p.lights[1] ?? 'unset'}">{#each p.lights as v}<span class="hdot" style={v ? `background:${hColor(th, v as any)}` : `border:1.5px solid ${th.muted}`}></span>{/each}</span>{/if}
          {#if p.why}<span class="cur-state wrap" class:own-line={!!p.name && !p.lights}>{p.why}</span>{/if}
          {#if p.where}<span class="mono small muted ip-where">{p.where.replace(/^.*\//, '')}</span>{/if}
        </button>
      {/each}
    </section>
  {/if}
{/snippet}

{#snippet stageList()}
  {#if stagePanel}
    <section class="stage-list" aria-label={stagePanel === 'test' ? 'To test' : stagePanel === 'refs' ? 'References' : 'Inbox'}>
      {#if stagePanel === 'refs'}
        <h2 class="cap">References <span class="mono">{refRows.length}</span><button type="button" class="link-help small" onclick={async () => (opened = { path: (await rootPath()) + '/links.md', name: 'How links move' })}>How links move</button></h2>
        {#each refRows as r, i (i)}
          <button type="button" class="row ref-row" class:archived={r.state === 'archived'} title={r.note ?? r.target} onclick={() => openRef(r)} disabled={!r.target && !r.node}>
            <span class="vdot" style={stateColor(r.state) ? `background:${stateColor(r.state)}` : `border:1.5px solid ${th.muted}`}></span>
            <span class="ref-main"><span class="ell strong">{r.label}</span>{#if r.note}<span class="ref-note clamp1 small muted">{r.note}</span>{/if}</span>
            <span class="mono small muted">{r.node ? 'node' : r.state ?? (r.kind === 'link' ? 'link' : r.kind)}</span>
          </button>
        {/each}
      {:else if stagePanel === 'test'}
        <h2 class="cap">Trials <span class="mono">{trials.length}</span></h2>
        {#each trials as t (t.id)}
          <div class="trial">
            <span class="mono small muted">{t.date}</span>
            <span class="vdot" title={t.verdict} aria-label={t.verdict} style={VERDICT_DOT[t.verdict] ? `background:${hColor(th, VERDICT_DOT[t.verdict] as any)}` : `border:1.5px solid ${th.muted}`}></span>
            <span class="outcome">{t.outcome}</span>
          </div>
        {:else}<p class="muted small">No trials yet.</p>{/each}
        <h2 class="cap">To test <span class="mono">{stageFiles.length}</span></h2>
      {/if}
      {#if stagePanel === 'inbox' && stageFiles.some((f) => f.name.endsWith('.md'))}<button type="button" class="btn primary deck-open" onclick={openDeck}>Triage {stageFiles.filter((f) => f.name.endsWith('.md')).length}</button>{/if}
      {#if stagePanel !== 'refs'}{#each stageFiles as f (f.absPath)}
        <button type="button" class="row" onclick={() => (opened = { path: f.absPath, name: f.name })}><span class="ell grow">{stageTitles[f.absPath] ?? f.name.replace(/\.md$/, '')}</span></button>
      {:else}<p class="muted small">Nothing here.</p>{/each}{/if}
    </section>
  {/if}
{/snippet}

<div class="app {size}" style="{cssVars} width:{W}px; height:{H}px;">
  {#if needsStorage}
    <div class="storage">
      <p>flownoter reads your notes from the Syncthing folder (/storage/emulated/0/syncthing/flownotes). Android needs "All files access" turned on for it.</p>
      <button type="button" class="btn primary" onclick={grantStorage}>Grant storage access</button>
    </div>
  {/if}
  {#if error}<p class="err">Scan failed: {error}</p>{/if}
  {#if g && node}
    {#if size === 'full'}
      <header class="band full-band">
        <div class="col left">
          <span class="brand">flownoter</span>
          <span class="muted small">{crumb}</span>
          <span class="theme-chip"><span class="sdot" style="background:var(--accent)"></span>{th.name} · active.json</span>
        </div>
        <div class="col mid">
          <div class="title-row"><h1>{node.t}</h1><div class="meta">{@render healthLine()}</div></div>
          {@render topLines('top-lines clamp3')}
        </div>
        <div class="col right">
          <div class="legend">
            <span><i style="border-top:1.5px solid var(--accent)"></i>Edges</span><span><i style="border-top:1px solid var(--faint)"></i>Parent / Children</span>
            <span><i style="border-top:1px dashed var(--mid)"></i>implementation</span><span><i style="border-top:1.5px dotted var(--mid)"></i>md-link</span>
          </div>
          <div class="muted small"><span class="mono">Ctrl ↑</span> up · <span class="mono">Ctrl W</span> search · <span class="mono">Ctrl O</span> open · <span class="mono">Ctrl H</span> help</div>
        </div>
      </header>
      <div class="full-body">
        <aside class="rail" aria-label="Flows">
          <h2 class="cap">Flows</h2>
          {#each [...busyFlows, ...(quietOpen ? quietFlows : [])] as f (f.id)}
            <button type="button" class="row rail-row" class:focus={f.id === focus} class:path={onPath.has(f.id)} onclick={() => pick(f.id)}>
              {@render glyphBox(f, 24)}<span class="ell grow strong">{f.t}</span>{#if painIn[f.f]}<span class="pain-n mono small" title="{painIn[f.f]} in red pain"><span class="hdot" style="background:var(--bad)"></span>{painIn[f.f]}</span>{/if}<span class="mono small muted">{pendingIn[f.f] || ''}</span>
            </button>
            {#if onPath.has(f.id)}
              <div class="rail-kids">
                {#each kidsOf(f.id) as e (e.id)}
                  {@const k = g.byId[e.id]}
                  <button type="button" class="row rail-row" class:focus={k.id === focus} class:path={onPath.has(k.id)} onclick={() => pick(k.id)}>
                    {@render glyphBox(k)}<span class="ell grow">{k.t}</span><span class="mono small muted">{k.c.inbox + k.c.test + k.c.cur || ''}</span>
                  </button>
                {/each}
              </div>
            {/if}
          {/each}
          {#if quietFlows.length}
            <button type="button" class="overhang rail-quiet" onclick={() => (quietOpen = !quietOpen)}>{quietOpen ? 'Hide quiet flows' : `+${quietFlows.length} quiet flows`}</button>
          {/if}
        </aside>
        <main class="graph-cell">
          <Graph {g} {focus} {th} w={Math.max(400, W - 740)} h={H - 153} onPick={pick} />
        </main>
        <aside class="panel" class:note-open={!!opened} aria-label="Node detail">
          {#if opened}<div class="note-in"><MarkdownPane path={opened.path} name={opened.name} kind="markdown" onExit={() => (opened = null)} onOpenTarget={(rel) => node && (opened = { path: node.dir + '/' + rel.replace(/^\.\//, ''), name: rel.replace(/^.*\//, '') })} onPickNode={(id) => g?.byId[id] && pick(id)} onOpenFile={openAbs} showHypothesis={size !== 'phone'} /></div>{:else}
          <div class="controls">
            <button type="button" class="btn" disabled={!parent} title={parent ? 'Up to ' + g.byId[parent].t : 'No parent'} onclick={up}>Up <span class="mono key">Ctrl ↑</span></button>
            <button type="button" class="btn" onclick={() => { searching = true; query = ''; }}>Search <span class="mono key">Ctrl W</span></button>
            <button type="button" class="btn primary" onclick={openNote} disabled={node.k === 'flow'}>Open note <span class="mono key">Ctrl O</span></button>
          </div>
          {#if node.repo}<RepoLinks repo={node.repo} onOpen={openAbs} />{/if}{@render proposalBand()}
          <div class="stats">{@render statPills()}</div>
          {@render stageList()}
          {@render currentList()}
          {#each groups as gp (gp.key)}
            {@const open = !closed[gp.key]}
            {@const all = !!full[gp.key]}
            <section class="group">
              <button type="button" class="ghead" aria-expanded={open} onclick={() => toggleSection(gp.key)}>
                <span class="chev" class:open>›</span><span class="grow">{gp.title}</span><span class="mono">{gp.ids.length}</span>
              </button>
              {#if open}
                {#each rowsOf(all ? gp.ids : gp.ids.slice(0, OVERHANG)) as n (n.id)}{@render row(n)}{/each}
                {#if gp.ids.length > OVERHANG}<button type="button" class="overhang" onclick={() => toggleFull(gp.key)}>{all ? 'Show fewer' : `+${gp.ids.length - OVERHANG} more`}</button>{/if}
              {/if}
            </section>
          {/each}
          {/if}
        </aside>
      </div>
    {:else if size === 'half'}
      <header class="band half-band">
        <div class="crumbline small muted"><span class="brand">flownoter</span><span class="ell grow">{crumb}</span><span class="theme-chip"><span class="sdot" style="background:var(--accent)"></span>{th.name} · active.json</span></div>
        <div class="title-row"><h1>{node.t}</h1><div class="meta">{@render healthLine()}</div></div>
        {@render topLines('top-lines clamp3 half-lines')}
      </header>
      {@const rest = H - 153}
      <main class="graph-cell" style="height:{Math.floor(rest / 2)}px"><Graph {g} {focus} {th} w={W} h={Math.floor(rest / 2)} onPick={pick} cap={8} cap2={14} /></main>
      <section class="bottom" class:note-open={!!opened} style="height:{Math.ceil(rest / 2)}px" aria-label="Node detail">
        {#if opened}<div class="note-in"><MarkdownPane path={opened.path} name={opened.name} kind="markdown" onExit={() => (opened = null)} onOpenTarget={(rel) => node && (opened = { path: node.dir + '/' + rel.replace(/^\.\//, ''), name: rel.replace(/^.*\//, '') })} onPickNode={(id) => g?.byId[id] && pick(id)} onOpenFile={openAbs} showHypothesis={size !== 'phone'} /></div>{:else}
        <div class="controls">
          <div class="stats left-stats">{@render statPills()}</div>
          <button type="button" class="btn" disabled={!parent} onclick={up}>Up <span class="mono key">Ctrl ↑</span></button>
          <button type="button" class="btn" onclick={() => { searching = true; query = ''; }}>Search <span class="mono key">Ctrl W</span></button>
          <button type="button" class="btn primary" onclick={openNote} disabled={node.k === 'flow'}>Open note <span class="mono key">Ctrl O</span></button>
        </div>
        {#if node.repo}<RepoLinks repo={node.repo} onOpen={openAbs} />{/if}{@render proposalBand()}
        {@render currentList()}
        <div class="tabs">
          {#each groups as gp (gp.key)}
            <button type="button" class="tab" class:on={openGroup === gp.key} aria-expanded={openGroup === gp.key} onclick={() => { openGroup = openGroup === gp.key ? null : gp.key; stagePanel = null; }}>{gp.title} <span class="mono">{gp.ids.length}</span></button>
          {/each}
        </div>
        {@render stageList()}
        {#if openGroup && !opened}
          <div class="two-col">{#each rowsOf(groups.find((x) => x.key === openGroup)?.ids ?? []) as n (n.id)}{@render row(n)}{/each}</div>
        {/if}
        {/if}
      </section>
    {:else}
      {@const rest = H - band}
      {@const gh = opened || openGroup === 'more' ? Math.floor(rest / 2) : rest - Math.min(Math.ceil(navPx + sheetPx + 36), Math.floor(rest / 2))}
      <header class="band phone-band" class:compact={halfHeight} bind:clientHeight={bandPx}>
        <span class="ell small muted crumb-phone">{crumb}</span>
        <h1 class="clamp2">{node.t}</h1>
        <div class="meta">{@render healthLine()}</div>
      </header>
      <div class="graph-cell" style="height:{gh}px">
        <Graph {g} {focus} {th} w={W} h={gh} mode="stagger" cap={halfHeight ? Math.max(2, Math.floor((gh - 60) / 48) + 1) : 5} satellites={halfHeight} onPick={pick} onMore={() => (openGroup = openGroup === 'more' ? null : 'more')} />
        <!-- John 2026-12-26: magnifying glass at the bottom of the graph, written onto it so it takes no space. -->
        <button type="button" class="graph-search" aria-label="Search nodes" onclick={() => { searching = true; query = ''; }}>
          <svg width="15" height="15" viewBox="0 0 16 16" aria-hidden="true"><circle cx="6.5" cy="6.5" r="5" fill="none" stroke="currentColor" stroke-width="1.8"/><line x1="10.3" y1="10.3" x2="15" y2="15" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/></svg>
        </button>
      </div>
      <div class="bottom phone-bottom" style="height:{H - band - gh}px">
        <!-- One row (John, 2026-12-26): pills left, only when they have entries; Note | Taskboard |
             Scratchpad right. "If they don't it shouldn't show shit." -->
        <nav class="phone-nav" aria-label="Note actions" bind:clientHeight={navPx}>
          <div class="nav-pills">{@render statPills()}</div>
          {#if node.repo}<RepoLinks repo={node.repo} onOpen={openAbs} />{/if}
        </nav>
        <section class="sheet" class:note-open={!!opened} aria-label="Node detail">
          {#if opened}<div class="note-in"><MarkdownPane path={opened.path} name={opened.name} kind="markdown" onExit={() => (opened = null)} onOpenTarget={(rel) => node && (opened = { path: node.dir + '/' + rel.replace(/^\.\//, ''), name: rel.replace(/^.*\//, '') })} onPickNode={(id) => g?.byId[id] && pick(id)} onOpenFile={openAbs} showHypothesis={size !== 'phone'} /></div>
          {:else if openGroup === 'more'}
            <div class="sheet-head"><h2 class="cap">All neighbors</h2><button type="button" class="btn" onclick={() => (openGroup = null)}>Done</button></div>
            {#each groups as gp (gp.key)}{#each rowsOf(gp.ids) as n (n.id)}{@render row(n, gp.title)}{/each}{/each}
          {:else}
            <div class="sheet-fit" bind:clientHeight={sheetPx}>
              {@render proposalBand()}
              {@render stageList()}
              {@render currentList()}
            </div>
          {/if}
        </section>
      </div>
    {/if}
  {:else if !error}
    <p class="loading muted">Scanning flownotes…</p>
  {/if}

  {#if searching && g}
    <div class="overlay" role="dialog" aria-label={walkMode ? 'Walk folders' : 'Search nodes'}>
      <div class="search-box">
        <div class="mode-tabs" role="tablist">
          <button type="button" role="tab" class="tab" class:on={!walkMode} aria-selected={!walkMode} onclick={() => (walkMode = false)}>Nodes</button>
          <button type="button" role="tab" class="tab" class:on={walkMode} aria-selected={walkMode} onclick={() => openWalker()}>Folders</button>
        </div>
        {#if walkMode}
          {#if walkNode && walkNode.id !== focus}<button type="button" class="btn walk-node" onclick={() => { pick(walkNode!.id); searching = false; }}>Go to node: {walkNode.t}</button>{/if}
          {#if walkErr}<p class="err small">{walkErr}</p>{/if}
          {#if walkListing}
            <div class="walker-cell">
              <Walker initialPath={walkListing.path} listing={walkListing} loadOnMount={false} tapOpens rootName="flownotes"
                onOpenPath={listFolder} onPathChange={(ev) => (walkListing = ev.listing)} onOpen={(ev) => walkOpen(ev.entry)} />
            </div>
          {/if}
        {:else}
          <!-- svelte-ignore a11y_autofocus -->
          <input class="search" placeholder="Search nodes" bind:value={query} autofocus />
          <div class="hits">{#each hits as n (n.id)}{@render row(n, n.f)}{/each}</div>
        {/if}
        <button type="button" class="btn" onclick={() => (searching = false)}>Close <span class="mono key">Esc</span></button>
      </div>
    </div>
  {/if}
  {#if deck}
    <div class="overlay" role="dialog" aria-label="Triage inbox">
      <div class="search-box deck">
        <div class="deck-head small muted"><span>{node?.t} · inbox</span><span class="mono">{deck.length ? `${Math.min(deckAt + 1, deck.length)} / ${deck.length}` : 'done'}</span></div>
        {#if deckCard}
          <h2 class="deck-title">{deckCard.title}</h2>
          {#if deckCard.url}<button type="button" class="deck-url mono small" onclick={() => openUrl(deckCard!.url)}>{deckCard.url}</button>{#if linkState(deckCard.url)}<span class="small muted"> · already {linkState(deckCard.url)!.state} in {linkState(deckCard.url)!.node}</span>{/if}{/if}
          {#if deckCard.about}<p class="deck-about">{deckCard.about}</p>{/if}
          {#if deckCard.note}<p class="deck-note small"><span class="muted">Note:</span> {deckCard.note}</p>{/if}
          {#if deckMode === 'archive'}
            <div class="deck-row">{#each ['off-topic', 'superseded', 'not worth testing', 'dead link'] as r}<button type="button" class="tab" class:on={deckReason === r} onclick={() => (deckReason = r)}>{r}</button>{/each}</div>
            <input class="search" placeholder="Why it's out (required)" bind:value={deckReason} />
            <div class="deck-row"><button type="button" class="btn" onclick={() => (deckMode = '')}>Back</button><button type="button" class="btn primary" disabled={!deckReason.trim() || deckBusy} onclick={() => deckAct('archive')}>Archive</button></div>
          {:else if deckMode === 'scratch'}
            <select class="search" bind:value={deckRepo} aria-label="Repo scratchpad"><option value="">Pick a repo</option>{#each deckRepos as r (r)}<option value={r}>{r}</option>{/each}</select>
            <div class="deck-row"><button type="button" class="btn" onclick={() => (deckMode = '')}>Back</button><button type="button" class="btn primary" disabled={!deckRepo || deckBusy} onclick={() => deckAct('scratchpad')}>To {deckRepo || '…'} scratchpad</button></div>
          {:else}
            <div class="deck-actions">
              <button type="button" class="btn" disabled={deckBusy} onclick={() => deckAct('skip')}>Skip</button>
              <button type="button" class="btn" disabled={deckBusy} onclick={() => (deckMode = 'archive')}>Archive…</button>
              <button type="button" class="btn" disabled={deckBusy} onclick={() => (deckMode = 'scratch')}>Scratchpad…</button>
              <button type="button" class="btn primary" disabled={deckBusy} onclick={() => deckAct('to-test')}>To test</button>
            </div>
          {/if}
        {:else}<p class="muted">Nothing left in this inbox.</p>{/if}
        {#if deckMsg}<p class="small muted">{deckMsg}</p>{/if}
        <button type="button" class="btn" onclick={closeDeck}>Close <span class="mono key">Esc</span></button>
      </div>
    </div>
  {/if}
  {#if helpOpen}
    <div class="overlay" role="dialog" aria-label="Keys">
      <div class="search-box mono small">
        <div>Ctrl ↑ up to parent</div><div>Ctrl W search nodes · Folders tab walks the tree</div><div>Ctrl O open note</div><div>Ctrl H this help</div><div>Esc back / close</div>
        <div class="muted">In a note: Ctrl R / E / T read, edit, text · Ctrl S save</div>
        <button type="button" class="btn" onclick={() => (helpOpen = false)}>Close</button>
      </div>
    </div>
  {/if}
</div>

<style>
  :global(html), :global(body) { margin: 0; overflow: hidden; }
  .app { position: relative; overflow: hidden; background: var(--bg); color: var(--fg); font-family: 'IBM Plex Sans', system-ui, sans-serif; display: flex; flex-direction: column; }
  h1 { margin: 0; font-weight: 600; letter-spacing: -0.015em; }
  .mono { font-family: 'IBM Plex Mono', ui-monospace, monospace; font-variant-numeric: tabular-nums; }
  .small { font-size: 12.5px; } .muted { color: var(--muted); } .strong { font-weight: 600; } .grow { flex: 1 1 auto; }
  .ell { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; min-width: 0; }
  .abs { position: absolute; }
  .clamp3, .clamp5 { display: -webkit-box; -webkit-box-orient: vertical; overflow: hidden; }
  .clamp1, .clamp2 { display: -webkit-box; -webkit-box-orient: vertical; overflow: hidden; }
  .clamp1 { -webkit-line-clamp: 1; line-clamp: 1; } .clamp2 { -webkit-line-clamp: 2; line-clamp: 2; }
  .clamp3 { -webkit-line-clamp: 3; line-clamp: 3; } .clamp5 { -webkit-line-clamp: 5; line-clamp: 5; }
  .link-help { appearance: none; border: 0; background: none; color: var(--accent); font: inherit; text-transform: none; letter-spacing: 0; margin-left: auto; padding: 4px 0 4px 12px; min-height: 32px; cursor: pointer; float: right; }
  .proposal { border: 1px dashed var(--accent); border-radius: 8px; padding: 8px 10px; margin: 6px 0; }
  .proposal p { margin: 0 0 6px; }
  .deck { gap: 10px; }
  .deck-head { display: flex; justify-content: space-between; }
  .deck-title { margin: 0; font-size: 18px; line-height: 1.3; }
  .deck-url { appearance: none; border: 0; background: none; color: var(--accent); padding: 0; text-align: left; overflow-wrap: anywhere; cursor: pointer; }
  .deck-about { margin: 0; font-family: 'IBM Plex Serif', Georgia, serif; line-height: 1.45; }
  .deck-note { margin: 0; }
  .deck-row { display: flex; flex-wrap: wrap; gap: 8px; justify-content: flex-end; }
  /* Reverse-J: the commit action is last, under the right thumb; Skip is farthest from it. */
  .deck-actions { display: grid; grid-template-columns: repeat(4, 1fr); gap: 8px; }
  .deck-actions .btn, .deck-row .btn { min-height: 48px; }
  .deck-open { margin: 4px 0 8px auto; display: block; }
  .mode-tabs { display: flex; gap: 6px; }
  .walker-cell { min-height: 0; max-height: 60vh; overflow: auto; border: 1px solid var(--line); border-radius: 8px; }
  .walk-node { align-self: flex-start; }
  .ref-row { align-items: center; gap: 10px; min-height: 44px; }
  .ref-row.archived { opacity: 0.6; }
  .ref-main { display: flex; flex-direction: column; flex: 1 1 auto; min-width: 0; text-align: left; }
  .clamp1 { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .is-summary { color: var(--muted); }
  .sum-tag { font-size: 11px; letter-spacing: 0.04em; text-transform: uppercase; margin-right: 8px; padding: 1px 6px; border: 1px solid var(--faint); border-radius: 4px; font-family: 'IBM Plex Mono', ui-monospace, monospace; font-style: normal; }
  .top-lines { margin: 0; font-family: 'IBM Plex Serif', Georgia, serif; text-align: justify; hyphens: auto; }
  .band { flex: 0 0 auto; box-sizing: border-box; border-bottom: 1px solid var(--line); }
  .brand { font-weight: 700; font-size: 15px; color: var(--fg); }
  .theme-chip { display: inline-flex; align-items: center; gap: 7px; height: 26px; padding: 0 10px; border-radius: 13px; font-size: 12px; color: var(--muted); background: var(--surface); align-self: flex-start; white-space: nowrap; }
  .title-row { display: flex; align-items: baseline; gap: 16px; flex-wrap: wrap; }
  .meta { display: flex; flex-wrap: wrap; gap: 14px; font-size: 13px; color: var(--muted); }
  .hl { display: inline-flex; align-items: center; gap: 6px; }
  .hdot, .sdot { width: 9px; height: 9px; border-radius: 50%; flex: 0 0 auto; } .sdot { width: 8px; height: 8px; }
  /* full */
  .full-band { height: 153px; display: grid; grid-template-columns: 300px minmax(0, 1fr) 440px; }
  .col { box-sizing: border-box; display: flex; flex-direction: column; gap: 7px; padding: 16px 22px; min-width: 0; }
  .col.mid { padding: 14px 60px 12px; gap: 6px; } .col.mid h1 { font-size: 26px; line-height: 1.15; }
  .col.mid .top-lines { max-width: 1000px; font-size: 15.5px; line-height: 23px; }
  .col.left { border-right: 1px solid var(--line); } .col.right { border-left: 1px solid var(--line); padding: 14px 26px; gap: 9px; }
  .legend { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 4px 14px; font-size: 12px; color: var(--muted); }
  .legend span { display: flex; align-items: center; gap: 9px; } .legend i { width: 24px; display: inline-block; }
  .full-body { flex: 1 1 auto; min-height: 0; display: grid; grid-template-columns: 300px minmax(0, 1fr) 440px; }
  .rail { overflow: auto; padding: 16px 12px; border-right: 1px solid var(--line); }
  .rail-kids { display: flex; flex-direction: column; gap: 1px; margin: 2px 0 8px 21px; padding-left: 8px; border-left: 1px solid var(--line); }
  .rail-row { background: transparent; }
  .rail-quiet { width: 100%; margin-top: 8px; } .rail-row.path { background: var(--surface); } .rail-row.focus { background: var(--accent-soft); }
  .panel { max-width: 440px; overflow: auto; padding: 16px 24px 32px; border-left: 1px solid var(--line); display: flex; flex-direction: column; gap: 14px; background: var(--panel); }
  .graph-cell { position: relative; min-width: 0; min-height: 0; flex: 0 0 auto; }
  /* half */
  .half-band { height: 153px; padding: 12px 120px 10px; display: flex; flex-direction: column; gap: 6px; }
  .half-band h1 { font-size: 24px; line-height: 1.15; }
  .crumbline { display: flex; align-items: center; gap: 12px; }
  .half-lines { font-size: 15px; line-height: 21px; max-width: 720px; align-self: center; }
  .bottom { box-sizing: border-box; overflow: auto; padding: 12px 24px 20px; border-top: 1px solid var(--line); display: flex; flex-direction: column; gap: 12px; }
  .left-stats { margin-right: auto; }
  .tabs { display: flex; flex-wrap: wrap; justify-content: flex-end; gap: 6px; }
  .two-col { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 4px 8px; }
  /* phone */
  .phone-band { padding: 0 20px 10px; display: flex; flex-direction: column; gap: 4px; overflow: hidden; }
  .phone-band.compact .crumb-phone { height: 26px; line-height: 26px; font-size: 12.5px; }
  .phone-band.compact h1 { font-size: 18px; }
  .crumb-phone { display: block; height: 40px; line-height: 40px; font-size: 14px; }
  .phone-band h1 { font-size: 21px; line-height: 1.2; }
  .phone-lines { font-size: 14px; line-height: 20px; margin-top: 4px; }
  .phone-bottom { padding: 0; gap: 0; }
  .sheet-fit { display: flex; flex-direction: column; gap: 12px; }
  .phone-nav { display: flex; justify-content: flex-end; gap: 8px; padding: 8px 16px; border-bottom: 1px solid var(--line); }
  .phone-nav .btn { min-height: 48px; font-size: 15px; }
  .phone-nav { align-items: center; }
  /* No overlap by construction (John, 2026-12-26: "cap the radius ... by an equation rather than the
     hardbounds"): the row is a size container; pills scale with it via clamp(); buttons never shrink;
     the pill area only gets what is left and clips rather than sliding under a button. */
  .phone-nav { container-type: inline-size; }
  .phone-nav > :global(*:not(.nav-pills)) { flex: none; }
  .nav-pills { display: flex; gap: clamp(2px, 1cqi, 6px); margin-right: auto; min-width: 0; flex: 1 1 0; flex-wrap: nowrap; overflow: hidden; }
  .nav-pills:empty { display: none; }
  /* Phone row fit, measured over CDP at 412px (2026-12-26): six items overlapped by ~190px with labels.
     Pills keep dot + count (colour = inbox / to test / refs; label in title + aria-label). */
  .nav-pills .stat { min-height: 48px; padding: 0 clamp(3px, 1.5cqi, 8px); gap: clamp(2px, 1cqi, 5px); flex: 0 1 auto; min-width: 0; }
  .nav-pills .slabel { display: none; }
  .nav-pills .sdot { width: clamp(4px, 1.5cqi, 8px); height: clamp(4px, 1.5cqi, 8px); } /* 6px at 412 (John's 1px-radius ask) */
  .phone-nav .btn { padding: 0 10px; }
  .phone-nav :global(.rl) { padding: 4px 9px; }
  .phone-nav :global(.repo-links) { gap: 6px; }
  .graph-search { position: absolute; right: 12px; bottom: 8px; display: grid; place-items: center; width: 27px; height: 27px; padding: 0; border-radius: 50%; border: 1px solid var(--line); background: var(--surface); color: var(--muted); cursor: pointer; }
  .graph-search:focus-visible { outline: 2px solid var(--accent); outline-offset: 2px; }
  .sheet { flex: 1 1 auto; overflow: auto; display: flex; flex-direction: column; gap: 12px; padding: 14px 20px 20px; }
  .sheet-head { display: flex; align-items: center; justify-content: space-between; }
  /* shared controls */
  .controls { display: flex; justify-content: flex-end; align-items: center; gap: 8px; flex-wrap: wrap; }
  .btn { appearance: none; display: inline-flex; align-items: center; gap: 9px; height: 34px; padding: 0 11px; border-radius: 7px; font: inherit; font-size: 13px; border: 1px solid var(--line); background: var(--surface); color: var(--fg); cursor: pointer; }
  .btn.primary { border: 0; background: var(--accent); color: var(--on-accent); font-weight: 600; }
  .btn:disabled { opacity: 0.45; cursor: default; }
  .btn:hover:not(:disabled), .row:hover, .tab:hover, .stat:hover { filter: brightness(1.08); }
  .btn:focus-visible, .row:focus-visible, .tab:focus-visible, .stat:focus-visible, .ghead:focus-visible { outline: 2px solid var(--accent); outline-offset: 2px; }
  .key { font-size: 11px; opacity: 0.75; }
  .stats { display: flex; flex-wrap: wrap; gap: 6px; }
  .stat { appearance: none; display: inline-flex; align-items: center; gap: 6px; height: 30px; padding: 0 11px; border-radius: 15px; font: inherit; font-size: 12.5px; background: var(--surface); color: var(--fg); border: 1px solid transparent; cursor: pointer; }
  span.stat { cursor: default; }
  .stat.on, .tab.on { border-color: var(--accent); }
  .tab { appearance: none; height: 32px; padding: 0 12px; border-radius: 16px; font: inherit; font-size: 13px; border: 1px solid var(--line); background: var(--surface); color: var(--fg); cursor: pointer; }
  .row { appearance: none; display: flex; align-items: center; gap: 10px; min-height: 40px; padding: 0 10px; border: 0; border-radius: 8px; background: var(--surface); color: var(--fg); font: inherit; font-size: 14px; cursor: pointer; text-align: left; width: 100%; box-sizing: border-box; }
  .glyph { position: relative; flex: 0 0 auto; }
  .group { display: flex; flex-direction: column; gap: 4px; }
  .ghead { appearance: none; display: flex; align-items: center; gap: 8px; height: 34px; padding: 0 4px; border: 0; background: transparent; color: var(--muted); font: inherit; font-size: 12px; font-weight: 600; letter-spacing: 0.08em; text-transform: uppercase; cursor: pointer; }
  .chev { display: inline-block; transition: transform 0.15s; } .chev.open { transform: rotate(90deg); }
  .overhang { appearance: none; height: 34px; border: 1px dashed var(--mid); border-radius: 8px; background: transparent; color: var(--muted); font: inherit; font-size: 13px; cursor: pointer; }
  .cap { margin: 0 4px 6px; font-size: 11.5px; font-weight: 600; letter-spacing: 0.08em; text-transform: uppercase; color: var(--muted); }
  .currents { display: flex; flex-direction: column; gap: 6px; }
  .cur-row { display: flex; align-items: baseline; gap: 10px; min-width: 0; font-size: 14px; }
  .cur-lights { display: inline-flex; gap: 3px; flex: 0 0 auto; align-self: center; }
  .cur-name { flex: 0 0 auto; }
  .sec-head { margin: 0 0 2px; display: flex; align-items: center; gap: 8px; font-size: 11.5px; font-weight: 600; letter-spacing: 0.08em; text-transform: uppercase; color: var(--muted); }
  .pencil { appearance: none; margin-left: auto; display: grid; place-items: center; width: 30px; height: 30px; padding: 0; border: 0; border-radius: 6px; background: transparent; color: var(--muted); cursor: pointer; }
  .pencil:hover { color: var(--fg); } .pencil:focus-visible { outline: 2px solid var(--accent); outline-offset: 2px; }
  .sec-head.pencil-only::before { display: none; }
  .sec-head::before { content: ''; width: 10px; height: 10px; border-radius: 50%; background: var(--sec); }
  .ip-mark { width: 9px; height: 9px; border-radius: 50%; box-sizing: border-box; flex: 0 0 auto; align-self: center; }
  /* In progress wraps in full (John, 11-24); the section scrolls instead of clamping. */
  .ip-box { max-height: 40vh; overflow: auto; }
  .ip-box .cur-row { align-items: flex-start; flex-wrap: wrap; }
  .cur-state.wrap { white-space: normal; overflow-wrap: anywhere; flex: 1 1 0; line-height: 20px; }
  /* With a name in front, the reason drops to its own line, indented under the name. */
  .cur-state.wrap.own-line { flex-basis: 100%; padding-left: 19px; }
  .ip-box .ip-mark { margin-top: 5.5px; align-self: flex-start; }
  .ip-note { margin-left: 8px; font-weight: 400; text-transform: none; letter-spacing: 0; }
  .ip-box .ip-lights { align-self: flex-start; margin-top: 5.5px; }
  .ip-mark.repo { border-radius: 1.5px; transform: rotate(45deg) scale(0.9); }
  .ip-where { flex: 0 0 auto; max-width: 40%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  button.cur-row { appearance: none; border: 0; background: transparent; color: inherit; font: inherit; text-align: left; padding: 4px 6px; margin: 0 -6px; border-radius: 6px; cursor: pointer; width: calc(100% + 12px); }
  button.cur-row:hover { background: var(--surface); }
  .note-open { padding: 0; overflow: hidden; }
  .note-in { height: 100%; min-height: 0; overflow: hidden; }
  .cur-state { flex: 1 1 auto; min-width: 0; font-family: 'IBM Plex Serif', Georgia, serif; color: var(--muted); }
  .vdot { width: 9px; height: 9px; border-radius: 50%; display: inline-block; box-sizing: border-box; align-self: center; }
  .stage-list { display: flex; flex-direction: column; gap: 4px; }
  .trial { display: grid; grid-template-columns: auto auto 1fr; gap: 10px; align-items: baseline; padding: 6px 10px; border-radius: 8px; background: var(--surface); font-size: 13px; }
    .outcome { font-family: 'IBM Plex Serif', Georgia, serif; }
  .overlay { position: absolute; inset: 0; background: rgba(0, 0, 0, 0.35); display: flex; justify-content: flex-end; align-items: center; padding: 16px; z-index: 20; }
  .search-box { width: min(440px, 100%); max-height: 80%; display: flex; flex-direction: column; gap: 8px; padding: 16px; border-radius: 12px; background: var(--panel); border: 1px solid var(--line); }
  .search { height: 44px; padding: 0 12px; border-radius: 8px; border: 1px solid var(--line); background: var(--surface); color: var(--fg); font: inherit; font-size: 15px; }
  .hits { overflow: auto; display: flex; flex-direction: column; gap: 4px; }
  .note-layer { position: absolute; inset: 0; z-index: 30; background: var(--bg); }
  .loading, .err { padding: 24px; }
  .storage { padding: 24px 20px; display: flex; flex-direction: column; gap: 16px; align-items: flex-start; } .storage p { margin: 0; line-height: 22px; }
  /* Phone: every target is at least 48dp (John's gesture-bar rule). */
  .app.phone .btn, .app.phone .row, .app.phone .tab, .app.phone .ghead, .app.phone .overhang { min-height: 48px; }
  .app.phone .stat { min-height: 48px; padding: 0 14px; border-radius: 24px; }
  .app.phone button.cur-row { min-height: 48px; align-items: center; }
  .err { color: var(--accent); }
</style>
