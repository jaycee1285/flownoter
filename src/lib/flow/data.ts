// The flownoter graph model. Ported from the approved design canvas (DESIGN.md):
// `build-data.ts` (scan → compact dataset) and the shared helpers of Graph/Main.dc.html.
// File reads happen in Rust (`scan_graph`: hypothesis, stage file counts, ## Current lines);
// everything here is pure, so the same code runs under Tauri and in a fixture test.

export type Health = 'ok' | 'strained' | 'pain';
export type Kind = 'flow' | 'node' | 'subnode' | 'implementation';
export type EdgeKind = 'touches' | 'implementation' | 'contains' | 'md-link' | 'ref';
/** A footer `fileRef:`/`htmlRef:`/`fsRef:` line, or a links.json entry (kind 'link', with a state). */
export type NodeRef = { kind: 'fileRef' | 'htmlRef' | 'fsRef' | 'link'; label: string; target: string; state?: string; note?: string; node?: string };

export type ScanNode = {
  id: string;
  path: string;
  title: string;
  kind: string;
  repo?: string | null;
  repo_health: string | null;
  pain_health: string | null;
  health: string | null;
  hypothesis: string | null;
  summary?: string | null;
  inbox_files: number;
  to_test_files: number;
  current: string[];
  in_progress?: string[];
  trials?: number;
  refs?: NodeRef[];
  status?: string | null;
};
export type ScanEdge = { source: string; target: string; kind: string; resolved: boolean; state?: string };
export type Scan = { nodes: ScanNode[]; edges: ScanEdge[]; links?: import('$lib/linkstates.svelte').LedgerLink[] };

export type FNode = {
  id: string;
  t: string; // title
  k: Kind;
  f: string; // flow id
  path: string; // node.md, or the flow folder for synthetic hubs
  dir: string; // folder holding node.md
  h: Health | null; // older single `health:`
  rp?: [Health | null, Health | null]; // [repo, pain]
  s: string; // hypothesis only (John's words)
  /** summary | purpose: shown, marked as a summary, only when there is no hypothesis. */
  sum?: string;
  /** References out of this node (footers, then links.json entries). */
  refs?: NodeRef[];
  /** true when an agent placed it and John hasn't applied it yet (status: proposed). */
  proposed?: boolean;
  current: string[];
  inProgress: string[];
  c: { inbox: number; test: number; cur: number };
  /** to-test files + trials only (no repo lines): lets the card say when the In progress list outruns to-test/. */
  tf?: number;
  /** Frontmatter `repo:` verbatim (`~/repos/x`); see repoName(). */
  repo?: string;
};
export type FEdge = [string, string, EdgeKind];
export type FData = { nodes: FNode[]; edges: FEdge[] };

const H: Record<string, Health> = {
  green: 'ok', good: 'ok', ok: 'ok', yellow: 'strained', strained: 'strained', red: 'pain', painful: 'pain', pain: 'pain'
};
const hw = (v: string | null | undefined): Health | null => (v ? H[v.toLowerCase()] ?? null : null);
const KINDS: Kind[] = ['flow', 'node', 'subnode', 'implementation'];
/** Node's path.dirname for '/'-separated paths: 'a/b' → 'a', 'a' → '.'. */
const dirname = (p: string) => (p.includes('/') ? p.replace(/\/[^/]*$/, '') : '.');
const rel = (root: string, p: string) => (p.startsWith(root + '/') ? p.slice(root.length + 1) : p);

const RANK: Record<string, number> = { touches: 5, implementation: 4, contains: 3, 'md-link': 2, ref: 2 };

/** Compact a `scan_graph` payload into the graph dataset (build-data.ts, minus fs). */
export function compact(scan: Scan, root: string): FData {
  const nodes: FNode[] = [];
  const byDir = new Map<string, string>();
  for (const n of scan.nodes) {
    const r = rel(root, n.path);
    const dir = dirname(r);
    const flow = r.split('/')[0];
    let t = n.title.replace(/^implementation-?/, '') || n.id;
    if (!t || t === 'implementation') t = n.id;
    const repo = hw(n.repo_health), pain = hw(n.pain_health);
    const k = (KINDS.includes(n.kind as Kind) ? n.kind : 'node') as Kind;
    nodes.push({
      id: n.id, t, k, f: flow, path: n.path, dir: dirname(n.path),
      h: n.health ? hw(n.health) : null,
      ...(repo || pain ? { rp: [repo, pain] as [Health | null, Health | null] } : {}),
      s: n.hypothesis ?? '',
      ...(n.summary ? { sum: n.summary } : {}),
      ...(n.refs?.length ? { refs: n.refs } : {}),
      ...(n.status === 'proposed' ? { proposed: true } : {}),
      current: n.current ?? [],
      inProgress: n.in_progress ?? [],
      tf: (n.to_test_files ?? 0) + (n.trials ?? 0),
      ...(n.repo ? { repo: n.repo } : {}),
      c: { inbox: n.inbox_files ?? 0, test: (n.to_test_files ?? 0) + (n.trials ?? 0) + (n.in_progress ?? []).filter((l) => /→\s*`?~?\/?[^`]*repos\//.test(l)).length, cur: (n.current ?? []).length }
    });
    if (k !== 'implementation' || !byDir.has(dir)) byDir.set(dir, n.id);
  }
  const ids = new Set(nodes.map((n) => n.id));

  // Synthetic flow hubs for top folders without a flow.md.
  for (const flow of [...new Set(nodes.map((n) => n.f))]) {
    if (ids.has(flow) || flow.endsWith('.md')) continue;
    const t = flow.replace(/-/g, ' ').replace(/\b\w/g, (c) => c.toUpperCase());
    nodes.push({ id: flow, t, k: 'flow', f: flow, path: root + '/' + flow, dir: root + '/' + flow, h: null, s: '', current: [], inProgress: [], c: { inbox: 0, test: 0, cur: 0 } });
    ids.add(flow);
    byDir.set(flow, flow);
  }

  const pair = new Map<string, FEdge>();
  const add = (a: string, b: string, kind: string) => {
    if (a === b || !ids.has(a) || !ids.has(b)) return;
    if (kind === 'folder' || kind === 'parent' || kind === 'subnode') kind = 'contains';
    if (!(kind in RANK)) return;
    const key = [a, b].sort().join('|');
    const prev = pair.get(key);
    if (!prev || RANK[kind] > RANK[prev[2]]) pair.set(key, [a, b, kind as EdgeKind]);
  };
  for (const e of scan.edges) {
    if (!e.resolved || e.kind === 'ledger' || e.kind === 'wikilink') continue;
    // `parent:` edges point child → parent; containment is parent → child, so flip them. (Folder
    // edges usually masked this; a flow.md parent has none, which made a child own its flow.)
    if (e.kind === 'parent') add(e.target, e.source, e.kind);
    else add(e.source, e.target, e.kind);
  }
  // Containment from the folder tree: nearest ancestor that is a node.
  for (const n of nodes) {
    const r = rel(root, n.path);
    const ndir = dirname(r);
    if (n.k === 'flow' && ndir === n.f) continue;
    let d = n.k === 'implementation' ? ndir : dirname(ndir);
    if (n.k === 'implementation' && byDir.get(d) === n.id) d = dirname(d);
    while (d && d !== '.') {
      const owner = byDir.get(d);
      if (owner && owner !== n.id) { add(owner, n.id, 'contains'); break; }
      d = dirname(d);
    }
  }
  return { nodes, edges: [...pair.values()] };
}

export type Adj = { id: string; k: EdgeKind; out: boolean };
export type Graph = { byId: Record<string, FNode>; adj: Record<string, Adj[]>; parentOf: Record<string, string>; nodes: FNode[] };

export function indexGraph(data: FData): Graph {
  const byId: Record<string, FNode> = {}, adj: Record<string, Adj[]> = {}, parentOf: Record<string, string> = {};
  for (const n of data.nodes) { byId[n.id] = n; adj[n.id] = []; }
  for (const [a, b, k] of data.edges) {
    if (!byId[a] || !byId[b]) continue;
    adj[a].push({ id: b, k, out: true });
    adj[b].push({ id: a, k, out: false });
    if (k === 'contains' && !parentOf[b]) parentOf[b] = a;
  }
  return { byId, adj, parentOf, nodes: data.nodes };
}

/** Red pain: the pain axis is red (`pain_health`), or the single older `health:` is. Surfaced first. */
export const isPain = (n: FNode | undefined): boolean => !!n && (n.rp ? n.rp[1] === 'pain' : n.h === 'pain');

/** Neighbor ranking (DESIGN.md §2): Edges, implementation, Parent/Children, md-link; then red pain
 *  first (John, 2026-11-30: swiftype, browser-tooling weren't surfacing), then degree, then id. */
export function ranked(g: Graph, id: string): Adj[] {
  return g.adj[id].slice().sort((x, y) =>
    (RANK[y.k] - RANK[x.k]) || (+isPain(g.byId[y.id]) - +isPain(g.byId[x.id])) || (g.adj[y.id].length - g.adj[x.id].length) || (x.id < y.id ? -1 : x.id > y.id ? 1 : 0));
}

export function healthList(n: FNode): { axis: 'repo' | 'health'; v: Health | null }[] {
  if (n.rp) return [{ axis: 'repo', v: n.rp[0] }, { axis: 'health', v: n.rp[1] }];
  if (n.h) return [{ axis: 'health', v: n.h }];
  return [];
}

export function chain(g: Graph, id: string): string[] {
  const out = [id];
  let cur = id, guard = 0;
  while (g.parentOf[cur] && guard++ < 10) { cur = g.parentOf[cur]; out.unshift(cur); }
  return out;
}

export const KIND_LABEL: Record<Kind, string> = { flow: 'Flow', node: 'Node', subnode: 'Subnode', implementation: 'Implementation' };
// Relation names written so a reader needs no vault vocabulary: Parent = containing node, Edges = authored touches.
export const REL = { up: 'Parent', touches: 'Edges', down: 'Children', impl: 'Implementations', implOf: 'Implements', links: 'Links' } as const;
export type RelKey = keyof typeof REL;

export function groupsFor(g: Graph, f: string): { key: RelKey; title: string; ids: string[] }[] {
  const G: Record<RelKey, string[]> = { up: [], touches: [], down: [], impl: [], implOf: [], links: [] };
  for (const e of ranked(g, f)) {
    const k: RelKey = e.k === 'contains' ? (e.out ? 'down' : 'up') : e.k === 'implementation' ? (e.out ? 'impl' : 'implOf') : e.k === 'touches' ? 'touches' : 'links';
    G[k].push(e.id);
  }
  return (Object.keys(REL) as RelKey[]).filter((k) => G[k].length).map((k) => ({ key: k, title: REL[k], ids: G[k] }));
}

/** Focus plus everything within `depth` hops, and the edges among them: the launch cache (no loading screen). */
export function neighborhood(data: FData, focus: string, depth = 2): FData {
  const g = indexGraph(data);
  if (!g.byId[focus]) return { nodes: [], edges: [] };
  const seen = new Set([focus]);
  let frontier = [focus];
  for (let d = 0; d < depth; d++) {
    const next: string[] = [];
    for (const id of frontier) for (const e of g.adj[id]) if (!seen.has(e.id)) { seen.add(e.id); next.push(e.id); }
    frontier = next;
  }
  return { nodes: data.nodes.filter((n) => seen.has(n.id)), edges: data.edges.filter(([a, b]) => seen.has(a) && seen.has(b)) };
}
