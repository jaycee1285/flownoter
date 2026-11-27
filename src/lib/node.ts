// node.md decoration parser (joverse-shaped, but schema-soft).
//
// The schema-blind core renders folders from structure alone. A `node.md`, when
// present, *declares* a node's health, hypothesis, and subnode roster — the card
// reads what is declared, never computes it. Absent or partial node.md degrades
// to whatever fields exist; a folder with no node.md falls back to the structural
// view upstream. Nothing here is required for the core to work.
//
// Health is declared in two places by design:
//   - the node's OWN repo/pain health lives in frontmatter (repo_health/pain_health)
//   - each subnode's health is cached in the body "## Subnodes (repo / pain)" list
// The body list is a denormalized cache of the child node.md files; keeping the
// two in sync is the walk-up updater's job, not the card's. The card trusts the
// body list because that is the one read cheaply from a single file.

export type Health = 'green' | 'yellow' | 'red' | null;

/** One subnode row as cached in the parent body list: name + repo/pain health. */
export type SubnodeHealth = {
  name: string;
  repo: Health;
  pain: Health;
};

export type NodeDoc = {
  title: string;
  /** The node's own health (frontmatter). Displayed pain-first to match subnodes. */
  repoHealth: Health;
  painHealth: Health;
  hypothesis: string | null;
  status: string | null;
  lastTouched: string | null;
  subnodes: SubnodeHealth[];
  /** Extra frontmatter, populated only by the YAML path (loadNodeDoc under Tauri). */
  id?: string | null;
  kind?: string | null;
  /** `flow` (newer schema) or `flow_id` (older). */
  flow?: string | null;
  parent?: string | null;
  /** Older schema's single `health:` word. */
  health?: string | null;
  surfacesPressure?: boolean | null;
  implementationIds?: string[];
  /** Ids of nodes this one touches (edges are id-based, not path-based). */
  touches?: string[];
  repo?: string | null;
};

function normalizeHealth(raw: string | undefined): Health {
  switch ((raw ?? '').trim().toLowerCase()) {
    case 'green':
      return 'green';
    case 'yellow':
      return 'yellow';
    case 'red':
      return 'red';
    default:
      return null;
  }
}

function stripQuotes(value: string): string {
  const trimmed = value.trim();
  if (
    (trimmed.startsWith('"') && trimmed.endsWith('"')) ||
    (trimmed.startsWith("'") && trimmed.endsWith("'"))
  ) {
    return trimmed.slice(1, -1);
  }
  return trimmed;
}

// `- **name** — repo / pain` (em-dash or hyphen separator; health words only).
const SUBNODE_ROW = /^\s*-\s*\*\*(.+?)\*\*\s*[—-]\s*(\w+)\s*\/\s*(\w+)/;

/**
 * Parse a node.md source string into a NodeDoc. Returns null only when there is
 * no recognizable frontmatter at all; partial frontmatter yields a partial doc
 * (the card hides what is missing). The parser is deliberately tiny — no YAML
 * dependency — because the node.md frontmatter is flat key:value plus one inline
 * array, not arbitrary YAML.
 */
export function parseNodeDoc(source: string): NodeDoc | null {
  const fm = source.match(/^---\r?\n([\s\S]*?)\r?\n---/);
  if (!fm) return null;

  const front: Record<string, string> = {};
  for (const line of fm[1].split(/\r?\n/)) {
    const idx = line.indexOf(':');
    if (idx === -1) continue;
    const key = line.slice(0, idx).trim();
    const value = line.slice(idx + 1).trim();
    if (key) front[key] = value;
  }

  const body = source.slice(fm[0].length);
  const subnodes: SubnodeHealth[] = [];
  for (const line of body.split(/\r?\n/)) {
    const m = line.match(SUBNODE_ROW);
    if (m) {
      subnodes.push({ name: m[1].trim(), repo: normalizeHealth(m[2]), pain: normalizeHealth(m[3]) });
    }
  }

  return {
    title: front.title ? stripQuotes(front.title) : '',
    repoHealth: normalizeHealth(front.repo_health),
    painHealth: normalizeHealth(front.pain_health),
    hypothesis: front.hypothesis ? stripQuotes(front.hypothesis) : null,
    status: front.status ? stripQuotes(front.status) : null,
    lastTouched: front.last_touched ? stripQuotes(front.last_touched) : null,
    subnodes
  };
}

/** A subnode is collapsed (hidden behind the dropdown) only when fully healthy. */
export function isHealthy(node: SubnodeHealth): boolean {
  return node.repo === 'green' && node.pain === 'green';
}

const str = (v: unknown): string | null =>
  typeof v === 'string' ? v : typeof v === 'number' || typeof v === 'boolean' ? String(v) : null;
const strList = (v: unknown): string[] =>
  Array.isArray(v) ? v.map(str).filter((x): x is string => x !== null) : [];

/** Subnode rows live in the body list (a denormalized cache), not in frontmatter. */
function bodySubnodes(source: string): SubnodeHealth[] {
  const fm = source.match(/^---\r?\n([\s\S]*?)\r?\n---/);
  const body = fm ? source.slice(fm[0].length) : source;
  const out: SubnodeHealth[] = [];
  for (const line of body.split(/\r?\n/)) {
    const m = line.match(SUBNODE_ROW);
    if (m) out.push({ name: m[1].trim(), repo: normalizeHealth(m[2]), pain: normalizeHealth(m[3]) });
  }
  return out;
}

/** Build a NodeDoc from full parsed YAML frontmatter (Rust `read_frontmatter`). */
export function nodeDocFromFrontmatter(
  front: Record<string, unknown>,
  source: string
): NodeDoc {
  return {
    title: str(front.title) ?? '',
    repoHealth: normalizeHealth(str(front.repo_health) ?? undefined),
    painHealth: normalizeHealth(str(front.pain_health) ?? undefined),
    hypothesis: str(front.hypothesis),
    status: str(front.status),
    lastTouched: str(front.last_touched),
    subnodes: bodySubnodes(source),
    id: str(front.id),
    kind: str(front.kind),
    flow: str(front.flow) ?? str(front.flow_id),
    parent: str(front.parent),
    health: str(front.health),
    surfacesPressure: typeof front.surfaces_pressure === 'boolean' ? front.surfaces_pressure : null,
    implementationIds: strList(front.implementation_ids),
    touches: strList(front.touches),
    repo: str(front.repo)
  };
}

function hasTauri(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

/**
 * Load a node.md: full YAML via the Rust `read_frontmatter` command under Tauri; the flat
 * parser above as the fallback when invoke is absent (web build) or the command fails.
 */
export async function loadNodeDoc(path: string): Promise<NodeDoc | null> {
  const { readFile } = await import('./fileio');
  const source = await readFile(path);
  if (hasTauri()) {
    try {
      const { invoke } = await import('@tauri-apps/api/core');
      const front = await invoke<Record<string, unknown> | null>('read_frontmatter', { path });
      if (front && typeof front === 'object') return nodeDocFromFrontmatter(front, source);
    } catch {
      /* fall through to the flat parser */
    }
  }
  return parseNodeDoc(source);
}
