// Handled links (John, 2026-12-11): every ledger entry with a `url` (inbox / to-test / archive JSONs
// and links.json) is the record of what he has already dealt with. Wherever that URL shows up in
// flownoter (a note, a capture, a scratchpad, a board, a reference), it gets a state chip so he
// doesn't re-open it. The scan (Rust `scan_graph` → `links`) feeds `setLedgerLinks`.

export type LedgerLink = { url: string; state: string; node: string; id?: string; note?: string; ledger: string };
export type LinkState = { state: string; node: string; all: LedgerLink[] };

// Same-link test ported from VaultAdd's canonical normalizeUrl (~/repos/VaultAdd/shared/src/linkindex.ts),
// so "the same link" means the same thing in both apps.
const TRACKING_PARAMS = new Set([
  'utm_source', 'utm_medium', 'utm_campaign', 'utm_term', 'utm_content',
  'utm_id', 'gclid', 'fbclid', 'msclkid', 'mc_cid', 'mc_eid', 'igshid',
  'ref', 'ref_src',
]);
function encodeComponent(s: string): string {
  return [...s].map((ch) => {
    if (/[A-Za-z0-9\-._~]/.test(ch)) return ch;
    return [...new TextEncoder().encode(ch)].map((b) => '%' + b.toString(16).toUpperCase().padStart(2, '0')).join('');
  }).join('');
}
export function normalizeUrl(raw: string): string {
  try {
    const u = new URL(raw.trim());
    if (u.protocol !== 'http:' && u.protocol !== 'https:') return raw;
    let host = u.hostname.toLowerCase();
    while (host.endsWith('.')) host = host.slice(0, -1);
    if (host.startsWith('www.')) host = host.slice(4);
    const port = (u.protocol === 'http:' && u.port === '80') || (u.protocol === 'https:' && u.port === '443') ? '' : u.port;
    const pairs: Array<[string, string]> = [];
    u.searchParams.forEach((value, key) => { if (!TRACKING_PARAMS.has(key.toLowerCase())) pairs.push([key, value]); });
    pairs.sort((a, b) => (a[0] === b[0] ? (a[1] < b[1] ? -1 : a[1] > b[1] ? 1 : 0) : (a[0] < b[0] ? -1 : 1)));
    const query = pairs.map(([k, v]) => `${encodeComponent(k)}=${encodeComponent(v)}`).join('&');
    let p = u.pathname || '/';
    if (p.length > 1 && p.endsWith('/')) p = p.slice(0, -1);
    return `${u.protocol}//${host}${port ? ':' + port : ''}${p}${query ? '?' + query : ''}`;
  } catch {
    return raw;
  }
}

// When one URL sits in several ledgers, the most settled state wins: archived means "don't re-open".
const RANK: Record<string, number> = { archived: 4, current: 3, scratchpad: 3, 'to-test': 2, inbox: 1 };

let index = $state<Record<string, LinkState>>({});

// `decisions` (the batch review record) can be older than a later ledger choice, so it only sets
// the state when no real ledger knows the URL; it stays in `all` for the hover.
export function setLedgerLinks(links: LedgerLink[] | undefined) {
  const m: Record<string, LinkState> = {};
  const fromLedger = new Set<string>();
  const ordered = [...(links ?? [])].sort((a, b) => +(a.ledger === 'decisions') - +(b.ledger === 'decisions'));
  for (const l of ordered) {
    const k = normalizeUrl(l.url);
    const real = l.ledger !== 'decisions';
    const cur = m[k];
    if (!cur) { m[k] = { state: l.state, node: l.node, all: [l] }; if (real) fromLedger.add(k); continue; }
    cur.all.push(l);
    if (!real && fromLedger.has(k)) continue;
    if ((RANK[l.state] ?? 0) > (RANK[cur.state] ?? 0)) { cur.state = l.state; cur.node = l.node; }
  }
  index = m;
}

export function linkState(url: string): LinkState | null {
  return /^https?:\/\//i.test(url) ? index[normalizeUrl(url)] ?? null : null;
}
