<script lang="ts">
  // Neighborhood graph, ported from the design canvas's Graph.dc.html (DESIGN.md §2).
  // Deterministic: rings are ellipses sized to the viewport, depth-2 nodes fan out behind their
  // parent, and a short collision pass separates labels without leaving the ring. Same focus,
  // same picture. "stagger" is the phone mode (§3): pills staggered right/left, parent = Up.
  import { ranked, healthList, KIND_LABEL, type Graph, type Adj } from './data';
  import { type Theme, hexA, discStyle, ringStyle, pipsFor, edgeLine } from './theme';

  let {
    g, focus, th, w, h, mode = 'field', depth = 2, cap = 12, cap2 = 26, satellites = false,
    onPick, onMore
  }: {
    g: Graph; focus: string; th: Theme; w: number; h: number;
    mode?: 'field' | 'stagger'; depth?: number; cap?: number; cap2?: number;
    /** Half-height phone (John, 11-24): instead of health lights, dots circle each neighbor, one per
     *  further neighbor (max 8), so the second degree shows as breadth without being drawn. */
    satellites?: boolean;
    onPick: (id: string) => void; onMore?: () => void;
  } = $props();

  const SIZE: Record<string, number> = { flow: 22, node: 16, subnode: 13, implementation: 11 };
  let hover = $state<string | null>(null);

  function layout(f: string, o: { w: number; h: number; depth: number; caps: number[]; mx: number; my: number }) {
    const seen: Record<string, { d: number; parent: string | null }> = { [f]: { d: 0, parent: null } };
    const rings: string[][] = [[f]];
    let hidden: string[] = [], hiddenDeep = 0;
    for (let d = 1; d <= o.depth; d++) {
      let next: string[] = [];
      for (const u of rings[d - 1]) for (const e of ranked(g, u)) if (!seen[e.id]) { seen[e.id] = { d, parent: u }; next.push(e.id); }
      const c = o.caps[d - 1] || 999;
      if (next.length > c) {
        const over = next.slice(c);
        for (const id of over) delete seen[id];
        if (d === 1) hidden = over; else hiddenDeep += over.length;
        next = next.slice(0, c);
      }
      rings.push(next);
    }
    const D = o.depth, ax = o.w / 2 - o.mx, ay = o.h / 2 - o.my;
    const pos: Record<string, { x: number; y: number }> = { [f]: { x: 0, y: 0 } };
    const ang: Record<string, number> = {};
    const n1 = rings[1].length + (hidden.length ? 1 : 0), start = -Math.PI / 2;
    rings[1].forEach((id, i) => (ang[id] = start + (2 * Math.PI * i) / Math.max(n1, 1)));
    const moreAng = hidden.length ? start + (2 * Math.PI * rings[1].length) / n1 : null;
    for (let r = 2; r <= D; r++) {
      const span = ((2 * Math.PI) / Math.max(rings[r - 1].length, 1)) * 0.9;
      const kids: Record<string, string[]> = {};
      for (const id of rings[r]) (kids[seen[id].parent!] ??= []).push(id);
      for (const p of Object.keys(kids)) kids[p].forEach((id, j) => (ang[id] = ang[p] + span * ((j + 0.5) / kids[p].length - 0.5)));
    }
    const ids: string[] = [];
    for (let q = 1; q <= D; q++) for (const id of rings[q]) { ids.push(id); pos[id] = { x: Math.cos(ang[id]) * ax * q / D, y: Math.sin(ang[id]) * ay * q / D }; }
    if (ids.length > 1) {
      const all = [f, ...ids], rad: Record<string, number> = {};
      for (const id of all) rad[id] = id === f ? 46 : Math.max(Math.min(g.byId[id].t.length * 7, 150) / 2, 22) * 0.9;
      for (let it = 0; it < 140; it++) {
        for (let i = 0; i < all.length; i++) for (let j = i + 1; j < all.length; j++) {
          const A = pos[all[i]], B = pos[all[j]];
          const dx = B.x - A.x, dy = (B.y - A.y) * 1.6, dist = Math.sqrt(dx * dx + dy * dy) || 0.01;
          const min = rad[all[i]] + rad[all[j]];
          if (dist < min) {
            const push = ((min - dist) / dist) * 0.25;
            if (all[i] !== f) { A.x -= dx * push; A.y -= (dy * push) / 1.6; }
            if (all[j] !== f) { B.x += dx * push; B.y += (dy * push) / 1.6; }
          }
        }
        for (const id of ids) {
          const P = pos[id], dd = seen[id].d, t = Math.atan2(P.y / ay, P.x / ax);
          P.x += (Math.cos(t) * ax * dd / D - P.x) * 0.22; P.y += (Math.sin(t) * ay * dd / D - P.y) * 0.22;
        }
      }
    }
    return { pos, seen, ids, hidden, hiddenDeep, more: moreAng == null ? null : { x: Math.cos(moreAng) * ax / D, y: Math.sin(moreAng) * ay / D } };
  }

  const L = $derived(mode === 'field' && g.byId[focus] ? layout(focus, { w, h, depth: Math.min(depth, 2), caps: [cap, cap2, 30], mx: 90, my: 50 }) : null);

  const near = $derived.by(() => {
    const s = new Set<string>();
    if (hover && g.adj[hover]) { s.add(hover); for (const e of g.adj[hover]) s.add(e.id); }
    return s;
  });

  const field = $derived.by(() => {
    if (!L) return null;
    const cx = w / 2, cy = h / 2, hv = hover && L.pos[hover] ? hover : null;
    const vis = new Set([focus, ...L.ids]);
    const edges: string[] = [], drawn = new Set<string>();
    for (const a of vis) for (const e of g.adj[a]) {
      if (!vis.has(e.id)) continue;
      const key = a < e.id ? a + '|' + e.id : e.id + '|' + a;
      if (drawn.has(key)) continue; drawn.add(key);
      const A = L.pos[a], B = L.pos[e.id];
      const lit = !!hv && (a === hv || e.id === hv);
      const deep = (L.seen[a]?.d ?? 0) > 1 || (L.seen[e.id]?.d ?? 0) > 1;
      const op = hv ? (lit ? 1 : 0.12) : deep && e.k !== 'touches' ? 0.7 : 1;
      edges.push(edgeLine(cx + A.x, cy + A.y, cx + B.x, cy + B.y, e.k, th, lit, op));
    }
    const nodes = [...vis].map((id) => {
      const n = g.byId[id], P = L.pos[id], isF = id === focus, d = isF ? 0 : L.seen[id].d;
      const s = (SIZE[n.k] || 14) * (isF ? 2.1 : d > 1 ? 0.85 : 1);
      const cn = n.c, thick = isF ? 4 : 2.5, gap = isF ? 5 : 2.5;
      const ringR = cn.inbox + cn.test + cn.cur ? gap + thick : 0;
      const hit = Math.max(44, s + 2 * ringR + 8);
      const fs = isF ? 15 : d > 1 ? 12 : 13, maxW = isF ? 200 : d > 1 ? 120 : 150;
      const labelTop = hit / 2 + s / 2 + ringR + (isF ? 10 : 4);
      const halo = `0 0 3px ${th.bg}, 0 0 6px ${th.bg}, 0 0 10px ${th.bg}`;
      return {
        id, label: n.t,
        aria: n.t + ', ' + KIND_LABEL[n.k].toLowerCase() + healthList(n).filter((x) => x.v && x.v !== 'ok').map((x) => `, ${x.axis} ${x.v}`).join(''),
        anchor: `left: ${(cx + P.x).toFixed(1)}px; top: ${(cy + P.y).toFixed(1)}px; opacity: ${hv && !near.has(id) ? 0.18 : 1}; z-index: ${isF ? 3 : hv === id ? 4 : 2};`,
        hit: `left: ${-hit / 2}px; top: ${-hit / 2}px; width: ${hit}px; height: ${hit}px; color: ${th.accent};`,
        ring: ringStyle(cn, th, s, gap, thick),
        disc: discStyle(n, th, s, isF) + (hv === id && !isF ? ` box-shadow: 0 0 0 3px ${th.accent};` : ''),
        pips: pipsFor(n, th, s, th.bg, ringR, true, isF ? -1 : 0),
        labelStyle: `top: ${labelTop.toFixed(1)}px; max-width: ${maxW}px; font-size: ${fs}px; font-weight: ${isF ? 650 : hv === id ? 600 : 500}; color: ${d > 1 && hv !== id ? th.muted : th.fg}; text-shadow: ${halo};`
      };
    });
    let more: { anchor: string; style: string; text: string } | null = null;
    if (L.more) more = { anchor: `left: ${(cx + L.more.x).toFixed(1)}px; top: ${(cy + L.more.y).toFixed(1)}px;`, style: `left: -30px; top: -22px; width: 60px; height: 44px; border-radius: 22px; border: 1.5px dashed ${th.muted}; background: ${th.bg}; color: ${th.fg};`, text: '+' + L.hidden.length };
    else if (L.hidden.length + L.hiddenDeep > 0) more = { anchor: `left: ${w - 16}px; top: ${h - 16}px;`, style: `right: 0; bottom: 0; height: 32px; padding: 0 12px; white-space: nowrap; border-radius: 16px; border: 1.5px dashed ${th.muted}; background: ${th.bg}; color: ${th.muted};`, text: `+${L.hidden.length + L.hiddenDeep} not drawn` };
    return { edges, nodes, more };
  });

  // Phone: top `cap` neighbors as pills staggered right/left over the full height; the parent
  // always holds a slot (it IS the Up control: nothing above the touch line is tappable).
  const stagger = $derived.by(() => {
    if (mode !== 'stagger' || !g.byId[focus]) return null;
    const nb = ranked(g, focus), c = cap || 5;
    let vis: Adj[] = nb.slice(0, c);
    const par = nb.find((e) => e.k === 'contains' && !e.out);
    if (par && !vis.includes(par)) vis = [...vis.slice(0, c - 1), par];
    const ph = 44;
    const hidden = nb.length - vis.length, slots = vis.length + (hidden ? 1 : 0);
    const m = Math.max(30, Math.round(h * 0.1) + ph / 2), cx = w / 2, cy = h / 2, pw = Math.round(Math.min(156, w * 0.38));
    const place = (i: number) => ({ x: i % 2 === 0 ? w * 0.75 : w * 0.25, y: slots < 2 ? cy : m + (i * (h - 2 * m)) / (slots - 1) });
    const edges: string[] = [];
    const pills = vis.map((e, i) => {
      const P = place(i), n = g.byId[e.id], lit = hover === e.id || hover === focus;
      edges.push(edgeLine(cx, cy, P.x, P.y, e.k, th, lit, hover && !lit ? 0.15 : 1));
      const gs = n.k === 'flow' ? 13 : 11;
      return {
        id: e.id, label: (e === par ? '↑ ' : '') + n.t, aria: (e === par ? 'Up to ' : '') + n.t,
        style: `left: ${(P.x - pw / 2).toFixed(1)}px; top: ${(P.y - ph / 2).toFixed(1)}px; width: ${pw}px; height: ${ph}px; background: ${th.surface}; border: 1px solid ${hover === e.id ? th.accent : hexA(th.fg, 0.12)}; color: ${th.fg}; opacity: ${hover && !near.has(e.id) ? 0.3 : 1};`,
        gbox: `width: ${healthList(n).length > 1 ? 28 : 24}px; height: 24px;`,
        ring: satellites ? 'display: none;' : ringStyle(n.c, th, gs, 2, 2.5), disc: discStyle(n, th, gs),
        pips: satellites ? [] : pipsFor(n, th, gs, th.surface, 0, false),
        sats: satellites ? satDots(e.id, gs) : []
      };
    });
    const n0 = g.byId[focus], s = 26, ringR = n0.c.inbox + n0.c.test + n0.c.cur ? 9 : 0, hit = Math.max(44, s + 2 * ringR + 8);
    const focusNode = {
      anchor: `left: ${cx}px; top: ${cy}px; z-index: 3;`,
      hit: `left: ${-hit / 2}px; top: ${-hit / 2}px; width: ${hit}px; height: ${hit}px;`,
      ring: ringStyle(n0.c, th, s, 5, 4), disc: discStyle(n0, th, s, true), pips: pipsFor(n0, th, s, th.bg, ringR, true, 1.5)
    };
    let more: { style: string; text: string } | null = null;
    if (hidden) { const P = place(slots - 1); more = { style: `left: ${(P.x - pw / 2).toFixed(1)}px; top: ${(P.y - 22).toFixed(1)}px; width: ${pw}px; height: 44px; border: 1.5px dashed ${th.muted}; background: ${th.bg}; color: ${th.fg};`, text: `+${hidden} more ▾` }; }
    return { edges, pills, focusNode, more };
  });

  // Dots on a circle around a pill glyph, one per neighbor other than the focus (max 8).
  // Same vocabulary as the edges: Edges (touches) accent dots, Parent/Children faint dots,
  // md-link muted dots, implementation small hollow diamonds. Strongest relations first.
  function satDots(id: string, gs: number): string[] {
    const rel = ranked(g, id).filter((x) => x.id !== focus).slice(0, 8), n = rel.length, r = gs / 2 + 5, z = 3.5;
    return rel.map((x, i) => {
      const a = -Math.PI / 2 + (2 * Math.PI * i) / n;
      const pos = `left: ${(12 + Math.cos(a) * r - z / 2).toFixed(1)}px; top: ${(12 + Math.sin(a) * r - z / 2).toFixed(1)}px; width: ${z}px; height: ${z}px; box-sizing: border-box;`;
      if (x.k === 'implementation') return pos + ` border-radius: 1px; transform: rotate(45deg); border: 1px solid ${th.muted};`;
      const c = x.k === 'touches' ? th.accent : x.k === 'contains' ? hexA(th.fg, 0.45) : th.muted;
      return pos + ` border-radius: 50%; background: ${c};`;
    });
  }

  const pick = (id: string) => { hover = null; onPick(id); };
</script>

<div class="fg-root" style="width: {w}px; height: {h}px; color: {th.fg};">
  {#if field}
    {#each field.edges as e, i (i)}<div class="fg-edge" style={e}></div>{/each}
    {#each field.nodes as n (n.id)}
      <div class="fg-anchor" style={n.anchor}>
        <button type="button" class="fg-node" style={n.hit} aria-label={n.aria}
          onclick={() => pick(n.id)} onmouseenter={() => (hover = n.id)} onmouseleave={() => (hover = null)}
          onfocus={() => (hover = n.id)} onblur={() => (hover = null)}>
          <span class="abs" style={n.ring}></span>
          <span class="abs" style={n.disc}></span>
          {#each n.pips as p}<span class="abs pip" style={p.style}><span style={p.letterStyle}>{p.letter}</span><span class="dot" style={p.dot}></span></span>{/each}
          <span class="fg-label" style={n.labelStyle}>{n.label}</span>
        </button>
      </div>
    {/each}
    {#if field.more}
      <div class="fg-anchor" style={field.more.anchor}>
        <button type="button" class="fg-node fg-more" style={field.more.style} onclick={() => onMore?.()}>{field.more.text}</button>
      </div>
    {/if}
  {:else if stagger}
    {#each stagger.edges as e, i (i)}<div class="fg-edge" style={e}></div>{/each}
    <div class="fg-anchor" style={stagger.focusNode.anchor}>
      <span class="fg-node" style={stagger.focusNode.hit} aria-hidden="true">
        <span class="abs" style={stagger.focusNode.ring}></span>
        <span class="abs" style={stagger.focusNode.disc}></span>
        {#each stagger.focusNode.pips as p}<span class="abs pip" style={p.style}><span style={p.letterStyle}>{p.letter}</span><span class="dot" style={p.dot}></span></span>{/each}
      </span>
    </div>
    {#each stagger.pills as p (p.id)}
      <button type="button" class="fg-pill" style={p.style} aria-label={p.aria} onclick={() => pick(p.id)}>
        <span class="gbox" style={p.gbox}>
          <span class="abs" style={p.ring}></span><span class="abs" style={p.disc}></span>
          {#each p.pips as q}<span class="abs pip" style={q.style}><span class="dot" style={q.dot}></span></span>{/each}
          {#each p.sats as d}<span class="abs" style={d}></span>{/each}
        </span>
        <span class="pill-label">{p.label}</span>
      </button>
    {/each}
    {#if stagger.more}<button type="button" class="fg-pill fg-more" style={stagger.more.style} onclick={() => onMore?.()}>{stagger.more.text}</button>{/if}
  {/if}
</div>

<style>
  .fg-root { position: relative; overflow: hidden; font-family: 'IBM Plex Sans', system-ui, sans-serif; }
  .fg-edge { position: absolute; }
  .fg-anchor { position: absolute; width: 0; height: 0; transition: left 0.45s cubic-bezier(0.2, 0.8, 0.2, 1), top 0.45s cubic-bezier(0.2, 0.8, 0.2, 1), opacity 0.15s; }
  .fg-node { position: absolute; appearance: none; border: 0; padding: 0; margin: 0; background: transparent; cursor: pointer; font: inherit; color: inherit; }
  .fg-node:focus-visible, .fg-pill:focus-visible { outline: 2px solid currentColor; outline-offset: 2px; border-radius: 999px; }
  .abs { position: absolute; }
  .pip { display: flex; align-items: center; gap: 2px; }
  .pip > span { display: block; }
  .dot { flex: 0 0 auto; }
  .fg-label { position: absolute; left: 50%; transform: translateX(-50%); line-height: 1.25; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; pointer-events: none; }
  .fg-more { font-family: 'IBM Plex Mono', ui-monospace, monospace; font-size: 14px; font-weight: 600; font-variant-numeric: tabular-nums; }
  .fg-pill { position: absolute; display: flex; align-items: center; gap: 9px; box-sizing: border-box; padding: 0 14px 0 10px; border-radius: 22px; cursor: pointer; font: inherit; font-size: 14px; font-weight: 500; transition: top 0.4s cubic-bezier(0.2, 0.8, 0.2, 1), left 0.4s cubic-bezier(0.2, 0.8, 0.2, 1), opacity 0.15s; z-index: 2; }
  .gbox { position: relative; flex: 0 0 auto; }
  .pill-label { flex: 1 1 auto; min-width: 0; text-align: left; font-size: 13px; line-height: 1.15; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; overflow: hidden; overflow-wrap: anywhere; }
</style>
